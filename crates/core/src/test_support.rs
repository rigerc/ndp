//! Helpers shared by the in-crate tests: in-memory audio and a test context.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ndp_audio::{Engine, EngineConfig, NullOutputConfig, OutputSelection, Source};
use ndp_library::{ArtworkCache, Library, LibraryRecord, SongRecord};
use tokio::sync::{broadcast, mpsc};

use crate::controller::{self, Start};
use crate::ctx::{Ctx, CtxParts};
use crate::error::{CoreError, Result};
use crate::events::{Event, SeqEvent};
use crate::secrets::MemorySecretStore;
use crate::settings::PersistedSettings;
use crate::source::{BoxFuture, OpenRequest, SourceProvider};

/// Starts a mock Navidrome that answers the probe and extension list, so a
/// real [`ndp_navidrome::Server`] can be built without Docker.
#[cfg(test)]
pub async fn mock_rest_server() -> wiremock::MockServer {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    let server = wiremock::MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/server"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "name": "Navidrome",
            "serverVersion": "0.65.0",
            "specVersion": "1.0.0",
            "setupRequired": false,
            "loginMethods": { "password": {} }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/rest/getOpenSubsonicExtensions"))
        .respond_with(ok_envelope(serde_json::json!({
            "openSubsonicExtensions": []
        })))
        .mount(&server)
        .await;
    server
}

/// A successful Subsonic envelope with `extra` fields.
#[cfg(test)]
pub fn ok_envelope(extra: serde_json::Value) -> wiremock::ResponseTemplate {
    let mut response = serde_json::json!({
        "status": "ok",
        "version": "1.16.1",
        "type": "navidrome",
        "openSubsonic": true
    });
    if let (Some(response), Some(extra)) = (response.as_object_mut(), extra.as_object()) {
        for (key, value) in extra {
            response.insert(key.clone(), value.clone());
        }
    }
    wiremock::ResponseTemplate::new(200)
        .set_body_json(serde_json::json!({ "subsonic-response": response }))
}

/// A failed Subsonic envelope.
#[cfg(test)]
pub fn error_envelope(code: i32, message: &str) -> wiremock::ResponseTemplate {
    wiremock::ResponseTemplate::new(200).set_body_json(serde_json::json!({
        "subsonic-response": {
            "status": "failed",
            "version": "1.16.1",
            "error": { "code": code, "message": message }
        }
    }))
}

/// Logs `ctx` in to the mock server at `url`, installing a real session.
#[cfg(test)]
pub async fn attach_rest(ctx: &Arc<Ctx>, url: &str) {
    let server = ndp_navidrome::Server::connect(
        url,
        ndp_navidrome::Credentials::password("user", "password"),
    )
    .await
    .expect("mock server");
    crate::session::replace(
        &ctx.session,
        Some(Arc::new(crate::session::Session { server })),
    );
}

/// A mono 16-bit PCM WAV of a sine wave.
pub fn wav(rate: u32, secs: f32) -> Vec<u8> {
    let n = (rate as f32 * secs) as usize;
    let mut data = Vec::with_capacity(n * 2);
    for i in 0..n {
        let v =
            (f32::sin(i as f32 * 440.0 * std::f32::consts::TAU / rate as f32) * 12_000.0) as i16;
        data.extend_from_slice(&v.to_le_bytes());
    }
    let mut out = Vec::with_capacity(44 + data.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&data);
    out
}

/// A song id and the transcode format asked for.
type AudioKey = (String, Option<String>);

/// Serves audio from memory and records what was opened.
#[derive(Default)]
pub struct MemoryProvider {
    /// Bytes per `(song id, transcode format)`.
    audio: Mutex<HashMap<AudioKey, Vec<u8>>>,
    /// Every open request, in order.
    pub opens: Mutex<Vec<AudioKey>>,
}

impl MemoryProvider {
    pub fn add(&self, song: &str, transcode: Option<&str>, bytes: Vec<u8>) {
        self.audio
            .lock()
            .unwrap()
            .insert((song.to_owned(), transcode.map(str::to_owned)), bytes);
    }

    pub fn open_log(&self) -> Vec<(String, Option<String>)> {
        self.opens.lock().unwrap().clone()
    }

    pub fn open_count(&self, song: &str) -> usize {
        self.open_log().iter().filter(|(s, _)| s == song).count()
    }
}

