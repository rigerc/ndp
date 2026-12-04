//! A blocking, seekable reader over an HTTP stream.

use std::io::{self, Read, Seek, SeekFrom};

use opensubsonic::Client;
pub use opensubsonic::StreamOptions;
use stream_download::http::{HttpStream, HttpStreamError};
use stream_download::storage::temp::TempStorageProvider;
use stream_download::{Settings, StreamDownload, StreamInitializationError};
use url::Url;

use crate::error::{Error, Result};

/// A song being downloaded in the background.
///
/// It implements [`Read`], [`Seek`] and [`Send`], so it can be handed to an
/// audio decoder on another thread. Reads block until the bytes have arrived,
/// and seeking past the downloaded part makes the download jump there (the
/// server must support range requests, which Navidrome does for untranscoded
/// files). Dropping it stops the download and deletes the temporary file.
pub struct StreamReader {
    inner: StreamDownload<TempStorageProvider>,
}

/// Builds the stream URL through the `/rest` client, then opens it with the
/// shared HTTP client.
///
/// The crate keeps its HTTP client private, so the caller passes the same
/// [`reqwest::Client`] it gave to [`Client::with_http_client`].
pub async fn open_stream(
    client: &Client,
    http: &reqwest::Client,
    id: &str,
    options: &StreamOptions,
) -> Result<StreamReader> {
    let url = client.stream_url(id, options)?;
    StreamReader::open(http.clone(), url).await
}

impl StreamReader {
    pub(crate) async fn open(http: reqwest::Client, url: Url) -> Result<Self> {
        // Subsonic reports a wrong password or an unknown song as a JSON body
        // with HTTP 200. Ask for one byte first so that shows up as an error
        // here instead of as garbage in the decoder.
        let probe = http
            .get(url.clone())
            .header(reqwest::header::RANGE, "bytes=0-0")
            .send()
            .await?;
        check_http_status(probe.status())?;
        let is_json = probe
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("json"));
        if is_json {
            let body = probe.bytes().await?;
            if let Some((code, message)) = json_api_error(&body) {
                return Err(Error::from_subsonic_error(code, message));
            }
            return Err(Error::protocol(
                "`stream` returned JSON instead of audio".to_owned(),
            ));
        }
        drop(probe);

        let stream = HttpStream::new(http, url).await.map_err(map_stream_error)?;
        let inner = StreamDownload::from_stream(
            stream,
            TempStorageProvider::with_prefix("segue-stream-"),
            Settings::default(),
        )
        .await
        .map_err(|err| match err {
            StreamInitializationError::StorageCreationFailure(e) => {
                Error::Protocol(format!("cannot create temporary storage: {e}"))
            }
            StreamInitializationError::StreamCreationFailure(e) => map_stream_error(e),
        })?;
        Ok(Self { inner })
    }

    /// The size of the file in bytes, when the server told us.
    pub fn content_length(&self) -> Option<u64> {
        self.inner.content_length()
    }
}

impl std::fmt::Debug for StreamReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StreamReader")
            .field("content_length", &self.content_length())
            .finish_non_exhaustive()
    }
}

impl Read for StreamReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.inner.read(buf)
    }
}

impl Seek for StreamReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}

/// Maps HTTP-level failures that happen before any envelope is read.
fn check_http_status(status: reqwest::StatusCode) -> Result<()> {
    use reqwest::StatusCode;
    match status {
        s if s.is_success() => Ok(()),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            Err(Error::Auth(format!("`stream` answered {status}")))
        }
        StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED | StatusCode::NOT_IMPLEMENTED => {
            Err(Error::Unavailable(format!("`stream` answered {status}")))
        }
        s => Err(Error::Server {
            code: i32::from(s.as_u16()),
            message: format!("`stream` answered {s}"),
        }),
    }
}

/// Reads the error code and message out of a Subsonic JSON envelope.
fn json_api_error(body: &[u8]) -> Option<(i32, String)> {
    let root: serde_json::Value = serde_json::from_slice(body).ok()?;
    let error = root.get("subsonic-response")?.get("error")?;
    let code = i32::try_from(error.get("code")?.as_i64()?).ok()?;
    let message = error
        .get("message")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown error")
        .to_owned();
    Some((code, message))
}

fn map_stream_error(err: HttpStreamError<reqwest::Client>) -> Error {
    match err {
        HttpStreamError::FetchFailure(e) => Error::from(e),
        HttpStreamError::ResponseFailure(e) => {
            let source = e.source();
            match source.status() {
                Some(status) => check_http_status(status)
                    .err()
                    .unwrap_or_else(|| Error::protocol(source)),
                None => Error::protocol(source),
            }
        }
    }
}
