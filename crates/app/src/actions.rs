//! App-wide actions and their key bindings.

use gpui_kit::{App, KeyBinding, actions};

actions!(
    segue,
    [
        /// Play or pause (Space, when no text field has focus).
        TogglePlayback,
        /// Open the search palette (Ctrl or Cmd+K).
        OpenSearch,
        /// Move the selection down in a list.
        SelectNext,
        /// Move the selection up in a list.
        SelectPrev,
        /// Move the selection a page down.
        SelectPageDown,
        /// Move the selection a page up.
        SelectPageUp,
        /// Activate the selected row (Enter).
        ActivateSelected
    ]
);

/// Key context of the window root.
pub const SHELL_CONTEXT: &str = "Shell";
/// Key context of the songs table.
pub const SONGS_CONTEXT: &str = "Songs";

/// Install the key bindings.
pub fn init(cx: &mut App) {
    cx.bind_keys([
        // Space types a space inside text fields, so the binding must not apply there.
        KeyBinding::new("space", TogglePlayback, Some("Shell && !Input")),
        KeyBinding::new("ctrl-k", OpenSearch, None),
        KeyBinding::new("cmd-k", OpenSearch, None),
        KeyBinding::new("down", SelectNext, Some(SONGS_CONTEXT)),
        KeyBinding::new("up", SelectPrev, Some(SONGS_CONTEXT)),
        KeyBinding::new("pagedown", SelectPageDown, Some(SONGS_CONTEXT)),
        KeyBinding::new("pageup", SelectPageUp, Some(SONGS_CONTEXT)),
        KeyBinding::new("enter", ActivateSelected, Some(SONGS_CONTEXT)),
    ]);
}
