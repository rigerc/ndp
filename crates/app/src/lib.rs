//! The Segue desktop app: bridge to the core, shell and views.
//!
//! * [`bridge`]: [`bridge::CoreModel`] mirrors the core's state slices into GPUI and
//!   [`bridge::Services`] hands the long-lived entities to views.
//! * [`shell`]: the window root (sidebar, top bar, page, queue panel, player bar).
//! * [`views`]: Home, Albums, Songs, Now Playing, the search palette and sign-in.
//! * [`media`]: OS media controls; [`startup`]: directories, secrets and core start.
//! * [`bench`]: the `--bench-view` frame-timing harness.

pub mod actions;
pub mod appearance;
pub mod bench;
pub mod bridge;
pub mod covers;
pub mod fmt;
pub mod media;
pub mod nav;
pub mod overlay;
pub mod player_bar;
pub mod queue_panel;
pub mod remote_host;
pub mod rules;
pub mod shell;
pub mod startup;
pub mod views;
