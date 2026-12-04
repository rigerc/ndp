//! The smart playlist editor: rules, sort, limit, a JSON tab and a live preview.
//!
//! The rule tree itself lives in [`crate::rules::Doc`] and has no GPUI. This view draws it,
//! keeps one text field per rule value, and asks the core to preview the rules from the
//! local library 80 ms after the last change, off the UI thread.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::component::input::{Input, InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, Window, div, px, relative,
};
use ndp_core::{CoreError, PlaylistCommand, QueueSource, Reply, SmartPreview};
use ndp_library::PlaylistRow;
use ndp_smart::{Criteria, Field, KnownField, Op, operators_for, templates};
use ndp_ui::components::{
    ActionButton, Cover, EmptyNote, IconButton, Panel, SelectField, StarRating, Tabs,
};
use ndp_ui::theme::{ActiveTokens, FONT_MONO, font_size, radius, weight};

use super::{play_source, start_source};
use crate::bridge::{Services, send_command};
use crate::covers::{SIZE_THUMB, cover_path};
use crate::fmt;
use crate::nav::{NavEvent, Route};
use crate::rules::{
    Doc, Group, GroupKind, Limit, Node, NodeId, Rule, RuleValue, Shape, SortChoice, field_label,
    field_options, op_label, sort_fields, sort_label,
};

/// Wait this long after the last change before previewing.
pub const PREVIEW_DEBOUNCE: Duration = Duration::from_millis(80);
/// Songs listed in the preview.
pub const PREVIEW_SONGS: u32 = 50;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Visual,
    Json,
}

/// What the preview panel shows.
#[derive(Clone)]
enum Preview {
    /// Nothing asked yet.
    Idle,
    /// Rules that are not finished.
    Incomplete,
    /// The rules use something the local library cannot evaluate.
    Unavailable,
    /// Matches.
    Ready(SmartPreview),
}

struct Status {
    text: String,
    error: bool,
    /// Offer to export the rules as a file (the server refused the save).
    offer_export: bool,
}

/// Text fields of one rule row.
struct RuleInputs {
    first: Entity<InputState>,
    second: Entity<InputState>,
    _subscriptions: Vec<Subscription>,
}

