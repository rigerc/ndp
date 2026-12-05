//! Signing in, restoring the account at start-up, and signing out.
//!
//! # Credentials
//!
//! The secret bundle (password, optional API key, optional API v1 grant
//! secret) is one JSON value in the [`SecretStore`](crate::SecretStore) under
//! `server:<url>:<user>`. The settings file keeps only the non-secret
//! [`AccountRecord`].
//!
//! The password is always kept: the native `/api` (incremental sync, smart
//! playlists) logs in with it. When the server lists `apiKeyAuthentication`
//! and the user supplied an API key, `/rest` uses the key. When the server has
//! API v1 with password login, a grant named after this device is created as
//! well. Whether a grant secret authenticates `/rest` or `/api` is untested
//! (the fixture servers have no `/api/v1`), so grants only unlock the v1
//! capabilities list and separate credentials stay in use for everything else.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use ndp_navidrome::v1::LoginRequest;
use ndp_navidrome::{Credentials, Server};
use serde::{Deserialize, Serialize};

use crate::controller::CtlMsg;
use crate::ctx::Ctx;
use crate::error::{CoreError, Result};
use crate::queue::QueueItem;
use crate::secrets::account_key;
use crate::session::{self, Session};
use crate::settings::{AccountRecord, AuthKind};
use crate::state::{AccountState, ConnectedInfo, RestorableQueue, ServerCapabilities};

const FIRST_RETRY: Duration = Duration::from_secs(5);
const MAX_RETRY: Duration = Duration::from_secs(300);

/// What is stored in the secret store for one account.
#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct SecretBundle {
    password: String,
    api_key: Option<String>,
    grant_secret: Option<String>,
}

fn clean_url(url: &str) -> Result<String> {
    let url = url.trim().trim_end_matches('/').to_owned();
    if url.is_empty() {
        return Err(CoreError::Invalid("the server URL is empty".into()));
    }
    Ok(url)
}

fn connect_error(error: ndp_navidrome::Error) -> CoreError {
    match error {
        ndp_navidrome::Error::Protocol(message) => CoreError::Invalid(message),
        other => other.into(),
    }
}

fn credentials(user: &str, bundle: &SecretBundle) -> Credentials {
    match &bundle.api_key {
        Some(key) if !key.is_empty() => Credentials::PasswordWithApiKey {
            username: user.to_owned(),
            password: bundle.password.clone(),
            api_key: key.clone(),
        },
        _ => Credentials::password(user, bundle.password.clone()),
    }
}

async fn secrets_blocking<T: Send + 'static>(
    ctx: &Arc<Ctx>,
    f: impl FnOnce(&dyn crate::SecretStore) -> Result<T> + Send + 'static,
) -> Result<T> {
    let store = ctx.secrets.clone();
    tokio::task::spawn_blocking(move || f(store.as_ref()))
        .await
        .map_err(CoreError::internal)?
}

