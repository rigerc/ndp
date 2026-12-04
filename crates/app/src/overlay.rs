//! Things that float above the pages: the right-click menu on songs and albums, the
//! "New playlist" dialog and short confirmations.
//!
//! One [`Overlay`] entity lives in [`Services`](crate::bridge::Services). A page opens the
//! menu with [`Overlay::open_menu`] from a right-click and the shell draws the entity
//! last, so the menu sits above everything, including the search palette.

use std::time::Duration;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, Render, StatefulInteractiveElement, Styled, Subscription, Window,
    deferred, div, px,
};
use ndp_core::{CoreHandle, PlaylistCommand, QueueCommand, QueueSource};
use ndp_library::PlaylistRow;
use ndp_ui::components::{ActionButton, Dialog, Icon};
use ndp_ui::theme::{ActiveTokens, font_size, menu_shadow, radius, spacing};

use crate::fmt;

const MENU_WIDTH: f32 = 190.0;
const TOAST_TIME: Duration = Duration::from_secs(3);

/// What a menu acts on.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuTarget {
    /// These songs, in this order.
    Songs {
        /// Song ids.
        ids: Vec<String>,
        /// A name for the queue's "Playing from" line.
        name: Option<String>,
    },
    /// All songs of one album.
    Album {
        /// Album id.
        id: String,
    },
}

impl MenuTarget {
    /// One song.
    pub fn song(id: impl Into<String>) -> Self {
        Self::Songs {
            ids: vec![id.into()],
            name: None,
        }
    }

    fn source(&self) -> QueueSource {
        match self {
            Self::Songs { ids, name } => QueueSource::Songs {
                ids: ids.clone(),
                name: name.clone(),
            },
            Self::Album { id } => QueueSource::Album { id: id.clone() },
        }
    }
}

struct OpenMenu {
    position: Point<Pixels>,
    target: MenuTarget,
    submenu: bool,
}

struct Confirm {
    title: String,
    message: String,
    label: String,
    action: Box<dyn FnOnce(&mut gpui_kit::App)>,
}

struct NewPlaylist {
    target: MenuTarget,
    input: Option<Entity<InputState>>,
    _subscription: Option<Subscription>,
}

/// The floating menu, the new-playlist dialog and the confirmation line.
pub struct Overlay {
    core: CoreHandle,
    menu: Option<OpenMenu>,
    dialog: Option<NewPlaylist>,
    confirm: Option<Confirm>,
    playlists: Vec<PlaylistRow>,
    toast: Option<String>,
    _toast_timer: Option<gpui_kit::Task<()>>,
    _load: Option<gpui_kit::Task<()>>,
}

impl Overlay {
    /// An overlay with nothing showing.
    pub fn new(core: CoreHandle) -> Self {
        Self {
            core,
            menu: None,
            dialog: None,
            confirm: None,
            playlists: Vec::new(),
            toast: None,
            _toast_timer: None,
            _load: None,
        }
    }

