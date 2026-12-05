//! Settings: account, library filter, playback, appearance and signed-in devices.

use gpui_kit::component::Disableable as _;
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, div, px,
};
use ndp_core::{
    AccountCommand, AccountState, AppearanceSettings, BackgroundTone, GrantInfo, LibraryCommand,
    OutputCommand, OutputInfo, ReplayGainSetting, Reply, SettingsCommand,
};
use ndp_ui::components::{
    ActionButton, DeviceRow, Panel, SelectField, Swatches, Tabs, VolumeSlider,
};
use ndp_ui::theme::{ActiveTokens, font_size, weight};

use super::page_column;
use crate::bridge::{Services, send_command};
use crate::nav::{NavEvent, Route};

/// What the account panel shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountSummary {
    /// Server name, such as `Navidrome`.
    pub server: String,
    /// Server version, when known.
    pub version: Option<String>,
    /// Server address.
    pub url: String,
    /// User name.
    pub user: String,
    /// Whether the server is reachable right now.
    pub online: bool,
}

/// The account panel's facts for `state`, falling back to the saved account.
pub fn account_summary(
    state: &AccountState,
    saved: Option<&ndp_core::AccountRecord>,
) -> Option<AccountSummary> {
    match state {
        AccountState::Connected(info) => Some(AccountSummary {
            server: info.server_name.clone(),
            version: info.server_version.clone(),
            url: info.url.clone(),
            user: info.user.clone(),
            online: true,
        }),
        AccountState::Offline { url, user, .. } => Some(AccountSummary {
            server: "Navidrome".to_owned(),
            version: None,
            url: url.clone(),
            user: user.clone(),
            online: false,
        }),
        _ => saved.map(|a| AccountSummary {
            server: "Navidrome".to_owned(),
            version: None,
            url: a.url.clone(),
            user: a.user.clone(),
            online: false,
        }),
    }
}

/// The ReplayGain choices in display order.
pub const REPLAY_GAIN: [(ReplayGainSetting, &str); 3] = [
    (ReplayGainSetting::Off, "Off"),
    (ReplayGainSetting::Track, "Track"),
    (ReplayGainSetting::Album, "Album"),
];

/// The accent presets in display order, as the core stores them.
pub const ACCENTS: [(ndp_core::Accent, ndp_ui::theme::Accent); 5] = [
    (ndp_core::Accent::Violet, ndp_ui::theme::Accent::Violet),
    (ndp_core::Accent::Cyan, ndp_ui::theme::Accent::Cyan),
    (ndp_core::Accent::Magenta, ndp_ui::theme::Accent::Magenta),
    (ndp_core::Accent::Green, ndp_ui::theme::Accent::Green),
    (ndp_core::Accent::Amber, ndp_ui::theme::Accent::Amber),
];

/// The background tones in display order.
pub const BACKGROUNDS: [(BackgroundTone, &str); 3] = [
    (BackgroundTone::Midnight, "Midnight"),
    (BackgroundTone::Neutral, "Neutral"),
    (BackgroundTone::Black, "Black"),
];

/// The opacity for a slider fraction. The track spans the allowed range, so
/// its left end is the lowest opacity and its right end is opaque.
pub fn opacity_from_fraction(fraction: f32) -> u8 {
    let range = ndp_core::OPACITY_RANGE;
    let (low, high) = (f32::from(*range.start()), f32::from(*range.end()));
    (low + fraction.clamp(0.0, 1.0) * (high - low))
        .round()
        .clamp(low, high) as u8
}

/// Where `opacity` sits on the slider track: the inverse of
/// [`opacity_from_fraction`].
pub fn fraction_from_opacity(opacity: u8) -> f32 {
    let range = ndp_core::OPACITY_RANGE;
    let (low, high) = (f32::from(*range.start()), f32::from(*range.end()));
    ((f32::from(opacity) - low) / (high - low)).clamp(0.0, 1.0)
}

enum Grants {
    NotLoaded,
    Loaded(Vec<GrantInfo>),
    Failed(String),
}