/// Signs in with a password (and optionally an API key).
pub(crate) async fn connect(
    ctx: &Arc<Ctx>,
    url: &str,
    username: &str,
    password: &str,
    api_key: Option<String>,
) -> Result<()> {
    let url = clean_url(url)?;
    let user = username.trim().to_owned();
    if user.is_empty() || password.is_empty() {
        return Err(CoreError::Invalid(
            "user name and password are required".into(),
        ));
    }
    let epoch = ctx.account_epoch.fetch_add(1, Ordering::AcqRel) + 1;
    ctx.hub
        .publish_account(AccountState::Connecting { url: url.clone() });
    let bundle = SecretBundle {
        password: password.to_owned(),
        api_key: api_key.filter(|k| !k.trim().is_empty()),
        grant_secret: None,
    };
    let server = match Server::connect(&url, credentials(&user, &bundle)).await {
        Ok(s) => s,
        Err(error) => {
            let error = connect_error(error);
            publish_failure(ctx, &error);
            return Err(error);
        }
    };
    let (server, grant) = try_grant(ctx, server, &user, password).await;
    // Forget the previous account's secret when the user or server changed.
    let previous = ctx.settings().account;
    if previous
        .as_ref()
        .is_some_and(|prev| prev.url != url || prev.user != user)
    {
        // The catalog, artwork and queue belong to the other account. Stop
        // its load and empty them before the new session's load starts.
        session::replace(&ctx.session, None);
        reset_catalog(ctx).await?;
        let _ = ctx.player.send(CtlMsg::SignedOut);
    }
    let record = AccountRecord {
        url: url.clone(),
        user: user.clone(),
        auth: if bundle.api_key.is_some() && server.capabilities().api_key_auth {
            AuthKind::PasswordWithApiKey
        } else {
            AuthKind::Password
        },
        grant_id: grant.as_ref().map(|g| g.0.clone()),
    };
    let bundle = SecretBundle {
        grant_secret: grant.map(|g| g.1),
        ..bundle
    };
    let key = account_key(&url, &user);
    let stored = serde_json::to_string(&bundle).map_err(CoreError::from)?;
    secrets_blocking(ctx, move |store| {
        if let Some(prev) = previous {
            let old = account_key(&prev.url, &prev.user);
            if old != key {
                store.delete(&old)?;
            }
        }
        store.set(&key, &stored)
    })
    .await?;
    ctx.update_settings(|p| p.settings.account = Some(record));
    if let Err(error) = ctx.flush_settings() {
        ctx.hub.emit_error(error);
    }
    finalize(ctx, server, &url, &user, epoch);
    Ok(())
}

/// Creates a grant named after this device when the server supports it.
/// Failure is not an error: grants are optional.
async fn try_grant(
    ctx: &Arc<Ctx>,
    mut server: Server,
    user: &str,
    password: &str,
) -> (Server, Option<(String, String)>) {
    let probe = server.probe_result();
    if !(probe.api_v1 && probe.v1_password_login()) {
        return (server, None);
    }
    let request = LoginRequest {
        username: user.to_owned(),
        password: password.to_owned(),
        client: server.client_info().name.clone(),
        client_version: Some(server.client_info().version.clone()),
        name: Some(format!(
            "{} on {}",
            server.client_info().name,
            ctx.device_name
        )),
        scopes: None,
    };
    match server.v1().login(&request).await {
        Ok(created) => {
            let id = created.grant.id.clone();
            let secret = created.secret.clone();
            if let Err(error) = server.use_grant(secret.clone()).await {
                tracing::debug!(%error, "grant capabilities unavailable");
            }
            (server, Some((id, secret)))
        }
        Err(error) => {
            tracing::debug!(%error, "could not create an API v1 grant");
            (server, None)
        }
    }
}

fn publish_failure(ctx: &Arc<Ctx>, error: &CoreError) {
    ctx.hub.publish_account(AccountState::Error {
        message: error.to_string(),
        kind: error.kind(),
    });
}

/// Installs the session, announces it and starts the follow-up work.
fn finalize(ctx: &Arc<Ctx>, server: Server, url: &str, user: &str, epoch: u64) {
    let info = ConnectedInfo {
        url: url.to_owned(),
        server_name: server.probe_result().display_name(),
        server_version: server.probe_result().display_version(),
        user: user.to_owned(),
        capabilities: ServerCapabilities::from(server.capabilities()),
    };
    session::replace(&ctx.session, Some(Arc::new(Session { server })));
    ctx.load_cancel.store(false, Ordering::Release);
    ctx.hub.publish_account(AccountState::Connected(info));
    let ctx = ctx.clone();
    ctx.rt.clone().spawn(async move {
        post_connect(&ctx, epoch).await;
    });
}

async fn post_connect(ctx: &Arc<Ctx>, epoch: u64) {
    if ctx.account_epoch.load(Ordering::Acquire) != epoch {
        return;
    }
    crate::controller::flush_scrobbles(ctx);
    if let Err(error) = crate::load::session(ctx).await {
        ctx.hub.emit_error(error);
    }
    // Offered after the load, so restoring it finds the songs and the local
    // queue from the last run has already been resolved. The controller
    // drops it when it matches the local queue.
    if ctx.account_epoch.load(Ordering::Acquire) != epoch {
        return;
    }
    if let Some(queue) = fetch_server_queue(ctx).await {
        let _ = ctx.player.send(CtlMsg::ServerQueue(Some(queue)));
    }
}