    /// Show the menu for `target` at `position` (window coordinates).
    pub fn open_menu(
        &mut self,
        position: Point<Pixels>,
        target: MenuTarget,
        cx: &mut Context<Self>,
    ) {
        self.menu = Some(OpenMenu {
            position,
            target,
            submenu: false,
        });
        let library = self.core.library();
        self._load = Some(cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_spawn(async move { library.playlists() })
                .await;
            this.update(cx, |this, cx| {
                if let Ok(rows) = loaded {
                    this.playlists = rows.into_iter().filter(|p| !p.smart).collect();
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Open the "New playlist" dialog; the new playlist starts with `target`'s songs.
    pub fn open_new_playlist(&mut self, target: MenuTarget, cx: &mut Context<Self>) {
        self.menu = None;
        self.dialog = Some(NewPlaylist {
            target,
            input: None,
            _subscription: None,
        });
        cx.notify();
    }

    /// Ask the user to confirm a risky action. `action` runs only on "label".
    pub fn confirm(
        &mut self,
        title: impl Into<String>,
        message: impl Into<String>,
        label: impl Into<String>,
        action: impl FnOnce(&mut gpui_kit::App) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.confirm = Some(Confirm {
            title: title.into(),
            message: message.into(),
            label: label.into(),
            action: Box::new(action),
        });
        cx.notify();
    }

    fn confirm_element(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = cx.tokens();
        let (title, message, label) = {
            let confirm = self.confirm.as_ref()?;
            (
                confirm.title.clone(),
                confirm.message.clone(),
                confirm.label.clone(),
            )
        };
        let this = cx.entity();
        let close = {
            let this = this.clone();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                this.update(cx, |this, cx| {
                    this.confirm = None;
                    cx.notify();
                })
            }
        };
        Some(
            Dialog::new()
                .id("confirm-dialog")
                .title(title)
                .width(400.0)
                .on_close(close.clone())
                .child(
                    div()
                        .text_size(px(font_size::BODY))
                        .text_color(t.muted)
                        .child(message),
                )
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(spacing::SM))
                        .child(
                            ActionButton::new("confirm-cancel", "Cancel")
                                .subtle()
                                .on_click({
                                    let close = close.clone();
                                    move |window, cx| close(window, cx)
                                }),
                        )
                        .child(ActionButton::new("confirm-ok", label).primary().on_click(
                            move |_, cx| {
                                let action = this.update(cx, |this, cx| {
                                    cx.notify();
                                    this.confirm.take().map(|c| c.action)
                                });
                                if let Some(action) = action {
                                    action(cx);
                                }
                            },
                        )),
                )
                .into_any_element(),
        )
    }

    /// Show `message` for a few seconds.
    pub fn toast(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.toast = Some(message.into());
        self._toast_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TOAST_TIME).await;
            this.update(cx, |this, cx| {
                this.toast = None;
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.notify();
        }
    }

    /// The song ids of `target`, loading an album's songs when needed.
    fn ids_of(
        &mut self,
        target: MenuTarget,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, Vec<String>, &mut Context<Self>) + 'static,
    ) {
        match target {
            MenuTarget::Songs { ids, .. } => then(self, ids, cx),
            MenuTarget::Album { id } => {
                let library = self.core.library();
                cx.spawn(async move |this, cx| {
                    let ids = cx
                        .background_spawn(async move {
                            library
                                .album_with_songs(&id)
                                .ok()
                                .flatten()
                                .map(|(_, songs)| songs.into_iter().map(|s| s.id).collect())
                                .unwrap_or_default()
                        })
                        .await;
                    this.update(cx, |this, cx| then(this, ids, cx)).ok();
                })
                .detach();
            }
        }
    }

    fn add_to_playlist(
        &mut self,
        playlist_id: String,
        name: String,
        target: MenuTarget,
        cx: &mut Context<Self>,
    ) {
        self.close_menu(cx);
        self.ids_of(target, cx, move |this, ids, cx| {
            if ids.is_empty() {
                return;
            }
            let count = ids.len();
            let reply = this.core.send(PlaylistCommand::AddSongs {
                playlist_id,
                song_ids: ids,
            });
            cx.spawn(async move |this, cx| {
                let result = reply.await;
                this.update(cx, |this, cx| match result {
                    Ok(_) => this.toast(
                        format!(
                            "Added {} to {name}.",
                            fmt::count(count as i64, "song", "songs")
                        ),
                        cx,
                    ),
                    Err(error) => this.toast(format!("Could not add to {name}: {error}"), cx),
                })
                .ok();
            })
            .detach();
        });
    }

    fn create_playlist(&mut self, name: String, cx: &mut Context<Self>) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };
        let name = name.trim().to_owned();
        if name.is_empty() {
            self.dialog = Some(dialog);
            return;
        }
        cx.notify();
        self.ids_of(dialog.target, cx, move |this, ids, cx| {
            let count = ids.len();
            let reply = this.core.send(PlaylistCommand::Create {
                name: name.clone(),
                song_ids: ids,
            });
            cx.spawn(async move |this, cx| {
                let result = reply.await;
                this.update(cx, |this, cx| match result {
                    Ok(_) if count == 0 => this.toast(format!("Created {name}."), cx),
                    Ok(_) => this.toast(
                        format!(
                            "Created {name} with {}.",
                            fmt::count(count as i64, "song", "songs")
                        ),
                        cx,
                    ),
                    Err(error) => this.toast(format!("Could not create {name}: {error}"), cx),
                })
                .ok();
            })
            .detach();
        });
    }

    fn queue(&mut self, add: QueueKind, target: MenuTarget, cx: &mut Context<Self>) {
        self.close_menu(cx);
        let source = target.source();
        let command = match add {
            QueueKind::Next => QueueCommand::AddNext { source },
            QueueKind::Last => QueueCommand::AddLast { source },
        };
        self.core.dispatch(command);
        self.toast(
            match add {
                QueueKind::Next => "Playing next.",
                QueueKind::Last => "Added to the queue.",
            },
            cx,
        );
    }

    fn item(
        &self,
        id: &'static str,
        label: impl Into<gpui_kit::SharedString>,
        trailing: Option<&'static str>,
        cx: &mut Context<Self>,
        on_click: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let t = cx.tokens();
        div()
            .id(id)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .min_h(px(31.0))
            .px(px(8.0))
            .rounded(px(radius::XS))
            .text_size(px(font_size::CAPTION))
            .text_color(t.ink)
            .cursor_pointer()
            .hover(move |s| s.bg(t.accent_surface))
            .on_click(cx.listener(move |this, _, _, cx| on_click(this, cx)))
            .child(div().truncate().child(label.into()))
            .children(trailing.map(|icon| Icon::new(icon).size(px(14.0)).color(t.muted)))
            .into_any_element()
    }

    fn menu_element(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let t = cx.tokens();
        let (position, target, submenu) = {
            let menu = self.menu.as_ref()?;
            (menu.position, menu.target.clone(), menu.submenu)
        };
        let panel = move |id: &'static str| {
            div()
                .id(id)
                .flex()
                .flex_col()
                .w(px(MENU_WIDTH))
                .p(px(4.0))
                .bg(t.raised)
                .border_1()
                .border_color(t.line)
                .rounded(px(radius::CONTROL))
                .shadow(menu_shadow())
                .occlude()
        };

        let next = {
            let target = target.clone();
            self.item("menu-next", "Play next", None, cx, move |this, cx| {
                this.queue(QueueKind::Next, target.clone(), cx)
            })
        };
        let last = {
            let target = target.clone();
            self.item("menu-last", "Add to queue", None, cx, move |this, cx| {
                this.queue(QueueKind::Last, target.clone(), cx)
            })
        };
        let add = self.item(
            "menu-add",
            "Add to playlist",
            Some("chevron"),
            cx,
            |this, cx| {
                if let Some(menu) = &mut this.menu {
                    menu.submenu = !menu.submenu;
                }
                cx.notify();
            },
        );

        let sub = submenu.then(|| {
            let mut rows: Vec<AnyElement> = Vec::new();
            let playlists = self.playlists.clone();
            for (index, playlist) in playlists.into_iter().enumerate() {
                let target = target.clone();
                let id = playlist.id.clone();
                let name = playlist.name.clone();
                let row = self.item("menu-playlist", playlist.name, None, cx, move |this, cx| {
                    this.add_to_playlist(id.clone(), name.clone(), target.clone(), cx)
                });
                rows.push(
                    div()
                        .id(("menu-playlist-row", index))
                        .child(row)
                        .into_any_element(),
                );
            }
            let new = {
                let target = target.clone();
                self.item(
                    "menu-new",
                    "New playlist…",
                    Some("plus"),
                    cx,
                    move |this, cx| this.open_new_playlist(target.clone(), cx),
                )
            };
            div()
                .absolute()
                .left(px(MENU_WIDTH + 4.0))
                .top(px(31.0 * 2.0 + 4.0))
                .child(
                    panel("menu-playlists")
                        .max_h(px(280.0))
                        .overflow_y_scroll()
                        .children(rows)
                        .child(new),
                )
        });

        // A full-window backdrop closes the menu. `on_mouse_down_out` on the panel
        // would also fire for the submenu, which sits outside the panel's bounds,
        // and close the menu before a click on a playlist could land.
        let close = |this: &mut Self, cx: &mut Context<Self>| this.close_menu(cx);
        let on_left = cx.listener(move |this, _: &MouseDownEvent, _, cx| close(this, cx));
        let on_right = cx.listener(move |this, _: &MouseDownEvent, _, cx| close(this, cx));
        Some(
            deferred(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .on_mouse_down(MouseButton::Left, on_left)
                    .on_mouse_down(MouseButton::Right, on_right)
                    .child(
                        div()
                            .absolute()
                            .left(position.x)
                            .top(position.y)
                            .child(panel("context-menu").child(next).child(last).child(add))
                            .children(sub),
                    ),
            )
            .with_priority(20)
            .into_any_element(),
        )
    }

    fn dialog_element(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        self.dialog.as_ref()?;
        let needs_input = self.dialog.as_ref().is_some_and(|d| d.input.is_none());
        if needs_input {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder("Playlist name"));
            let subscription =
                cx.subscribe_in(&input, window, |this, input, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        let name = input.read(cx).value().to_string();
                        this.create_playlist(name, cx);
                    }
                });
            input.update(cx, |input, cx| input.focus(window, cx));
            if let Some(dialog) = &mut self.dialog {
                dialog.input = Some(input);
                dialog._subscription = Some(subscription);
            }
        }
        let input = self.dialog.as_ref()?.input.clone()?;
        let this = cx.entity();
        let close = {
            let this = this.clone();
            move |_: &mut Window, cx: &mut gpui_kit::App| {
                this.update(cx, |this, cx| {
                    this.dialog = None;
                    cx.notify();
                })
            }
        };
        let create_input = input.clone();
        Some(
            Dialog::new()
                .id("new-playlist-dialog")
                .title("New playlist")
                .width(380.0)
                .take_focus(false)
                .on_close(close.clone())
                .child(Input::new(&input))
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(spacing::SM))
                        .child(
                            ActionButton::new("new-playlist-cancel", "Cancel")
                                .subtle()
                                .on_click(move |window, cx| close(window, cx)),
                        )
                        .child(
                            ActionButton::new("new-playlist-create", "Create")
                                .primary()
                                .on_click(move |_, cx| {
                                    let name = create_input.read(cx).value().to_string();
                                    this.update(cx, |this, cx| this.create_playlist(name, cx));
                                }),
                        ),
                )
                .into_any_element(),
        )
    }
}

#[derive(Clone, Copy)]
enum QueueKind {
    Next,
    Last,
}

impl Render for Overlay {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let menu = self.menu_element(cx);
        let dialog = self.dialog_element(window, cx);
        let confirm = self.confirm_element(cx);
        let toast = self.toast.clone().map(|message| {
            deferred(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(spacing::PLAYER_HEIGHT + 14.0))
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .px(px(14.0))
                            .py(px(9.0))
                            .max_w(px(460.0))
                            .bg(t.raised)
                            .border_1()
                            .border_color(t.control_line)
                            .rounded(px(radius::CONTROL))
                            .shadow(menu_shadow())
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.ink)
                            .child(message),
                    ),
            )
            .with_priority(30)
        });
        // Covers the window so the menu and toast position against it; it takes no clicks.
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .children(menu)
            .children(dialog)
            .children(confirm)
            .children(toast)
    }
}
