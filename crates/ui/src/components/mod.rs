//! Segue components.
//!
//! Components are stateless builders: props go in, callbacks out, and the host owns
//! the state. They use plain data and never touch app or core types. The few that
//! need transient UI state (a select's open flag, drag bounds) keep it in GPUI keyed
//! element state. Colours come from the active [`crate::theme::Tokens`].

mod buttons;
mod cards;
mod cover;
mod dialog;
mod filter;
mod icon;
mod layout;
mod misc;
mod seek;
mod track;
mod transport;

use std::rc::Rc;

use gpui_kit::{App, Window};

pub use buttons::{ActionButton, ActionVariant, IconButton};
pub use cards::{AlbumCard, DeviceRow, PlaylistRow};
pub use cover::Cover;
pub use dialog::{DIALOG_CONTEXT, Dialog, Dismiss};
pub use filter::{FilterBar, FilterField, SelectField};
pub use icon::Icon;
pub use layout::{CapsLabel, EmptyNote, PageTitle, SectionTitle};
pub use misc::{Kbd, Panel, SideLink, StarRating, StatusDot, Swatches, Tabs};
pub use seek::{VolumeSlider, WaveSeek};
pub use track::TrackMeta;
pub use transport::Transport;

/// A click-style callback.
pub type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
/// A callback that receives a value.
pub type ValueHandler<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// Register key bindings used by the components. Called by [`crate::init`].
pub(crate) fn init(cx: &mut App) {
    dialog::init(cx);
}

pub(crate) fn handler(f: impl Fn(&mut Window, &mut App) + 'static) -> Handler {
    Rc::new(f)
}

pub(crate) fn value_handler<T>(f: impl Fn(T, &mut Window, &mut App) + 'static) -> ValueHandler<T> {
    Rc::new(f)
}