/// The smart playlist editor page.
pub struct EditorView {
    services: Services,
    id: Option<String>,
    doc: Doc,
    dirty: bool,
    mode: Mode,
    loading: bool,
    /// The saved playlist's server visibility, to warn about private targets.
    playlists: Vec<PlaylistRow>,
    name_input: Entity<InputState>,
    limit_input: Entity<InputState>,
    json_input: Entity<TextareaState>,
    rule_inputs: HashMap<NodeId, RuleInputs>,
    /// The fields must be filled from `doc` at the next render (they need a window).
    stale: bool,
    json_stale: bool,
    json_error: Option<String>,
    preview: Preview,
    status: Option<Status>,
    _preview_task: Option<gpui_kit::Task<()>>,
    _load_task: Option<gpui_kit::Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl EditorView {
    /// Create the editor for the playlist the navigation points at.
    pub fn new(services: Services, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("Playlist name"));
        let limit_input = cx.new(|cx| InputState::new(window, cx).placeholder("100"));
        let json_input = cx.new(|cx| TextareaState::new(window, cx));
        let subscriptions = vec![
            cx.observe(&services.model, |this, _, cx| this.refresh_playlists(cx)),
            cx.observe(&services.covers, |_, _, cx| cx.notify()),
            cx.subscribe(&services.nav, |this, _, event: &NavEvent, cx| {
                if matches!(event, NavEvent::Route(Route::Editor)) {
                    this.open_target(cx);
                }
            }),
            cx.subscribe_in(
                &name_input,
                window,
                |this, input, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        let text = input.read(cx).value().to_string();
                        if text != this.doc.name {
                            this.doc.name = text;
                            this.dirty = true;
                            this.status = None;
                            cx.notify();
                        }
                    }
                },
            ),
            cx.subscribe_in(
                &limit_input,
                window,
                |this, input, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        let text = input.read(cx).value().to_string();
                        let next = match &this.doc.limit {
                            Limit::Count(old) if *old != text => Some(Limit::Count(text)),
                            Limit::Percent(old) if *old != text => Some(Limit::Percent(text)),
                            _ => None,
                        };
                        if let Some(next) = next {
                            this.doc.limit = next;
                            this.changed(cx);
                        }
                    }
                },
            ),
            cx.subscribe_in(
                &json_input,
                window,
                |this, input, event: &InputEvent, _, cx| {
                    if matches!(event, InputEvent::Change) && this.mode == Mode::Json {
                        let text = input.read(cx).value().to_string();
                        this.json_changed(&text, cx);
                    }
                },
            ),
        ];
        let mut view = Self {
            services,
            id: None,
            doc: Doc::blank(),
            dirty: false,
            mode: Mode::Visual,
            loading: false,
            playlists: Vec::new(),
            name_input,
            limit_input,
            json_input,
            rule_inputs: HashMap::new(),
            stale: true,
            json_stale: false,
            json_error: None,
            preview: Preview::Idle,
            status: None,
            _preview_task: None,
            _load_task: None,
            _subscriptions: subscriptions,
        };
        view.refresh_playlists(cx);
        view.open_target(cx);
        view
    }

    // ---- loading ---------------------------------------------------------

    fn refresh_playlists(&mut self, cx: &mut Context<Self>) {
        let library = self.services.core.library();
        cx.spawn(async move |this, cx| {
            let rows = cx
                .background_spawn(async move { library.playlists() })
                .await;
            this.update(cx, |this, cx| {
                if let Ok(rows) = rows {
                    this.playlists = rows;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// The navigation target changed: load that playlist, or start a new one.
    fn open_target(&mut self, cx: &mut Context<Self>) {
        let target = self.services.nav.read(cx).target().map(str::to_owned);
        self.status = None;
        self.mode = Mode::Visual;
        self.json_error = None;
        let Some(id) = target else {
            self.id = None;
            self.loading = false;
            self.dirty = false;
            self.load_doc(Doc::blank(), cx);
            return;
        };
        self.id = Some(id.clone());
        self.loading = true;
        let library = self.services.core.library();
        let core = self.services.core.clone();
        self._load_task = Some(cx.spawn(async move |this, cx| {
            let lookup = id.clone();
            let row = cx
                .background_spawn(async move {
                    library
                        .playlists()
                        .ok()
                        .and_then(|rows| rows.into_iter().find(|p| p.id == lookup))
                })
                .await;
            let stored = row.as_ref().and_then(|r| r.rules.clone());
            this.update(cx, |this, cx| {
                this.loading = false;
                match row {
                    Some(row) => {
                        let criteria = stored
                            .as_deref()
                            .and_then(|text| Criteria::from_json(text).ok());
                        match criteria {
                            Some(criteria) => {
                                let doc = Doc::from_criteria(row.name, row.public, &criteria);
                                this.dirty = false;
                                this.load_doc(doc, cx);
                            }
                            None => {
                                this.status = Some(Status {
                                    text: "The rules of this playlist could not be read."
                                        .to_owned(),
                                    error: true,
                                    offer_export: false,
                                });
                                cx.notify();
                            }
                        }
                    }
                    None => {
                        this.status = Some(Status {
                            text: "This playlist no longer exists.".to_owned(),
                            error: true,
                            offer_export: false,
                        });
                        cx.notify();
                    }
                }
            })
            .ok();
            // The server's own copy of the rules is the truth; use it when the user
            // has not started editing.
            let fresh = core.playlist_rules(&id).await;
            this.update(cx, |this, cx| {
                if this.dirty || this.id.as_deref() != Some(id.as_str()) {
                    return;
                }
                if let Some(Ok(criteria)) = fresh.map(Criteria::from_value)
                    && criteria.to_value() != this.doc.to_criteria().to_value()
                {
                    let doc = Doc::from_criteria(this.doc.name.clone(), this.doc.public, &criteria);
                    this.load_doc(doc, cx);
                }
            })
            .ok();
        }));
        cx.notify();
    }

    /// Replace the document and refresh every field and the preview.
    fn load_doc(&mut self, doc: Doc, cx: &mut Context<Self>) {
        self.doc = doc;
        self.stale = true;
        self.json_stale = self.mode == Mode::Json;
        self.rule_inputs.clear();
        self.schedule_preview(cx);
        cx.notify();
    }

    // ---- editing ---------------------------------------------------------

    /// The document changed through the form.
    fn changed(&mut self, cx: &mut Context<Self>) {
        self.dirty = true;
        self.status = None;
        self.schedule_preview(cx);
        cx.notify();
    }

    fn set_field(&mut self, path: Vec<usize>, field: Field, cx: &mut Context<Self>) {
        if let Some(id) = self.doc.rule(&path).map(|r| r.id) {
            self.rule_inputs.remove(&id);
        }
        self.doc.set_field(&path, field);
        self.changed(cx);
    }

    fn set_op(&mut self, path: Vec<usize>, op: Op, cx: &mut Context<Self>) {
        if let Some(id) = self.doc.rule(&path).map(|r| r.id) {
            self.rule_inputs.remove(&id);
        }
        self.doc.set_op(&path, op);
        self.changed(cx);
    }

    fn set_value(&mut self, path: Vec<usize>, value: RuleValue, cx: &mut Context<Self>) {
        self.doc.set_value(&path, value);
        self.changed(cx);
    }

    fn add_rule(&mut self, path: Vec<usize>, cx: &mut Context<Self>) {
        self.doc.add_rule(&path);
        self.changed(cx);
    }

    fn add_group(&mut self, path: Vec<usize>, cx: &mut Context<Self>) {
        self.doc.add_group(&path);
        self.changed(cx);
    }

    fn remove(&mut self, path: Vec<usize>, cx: &mut Context<Self>) {
        self.doc.remove(&path);
        self.changed(cx);
    }

    fn apply_template(&mut self, which: usize, cx: &mut Context<Self>) {
        let (name, criteria) = match which {
            1 => ("Recently added", templates::recently_added()),
            2 => ("Never played", templates::never_played()),
            3 => ("Top rated", templates::top_rated()),
            4 => ("Forgotten favourites", templates::forgotten_favourites()),
            _ => return,
        };
        let keep_name = if self.doc.name.trim().is_empty() {
            name.to_owned()
        } else {
            self.doc.name.clone()
        };
        let doc = Doc::from_criteria(keep_name, self.doc.public, &criteria);
        self.mode = Mode::Visual;
        self.json_error = None;
        self.dirty = true;
        self.status = None;
        self.load_doc(doc, cx);
    }

    // ---- JSON tab --------------------------------------------------------

    fn json_changed(&mut self, text: &str, cx: &mut Context<Self>) {
        match Criteria::from_json(text) {
            Ok(criteria) => {
                let issues = criteria.validate();
                self.json_error = issues.first().map(ToString::to_string);
                self.dirty = true;
                self.schedule_preview_of(Ok(criteria), cx);
            }
            Err(error) => {
                self.json_error = Some(error.to_string());
            }
        }
        self.status = None;
        cx.notify();
    }

    /// Switch tab. Going back to the visual tab applies the JSON; invalid JSON blocks it.
    fn set_mode(&mut self, mode: Mode, cx: &mut Context<Self>) {
        if mode == self.mode {
            return;
        }
        match mode {
            Mode::Json => {
                self.mode = Mode::Json;
                self.json_stale = true;
                self.json_error = None;
                cx.notify();
            }
            Mode::Visual => {
                if self.apply_json(cx) {
                    self.mode = Mode::Visual;
                    self.json_error = None;
                    cx.notify();
                }
            }
        }
    }

    /// Read the JSON text into the document. Returns false and shows the error when the
    /// text is not valid rules.
    fn apply_json(&mut self, cx: &mut Context<Self>) -> bool {
        if self.mode != Mode::Json {
            return true;
        }
        let text = self.json_input.read(cx).value().to_string();
        match Criteria::from_json(&text) {
            Ok(criteria) => {
                let name = self.doc.name.clone();
                let public = self.doc.public;
                let doc = Doc::from_criteria(name, public, &criteria);
                let dirty = self.dirty;
                self.load_doc(doc, cx);
                self.dirty = dirty;
                true
            }
            Err(error) => {
                self.json_error = Some(error.to_string());
                cx.notify();
                false
            }
        }
    }

    // ---- preview ---------------------------------------------------------

    fn schedule_preview(&mut self, cx: &mut Context<Self>) {
        if self.mode == Mode::Json {
            return;
        }
        let criteria = if self.doc.has_empty_value() {
            Err(())
        } else {
            Ok(self.doc.to_criteria())
        };
        self.schedule_preview_of(criteria, cx);
    }

    fn schedule_preview_of(&mut self, criteria: Result<Criteria, ()>, cx: &mut Context<Self>) {
        let core = self.services.core.clone();
        self._preview_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PREVIEW_DEBOUNCE).await;
            let result = match criteria {
                Err(()) => Preview::Incomplete,
                Ok(criteria) => {
                    let outcome = cx
                        .background_spawn(
                            async move { core.smart_preview(&criteria, PREVIEW_SONGS) },
                        )
                        .await;
                    match outcome {
                        Ok(preview) => Preview::Ready(preview),
                        Err(error) => {
                            tracing::debug!(%error, "smart preview unavailable");
                            Preview::Unavailable
                        }
                    }
                }
            };
            this.update(cx, |this, cx| {
                this.preview = result;
                cx.notify();
            })
            .ok();
        }));
    }

    // ---- save, export, delete, play --------------------------------------

    /// The document, after applying the JSON tab. `None` when it cannot be used.
    fn checked_doc(&mut self, cx: &mut Context<Self>) -> Option<Doc> {
        if !self.apply_json(cx) {
            return None;
        }
        if self.doc.name.trim().is_empty() {
            self.status = Some(Status {
                text: "Give the playlist a name first.".to_owned(),
                error: true,
                offer_export: false,
            });
            cx.notify();
            return None;
        }
        let issues = self.doc.issues();
        if let Some(first) = issues.first() {
            self.status = Some(Status {
                text: format!("Fix the rules before saving: {first}"),
                error: true,
                offer_export: false,
            });
            cx.notify();
            return None;
        }
        Some(self.doc.clone())
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(doc) = self.checked_doc(cx) else {
            return;
        };
        let criteria = Box::new(doc.to_criteria());
        let name = doc.name.trim().to_owned();
        let command = match &self.id {
            Some(id) => PlaylistCommand::UpdateSmart {
                id: id.clone(),
                name: Some(name),
                comment: None,
                public: Some(doc.public),
                criteria: Some(criteria),
            },
            None => PlaylistCommand::CreateSmart {
                name,
                comment: String::new(),
                public: doc.public,
                criteria,
            },
        };
        self.status = Some(Status {
            text: "Saving…".to_owned(),
            error: false,
            offer_export: false,
        });
        cx.notify();
        let existing = self.id.clone();
        send_command(
            &self.services.core,
            command,
            cx,
            move |this: &mut Self, reply, cx| match reply {
                Ok(reply) => {
                    this.dirty = false;
                    let id = match reply {
                        Reply::Id(id) => Some(id),
                        _ => existing,
                    };
                    this.status = Some(Status {
                        text: "Saved. Navidrome now evaluates these rules for every client."
                            .to_owned(),
                        error: false,
                        offer_export: false,
                    });
                    if let Some(id) = id
                        && this.id.as_deref() != Some(id.as_str())
                    {
                        // A new playlist: reopen it by id so the page shows the saved copy.
                        this.id = Some(id.clone());
                        this.services
                            .nav
                            .update(cx, |nav, cx| nav.open(Route::Editor, Some(id), cx));
                        this.status = Some(Status {
                            text: "Saved. Navidrome now evaluates these rules for every client."
                                .to_owned(),
                            error: false,
                            offer_export: false,
                        });
                    }
                    cx.notify();
                }
                Err(CoreError::Unavailable(message)) => {
                    this.status = Some(Status {
                        text: format!(
                            "This server did not accept the playlist ({message}). You can export the rules as an .nsp file and put it in Navidrome's playlist folder."
                        ),
                        error: true,
                        offer_export: true,
                    });
                    cx.notify();
                }
                Err(error) => {
                    this.status = Some(Status {
                        text: format!("Could not save: {error}"),
                        error: true,
                        offer_export: false,
                    });
                    cx.notify();
                }
            },
        );
    }

    fn export(&mut self, cx: &mut Context<Self>) {
        let Some(doc) = self.checked_doc(cx) else {
            return;
        };
        let directory = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map_or_else(|| PathBuf::from("."), PathBuf::from);
        let suggested = format!("{}.nsp", file_stem(&doc.name));
        let picked = cx.prompt_for_new_path(&directory, Some(&suggested));
        let core = self.services.core.clone();
        cx.spawn(async move |this, cx| {
            let chosen = match picked.await {
                Ok(Ok(Some(path))) => path,
                Ok(Ok(None)) => return,
                Ok(Err(error)) => {
                    this.update(cx, |this, cx| {
                        this.status = Some(Status {
                            text: format!("Could not open the save dialog: {error}"),
                            error: true,
                            offer_export: false,
                        });
                        cx.notify();
                    })
                    .ok();
                    return;
                }
                Err(_) => return,
            };
            let reply = core.send(PlaylistCommand::ExportNsp {
                criteria: Box::new(doc.to_criteria()),
                name: Some(doc.name.trim().to_owned()),
                path: chosen,
            });
            let result = reply.await;
            this.update(cx, |this, cx| {
                this.status = Some(match result {
                    Ok(Reply::Path(path)) => Status {
                        text: format!("Exported to {}.", path.display()),
                        error: false,
                        offer_export: false,
                    },
                    Ok(_) => Status {
                        text: "Exported.".to_owned(),
                        error: false,
                        offer_export: false,
                    },
                    Err(error) => Status {
                        text: format!("Could not export: {error}"),
                        error: true,
                        offer_export: false,
                    },
                });
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn delete(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.id.clone() else { return };
        let services = self.services.clone();
        let name = self.doc.name.clone();
        self.services.overlay.update(cx, |overlay, cx| {
            overlay.confirm(
                "Delete smart playlist",
                format!("Delete {name}? This cannot be undone."),
                "Delete",
                move |cx| {
                    services.core.dispatch(PlaylistCommand::Delete { id });
                    services.nav.update(cx, |nav, cx| nav.go(Route::Home, cx));
                },
                cx,
            );
        });
    }

    fn play(&mut self, cx: &mut Context<Self>) {
        if !self.apply_json(cx) || self.doc.has_empty_value() {
            return;
        }
        let name = self.doc.name.trim();
        play_source(
            &self.services,
            QueueSource::SmartCriteria {
                criteria: Box::new(self.doc.to_criteria()),
                name: (!name.is_empty()).then(|| name.to_owned()),
            },
            0,
            cx,
        );
    }

    fn play_preview(&mut self, index: usize) {
        let Preview::Ready(preview) = &self.preview else {
            return;
        };
        let ids = preview.songs.iter().map(|s| s.id.clone()).collect();
        let name = self.doc.name.trim();
        start_source(
            &self.services,
            QueueSource::Songs {
                ids,
                name: (!name.is_empty()).then(|| name.to_owned()),
            },
            index,
        );
    }

    // ---- inputs ----------------------------------------------------------

    /// Fill the text fields from the document, and make the fields rule rows need.
    fn sync_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.stale {
            self.stale = false;
            let name = self.doc.name.clone();
            let limit = match &self.doc.limit {
                Limit::Count(t) | Limit::Percent(t) => t.clone(),
                Limit::None => String::new(),
            };
            self.name_input
                .update(cx, |input, cx| input.set_value(name, window, cx));
            self.limit_input
                .update(cx, |input, cx| input.set_value(limit, window, cx));
        }
        if self.json_stale {
            self.json_stale = false;
            let text = self.doc.to_criteria().to_json_pretty();
            self.json_input
                .update(cx, |input, cx| input.set_value(text, window, cx));
        }
        if self.mode == Mode::Visual {
            let mut wanted = Vec::new();
            collect_text_rules(&self.doc.root, &mut wanted);
            for (id, first, second) in wanted {
                if !self.rule_inputs.contains_key(&id) {
                    let inputs = self.make_rule_inputs(id, &first, &second, window, cx);
                    self.rule_inputs.insert(id, inputs);
                }
            }
        }
    }

    fn make_rule_inputs(
        &self,
        id: NodeId,
        first: &str,
        second: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> RuleInputs {
        let placeholder = self
            .doc
            .path_of(id)
            .and_then(|p| self.doc.rule(&p))
            .map_or("", |r| placeholder_for(r.shape()));
        let first_input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let second_input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        first_input.update(cx, |input, cx| {
            input.set_value(first.to_owned(), window, cx)
        });
        second_input.update(cx, |input, cx| {
            input.set_value(second.to_owned(), window, cx)
        });
        let mut subscriptions = Vec::new();
        for (input, which) in [(&first_input, 0u8), (&second_input, 1u8)] {
            subscriptions.push(cx.subscribe_in(
                input,
                window,
                move |this, input, event: &InputEvent, _, cx| {
                    if !matches!(event, InputEvent::Change) {
                        return;
                    }
                    let text = input.read(cx).value().to_string();
                    let Some(path) = this.doc.path_of(id) else {
                        return;
                    };
                    let Some(rule) = this.doc.rule(&path) else {
                        return;
                    };
                    let next = match (&rule.value, which) {
                        (RuleValue::Text(t), 0) if *t != text => Some(RuleValue::Text(text)),
                        (RuleValue::Number(t), 0) if *t != text => Some(RuleValue::Number(text)),
                        (RuleValue::Date(t), 0) if *t != text => Some(RuleValue::Date(text)),
                        (RuleValue::Days(t), 0) if *t != text => Some(RuleValue::Days(text)),
                        (RuleValue::Range(a, b), 0) if *a != text => {
                            Some(RuleValue::Range(text, b.clone()))
                        }
                        (RuleValue::Range(a, b), 1) if *b != text => {
                            Some(RuleValue::Range(a.clone(), text))
                        }
                        _ => None,
                    };
                    if let Some(next) = next {
                        this.set_value(path, next, cx);
                    }
                },
            ));
        }
        RuleInputs {
            first: first_input,
            second: second_input,
            _subscriptions: subscriptions,
        }
    }
}

/// Rules that need text fields: `(id, first text, second text)`.
fn collect_text_rules(group: &Group, out: &mut Vec<(NodeId, String, String)>) {
    for child in &group.children {
        match child {
            Node::Rule(rule) => match &rule.value {
                RuleValue::Text(a)
                | RuleValue::Number(a)
                | RuleValue::Date(a)
                | RuleValue::Days(a) => out.push((rule.id, a.clone(), String::new())),
                RuleValue::Range(a, b) => out.push((rule.id, a.clone(), b.clone())),
                _ => {}
            },
            Node::Group(g) => collect_text_rules(g, out),
            Node::Raw { .. } => {}
        }
    }
}

fn placeholder_for(shape: Shape) -> &'static str {
    match shape {
        Shape::Date | Shape::DateRange => "YYYY-MM-DD",
        Shape::Days => "30",
        Shape::Number | Shape::NumberRange => "0",
        _ => "Value",
    }
}

/// A file name stem from a playlist name: no path separators or reserved characters.
fn file_stem(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "playlist".to_owned()
    } else {
        cleaned
    }
}

impl EditorView {
    fn rule_row(&self, path: Vec<usize>, rule: &Rule, cx: &mut Context<Self>) -> AnyElement {
        let t = cx.tokens();
        let this = cx.entity();
        let options = field_options();
        let value_type = rule.value_type();

        // Field picker: an unknown tag comes first so it can be shown.
        let mut field_choices: Vec<Field> = Vec::new();
        let mut field_labels: Vec<String> = Vec::new();
        let custom = matches!(&rule.field, Field::Tag(_)) && rule.field.resolve().is_none();
        if custom {
            field_choices.push(rule.field.clone());
            field_labels.push(field_label(&rule.field));
        }
        let offset = field_choices.len();
        for field in &options.fields {
            field_choices.push(Field::Known(*field));
            field_labels.push(field.label().to_owned());
        }
        let selected_field = field_choices
            .iter()
            .position(|f| {
                f.resolve() == rule.field.resolve()
                    && f.name().eq_ignore_ascii_case(rule.field.name())
            })
            .or_else(|| field_choices.iter().position(|f| *f == rule.field))
            .unwrap_or(0);
        let mut field_select = SelectField::new(
            ("rule-field", rule.id as usize),
            field_labels,
            selected_field,
        )
        .fill()
        .compact()
        .menu_height(320.0)
        .width(220.0);
        for (index, heading) in &options.headings {
            field_select = field_select.heading_before(index + offset, *heading);
        }
        let field_select = field_select.on_change({
            let this = this.clone();
            let path = path.clone();
            move |index, _, cx| {
                if let Some(field) = field_choices.get(index).cloned() {
                    let path = path.clone();
                    this.update(cx, |this, cx| this.set_field(path, field, cx));
                }
            }
        });

        // Operators for the field's type.
        let known_ops = operators_for(value_type);
        let mut ops: Vec<Op> = known_ops.to_vec();
        if !ops.contains(&rule.op) {
            ops.insert(0, rule.op.clone());
        }
        let selected_op = ops.iter().position(|o| *o == rule.op).unwrap_or(0);
        let op_select = SelectField::new(
            ("rule-op", rule.id as usize),
            ops.iter()
                .map(|o| op_label(o, value_type))
                .collect::<Vec<_>>(),
            selected_op,
        )
        .fill()
        .compact()
        .width(190.0)
        .on_change({
            let this = this.clone();
            let path = path.clone();
            move |index, _, cx| {
                if let Some(op) = ops.get(index).cloned() {
                    let path = path.clone();
                    this.update(cx, |this, cx| this.set_op(path, op, cx));
                }
            }
        });

        let value = self.value_input(&path, rule, cx);
        let remove = IconButton::new(("rule-remove", rule.id as usize), "close", "Remove rule")
            .dimensions(32.0, 32.0)
            .icon_size(16.0)
            .on_click({
                let this = this.clone();
                move |_, cx| {
                    let path = path.clone();
                    this.update(cx, |this, cx| this.remove(path, cx))
                }
            });
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .my(px(6.0))
            .text_color(t.ink)
            .child(div().w(relative(0.28)).min_w(px(110.0)).child(field_select))
            .child(div().w(relative(0.26)).min_w(px(110.0)).child(op_select))
            .child(div().flex_1().min_w(px(100.0)).child(value))
            .child(remove)
            .into_any_element()
    }

    fn value_input(&self, path: &[usize], rule: &Rule, cx: &mut Context<Self>) -> AnyElement {
        let t = cx.tokens();
        let this = cx.entity();
        let inputs = self.rule_inputs.get(&rule.id);
        let hint = |text: &'static str| {
            div()
                .text_size(px(font_size::CAPTION))
                .text_color(t.muted)
                .child(text)
                .into_any_element()
        };
        match (&rule.value, inputs) {
            (RuleValue::Flag, _) => hint("No value needed"),
            (RuleValue::Raw(value), _) => div()
                .truncate()
                .text_size(px(font_size::SMALL))
                .font_family(FONT_MONO)
                .text_color(t.muted)
                .child(format!("{value} (edit in the JSON tab)"))
                .into_any_element(),
            (
                RuleValue::Text(_) | RuleValue::Number(_) | RuleValue::Date(_) | RuleValue::Days(_),
                Some(inputs),
            ) => Input::new(&inputs.first).into_any_element(),
            (RuleValue::Range(..), Some(inputs)) => div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(div().flex_1().min_w_0().child(Input::new(&inputs.first)))
                .child(hint("to"))
                .child(div().flex_1().min_w_0().child(Input::new(&inputs.second)))
                .into_any_element(),
            (
                RuleValue::Text(_)
                | RuleValue::Number(_)
                | RuleValue::Date(_)
                | RuleValue::Days(_)
                | RuleValue::Range(..),
                None,
            ) => div().into_any_element(),
            (RuleValue::Bool(on), _) => SelectField::new(
                ("rule-bool", rule.id as usize),
                ["Yes", "No"],
                usize::from(!*on),
            )
            .fill()
            .compact()
            .width(90.0)
            .on_change({
                let path = path.to_vec();
                move |index, _, cx| {
                    let path = path.clone();
                    this.update(cx, |this, cx| {
                        this.set_value(path, RuleValue::Bool(index == 0), cx)
                    });
                }
            })
            .into_any_element(),
            (RuleValue::Rating(stars), _) => {
                StarRating::new(("rule-stars", rule.id as usize), *stars)
                    .on_rate({
                        let path = path.to_vec();
                        let current = *stars;
                        move |stars, _, cx| {
                            // Clicking the lit last star clears the rating.
                            let stars = if stars == current { 0 } else { stars };
                            let path = path.clone();
                            this.update(cx, |this, cx| {
                                this.set_value(path, RuleValue::Rating(stars), cx)
                            });
                        }
                    })
                    .into_any_element()
            }
            (RuleValue::Playlist(selected), _) => {
                let own = self.id.as_deref();
                let choices: Vec<&PlaylistRow> = self
                    .playlists
                    .iter()
                    .filter(|p| Some(p.id.as_str()) != own)
                    .collect();
                let labels: Vec<String> = std::iter::once("Choose a playlist".to_owned())
                    .chain(choices.iter().map(|p| p.name.clone()))
                    .collect();
                let current = choices
                    .iter()
                    .position(|p| p.id == *selected)
                    .map_or(0, |i| i + 1);
                let ids: Vec<String> = choices.iter().map(|p| p.id.clone()).collect();
                SelectField::new(("rule-playlist", rule.id as usize), labels, current)
                    .fill()
                    .compact()
                    .width(200.0)
                    .menu_height(260.0)
                    .on_change({
                        let path = path.to_vec();
                        move |index, _, cx| {
                            let id = index
                                .checked_sub(1)
                                .and_then(|i| ids.get(i))
                                .cloned()
                                .unwrap_or_default();
                            let path = path.clone();
                            this.update(cx, |this, cx| {
                                this.set_value(path, RuleValue::Playlist(id), cx)
                            });
                        }
                    })
                    .into_any_element()
            }
        }
    }

    fn group_view(&self, path: Vec<usize>, group: &Group, cx: &mut Context<Self>) -> AnyElement {
        let t = cx.tokens();
        let this = cx.entity();
        let nested = !path.is_empty();
        let rows: Vec<AnyElement> = group
            .children
            .iter()
            .enumerate()
            .map(|(index, child)| {
                let mut child_path = path.clone();
                child_path.push(index);
                match child {
                    Node::Rule(rule) => self.rule_row(child_path, rule, cx),
                    Node::Group(inner) => self.group_view(child_path, inner, cx),
                    Node::Raw { id, value } => {
                        let this = this.clone();
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .my(px(6.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(font_size::SMALL))
                                    .font_family(FONT_MONO)
                                    .text_color(t.muted)
                                    .child(format!("Not editable here: {value}")),
                            )
                            .child(
                                IconButton::new(("raw-remove", *id as usize), "close", "Remove")
                                    .dimensions(32.0, 32.0)
                                    .icon_size(16.0)
                                    .on_click(move |_, cx| {
                                        let path = child_path.clone();
                                        this.update(cx, |this, cx| this.remove(path, cx))
                                    }),
                            )
                            .into_any_element()
                    }
                }
            })
            .collect();

        let kind_select = SelectField::new(
            ("group-kind", group.id as usize),
            ["Match all rules", "Match any rule"],
            usize::from(group.kind == GroupKind::Any),
        )
        .compact()
        .width(170.0)
        .on_change({
            let this = this.clone();
            let path = path.clone();
            move |index, _, cx| {
                let kind = if index == 0 {
                    GroupKind::All
                } else {
                    GroupKind::Any
                };
                let path = path.clone();
                this.update(cx, |this, cx| {
                    this.doc.set_group_kind(&path, kind);
                    this.changed(cx);
                });
            }
        });

        let id = group.id as usize;
        div()
            .flex()
            .flex_col()
            .when(nested, |el| {
                el.mt(px(10.0))
                    .pl(px(14.0))
                    .border_l_2()
                    .border_color(t.line)
            })
            .when(!nested, |el| {
                el.pt(px(15.0))
                    .mt(px(10.0))
                    .border_t_1()
                    .border_color(t.line)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_size(px(if nested { font_size::BODY } else { 15.0 }))
                            .font_weight(weight::SEMIBOLD)
                            .text_color(t.ink)
                            .child(group.kind.heading(nested)),
                    )
                    .child(kind_select)
                    .when(nested, |el| {
                        el.child(
                            IconButton::new(("group-remove", id), "close", "Remove group")
                                .dimensions(32.0, 32.0)
                                .icon_size(16.0)
                                .on_click({
                                    let this = this.clone();
                                    let path = path.clone();
                                    move |_, cx| {
                                        let path = path.clone();
                                        this.update(cx, |this, cx| this.remove(path, cx))
                                    }
                                }),
                        )
                    }),
            )
            .children(rows)
            .child(
                div()
                    .flex()
                    .gap(px(8.0))
                    .mt(px(4.0))
                    .child(
                        ActionButton::new(("add-rule", id), "Add rule")
                            .icon("plus")
                            .on_click({
                                let this = this.clone();
                                let path = path.clone();
                                move |_, cx| {
                                    let path = path.clone();
                                    this.update(cx, |this, cx| this.add_rule(path, cx))
                                }
                            }),
                    )
                    .child(
                        ActionButton::new(("add-group", id), "Add rule group")
                            .subtle()
                            .icon("plus")
                            .on_click(move |_, cx| {
                                let path = path.clone();
                                this.update(cx, |this, cx| this.add_group(path, cx))
                            }),
                    ),
            )
            .into_any_element()
    }

    fn fields_row(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = cx.tokens();
        let this = cx.entity();

        // Sort: Default, Random, then every field grouped like the rule picker.
        let options = field_options();
        let mut sort_labels = vec!["Default".to_owned(), "Random".to_owned()];
        let mut sort_names: Vec<Option<String>> = vec![None, None];
        let sortable: Vec<KnownField> = sort_fields().collect();
        let mut heading_at = Vec::new();
        for group in ndp_smart::PickerGroup::ALL {
            let first = sort_labels.len();
            for field in options.fields.iter().filter(|f| f.group() == group) {
                if sortable.contains(field) {
                    sort_labels.push(field.label().to_owned());
                    sort_names.push(Some(field.name().to_owned()));
                }
            }
            if sort_labels.len() > first {
                heading_at.push((first, group.label()));
            }
        }
        let selected = match &self.doc.sort {
            SortChoice::Default => 0,
            SortChoice::Random => 1,
            SortChoice::Field(name) => sort_names
                .iter()
                .position(|n| n.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(name)))
                .unwrap_or_else(|| {
                    sort_labels.push(sort_label(&self.doc.sort));
                    sort_names.push(Some(name.clone()));
                    sort_labels.len() - 1
                }),
            SortChoice::Custom(..) => {
                sort_labels.push(sort_label(&self.doc.sort));
                sort_names.push(None);
                sort_labels.len() - 1
            }
        };
        let custom_at = matches!(self.doc.sort, SortChoice::Custom(..)).then_some(selected);
        let mut sort = SelectField::new("editor-sort", sort_labels, selected)
            .label("Sort by")
            .fill()
            .menu_height(320.0)
            .width(190.0);
        for (index, heading) in heading_at {
            sort = sort.heading_before(index, heading);
        }
        let sort = sort.on_change({
            let this = this.clone();
            move |index, _, cx| {
                if Some(index) == custom_at {
                    return;
                }
                let choice = match (index, sort_names.get(index).cloned().flatten()) {
                    (0, _) => SortChoice::Default,
                    (1, _) => SortChoice::Random,
                    (_, Some(name)) => SortChoice::Field(name),
                    _ => return,
                };
                this.update(cx, |this, cx| {
                    this.doc.sort = choice;
                    this.changed(cx);
                });
            }
        });

        let order = matches!(self.doc.sort, SortChoice::Field(_)).then(|| {
            SelectField::new(
                "editor-order",
                ["Low to high", "High to low"],
                usize::from(self.doc.descending),
            )
            .label("Order")
            .fill()
            .width(120.0)
            .on_change({
                let this = this.clone();
                move |index, _, cx| {
                    this.update(cx, |this, cx| {
                        this.doc.descending = index == 1;
                        this.changed(cx);
                    })
                }
            })
        });

        let limit_mode = match self.doc.limit {
            Limit::None => 0,
            Limit::Count(_) => 1,
            Limit::Percent(_) => 2,
        };
        let limit = SelectField::new(
            "editor-limit",
            ["No limit", "Songs", "Percent of matches"],
            limit_mode,
        )
        .label("Song limit")
        .fill()
        .width(150.0)
        .on_change({
            let this = this.clone();
            move |index, _, cx| {
                this.update(cx, |this, cx| {
                    let text = match &this.doc.limit {
                        Limit::Count(t) | Limit::Percent(t) => t.clone(),
                        Limit::None => String::new(),
                    };
                    this.doc.limit = match index {
                        1 => Limit::Count(text),
                        2 => Limit::Percent(text),
                        _ => Limit::None,
                    };
                    this.changed(cx);
                })
            }
        });

        let visibility = SelectField::new(
            "editor-visibility",
            ["Private", "Public"],
            usize::from(self.doc.public),
        )
        .label("Visibility")
        .fill()
        .width(120.0)
        .on_change({
            let this = this.clone();
            move |index, _, cx| {
                this.update(cx, |this, cx| {
                    this.doc.public = index == 1;
                    this.dirty = true;
                    this.status = None;
                    cx.notify();
                })
            }
        });

        let cell = |element: AnyElement| div().flex_1().min_w(px(120.0)).child(element);
        div()
            .flex()
            .flex_wrap()
            .items_end()
            .gap(px(8.0))
            .mt(px(17.0))
            .child(cell(sort.into_any_element()))
            .children(order.map(|o| cell(o.into_any_element())))
            .child(cell(limit.into_any_element()))
            .children((limit_mode != 0).then(|| {
                cell(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .child(
                            div()
                                .text_size(px(font_size::CAPTION))
                                .text_color(t.muted)
                                .child(if limit_mode == 1 { "Songs" } else { "Percent" }),
                        )
                        .child(Input::new(&self.limit_input))
                        .into_any_element(),
                )
            }))
            .child(cell(visibility.into_any_element()))
            .into_any_element()
    }

    fn preview_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = cx.tokens();
        let this = cx.entity();
        let body: AnyElement = match &self.preview {
            Preview::Idle => div().into_any_element(),
            Preview::Incomplete => EmptyNote::new("Finish the rules to see matching songs.")
                .into_any_element(),
            Preview::Unavailable => div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(font_size::BODY))
                        .font_weight(weight::SEMIBOLD)
                        .text_color(t.ink)
                        .child("Preview unavailable"),
                )
                .child(
                    div()
                        .text_size(px(font_size::CAPTION))
                        .text_color(t.muted)
                        .child(
                            "These rules use something that cannot be checked here. Navidrome will still evaluate them once saved.",
                        ),
                )
                .into_any_element(),
            Preview::Ready(preview) => {
                let count = fmt::count(preview.count, "song matches", "songs match");
                let count = if preview.count == 1 {
                    "1 song matches".to_owned()
                } else {
                    count
                };
                let rows: Vec<AnyElement> = preview
                    .songs
                    .iter()
                    .enumerate()
                    .map(|(index, song)| {
                        let cover = cover_path(cx, song.cover_id.as_deref(), SIZE_THUMB);
                        let mut thumb = Cover::new(
                            song.album_id.clone().unwrap_or_else(|| song.id.clone()),
                        )
                        .size(27.0)
                        .radius(radius::XS);
                        if let Some(path) = cover {
                            thumb = thumb.path(path);
                        }
                        let this = this.clone();
                        div()
                            .id(("preview-row", index))
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .min_h(px(42.0))
                            .px(px(4.0))
                            .border_t_1()
                            .border_color(t.line)
                            .cursor_pointer()
                            .hover(move |s| s.bg(t.raised))
                            .on_click(move |_, _, cx| {
                                this.update(cx, |this, _| this.play_preview(index))
                            })
                            .child(thumb)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(font_size::BODY))
                                            .text_color(t.ink)
                                            .child(song.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(font_size::SMALL))
                                            .text_color(t.muted)
                                            .child(song.artist.clone().unwrap_or_default()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(font_size::SMALL))
                                    .font_family(FONT_MONO)
                                    .text_color(t.muted)
                                    .child(
                                        song.duration_ms
                                            .map(fmt::clock_ms)
                                            .unwrap_or_default(),
                                    ),
                            )
                            .into_any_element()
                    })
                    .collect();
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(font_size::BODY))
                            .font_weight(weight::SEMIBOLD)
                            .text_color(t.ink)
                            .child(count),
                    )
                    .child(if preview.count == 0 {
                        div()
                            .mt(px(8.0))
                            .child(EmptyNote::new("Change a rule to find matching songs."))
                            .into_any_element()
                    } else {
                        div()
                            .id("preview-list")
                            .mt(px(8.0))
                            .flex()
                            .flex_col()
                            .max_h(px(560.0))
                            .overflow_y_scroll()
                            .children(rows)
                            .into_any_element()
                    })
                    .into_any_element()
            }
        };
        Panel::new()
            .title("Live preview")
            .child(
                div()
                    .mb(px(12.0))
                    .text_size(px(font_size::CAPTION))
                    .text_color(t.muted)
                    .child("Matches from the local library"),
            )
            .child(body)
            .into_any_element()
    }

    fn warnings(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let t = cx.tokens();
        let mut lines: Vec<(String, bool)> = Vec::new();
        if self.mode == Mode::Json {
            if let Some(error) = &self.json_error {
                lines.push((error.clone(), true));
            }
        } else {
            for issue in self.doc.issues() {
                lines.push((issue, false));
            }
            for target in self.doc.playlist_targets() {
                if let Some(playlist) = self.playlists.iter().find(|p| p.id == target)
                    && !playlist.public
                {
                    lines.push((
                        format!(
                            "{} is private. Other users will not see songs from it in this playlist.",
                            playlist.name
                        ),
                        false,
                    ));
                }
            }
        }
        lines
            .into_iter()
            .map(|(text, error)| {
                div()
                    .text_size(px(font_size::CAPTION))
                    .text_color(if error { t.danger } else { t.muted })
                    .child(text)
                    .into_any_element()
            })
            .collect()
    }
}

