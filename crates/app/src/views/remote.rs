//! Phone remote: the switch, the pairing code and the paired phones.

use std::time::Duration;

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::scroll::ScrollableElement as _;
use gpui_kit::component::switch::Switch;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Bounds, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    Styled, Subscription, Window, black, canvas, div, fill, point, px, size, white,
};
use ndp_core::{DeviceInfo, RemoteCommand, SettingsCommand, unix_ms_now};
use ndp_remote::QrMatrix;
use ndp_ui::components::{ActionButton, DeviceRow, Icon, Panel, StatusDot};
use ndp_ui::theme::{ActiveTokens, FONT_MONO, font_size, weight};

use super::page_column;
use crate::bridge::Services;
use crate::nav::{NavEvent, Route};

/// How often the countdown redraws.
const TICK: Duration = Duration::from_secs(1);
/// Modules of white around the QR code.
const QUIET_ZONE: usize = 4;

/// `AB12 CD34` from the first eight hex digits of the certificate fingerprint.
pub fn short_fingerprint(fingerprint_hex: &str) -> String {
    let upper: String = fingerprint_hex
        .chars()
        .filter(char::is_ascii_hexdigit)
        .take(8)
        .collect::<String>()
        .to_uppercase();
    match upper.len() {
        0..=4 => upper,
        _ => format!("{} {}", &upper[..4], &upper[4..]),
    }
}

/// How long ago a device was seen: `Active just now`, `Last seen 3 hours ago`, `Never connected`.
pub fn last_seen_text(now_ms: u64, last_seen_ms: Option<u64>) -> String {
    let Some(last) = last_seen_ms else {
        return "Never connected".to_owned();
    };
    let seconds = now_ms.saturating_sub(last) / 1000;
    let plural = |n: u64, unit: &str| {
        if n == 1 {
            format!("Last seen 1 {unit} ago")
        } else {
            format!("Last seen {n} {unit}s ago")
        }
    };
    match seconds {
        0..=59 => "Active just now".to_owned(),
        60..=3599 => plural(seconds / 60, "minute"),
        3600..=86_399 => plural(seconds / 3600, "hour"),
        _ => plural(seconds / 86_400, "day"),
    }
}

/// `1:42` for the time a pairing code has left, or `None` once it ran out.
pub fn countdown(remaining: Duration) -> Option<String> {
    let seconds = remaining.as_secs_f64().ceil() as u64;
    (seconds > 0).then(|| format!("{}:{:02}", seconds / 60, seconds % 60))
}

/// Parse the port field: 1 to 65535.
pub fn parse_port(text: &str) -> Option<u16> {
    text.trim().parse::<u16>().ok().filter(|p| *p != 0)
}

/// The Phone remote page.
pub struct RemoteView {
    services: Services,
    port_input: Entity<InputState>,
    port_error: Option<String>,
    synced_port: Option<u16>,
    _tick: Option<gpui_kit::Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl RemoteView {
    /// Create the page and make a fresh pairing code.
    pub fn new(services: Services, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let port_input = cx.new(|cx| InputState::new(window, cx).placeholder("8484"));
        let subscriptions = vec![
            cx.observe(&services.model, |_, _, cx| cx.notify()),
            cx.observe(&services.remote, |this, host, cx| {
                // The server just started while the page is open: make the first code.
                let needs_code = {
                    let host = host.read(cx);
                    host.is_running() && host.code().is_none()
                };
                if needs_code && this.showing(cx) {
                    this.services
                        .remote
                        .update(cx, |host, cx| host.new_code(cx));
                }
                cx.notify();
            }),
            cx.subscribe(&services.nav, |this, _, event: &NavEvent, cx| {
                if matches!(event, NavEvent::Route(Route::Remote)) {
                    this.shown(cx);
                }
            }),
            cx.subscribe_in(&port_input, window, |this, _, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.apply_port(cx);
                }
            }),
        ];
        let mut view = Self {
            services,
            port_input,
            port_error: None,
            synced_port: None,
            _tick: None,
            _subscriptions: subscriptions,
        };
        view.shown(cx);
        view
    }

    fn showing(&self, cx: &gpui_kit::App) -> bool {
        self.services.nav.read(cx).route() == Route::Remote
    }

    /// The page came into view: a fresh code, and a clock for its countdown.
    fn shown(&mut self, cx: &mut Context<Self>) {
        self.services
            .remote
            .update(cx, |host, cx| host.new_code(cx));
        self._tick = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(TICK).await;
                let keep_going = this
                    .update(cx, |this, cx| {
                        if this.showing(cx) {
                            cx.notify();
                            true
                        } else {
                            false
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
        cx.notify();
    }

    fn apply_port(&mut self, cx: &mut Context<Self>) {
        let text = self.port_input.read(cx).value().to_string();
        match parse_port(&text) {
            Some(port) => {
                self.port_error = None;
                self.services
                    .core
                    .dispatch(SettingsCommand::SetRemotePort { port });
            }
            None => {
                self.port_error = Some("Enter a port from 1 to 65535.".to_owned());
            }
        }
        cx.notify();
    }
}

/// Draw `matrix` as dark modules on a light square with a quiet zone.
fn qr_element(matrix: QrMatrix) -> impl IntoElement {
    let total = matrix.width + 2 * QUIET_ZONE;
    let cell: f32 = if total > 60 { 3.0 } else { 4.0 };
    let side = total as f32 * cell;
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            window.paint_quad(fill(bounds, white()));
            for y in 0..matrix.width {
                for x in 0..matrix.width {
                    if matrix.dark(x, y) {
                        let origin = bounds.origin
                            + point(
                                px((x + QUIET_ZONE) as f32 * cell),
                                px((y + QUIET_ZONE) as f32 * cell),
                            );
                        window.paint_quad(fill(
                            Bounds::new(origin, size(px(cell), px(cell))),
                            black(),
                        ));
                    }
                }
            }
        },
    )
    .size(px(side))
}

