//! Update check against the latest GitHub release.
//!
//! [`check`] asks `api.github.com` for the newest published release of a
//! repository and reports it when it is newer than the running version. It
//! uses blocking HTTP, so call it from a background thread, never from inside
//! an async runtime. Nothing is downloaded or installed: the app shows the
//! release link and the user installs the new version themselves.

use std::time::Duration;

use serde::Deserialize;

use crate::{Error, Result};

/// The GitHub API host used by [`check`].
pub const GITHUB_API: &str = "https://api.github.com";

/// Sent with every request. It names the feature, not the user.
const USER_AGENT: &str = "segue-update-check";
const TIMEOUT: Duration = Duration::from_secs(10);
const EXCERPT_CHARS: usize = 300;

/// A published release that is newer than the running version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    /// The release version without a leading `v`, for example `1.2.3`.
    pub version: String,
    /// The release page to open in a browser.
    pub url: String,
    /// The start of the release notes, shortened for a small dialog.
    pub notes_excerpt: String,
    /// When the release was published, as an RFC 3339 timestamp.
    pub published_at: String,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
}

/// Checks `repo` (`owner/name`) for a release newer than `current` (semver).
///
/// Returns `Ok(None)` when the running version is current, or when the latest
/// release is a draft or prerelease.
pub fn check(repo: &str, current: &str) -> Result<Option<ReleaseInfo>> {
    check_at(GITHUB_API, repo, current)
}

/// Like [`check`], against another API base URL. Tests use this with a local
/// server.
pub fn check_at(base_url: &str, repo: &str, current: &str) -> Result<Option<ReleaseInfo>> {
    let current = parse_version(current)?;
    if !valid_repo(repo) {
        return Err(Error::Update(format!("'{repo}' is not an owner/name pair")));
    }
    let client = reqwest::blocking::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(TIMEOUT)
        .build()
        .map_err(update_err)?;
    let url = format!(
        "{}/repos/{repo}/releases/latest",
        base_url.trim_end_matches('/')
    );
    let release: ApiRelease = client
        .get(url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .and_then(reqwest::blocking::Response::error_for_status)
        .and_then(reqwest::blocking::Response::json)
        .map_err(update_err)?;
    if release.draft || release.prerelease {
        return Ok(None);
    }
    let latest = parse_version(&release.tag_name)?;
    if latest <= current {
        return Ok(None);
    }
    Ok(Some(ReleaseInfo {
        version: latest.to_string(),
        url: release.html_url,
        notes_excerpt: excerpt(release.body.as_deref().unwrap_or_default()),
        published_at: release.published_at.unwrap_or_default(),
    }))
}

fn update_err(error: reqwest::Error) -> Error {
    Error::Update(error.without_url().to_string())
}

fn parse_version(text: &str) -> Result<semver::Version> {
    let trimmed = text.trim();
    semver::Version::parse(trimmed.strip_prefix('v').unwrap_or(trimmed))
        .map_err(|e| Error::Update(format!("'{text}' is not a version: {e}")))
}

fn valid_repo(repo: &str) -> bool {
    let part = |s: &str| {
        !s.is_empty()
            && s != ".."
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    matches!(repo.split_once('/'), Some((owner, name)) if part(owner) && part(name))
}

fn excerpt(body: &str) -> String {
    let text = body.trim();
    if text.chars().count() <= EXCERPT_CHARS {
        return text.to_owned();
    }
    let cut: String = text.chars().take(EXCERPT_CHARS).collect();
    format!("{}...", cut.trim_end())
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread::JoinHandle;

    use super::*;

    /// Serves one canned response and returns the request head it received.
    fn serve(status: &str, body: &str) -> (String, JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let base = format!("http://{}", listener.local_addr().expect("addr"));
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut head = String::new();
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).expect("read") == 0 || line == "\r\n" {
                    break;
                }
                head.push_str(&line);
            }
            stream.write_all(response.as_bytes()).expect("write");
            head
        });
        (base, handle)
    }

    fn release_json(tag: &str, draft: bool, prerelease: bool) -> String {
        format!(
            r#"{{"tag_name":"{tag}","html_url":"https://github.com/o/n/releases/tag/{tag}",
            "body":"Added things.","draft":{draft},"prerelease":{prerelease},
            "published_at":"2026-01-02T03:04:05Z"}}"#
        )
    }

    #[test]
    fn reports_a_newer_release_and_sends_the_generic_agent() {
        let (base, server) = serve("200 OK", &release_json("v1.2.0", false, false));
        let info = check_at(&base, "o/n", "1.1.9")
            .expect("check")
            .expect("newer");
        assert_eq!(info.version, "1.2.0");
        assert_eq!(info.url, "https://github.com/o/n/releases/tag/v1.2.0");
        assert_eq!(info.notes_excerpt, "Added things.");
        assert_eq!(info.published_at, "2026-01-02T03:04:05Z");
        let head = server.join().expect("server");
        assert!(
            head.starts_with("GET /repos/o/n/releases/latest HTTP/1.1"),
            "{head}"
        );
        assert!(
            head.to_lowercase()
                .contains("user-agent: segue-update-check"),
            "{head}"
        );
    }

    #[test]
    fn same_or_older_release_is_not_an_update() {
        for current in ["1.2.0", "2.0.0"] {
            let (base, _s) = serve("200 OK", &release_json("v1.2.0", false, false));
            assert_eq!(check_at(&base, "o/n", current).expect("check"), None);
        }
    }

    #[test]
    fn drafts_and_prereleases_are_ignored() {
        for (draft, pre) in [(true, false), (false, true)] {
            let (base, _s) = serve("200 OK", &release_json("v9.0.0", draft, pre));
            assert_eq!(check_at(&base, "o/n", "1.0.0").expect("check"), None);
        }
    }

    #[test]
    fn http_errors_and_bad_tags_are_errors() {
        let (base, _s) = serve("404 Not Found", r#"{"message":"Not Found"}"#);
        assert!(matches!(
            check_at(&base, "o/n", "1.0.0"),
            Err(Error::Update(_))
        ));
        let (base, _s) = serve("200 OK", &release_json("nightly", false, false));
        assert!(matches!(
            check_at(&base, "o/n", "1.0.0"),
            Err(Error::Update(_))
        ));
    }

    #[test]
    fn rejects_bad_input_before_any_request() {
        assert!(check_at("http://127.0.0.1:1", "not-a-repo", "1.0.0").is_err());
        assert!(check_at("http://127.0.0.1:1", "a/../c", "1.0.0").is_err());
        assert!(check_at("http://127.0.0.1:1", "o/n", "one").is_err());
    }

    #[test]
    fn long_notes_are_shortened() {
        let long = "x".repeat(500);
        let out = excerpt(&long);
        assert_eq!(out.chars().count(), EXCERPT_CHARS + 3);
        assert!(out.ends_with("..."));
    }
}
