//! Sign-in: server URL, user name and password.

use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px,
};
use ndp_core::{AccountCommand, AccountState};
use ndp_ui::components::{ActionButton, CapsLabel, Panel};
use ndp_ui::theme::{ActiveTokens, font_size};

use crate::bridge::Services;

/// The sign-in page.
pub struct ConnectView {
    services: Services,
    url: Entity<InputState>,
    user: Entity<InputState>,
    password: Entity<InputState>,
    /// Error from the last `Connect` that the account state does not carry.
    error: Option<String>,
    submitting: bool,
    _subscriptions: Vec<Subscription>,
}

impl ConnectView {
    /// Create the form, prefilled from a saved account when there is one.
    pub fn new(services: Services, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let saved = services.model.read(cx).settings.account.clone();
        let url = cx.new(|cx| InputState::new(window, cx).placeholder("https://music.example.com"));
        let user = cx.new(|cx| InputState::new(window, cx).placeholder("Username"));
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Password")
                .masked(true)
        });
        if let Some(account) = saved {
            url.update(cx, |input, cx| input.set_value(account.url, window, cx));
            user.update(cx, |input, cx| input.set_value(account.user, window, cx));
        }
        let first = if url.read(cx).value().is_empty() {
            &url
        } else {
            &password
        };
        first.update(cx, |input, cx| input.focus(window, cx));
        let mut subscriptions = vec![cx.observe(&services.model, |_, _, cx| cx.notify())];
        for input in [&url, &user, &password] {
            subscriptions.push(cx.subscribe_in(
                input,
                window,
                |this, _, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.submit(cx);
                    }
                },
            ));
        }
        Self {
            services,
            url,
            user,
            password,
            error: None,
            submitting: false,
            _subscriptions: subscriptions,
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let url = self.url.read(cx).value().trim().to_owned();
        let username = self.user.read(cx).value().trim().to_owned();
        let password = self.password.read(cx).value().to_string();
        if url.is_empty() || username.is_empty() {
            self.error = Some("Enter the server address and your user name.".to_owned());
            cx.notify();
            return;
        }
        self.error = None;
        self.submitting = true;
        cx.notify();
        crate::bridge::send_command(
            &self.services.core,
            AccountCommand::Connect {
                url,
                username,
                password,
                api_key: None,
            },
            cx,
            |this: &mut Self, reply, cx| {
                this.submitting = false;
                if let Err(error) = reply {
                    this.error = Some(error.to_string());
                }
                cx.notify();
            },
        );
    }
}

impl Render for ConnectView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.tokens();
        let account = self.services.model.read(cx).account.clone();
        let connecting = self.submitting || matches!(*account, AccountState::Connecting { .. });
        let error = self.error.clone().or_else(|| match &*account {
            AccountState::Error { message, .. } => Some(message.clone()),
            AccountState::Offline { message, .. } => {
                Some(format!("Cannot reach the server: {message}"))
            }
            _ => None,
        });

        let field = |label: &'static str, input: &Entity<InputState>| {
            div()
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .text_size(px(font_size::CAPTION))
                        .text_color(t.muted)
                        .child(label),
                )
                .child(Input::new(input))
        };

        div().size_full().flex().items_center().justify_center().child(
            div().w(px(420.0)).max_w_full().child(
                Panel::new()
                    .title("Connect to Navidrome")
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .child(
                                div()
                                    .text_size(px(font_size::BODY))
                                    .text_color(t.muted)
                                    .child("Sign in to load your library. Your password stays in the system keychain."),
                            )
                            .child(field("Server address", &self.url))
                            .child(field("User name", &self.user))
                            .child(field("Password", &self.password))
                            .children(error.map(|message| {
                                div()
                                    .text_size(px(font_size::CAPTION))
                                    .text_color(t.danger)
                                    .child(message)
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(CapsLabel::new(if connecting { "Connecting…" } else { "" }))
                                    .child(
                                        ActionButton::new(
                                            "connect",
                                            if connecting { "Connecting…" } else { "Connect" },
                                        )
                                        .primary()
                                        .on_click({
                                            let this = cx.entity();
                                            move |_, cx| {
                                                if !connecting {
                                                    this.update(cx, |this, cx| this.submit(cx));
                                                }
                                            }
                                        }),
                                    ),
                            ),
                    ),
            ),
        )
    }
}