impl Render for RemoteView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let (enabled, port, devices): (bool, u16, Vec<DeviceInfo>) = {
            let remote = &self.services.model.read(cx).remote;
            (remote.enabled, remote.port, remote.devices.clone())
        };
        if self.synced_port != Some(port) {
            self.synced_port = Some(port);
            self.port_input.update(cx, |input, cx| {
                input.set_value(port.to_string(), window, cx)
            });
        }
        let (running, starting, error, code, qr) = {
            let host = self.services.remote.read(cx);
            (
                host.running().cloned(),
                host.is_starting(),
                host.error().map(str::to_owned),
                host.code().cloned(),
                host.qr().cloned(),
            )
        };
        let this = cx.entity();
        let remote_host = self.services.remote.clone();

        let toggle = Switch::new("remote-enabled")
            .checked(enabled)
            .label("Enable remote")
            .on_click({
                let core = self.services.core.clone();
                move |checked, _, _| {
                    core.dispatch(SettingsCommand::SetRemoteEnabled { enabled: *checked });
                }
            });

        let pair_body: AnyElement = if !enabled {
            div()
                .text_size(px(font_size::BODY))
                .text_color(t.muted)
                .child("Enable the remote to show a pairing code.")
                .into_any_element()
        } else if let Some(message) = &error {
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(font_size::BODY))
                        .font_weight(weight::SEMIBOLD)
                        .text_color(t.danger)
                        .child("The remote did not start"),
                )
                .child(
                    div()
                        .text_size(px(font_size::CAPTION))
                        .text_color(t.muted)
                        .child(message.clone()),
                )
                .into_any_element()
        } else if let Some(running) = running.filter(|_| !starting) {
            let status = &running.status;
            let remaining = code.as_ref().map(|c| c.remaining());
            let left = remaining.and_then(countdown);
            let code_block = div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(font_size::CAPTION))
                        .text_color(t.muted)
                        .child("1. Open Add a desktop in Segue for Android."),
                )
                .child(
                    div()
                        .text_size(px(font_size::CAPTION))
                        .text_color(t.muted)
                        .child("2. Scan this code or enter the six digits."),
                )
                .child(
                    div()
                        .mt(px(4.0))
                        .text_size(px(30.0))
                        .font_family(FONT_MONO)
                        .font_weight(weight::SEMIBOLD)
                        .text_color(if left.is_some() { t.ink } else { t.muted })
                        .child(code.as_ref().map(|c| c.display.clone()).unwrap_or_default()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_size(px(font_size::CAPTION))
                                .text_color(t.muted)
                                .child(match &left {
                                    Some(left) => format!("Expires in {left}"),
                                    None => "This code has expired".to_owned(),
                                }),
                        )
                        .child(
                            ActionButton::new("remote-new-code", "New code")
                                .icon("arrow")
                                .on_click(move |_, cx| {
                                    remote_host.update(cx, |host, cx| host.new_code(cx))
                                }),
                        ),
                );
            let qr_block = qr.filter(|_| left.is_some()).map(|qr| {
                div()
                    .flex_none()
                    .rounded(px(5.0))
                    .overflow_hidden()
                    .child(qr_element(qr))
            });
            let mut notes = div()
                .mt(px(14.0))
                .pt(px(12.0))
                .border_t_1()
                .border_color(t.line)
                .flex()
                .flex_col()
                .gap(px(6.0))
                .text_size(px(font_size::CAPTION))
                .text_color(t.muted)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(7.0))
                        .child(StatusDot::new(true))
                        .child(format!("Visible as {}", status.advertised_name)),
                )
                .child(format!(
                    "Check that the phone shows the same fingerprint: {}",
                    short_fingerprint(&status.fingerprint_sha256_hex)
                ));
            if !status.mdns_active {
                notes = notes.child(
                    "Automatic discovery is not running, so the phone will not find this computer by itself. Pair by scanning the code.",
                );
            }
            if let Some(addr) = status.listening_addrs.first() {
                notes = notes.child(format!("Listening on {addr}"));
            }
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(18.0))
                        .children(qr_block)
                        .child(code_block),
                )
                .child(notes)
                .into_any_element()
        } else {
            div()
                .text_size(px(font_size::BODY))
                .text_color(t.muted)
                .child("Starting the remote…")
                .into_any_element()
        };

        let advanced = div()
            .mt(px(14.0))
            .pt(px(12.0))
            .border_t_1()
            .border_color(t.line)
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .text_size(px(font_size::CAPTION))
                    .text_color(t.muted)
                    .child("Advanced: port"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().w(px(110.0)).child(Input::new(&self.port_input)))
                    .child(ActionButton::new("remote-port", "Apply").on_click({
                        let this = this.clone();
                        move |_, cx| this.update(cx, |this, cx| this.apply_port(cx))
                    })),
            )
            .children(self.port_error.clone().map(|message| {
                div()
                    .text_size(px(font_size::CAPTION))
                    .text_color(t.danger)
                    .child(message)
            }));

        let pair_panel = Panel::new()
            .title("Pair a phone")
            .child(pair_body)
            .child(advanced);

        let now = unix_ms_now();
        let device_rows: Vec<AnyElement> = devices
            .iter()
            .enumerate()
            .map(|(index, device)| {
                let id = device.id.clone();
                let core = self.services.core.clone();
                DeviceRow::new(
                    device.name.clone(),
                    last_seen_text(now, device.last_seen_ms),
                )
                .online(
                    enabled
                        && device
                            .last_seen_ms
                            .is_some_and(|seen| now.saturating_sub(seen) < 60_000),
                )
                .separator(index > 0)
                .action(
                    ActionButton::new(("revoke-device", index), "Revoke")
                        .subtle()
                        .on_click(move |_, _| {
                            core.dispatch(RemoteCommand::RevokeDevice { id: id.clone() })
                        }),
                )
                .into_any_element()
            })
            .collect();
        let devices_panel = Panel::new()
            .title("Paired devices")
            .child(if device_rows.is_empty() {
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text_size(px(font_size::BODY))
                    .text_color(t.muted)
                    .child(Icon::new("phone").size(px(18.0)).color(t.muted))
                    .child("No phones are paired.")
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .children(device_rows)
                    .into_any_element()
            });

        div().id("remote").size_full().overflow_y_scrollbar().child(
            page_column()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .min_h(px(42.0))
                        .mb(px(8.0))
                        .child(
                            div()
                                .text_size(px(font_size::H1))
                                .font_weight(weight::SEMIBOLD)
                                .text_color(t.ink)
                                .child("Phone remote"),
                        )
                        .child(toggle),
                )
                .child(
                    div()
                        .mb(px(18.0))
                        .text_size(px(font_size::BODY))
                        .text_color(t.muted)
                        .child(
                            "Control this Segue player from an Android phone on the same network.",
                        ),
                )
                .child(
                    div()
                        .grid()
                        .grid_cols(if f32::from(window.viewport_size().width) >= 1100.0 {
                            2
                        } else {
                            1
                        })
                        .gap(px(15.0))
                        .child(pair_panel)
                        .child(devices_panel),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprints_are_grouped_in_fours() {
        assert_eq!(short_fingerprint("ab12cd34ef56"), "AB12 CD34");
        assert_eq!(short_fingerprint("ab12"), "AB12");
        assert_eq!(short_fingerprint(""), "");
    }

    #[test]
    fn last_seen_reads_naturally() {
        let now = 10 * 86_400_000;
        assert_eq!(last_seen_text(now, None), "Never connected");
        assert_eq!(last_seen_text(now, Some(now - 5_000)), "Active just now");
        assert_eq!(
            last_seen_text(now, Some(now - 60_000)),
            "Last seen 1 minute ago"
        );
        assert_eq!(
            last_seen_text(now, Some(now - 3 * 3_600_000)),
            "Last seen 3 hours ago"
        );
        assert_eq!(
            last_seen_text(now, Some(now - 2 * 86_400_000)),
            "Last seen 2 days ago"
        );
    }

    #[test]
    fn countdown_counts_down_and_stops() {
        assert_eq!(countdown(Duration::from_secs(102)).as_deref(), Some("1:42"));
        assert_eq!(
            countdown(Duration::from_millis(500)).as_deref(),
            Some("0:01")
        );
        assert_eq!(countdown(Duration::ZERO), None);
    }

    #[test]
    fn ports_are_validated() {
        assert_eq!(parse_port(" 8484 "), Some(8484));
        assert_eq!(parse_port("0"), None);
        assert_eq!(parse_port("70000"), None);
        assert_eq!(parse_port("abc"), None);
    }
}