/// The settings page.
pub struct SettingsView {
    services: Services,
    outputs: Vec<OutputInfo>,
    grants: Grants,
    _load: Option<gpui_kit::Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl SettingsView {
    /// Create the page and load the output devices.
    pub fn new(services: Services, cx: &mut Context<Self>) -> Self {
        let subscriptions = vec![
            cx.observe(&services.model, |_, _, cx| cx.notify()),
            cx.subscribe(&services.nav, |this, _, event: &NavEvent, cx| {
                if matches!(event, NavEvent::Route(Route::Settings)) {
                    this.refresh(cx);
                }
            }),
        ];
        let mut view = Self {
            services,
            outputs: Vec::new(),
            grants: Grants::NotLoaded,
            _load: None,
            _subscriptions: subscriptions,
        };
        view.refresh(cx);
        view
    }

    fn grants_supported(&self, cx: &gpui_kit::App) -> bool {
        self.services
            .model
            .read(cx)
            .account
            .connected()
            .is_some_and(|c| c.capabilities.v1_grants)
    }

    /// Look at the output devices (slow, so off the UI thread) and the grants again.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let core = self.services.core.clone();
        self._load = Some(cx.spawn(async move |this, cx| {
            let outputs = cx.background_spawn(async move { core.outputs() }).await;
            this.update(cx, |this, cx| {
                this.outputs = outputs;
                cx.notify();
            })
            .ok();
        }));
        if self.grants_supported(cx) {
            send_command(
                &self.services.core,
                AccountCommand::ListGrants,
                cx,
                |this: &mut Self, reply, cx| {
                    this.grants = match reply {
                        Ok(Reply::Grants(list)) => Grants::Loaded(list),
                        Ok(_) => Grants::Loaded(Vec::new()),
                        Err(error) => Grants::Failed(error.to_string()),
                    };
                    cx.notify();
                },
            );
        } else {
            self.grants = Grants::NotLoaded;
        }
    }

    fn revoke(&mut self, id: String, cx: &mut Context<Self>) {
        send_command(
            &self.services.core,
            AccountCommand::RevokeGrant { id },
            cx,
            |this: &mut Self, reply, cx| {
                if let Err(error) = reply {
                    this.grants = Grants::Failed(error.to_string());
                    cx.notify();
                } else {
                    this.refresh(cx);
                }
            },
        );
    }

    fn sign_out(&mut self, cx: &mut Context<Self>) {
        let services = self.services.clone();
        self.services.overlay.update(cx, |overlay, cx| {
            overlay.confirm(
                "Sign out",
                "Sign out of this server? The loaded library is cleared from this computer.",
                "Sign out",
                move |_| services.core.dispatch(AccountCommand::SignOut),
                cx,
            );
        });
    }
}

fn row(
    label: &'static str,
    value: impl Into<gpui_kit::SharedString>,
    cx: &gpui_kit::App,
) -> AnyElement {
    let t = cx.tokens();
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .min_h(px(30.0))
        .child(
            div()
                .w(px(110.0))
                .flex_none()
                .text_size(px(font_size::CAPTION))
                .text_color(t.muted)
                .child(label),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(font_size::BODY))
                .text_color(t.ink)
                .child(value.into()),
        )
        .into_any_element()
}

/// A short date from an RFC 3339 timestamp: the part before the `T`.
/// Changes the saved appearance with an edit, dispatching only a real change.
type SetAppearance = std::rc::Rc<dyn Fn(&dyn Fn(&mut AppearanceSettings))>;