/// The server's saved queue, when it has one.
async fn fetch_server_queue(ctx: &Arc<Ctx>) -> Option<RestorableQueue> {
    let session = ctx.session()?;
    let saved = session.server.rest().get_play_queue().await.ok()?;
    if saved.entry.is_empty() {
        return None;
    }
    let current = saved
        .current
        .as_ref()
        .and_then(|id| saved.entry.iter().position(|s| &s.id == id));
    let items = saved
        .entry
        .iter()
        .enumerate()
        .map(|(i, s)| QueueItem {
            uid: i as u64,
            song_id: s.id.clone(),
            title: s.title.clone(),
            artist: s.display_artist.clone().or_else(|| s.artist.clone()),
            album: s.album.clone(),
            cover_id: s.cover_art.clone(),
            duration_ms: s
                .duration
                .and_then(|d| u64::try_from(d).ok())
                .map(|d| d * 1000),
        })
        .collect();
    Some(RestorableQueue {
        items,
        current,
        position_ms: saved
            .position
            .and_then(|p| u64::try_from(p).ok())
            .unwrap_or(0),
        changed_by: Some(saved.changed_by),
    })
}

/// Reconnects with the stored account. Retries with back-off while the
/// server is unreachable; stops on a rejected password.
pub(crate) fn restore(ctx: &Arc<Ctx>) {
    let Some(record) = ctx.settings().account else {
        return;
    };
    let epoch = ctx.account_epoch.fetch_add(1, Ordering::AcqRel) + 1;
    let ctx = ctx.clone();
    ctx.rt.clone().spawn(async move {
        reconnect_loop(&ctx, record, epoch).await;
    });
}

async fn reconnect_loop(ctx: &Arc<Ctx>, record: AccountRecord, epoch: u64) {
    let mut delay = FIRST_RETRY;
    ctx.hub.publish_account(AccountState::Connecting {
        url: record.url.clone(),
    });
    loop {
        let key = account_key(&record.url, &record.user);
        let bundle = match secrets_blocking(ctx, move |s| s.get(&key)).await {
            Ok(Some(text)) => serde_json::from_str::<SecretBundle>(&text).ok(),
            Ok(None) => None,
            Err(error) => {
                ctx.hub.emit_error(error);
                None
            }
        };
        let Some(bundle) = bundle else {
            if ctx.account_epoch.load(Ordering::Acquire) == epoch {
                ctx.hub.publish_account(AccountState::Error {
                    message: "the saved credentials are missing; sign in again".into(),
                    kind: crate::error::ErrorKind::Auth,
                });
            }
            return;
        };
        let attempt = Server::connect(&record.url, credentials(&record.user, &bundle)).await;
        if ctx.account_epoch.load(Ordering::Acquire) != epoch
            || ctx.shutting_down.load(Ordering::Acquire)
        {
            return; // Replaced by a newer sign-in or sign-out.
        }
        match attempt {
            Ok(mut server) => {
                if let Some(secret) = bundle.grant_secret
                    && let Err(error) = server.use_grant(secret).await
                {
                    tracing::debug!(%error, "stored grant no longer works");
                }
                finalize(ctx, server, &record.url, &record.user, epoch);
                return;
            }
            Err(error) => {
                let error = connect_error(error);
                if matches!(error.kind(), crate::error::ErrorKind::Network) {
                    ctx.hub.publish_account(AccountState::Offline {
                        url: record.url.clone(),
                        user: record.user.clone(),
                        message: error.to_string(),
                    });
                } else {
                    publish_failure(ctx, &error);
                    return;
                }
            }
        }
        // Sleep in slices so a new sign-in or shutdown is noticed quickly.
        let mut waited = Duration::ZERO;
        while waited < delay {
            tokio::time::sleep(Duration::from_millis(500)).await;
            waited += Duration::from_millis(500);
            if ctx.account_epoch.load(Ordering::Acquire) != epoch
                || ctx.shutting_down.load(Ordering::Acquire)
            {
                return;
            }
        }
        delay = (delay * 2).min(MAX_RETRY);
    }
}