impl Render for EditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_inputs(window, cx);
        let t = cx.tokens();
        let this = cx.entity();
        let wide = f32::from(window.viewport_size().width) >= 1180.0;

        if self.loading {
            return div().size_full().into_any_element();
        }

        let title = if self.id.is_some() {
            "Edit smart playlist"
        } else {
            "Smart playlist"
        };
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .min_h(px(42.0))
            .mb(px(15.0))
            .child(
                div()
                    .truncate()
                    .text_size(px(font_size::H1))
                    .font_weight(weight::SEMIBOLD)
                    .text_color(t.ink)
                    .child(title),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        ActionButton::new("editor-play", "Play")
                            .icon("play")
                            .on_click({
                                let this = this.clone();
                                move |_, cx| this.update(cx, |this, cx| this.play(cx))
                            }),
                    )
                    .child(
                        ActionButton::new("editor-export", "Export .nsp file…")
                            .subtle()
                            .on_click({
                                let this = this.clone();
                                move |_, cx| this.update(cx, |this, cx| this.export(cx))
                            }),
                    )
                    .children(self.id.is_some().then(|| {
                        ActionButton::new("editor-delete", "Delete")
                            .subtle()
                            .icon("trash")
                            .on_click({
                                let this = this.clone();
                                move |_, cx| this.update(cx, |this, cx| this.delete(cx))
                            })
                    }))
                    .child(
                        ActionButton::new("editor-save", "Save playlist")
                            .primary()
                            .icon("check")
                            .on_click({
                                let this = this.clone();
                                move |_, cx| this.update(cx, |this, cx| this.save(cx))
                            }),
                    ),
            );

        let template_labels = [
            "Start from a template",
            "Recently added",
            "Never played",
            "Top rated",
            "Forgotten favourites",
        ];
        let tabs = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .mt(px(14.0))
            .child(
                Tabs::new(
                    "editor-tabs",
                    ["Rules", "JSON"],
                    usize::from(self.mode == Mode::Json),
                )
                .on_select({
                    let this = this.clone();
                    move |index, _, cx| {
                        this.update(cx, |this, cx| {
                            this.set_mode(if index == 0 { Mode::Visual } else { Mode::Json }, cx)
                        })
                    }
                }),
            )
            .child(
                SelectField::new("editor-templates", template_labels, 0)
                    .compact()
                    .width(190.0)
                    .on_change({
                        let this = this.clone();
                        move |index, _, cx| {
                            this.update(cx, |this, cx| this.apply_template(index, cx))
                        }
                    }),
            );

        let rules: AnyElement = match self.mode {
            Mode::Visual => div()
                .child(self.group_view(Vec::new(), &self.doc.root, cx))
                .child(self.fields_row(cx))
                .into_any_element(),
            Mode::Json => div()
                .mt(px(12.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(FONT_MONO)
                        .child(Textarea::new(&self.json_input).h(px(360.0))),
                )
                .child(
                    div()
                        .text_size(px(font_size::CAPTION))
                        .text_color(t.muted)
                        .child(
                            "These are Navidrome's own rules. Switch back to Rules to edit them with the form.",
                        ),
                )
                .into_any_element(),
        };

        let status = self.status.as_ref().map(|status| {
            let offer = status.offer_export;
            div()
                .mt(px(12.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(font_size::CAPTION))
                        .text_color(if status.error { t.danger } else { t.muted })
                        .child(status.text.clone()),
                )
                .children(offer.then(|| {
                    div().flex().child(
                        ActionButton::new("editor-export-offer", "Export .nsp file…")
                            .icon("arrow")
                            .on_click({
                                let this = this.clone();
                                move |_, cx| this.update(cx, |this, cx| this.export(cx))
                            }),
                    )
                }))
        });

        let editor = Panel::new()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(5.0))
                    .child(
                        div()
                            .text_size(px(font_size::CAPTION))
                            .text_color(t.muted)
                            .child("Playlist name"),
                    )
                    .child(Input::new(&self.name_input)),
            )
            .child(tabs)
            .child(rules)
            .children(
                self.warnings(cx)
                    .into_iter()
                    .map(|w| div().mt(px(8.0)).child(w)),
            )
            .children(status)
            .child(
                div()
                    .mt(px(12.0))
                    .text_size(px(font_size::CAPTION))
                    .text_color(t.muted)
                    .child("Navidrome evaluates saved rules for every client."),
            );

        let preview = self.preview_panel(cx);
        div()
            .id("editor-page")
            .size_full()
            .overflow_y_scroll()
            .child(super::page_column().child(header).child(if wide {
                div()
                    .flex()
                    .items_start()
                    .gap(px(15.0))
                    .child(div().flex_1().min_w_0().flex_grow(1.0).child(editor))
                    .child(div().w(relative(0.36)).min_w(px(320.0)).child(preview))
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(15.0))
                    .child(editor)
                    .child(preview)
                    .into_any_element()
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_names_are_safe() {
        assert_eq!(file_stem("Unplayed 70s jazz"), "Unplayed 70s jazz");
        assert_eq!(file_stem("a/b\\c:d"), "a-b-c-d");
        assert_eq!(file_stem("   "), "playlist");
    }

    #[test]
    fn only_value_rules_get_text_fields() {
        let mut doc = Doc::blank();
        doc.add_rule(&[]);
        doc.set_field(&[1], Field::Known(KnownField::Loved));
        doc.set_value(&[0], RuleValue::Text("Jazz".into()));
        let mut found = Vec::new();
        collect_text_rules(&doc.root, &mut found);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1, "Jazz");
    }
}
