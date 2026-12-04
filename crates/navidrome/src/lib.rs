//! Clients for Navidrome and its three APIs, and capability discovery.
//!
//! | Module | API | Purpose |
//! | --- | --- | --- |
//! | [`opensubsonic`] | `/rest` (OpenSubsonic) | browsing, streaming, scrobbles, stars, lyrics, play queue |
//! | [`native`] | `/api` | song pages, smart playlist rules |
//! | [`v1`] | `/api/v1` | server info before login, capabilities, grants |
//!
//! [`Server`] ties them together:
//!
//! ```no_run
//! # async fn demo() -> Result<(), ndp_navidrome::Error> {
//! use ndp_navidrome::{Credentials, Server};
//!
//! let probe = Server::probe("https://music.example.com").await?;
//! println!("found {}", probe.display_name());
//!
//! let server = Server::connect("https://music.example.com", Credentials::password("me", "secret")).await?;
//! if server.capabilities().song_lyrics {
//!     // show the lyrics tab
//! }
//! # Ok(()) }
//! ```
//!
//! Features check [`Capabilities`], never version strings. Nothing here
//! stores credentials; that is the platform crate's job.

mod capabilities;
mod credentials;
mod error;
pub mod native;
mod server;
mod stream;
mod util;
pub mod v1;

pub use capabilities::{Capabilities, Probe};
pub use credentials::Credentials;
pub use error::{Error, Result};
pub use native::{NativeApi, NativeClient, NativeError};
pub use opensubsonic;
pub use opensubsonic::StreamOptions;
pub use server::{ClientInfo, Server};
pub use stream::StreamReader;
pub use v1::V1Client;