/// Forgets the account: secrets, grant, session, queue, catalog and artwork.
/// The next account starts with an empty session library.
pub(crate) async fn sign_out(ctx: &Arc<Ctx>) -> Result<()> {
    ctx.account_epoch.fetch_add(1, Ordering::AcqRel);
    ctx.load_cancel.store(true, Ordering::Release);
    let record = ctx.settings().account;
    if let (Some(session), Some(record)) = (ctx.session(), &record)
        && let Some(grant_id) = &record.grant_id
        && let Err(error) = session.server.v1().revoke_grant(grant_id).await
    {
        tracing::debug!(%error, "could not revoke the grant");
    }
    session::replace(&ctx.session, None);
    if let Some(record) = record {
        let key = account_key(&record.url, &record.user);
        secrets_blocking(ctx, move |s| s.delete(&key)).await?;
    }
    reset_catalog(ctx).await?;
    ctx.update_settings(|p| p.settings.account = None);
    ctx.flush_settings()?;
    let _ = ctx.player.send(CtlMsg::SignedOut);
    ctx.hub.publish_account(AccountState::Disconnected);
    Ok(())
}

/// Stops any running load, then empties the catalog, artwork and load time,
/// and forgets plays the previous account had not scrobbled yet.
///
/// The load is waited for before the catalog is emptied, so a late page
/// cannot put the previous account's rows back. `load_cancel` stays set; the
/// next session's `finalize` clears it.
async fn reset_catalog(ctx: &Arc<Ctx>) -> Result<()> {
    ctx.load_cancel.store(true, Ordering::Release);
    let _load_done = ctx.load_lock.lock().await;
    ctx.library.clear()?;
    ctx.artwork.clear()?;
    ctx.set_loaded_at(None);
    ctx.refresh_library_state();
    ctx.pending_scrobbles().clear();
    Ok(())
}

/// Page size when listing grants.
const GRANT_PAGE: u32 = 50;

/// Every grant of the signed-in user, newest use first. Fails with
/// `Unavailable` when the client holds no grant (grants are optional).
pub(crate) async fn list_grants(
    v1: &ndp_navidrome::V1Client,
) -> Result<Vec<crate::dto::GrantInfo>> {
    if !v1.has_grant() {
        return Err(CoreError::Unavailable(
            "this sign-in has no grant, so devices cannot be listed".into(),
        ));
    }
    let mut out = Vec::new();
    loop {
        let page = v1.grants(out.len() as u32, GRANT_PAGE).await?;
        let got = page.items.len();
        out.extend(page.items.iter().map(crate::dto::GrantInfo::from));
        if got == 0 || out.len() >= page.total as usize {
            return Ok(out);
        }
    }
}

/// Revokes one grant.
pub(crate) async fn revoke_grant(v1: &ndp_navidrome::V1Client, id: &str) -> Result<()> {
    if !v1.has_grant() {
        return Err(CoreError::Unavailable(
            "this sign-in has no grant, so devices cannot be signed out".into(),
        ));
    }
    v1.revoke_grant(id).await?;
    Ok(())
}