/// The player bar's own transparency: a switch to follow the window, and its own
/// opacity and blur once that is off.
fn player_bar_controls(
    appearance: AppearanceSettings,
    set_appearance: SetAppearance,
    cx: &gpui_kit::App,
) -> AnyElement {
    let t = cx.tokens();
    let bar = appearance.player_bar;
    let caption = |text: &'static str| {
        div()
            .text_size(px(font_size::CAPTION))
            .text_color(t.muted)
            .child(text)
    };
    let mut section = div()
        .mt(px(18.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(caption("Player bar"))
        .child(
            Switch::new("settings-bar-match")
                .checked(bar.match_window)
                .label("Match the window")
                .on_click({
                    let set = set_appearance.clone();
                    move |checked, _, _| {
                        let matching = *checked;
                        set(&|a| a.player_bar.match_window = matching);
                    }
                }),
        );
    if !bar.match_window {
        section = section
            .child(
                div()
                    .mt(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(caption("Player bar opacity"))
                    .child(
                        VolumeSlider::new("settings-bar-opacity", fraction_from_opacity(bar.opacity))
                            .without_icon()
                            .text(format!("{}%", bar.opacity))
                            .width(220.0)
                            .on_change({
                                let set = set_appearance.clone();
                                move |fraction, _, _| {
                                    let opacity = opacity_from_fraction(fraction);
                                    set(&|a| a.player_bar.opacity = opacity);
                                }
                            }),
                    ),
            )
            .child(
                div().mt(px(8.0)).child(
                    Switch::new("settings-bar-blur")
                        .checked(bar.blur)
                        .label("Blur behind the player bar")
                        .disabled(bar.opacity >= 100)
                        .on_click({
                            let set = set_appearance.clone();
                            move |checked, _, _| {
                                let blur = *checked;
                                set(&|a| a.player_bar.blur = blur);
                            }
                        }),
                ),
            )
            .child(caption(
                "Your system blurs the whole window at once, so blur also reaches any other see-through part.",
            ));
    }
    section.into_any_element()
}

fn short_date(timestamp: &str) -> String {
    timestamp.split('T').next().unwrap_or(timestamp).to_owned()
}

impl Render for SettingsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let this = cx.entity();
        let (account, saved, libraries, filter, settings) = {
            let model = self.services.model.read(cx);
            (
                model.account.clone(),
                model.settings.account.clone(),
                model.library.libraries.clone(),
                model.library.filter.clone(),
                model.settings.clone(),
            )
        };

        let account_panel = {
            let mut panel = Panel::new().title("Account");
            match account_summary(&account, saved.as_ref()) {
                Some(summary) => {
                    let server = match &summary.version {
                        Some(version) => format!("{} {version}", summary.server),
                        None => summary.server.clone(),
                    };
                    panel = panel
                        .child(row("Server", server, cx))
                        .child(row("Address", summary.url.clone(), cx))
                        .child(row("User", summary.user.clone(), cx))
                        .child(row(
                            "Status",
                            if summary.online {
                                "Connected"
                            } else {
                                "Not connected"
                            },
                            cx,
                        ))
                        .child(div().mt(px(12.0)).flex().child(
                            ActionButton::new("settings-sign-out", "Sign out").on_click({
                                let this = this.clone();
                                move |_, cx| this.update(cx, |this, cx| this.sign_out(cx))
                            }),
                        ));
                }
                None => {
                    panel = panel.child(
                        div()
                            .text_size(px(font_size::BODY))
                            .text_color(t.muted)
                            .child("Not signed in."),
                    );
                }
            }
            panel
        };

        let library_options: Vec<String> = std::iter::once("All libraries".to_owned())
            .chain(libraries.iter().map(|l| l.name.clone()))
            .collect();
        let library_selected = match filter.as_deref() {
            Some([id]) => libraries
                .iter()
                .position(|l| l.id == *id)
                .map_or(0, |i| i + 1),
            _ => 0,
        };
        let library_panel = Panel::new()
            .title("Libraries")
            .child(
                div()
                    .mb(px(10.0))
                    .text_size(px(font_size::CAPTION))
                    .text_color(t.muted)
                    .child("Songs, albums and search show only this library."),
            )
            .child(
                SelectField::new("settings-library", library_options, library_selected)
                    .label("Default library")
                    .width(260.0)
                    .on_change({
                        let core = self.services.core.clone();
                        let ids: Vec<i64> = libraries.iter().map(|l| l.id).collect();
                        move |index, _, _| {
                            let library_ids = index
                                .checked_sub(1)
                                .and_then(|i| ids.get(i))
                                .map(|id| vec![*id]);
                            core.dispatch(LibraryCommand::SetFilter { library_ids });
                        }
                    }),
            );

        let mut device_labels = vec!["System default".to_owned()];
        device_labels.extend(self.outputs.iter().map(|o| {
            if o.is_default {
                format!("{} (default)", o.name)
            } else {
                o.name.clone()
            }
        }));
        let device_selected = settings
            .output_device
            .as_ref()
            .and_then(|id| self.outputs.iter().position(|o| o.id == *id))
            .map_or(0, |i| i + 1);
        let gain_selected = REPLAY_GAIN
            .iter()
            .position(|(mode, _)| *mode == settings.replay_gain)
            .unwrap_or(0);
        let playback_panel = Panel::new()
            .title("Playback")
            .child(
                SelectField::new("settings-output", device_labels, device_selected)
                    .label("Output device")
                    .width(320.0)
                    .menu_height(280.0)
                    .on_change({
                        let core = self.services.core.clone();
                        let ids: Vec<String> = self.outputs.iter().map(|o| o.id.clone()).collect();
                        move |index, _, _| {
                            let device = index.checked_sub(1).and_then(|i| ids.get(i)).cloned();
                            core.dispatch(OutputCommand::Select { device });
                        }
                    }),
            )
            .child(
                div()
                    .mt(px(14.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.muted)
                            .child("Volume levelling (ReplayGain)"),
                    )
                    .child(
                        Tabs::new(
                            "settings-replaygain",
                            REPLAY_GAIN.iter().map(|(_, label)| *label),
                            gain_selected,
                        )
                        .on_select({
                            let core = self.services.core.clone();
                            move |index, _, _| {
                                if let Some((mode, _)) = REPLAY_GAIN.get(index) {
                                    core.dispatch(SettingsCommand::SetReplayGain { mode: *mode });
                                }
                            }
                        }),
                    ),
            );

        let appearance = settings.appearance;
        let accent_selected = ACCENTS
            .iter()
            .position(|(core, _)| *core == appearance.accent)
            .unwrap_or(0);
        let background_selected = BACKGROUNDS
            .iter()
            .position(|(tone, _)| *tone == appearance.background)
            .unwrap_or(0);
        let set_appearance = {
            let core = self.services.core.clone();
            move |change: &dyn Fn(&mut AppearanceSettings)| {
                let mut next = appearance;
                change(&mut next);
                if next != appearance {
                    core.dispatch(SettingsCommand::SetAppearance { appearance: next });
                }
            }
        };
        let set_appearance = std::rc::Rc::new(set_appearance);
        let translucent = appearance.opacity < 100;
        let appearance_panel = Panel::new()
            .title("Appearance")
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.muted)
                            .child("Accent colour"),
                    )
                    .child(
                        Swatches::new(
                            "settings-accent",
                            ACCENTS
                                .iter()
                                .map(|(_, ui)| (ui.label(), ui.colours().action)),
                            accent_selected,
                        )
                        .on_select({
                            let set = set_appearance.clone();
                            move |index, _, _| {
                                if let Some((accent, _)) = ACCENTS.get(index) {
                                    set(&|a| a.accent = *accent);
                                }
                            }
                        }),
                    ),
            )
            .child(
                div()
                    .mt(px(14.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.muted)
                            .child("Background"),
                    )
                    .child(
                        Tabs::new(
                            "settings-background",
                            BACKGROUNDS.iter().map(|(_, label)| *label),
                            background_selected,
                        )
                        .on_select({
                            let set = set_appearance.clone();
                            move |index, _, _| {
                                if let Some((tone, _)) = BACKGROUNDS.get(index) {
                                    set(&|a| a.background = *tone);
                                }
                            }
                        }),
                    ),
            )
            .child(
                div()
                    .mt(px(14.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.muted)
                            .child("Window opacity"),
                    )
                    .child(
                        VolumeSlider::new(
                            "settings-opacity",
                            fraction_from_opacity(appearance.opacity),
                        )
                        .without_icon()
                        .text(format!("{}%", appearance.opacity))
                        .width(220.0)
                        .on_change({
                            let set = set_appearance.clone();
                            move |fraction, _, _| {
                                let opacity = opacity_from_fraction(fraction);
                                set(&|a| a.opacity = opacity);
                            }
                        }),
                    ),
            )
            .child(
                div()
                    .mt(px(14.0))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        Switch::new("settings-blur")
                            .checked(appearance.blur)
                            .label("Blur behind the window")
                            .disabled(!translucent)
                            .on_click({
                                let set = set_appearance.clone();
                                move |checked, _, _| {
                                    let blur = *checked;
                                    set(&|a| a.blur = blur);
                                }
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.muted)
                            .child(
                                "Blur needs window opacity below 100% and depends on your system.",
                            ),
                    ),
            )
            .child(player_bar_controls(appearance, set_appearance.clone(), cx));

        let devices_panel = self.grants_supported(cx).then(|| {
            let mut panel = Panel::new().title("Signed-in devices").child(
                div()
                    .mb(px(8.0))
                    .text_size(px(font_size::CAPTION))
                    .text_color(t.muted)
                    .child("Apps and computers signed in to your Navidrome account."),
            );
            match &self.grants {
                Grants::NotLoaded => {
                    panel = panel.child(
                        div()
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.muted)
                            .child("Loading…"),
                    );
                }
                Grants::Failed(message) => {
                    panel = panel.child(
                        div()
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.danger)
                            .child(format!("Could not load the list: {message}")),
                    );
                }
                Grants::Loaded(list) => {
                    for (index, grant) in list.iter().enumerate() {
                        let used = grant.last_used_at.as_deref().map_or_else(
                            || "never used".to_owned(),
                            |t| format!("last used {}", short_date(t)),
                        );
                        let detail = format!(
                            "{} · created {} · {used}",
                            grant.client,
                            short_date(&grant.created_at)
                        );
                        let id = grant.id.clone();
                        let this = this.clone();
                        let mut device_row = DeviceRow::new(
                            if grant.current {
                                format!("{} (this computer)", grant.name)
                            } else {
                                grant.name.clone()
                            },
                            detail,
                        )
                        .online(grant.current)
                        .separator(index > 0);
                        if !grant.current {
                            device_row = device_row.action(
                                ActionButton::new(("revoke-grant", index), "Revoke")
                                    .subtle()
                                    .on_click(move |_, cx| {
                                        let id = id.clone();
                                        this.update(cx, |this, cx| this.revoke(id, cx))
                                    }),
                            );
                        }
                        panel = panel.child(device_row);
                    }
                }
            }
            panel
        });

        div()
            .id("settings")
            .size_full()
            .overflow_y_scrollbar()
            .child(
                page_column()
                    .max_w(px(760.0))
                    .child(
                        div()
                            .mb(px(15.0))
                            .text_size(px(font_size::H1))
                            .font_weight(weight::SEMIBOLD)
                            .text_color(t.ink)
                            .child("Settings"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(15.0))
                            .child(account_panel)
                            .child(library_panel)
                            .child(playback_panel)
                            .child(appearance_panel)
                            .children(devices_panel),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndp_core::{AccountRecord, ConnectedInfo};

    #[test]
    fn the_account_panel_reads_connected_offline_and_saved_state() {
        let connected = AccountState::Connected(ConnectedInfo {
            url: "https://m.example".into(),
            server_name: "Navidrome".into(),
            server_version: Some("0.60".into()),
            user: "ana".into(),
            capabilities: Default::default(),
        });
        let summary = account_summary(&connected, None).unwrap();
        assert!(summary.online);
        assert_eq!(summary.version.as_deref(), Some("0.60"));

        let offline = AccountState::Offline {
            url: "https://m.example".into(),
            user: "ana".into(),
            message: "down".into(),
        };
        assert!(!account_summary(&offline, None).unwrap().online);

        let saved = AccountRecord {
            url: "https://s.example".into(),
            user: "bo".into(),
            ..AccountRecord::default()
        };
        let summary = account_summary(&AccountState::Disconnected, Some(&saved)).unwrap();
        assert_eq!(summary.user, "bo");
        assert!(account_summary(&AccountState::Disconnected, None).is_none());
    }

    #[test]
    fn the_opacity_slider_stays_in_range() {
        assert_eq!(opacity_from_fraction(0.0), 50);
        assert_eq!(opacity_from_fraction(0.5), 75);
        assert_eq!(opacity_from_fraction(1.0), 100);
        assert_eq!(opacity_from_fraction(3.0), 100);
        assert_eq!(opacity_from_fraction(-1.0), 50);
        for opacity in 50..=100 {
            assert_eq!(
                opacity_from_fraction(fraction_from_opacity(opacity)),
                opacity
            );
        }
    }

    #[test]
    fn the_accent_list_matches_the_ui_presets() {
        let ui: Vec<_> = ACCENTS.iter().map(|(_, ui)| *ui).collect();
        assert_eq!(ui, ndp_ui::theme::Accent::ALL);
    }

    #[test]
    fn dates_are_shortened() {
        assert_eq!(short_date("2026-01-02T03:04:05Z"), "2026-01-02");
        assert_eq!(short_date("nonsense"), "nonsense");
    }
}