impl SourceProvider for MemoryProvider {
    fn open(&self, request: OpenRequest) -> BoxFuture<Result<Source>> {
        let key = (request.song.id.clone(), request.transcode.clone());
        self.opens.lock().unwrap().push(key.clone());
        let bytes = self.audio.lock().unwrap().get(&key).cloned();
        Box::pin(async move {
            let bytes =
                bytes.ok_or_else(|| CoreError::NotFound(format!("no audio for {key:?}")))?;
            let hint = key.1.clone().or(request.song.suffix.clone());
            let mut source = Source::from_bytes(request.id, bytes);
            if let Some(h) = hint {
                source = source.with_hint(h);
            }
            Ok(source)
        })
    }
}

/// A controller running against a null output and an in-memory library.
pub struct Harness {
    pub ctx: Arc<Ctx>,
    pub provider: Arc<MemoryProvider>,
    pub events: broadcast::Receiver<SeqEvent>,
    _dir: tempfile::TempDir,
}

impl Harness {
    /// `realtime` makes the null sink consume audio at playback speed.
    pub fn new(realtime: bool) -> Self {
        Self::with_restored(realtime, None)
    }

    /// Like [`Self::new`], starting with a queue saved by the last run.
    pub fn with_restored(realtime: bool, restored: Option<controller::RestoredQueue>) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let library = Arc::new(Library::session().unwrap());
        library
            .upsert_libraries(&[LibraryRecord {
                id: 1,
                name: "Music".into(),
                path: None,
            }])
            .unwrap();
        let artwork = ArtworkCache::new(library.clone(), dir.path().join("art"), 1 << 20).unwrap();
        let (tx, rx) = mpsc::unbounded_channel();
        let ctx = Ctx::new(CtxParts {
            config_dir: dir.path().join("config"),
            data_dir: dir.path().to_owned(),
            device_name: "test".into(),
            library,
            artwork,
            secrets: Arc::new(MemorySecretStore::new()),
            persisted: PersistedSettings::default(),
            player: tx.clone(),
            rt: tokio::runtime::Handle::current(),
        });
        let provider = Arc::new(MemoryProvider::default());
        let engine = Engine::new(EngineConfig {
            output: OutputSelection::Null(NullOutputConfig {
                sample_rate: 8_000,
                channels: 1,
                realtime,
                capture: None,
            }),
            ..EngineConfig::default()
        })
        .unwrap();
        let events = ctx.hub.subscribe();
        controller::spawn(
            ctx.clone(),
            rx,
            tx,
            engine,
            provider.clone(),
            Start { restored },
        );
        Self {
            ctx,
            provider,
            events,
            _dir: dir,
        }
    }

    /// Adds a song to the library and its audio to the provider.
    pub fn add_song(&self, id: &str, suffix: &str, secs: f32) {
        self.ctx
            .library
            .upsert_songs(&[SongRecord {
                id: id.into(),
                library_id: 1,
                title: format!("Title {id}"),
                suffix: Some(suffix.into()),
                duration: Some(f64::from(secs)),
                ..SongRecord::default()
            }])
            .unwrap();
        self.provider.add(id, None, wav(8_000, secs));
    }

    /// Waits for an event matching `pred`.
    pub async fn wait(&mut self, what: &str, pred: impl Fn(&Event) -> bool) -> SeqEvent {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
        loop {
            match tokio::time::timeout_at(deadline, self.events.recv()).await {
                Ok(Ok(ev)) if pred(&ev.event) => return ev,
                Ok(Ok(_)) | Ok(Err(broadcast::error::RecvError::Lagged(_))) => {}
                Ok(Err(e)) => panic!("event stream ended while waiting for {what}: {e}"),
                Err(_) => panic!("timed out waiting for {what}"),
            }
        }
    }

    /// Drains and returns events already queued.
    pub fn drain(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        while let Ok(ev) = self.events.try_recv() {
            out.push(ev.event);
        }
        out
    }

    pub async fn run(&self, cmd: impl Into<crate::Command>) -> Result<crate::Reply> {
        crate::core::execute(&self.ctx, cmd.into()).await
    }
}

impl MemoryProvider {
    pub fn audio_remove(&self, song: &str) {
        self.audio.lock().unwrap().remove(&(song.to_owned(), None));
    }
}