#[cfg(test)]
mod grant_tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};
    fn grant(id: &str, current: bool) -> serde_json::Value {
        json!({
            "id": id, "name": "laptop", "client": "Segue", "scopes": ["all"],
            "provider": "password", "createdAt": "2026-01-01T00:00:00Z",
            "lastUsedAt": null, "current": current
        })
    }

    async fn client(server: &MockServer, secret: Option<&str>) -> ndp_navidrome::V1Client {
        let base = url::Url::parse(&server.uri()).unwrap();
        ndp_navidrome::V1Client::new(reqwest::Client::new(), &base, secret.map(str::to_owned))
            .unwrap()
    }

    #[tokio::test]
    async fn grants_are_listed_across_pages_and_revoked() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/auth/grants"))
            .and(query_param("offset", "0"))
            .and(header("authorization", "Bearer s"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [grant("g1", true)], "total": 2, "offset": 0, "limit": 50
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v1/auth/grants"))
            .and(query_param("offset", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [grant("g2", false)], "total": 2, "offset": 1, "limit": 50
            })))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/api/v1/auth/grants/g2"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;

        let v1 = client(&server, Some("s")).await;
        let grants = list_grants(&v1).await.unwrap();
        assert_eq!(grants.len(), 2);
        assert!(grants[0].current && !grants[1].current);
        assert_eq!(grants[1].id, "g2");
        revoke_grant(&v1, "g2").await.unwrap();
    }

    #[tokio::test]
    async fn without_a_grant_nothing_is_attempted() {
        let server = MockServer::start().await;
        let v1 = client(&server, None).await;
        assert!(matches!(
            list_grants(&v1).await,
            Err(CoreError::Unavailable(_))
        ));
        assert!(matches!(
            revoke_grant(&v1, "g").await,
            Err(CoreError::Unavailable(_))
        ));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use ndp_library::LibraryFilter;

    use crate::command::AccountCommand;
    use crate::test_support::Harness;

    /// A 1×1 PNG: enough for the artwork cache's format check.
    const PNG: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, b'I', b'H', b'D',
        b'R', 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, b'I', b'D', b'A', b'T', 0x78, 0x9c, 0x62, 0x00,
        0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, 0xb4, 0x00, 0x00, 0x00, 0x00, b'I',
        b'E', b'N', b'D', 0xae, 0x42, 0x60, 0x82,
    ];

    #[tokio::test(flavor = "multi_thread")]
    async fn signing_out_empties_the_catalog_and_the_artwork_cache() {
        let h = Harness::new(false);
        h.add_song("a", "wav", 3.0);
        h.ctx
            .artwork
            .put_original("cover", PNG)
            .expect("artwork written");
        assert!(h.ctx.artwork.get("cover", 0).is_some());
        assert!(h.ctx.artwork.total_bytes().unwrap() > 0);

        h.run(AccountCommand::SignOut).await.expect("sign out");

        let all = LibraryFilter::all();
        assert_eq!(h.ctx.library.counts(&all).unwrap().songs, 0);
        assert!(h.ctx.library.libraries().unwrap().is_empty());
        assert!(h.ctx.library.song("a").unwrap().is_none());
        assert!(h.ctx.artwork.get("cover", 0).is_none());
        assert_eq!(h.ctx.artwork.total_bytes().unwrap(), 0);
        assert_eq!(h.ctx.loaded_at(), None);
        assert_eq!(h.ctx.hub.library().counts.songs, 0);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_catalog_reset_waits_for_the_running_load() {
        let h = Harness::new(false);
        h.add_song("old", "wav", 3.0);
        h.ctx.set_loaded_at(Some("2026-12-05T14:32:07Z".into()));
        h.ctx
            .pending_scrobbles()
            .push_back(crate::ctx::PendingScrobble {
                song_id: "old".into(),
                started_ms: 1,
            });

        // A load of the previous account, still finishing a page.
        let ctx = h.ctx.clone();
        let (held, holding) = tokio::sync::oneshot::channel();
        let late = tokio::spawn(async move {
            let _guard = ctx.load_lock.lock().await;
            held.send(()).unwrap();
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            assert!(ctx.load_cancel.load(Ordering::Acquire), "cancel requested");
            ctx.library
                .upsert_songs(&[ndp_library::SongRecord {
                    id: "late".into(),
                    library_id: 1,
                    title: "Late".into(),
                    ..ndp_library::SongRecord::default()
                }])
                .unwrap();
        });

        holding.await.unwrap();
        super::reset_catalog(&h.ctx).await.expect("reset");
        late.await.unwrap();

        assert!(
            h.ctx.library.song("late").unwrap().is_none(),
            "late page gone"
        );
        assert!(h.ctx.library.song("old").unwrap().is_none());
        assert_eq!(h.ctx.loaded_at(), None);
        assert!(h.ctx.pending_scrobbles().is_empty());
    }
}
