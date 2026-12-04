//! The smart playlist editor's document: a rule tree that edits like a form.
//!
//! This module has no GPUI. [`Doc`] holds what the visual editor shows (a name, a tree of
//! rule groups, sort, limit and visibility) and converts to and from
//! [`ndp_smart::Criteria`]. Anything the editor does not understand (an unknown
//! operator, a rule with two fields, a sort on several keys) is kept verbatim, so opening
//! and saving a playlist never loses rules written elsewhere.

use ndp_smart::{Criteria, Expr, Field, KnownField, Op, Order, ValueType, operators_for};
use serde_json::{Map, Number, Value};

/// Identifies a node for the lifetime of a [`Doc`], so the view can keep input widgets
/// apart even when siblings move.
pub type NodeId = u64;

/// Whether a group needs every child to match or just one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupKind {
    /// `all`
    All,
    /// `any`
    Any,
}

impl GroupKind {
    /// The heading shown above the group's rules.
    pub fn heading(self, nested: bool) -> &'static str {
        match (self, nested) {
            (Self::All, false) => "Match all rules",
            (Self::Any, false) => "Match any rule",
            (Self::All, true) => "Match all rules in this group",
            (Self::Any, true) => "Match any rule in this group",
        }
    }
}

/// How a rule's value is entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// No value (`isMissing`, `isPresent`).
    Flag,
    /// Free text.
    Text,
    /// A number.
    Number,
    /// A date, `YYYY-MM-DD`.
    Date,
    /// A number of days.
    Days,
    /// Two numbers.
    NumberRange,
    /// Two dates.
    DateRange,
    /// Yes or no.
    Bool,
    /// Zero to five stars.
    Rating,
    /// A playlist.
    Playlist,
    /// An operator the editor does not know: the value is kept as it is.
    Opaque,
}

impl Shape {
    /// The shape of the value for `op` on a field of `value_type`.
    pub fn of(value_type: ValueType, op: &Op) -> Self {
        match op {
            Op::Unknown(_) => Self::Opaque,
            Op::IsMissing | Op::IsPresent => Self::Flag,
            Op::InTheLast | Op::NotInTheLast => Self::Days,
            Op::InPlaylist | Op::NotInPlaylist => Self::Playlist,
            Op::InTheRange => match value_type {
                ValueType::Date => Self::DateRange,
                _ => Self::NumberRange,
            },
            _ => match value_type {
                ValueType::Text => Self::Text,
                ValueType::Number => Self::Number,
                ValueType::Date => Self::Date,
                ValueType::Boolean => Self::Bool,
                ValueType::Rating => Self::Rating,
                ValueType::Playlist => Self::Playlist,
            },
        }
    }
}

/// What the user typed or picked for a rule, before it becomes JSON.
#[derive(Clone, Debug, PartialEq)]
pub enum RuleValue {
    /// No value.
    Flag,
    /// Text.
    Text(String),
    /// A number as typed.
    Number(String),
    /// A date as typed.
    Date(String),
    /// A number of days as typed.
    Days(String),
    /// Two numbers or dates as typed.
    Range(String, String),
    /// Yes or no.
    Bool(bool),
    /// Stars, 0 to 5.
    Rating(u8),
    /// A playlist id (empty when none is chosen).
    Playlist(String),
    /// A value of an unexpected shape, kept exactly.
    Raw(Value),
}

fn number_text(value: &Value) -> Option<String> {
    match value {
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) => Some(s.clone()),
        _ => None,
    }
}

fn plain_text(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn truthy(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => n.as_i64().map(|n| n != 0),
        Value::String(s) if s.eq_ignore_ascii_case("true") => Some(true),
        Value::String(s) if s.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    }
}

fn number_json(text: &str) -> Value {
    let text = text.trim();
    if let Ok(n) = text.parse::<i64>() {
        return Value::from(n);
    }
    match text.parse::<f64>().ok().and_then(Number::from_f64) {
        Some(n) => Value::Number(n),
        // Not a number: keep what was typed, and `validate` says what is wrong.
        None => Value::String(text.to_owned()),
    }
}

impl RuleValue {
    /// An empty value of `shape`.
    pub fn empty(shape: Shape) -> Self {
        match shape {
            Shape::Flag => Self::Flag,
            Shape::Text => Self::Text(String::new()),
            Shape::Number => Self::Number(String::new()),
            Shape::Date => Self::Date(String::new()),
            Shape::Days => Self::Days(String::new()),
            Shape::NumberRange | Shape::DateRange => Self::Range(String::new(), String::new()),
            Shape::Bool => Self::Bool(true),
            Shape::Rating => Self::Rating(0),
            Shape::Playlist => Self::Playlist(String::new()),
            Shape::Opaque => Self::Raw(Value::Null),
        }
    }

    /// Reads a rule's JSON value as `shape`. A value of the wrong kind is kept as
    /// [`RuleValue::Raw`].
    pub fn from_json(shape: Shape, value: &Value) -> Self {
        let parsed = match shape {
            Shape::Opaque => None,
            Shape::Flag => Some(Self::Flag),
            Shape::Text => plain_text(value).map(Self::Text),
            Shape::Number => number_text(value).map(Self::Number),
            Shape::Date => plain_text(value).map(Self::Date),
            Shape::Days => number_text(value).map(Self::Days),
            Shape::NumberRange | Shape::DateRange => match value {
                Value::Array(items) if items.len() == 2 => {
                    let read = |v: &Value| {
                        if shape == Shape::DateRange {
                            plain_text(v)
                        } else {
                            number_text(v)
                        }
                    };
                    read(&items[0])
                        .zip(read(&items[1]))
                        .map(|(a, b)| Self::Range(a, b))
                }
                _ => None,
            },
            Shape::Bool => truthy(value).map(Self::Bool),
            Shape::Rating => match value {
                Value::Number(n) => n.as_u64().map(|n| Self::Rating(n.min(5) as u8)),
                Value::String(s) => s.trim().parse::<u8>().ok().map(|n| Self::Rating(n.min(5))),
                _ => None,
            },
            Shape::Playlist => match value {
                Value::String(s) => Some(Self::Playlist(s.clone())),
                Value::Object(map) => match map.get("id") {
                    Some(Value::String(id)) => Some(Self::Playlist(id.clone())),
                    _ => None,
                },
                _ => None,
            },
        };
        parsed.unwrap_or_else(|| Self::Raw(value.clone()))
    }

    /// The JSON written for this value.
    pub fn to_json(&self) -> Value {
        match self {
            Self::Flag => Value::Bool(true),
            Self::Text(s) | Self::Date(s) => Value::String(s.trim().to_owned()),
            Self::Number(s) | Self::Days(s) => number_json(s),
            Self::Range(a, b) => Value::Array(vec![range_end(a), range_end(b)]),
            Self::Bool(b) => Value::Bool(*b),
            Self::Rating(n) => Value::from(*n),
            // `{"inPlaylist": {"id": "<playlist id>"}}`: the field is the `id`
            // pseudo-field and the value is the playlist id.
            Self::Playlist(id) => Value::String(id.clone()),
            Self::Raw(v) => v.clone(),
        }
    }
}

/// A range end: a number when it looks like one, otherwise the text (dates).
fn range_end(text: &str) -> Value {
    let text = text.trim();
    if !text.is_empty()
        && text.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && !text.contains('-')
    {
        number_json(text)
    } else {
        Value::String(text.to_owned())
    }
}

/// One comparison.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    /// Identity.
    pub id: NodeId,
    /// The field compared.
    pub field: Field,
    /// How it is compared.
    pub op: Op,
    /// What it is compared to.
    pub value: RuleValue,
}

impl Rule {
    /// The value type of this rule's field. An unknown tag is text.
    pub fn value_type(&self) -> ValueType {
        value_type_of(&self.field)
    }

    /// How the value is entered, given the field and operator.
    pub fn shape(&self) -> Shape {
        Shape::of(self.value_type(), &self.op)
    }
}

/// The value type of `field`; a tag the catalog does not know is text.
pub fn value_type_of(field: &Field) -> ValueType {
    field
        .resolve()
        .map_or(ValueType::Text, KnownField::value_type)
}

/// A list of rules and nested groups.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// Identity.
    pub id: NodeId,
    /// All or any.
    pub kind: GroupKind,
    /// The members.
    pub children: Vec<Node>,
}

/// A member of a [`Group`].
#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    /// A comparison.
    Rule(Rule),
    /// A nested group.
    Group(Group),
    /// JSON the editor does not understand; kept and written back unchanged.
    Raw {
        /// Identity.
        id: NodeId,
        /// The JSON.
        value: Value,
    },
}

impl Node {
    /// Identity of this node.
    pub fn id(&self) -> NodeId {
        match self {
            Self::Rule(r) => r.id,
            Self::Group(g) => g.id,
            Self::Raw { id, .. } => *id,
        }
    }
}

/// Which field the playlist is sorted by.
#[derive(Clone, Debug, PartialEq)]
pub enum SortChoice {
    /// Server order.
    Default,
    /// Shuffled.
    Random,
    /// One field's canonical name, such as `year`.
    Field(String),
    /// Several keys or something the editor cannot show; kept as written.
    Custom(String, Option<Order>),
}

/// How many songs to keep.
#[derive(Clone, Debug, PartialEq)]
pub enum Limit {
    /// All matches.
    None,
    /// At most this many songs, as typed.
    Count(String),
    /// This percentage of the matches, as typed.
    Percent(String),
}

/// The whole editor state.
#[derive(Clone, Debug, PartialEq)]
pub struct Doc {
    /// The playlist name.
    pub name: String,
    /// Whether other users see it.
    pub public: bool,
    /// The top-level group.
    pub root: Group,
    /// Sort field.
    pub sort: SortChoice,
    /// Sort from high to low.
    pub descending: bool,
    /// Song limit.
    pub limit: Limit,
    /// Top-level keys the editor does not own, written back unchanged.
    extra: Map<String, Value>,
    next_id: NodeId,
}

/// A way of reaching a node: child indexes from the root group.
pub type Path = Vec<usize>;

/// Keys of the criteria JSON that belong to the playlist, not the rules.
const PLAYLIST_KEYS: [&str; 3] = ["name", "comment", "public"];

impl Doc {
    /// A new playlist: one empty genre rule, newest sort, no limit, private.
    pub fn blank() -> Self {
        let mut doc = Self {
            name: String::new(),
            public: false,
            root: Group {
                id: 0,
                kind: GroupKind::All,
                children: Vec::new(),
            },
            sort: SortChoice::Default,
            descending: false,
            limit: Limit::None,
            extra: Map::new(),
            next_id: 1,
        };
        let rule = doc.new_rule();
        doc.root.children.push(Node::Rule(rule));
        doc
    }

    /// Read `criteria` into a document called `name`.
    pub fn from_criteria(name: impl Into<String>, public: bool, criteria: &Criteria) -> Self {
        let mut next_id = 1;
        let root = match &criteria.expr {
            Expr::All(items) => read_group(GroupKind::All, items, &mut next_id),
            Expr::Any(items) => read_group(GroupKind::Any, items, &mut next_id),
            other => read_group(GroupKind::All, std::slice::from_ref(other), &mut next_id),
        };
        let keys = criteria.sort_keys();
        let (sort, descending) = match (&criteria.sort, keys.as_slice()) {
            (None, _) => (SortChoice::Default, false),
            (Some(_), [only]) if only.field.eq_ignore_ascii_case("random") => {
                (SortChoice::Random, false)
            }
            (Some(_), [only]) => (SortChoice::Field(only.field.clone()), only.descending),
            (Some(raw), _) => (SortChoice::Custom(raw.clone(), criteria.order), false),
        };
        let limit = match (criteria.limit_percent, criteria.limit) {
            (Some(p), _) => Limit::Percent(p.to_string()),
            (None, Some(n)) => Limit::Count(n.to_string()),
            (None, None) => Limit::None,
        };
        let mut extra = criteria.extra.clone();
        let mut name = name.into();
        if name.is_empty()
            && let Some(Value::String(from_file)) = extra.get("name")
        {
            name = from_file.clone();
        }
        let mut public = public;
        if let Some(Value::Bool(p)) = extra.get("public") {
            public = *p;
        }
        for key in PLAYLIST_KEYS {
            extra.remove(key);
        }
        Self {
            name,
            public,
            root,
            sort,
            descending,
            limit,
            extra,
            next_id,
        }
    }

    /// The rules as criteria, ready to save, preview or export.
    pub fn to_criteria(&self) -> Criteria {
        let items: Vec<Expr> = self.root.children.iter().map(node_expr).collect();
        let expr = match self.root.kind {
            GroupKind::All => Expr::All(items),
            GroupKind::Any => Expr::Any(items),
        };
        let mut criteria = Criteria::new(expr);
        criteria.extra = self.extra.clone();
        match &self.sort {
            SortChoice::Default => {}
            SortChoice::Random => criteria.sort = Some("random".into()),
            SortChoice::Field(name) => {
                criteria.sort = Some(name.clone());
                criteria.order = Some(if self.descending {
                    Order::Desc
                } else {
                    Order::Asc
                });
            }
            SortChoice::Custom(raw, order) => {
                criteria.sort = Some(raw.clone());
                criteria.order = *order;
            }
        }
        match &self.limit {
            Limit::None => {}
            Limit::Count(text) => criteria.limit = text.trim().parse().ok(),
            Limit::Percent(text) => criteria.limit_percent = text.trim().parse().ok(),
        }
        criteria
    }

    /// Problems to show before saving: the limit, then every rule problem the rules
    /// crate finds.
    pub fn issues(&self) -> Vec<String> {
        let mut out = Vec::new();
        match &self.limit {
            Limit::Count(text) if text.trim().parse::<u32>().is_err() => {
                out.push("The song limit must be a whole number.".to_owned());
            }
            Limit::Count(text) if text.trim().parse::<u32>() == Ok(0) => {
                out.push("The song limit must be at least 1.".to_owned());
            }
            Limit::Percent(text)
                if !text
                    .trim()
                    .parse::<u8>()
                    .is_ok_and(|p| (1..=100).contains(&p)) =>
            {
                out.push("The percentage must be between 1 and 100.".to_owned());
            }
            _ => {}
        }
        if self.has_empty_value() {
            out.push("A rule has no value yet.".to_owned());
        }
        out.extend(
            self.to_criteria()
                .validate()
                .iter()
                .map(ToString::to_string),
        );
        out
    }

    /// Whether any rule still waits for its value.
    pub fn has_empty_value(&self) -> bool {
        fn blank(s: &str) -> bool {
            s.trim().is_empty()
        }
        fn walk(group: &Group) -> bool {
            group.children.iter().any(|child| match child {
                Node::Rule(rule) => match &rule.value {
                    RuleValue::Text(s)
                    | RuleValue::Number(s)
                    | RuleValue::Date(s)
                    | RuleValue::Days(s)
                    | RuleValue::Playlist(s) => blank(s),
                    RuleValue::Range(a, b) => blank(a) || blank(b),
                    _ => false,
                },
                Node::Group(g) => walk(g),
                Node::Raw { .. } => false,
            })
        }
        walk(&self.root)
    }

    /// Ids of the playlists the rules refer to.
    pub fn playlist_targets(&self) -> Vec<String> {
        fn walk(group: &Group, out: &mut Vec<String>) {
            for child in &group.children {
                match child {
                    Node::Rule(Rule {
                        value: RuleValue::Playlist(id),
                        ..
                    }) if !id.is_empty() => out.push(id.clone()),
                    Node::Group(g) => walk(g, out),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut out);
        out
    }

    fn fresh_id(&mut self) -> NodeId {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn new_rule(&mut self) -> Rule {
        Rule {
            id: self.fresh_id(),
            field: Field::Known(KnownField::Genre),
            op: Op::Is,
            value: RuleValue::Text(String::new()),
        }
    }

    /// The group at `path` (empty for the root).
    pub fn group(&self, path: &[usize]) -> Option<&Group> {
        let mut group = &self.root;
        for &index in path {
            match group.children.get(index)? {
                Node::Group(g) => group = g,
                _ => return None,
            }
        }
        Some(group)
    }

    fn group_mut(&mut self, path: &[usize]) -> Option<&mut Group> {
        let mut group = &mut self.root;
        for &index in path {
            match group.children.get_mut(index)? {
                Node::Group(g) => group = g,
                _ => return None,
            }
        }
        Some(group)
    }

    fn rule_mut(&mut self, path: &[usize]) -> Option<&mut Rule> {
        let (last, parent) = path.split_last()?;
        match self.group_mut(parent)?.children.get_mut(*last)? {
            Node::Rule(rule) => Some(rule),
            _ => None,
        }
    }

    /// Add an empty rule at the end of the group at `path`.
    pub fn add_rule(&mut self, path: &[usize]) {
        let rule = self.new_rule();
        if let Some(group) = self.group_mut(path) {
            group.children.push(Node::Rule(rule));
        }
    }

    /// Add a nested group, with one empty rule, at the end of the group at `path`. A group
    /// directly inside an "all" group matches any, and the other way round, so the
    /// nesting changes the meaning.
    pub fn add_group(&mut self, path: &[usize]) {
        let kind = match self.group(path).map(|g| g.kind) {
            Some(GroupKind::All) => GroupKind::Any,
            _ => GroupKind::All,
        };
        let rule = self.new_rule();
        let id = self.fresh_id();
        if let Some(group) = self.group_mut(path) {
            group.children.push(Node::Group(Group {
                id,
                kind,
                children: vec![Node::Rule(rule)],
            }));
        }
    }

    /// Remove the node at `path`. The root cannot be removed.
    pub fn remove(&mut self, path: &[usize]) {
        let Some((last, parent)) = path.split_last() else {
            return;
        };
        if let Some(group) = self.group_mut(parent)
            && *last < group.children.len()
        {
            group.children.remove(*last);
        }
    }

    /// Make the group at `path` match all or any of its rules.
    pub fn set_group_kind(&mut self, path: &[usize], kind: GroupKind) {
        if let Some(group) = self.group_mut(path) {
            group.kind = kind;
        }
    }

    /// Change the field of the rule at `path`. The operator and value are kept when they
    /// still fit and reset otherwise.
    pub fn set_field(&mut self, path: &[usize], field: Field) {
        let Some(rule) = self.rule_mut(path) else {
            return;
        };
        rule.field = field;
        let value_type = rule.value_type();
        if !operators_for(value_type).contains(&rule.op) {
            rule.op = operators_for(value_type)[0].clone();
        }
        reshape(rule);
    }

    /// Change the operator of the rule at `path`.
    pub fn set_op(&mut self, path: &[usize], op: Op) {
        if let Some(rule) = self.rule_mut(path) {
            rule.op = op;
            reshape(rule);
        }
    }

    /// Replace the value of the rule at `path`.
    pub fn set_value(&mut self, path: &[usize], value: RuleValue) {
        if let Some(rule) = self.rule_mut(path) {
            rule.value = value;
        }
    }

    /// Where the node `id` is, as child indexes from the root. `Some(vec![])` is the root.
    pub fn path_of(&self, id: NodeId) -> Option<Path> {
        fn walk(group: &Group, id: NodeId, path: &mut Path) -> bool {
            if group.id == id {
                return true;
            }
            for (index, child) in group.children.iter().enumerate() {
                path.push(index);
                match child {
                    Node::Group(g) if walk(g, id, path) => return true,
                    other if other.id() == id && !matches!(other, Node::Group(_)) => return true,
                    _ => {}
                }
                path.pop();
            }
            false
        }
        let mut path = Vec::new();
        walk(&self.root, id, &mut path).then_some(path)
    }

    /// The rule at `path`.
    pub fn rule(&self, path: &[usize]) -> Option<&Rule> {
        let (last, parent) = path.split_last()?;
        match self.group(parent)?.children.get(*last)? {
            Node::Rule(rule) => Some(rule),
            _ => None,
        }
    }
}

/// Give `rule` an empty value when its shape changed, and keep it otherwise.
fn reshape(rule: &mut Rule) {
    let shape = rule.shape();
    let fits = matches!(
        (&rule.value, shape),
        (RuleValue::Flag, Shape::Flag)
            | (RuleValue::Text(_), Shape::Text)
            | (RuleValue::Number(_), Shape::Number)
            | (RuleValue::Date(_), Shape::Date)
            | (RuleValue::Days(_), Shape::Days)
            | (RuleValue::Range(..), Shape::NumberRange | Shape::DateRange)
            | (RuleValue::Bool(_), Shape::Bool)
            | (RuleValue::Rating(_), Shape::Rating)
            | (RuleValue::Playlist(_), Shape::Playlist)
            | (RuleValue::Raw(_), Shape::Opaque)
    );
    if !fits {
        rule.value = RuleValue::empty(shape);
    }
}

fn read_group(kind: GroupKind, items: &[Expr], next_id: &mut NodeId) -> Group {
    let mut take = || {
        let id = *next_id;
        *next_id += 1;
        id
    };
    let id = take();
    let children = items
        .iter()
        .map(|item| match item {
            Expr::All(inner) => Node::Group(read_group(GroupKind::All, inner, next_id)),
            Expr::Any(inner) => Node::Group(read_group(GroupKind::Any, inner, next_id)),
            Expr::Rule { op, field, value } => {
                let id = *next_id;
                *next_id += 1;
                let shape = Shape::of(value_type_of(field), op);
                Node::Rule(Rule {
                    id,
                    field: field.clone(),
                    op: op.clone(),
                    value: RuleValue::from_json(shape, value),
                })
            }
            Expr::Raw(value) => {
                let id = *next_id;
                *next_id += 1;
                Node::Raw {
                    id,
                    value: value.clone(),
                }
            }
        })
        .collect();
    Group { id, kind, children }
}

fn node_expr(node: &Node) -> Expr {
    match node {
        Node::Rule(rule) => Expr::Rule {
            op: rule.op.clone(),
            field: rule.field.clone(),
            value: rule.value.to_json(),
        },
        Node::Group(group) => {
            let items = group.children.iter().map(node_expr).collect();
            match group.kind {
                GroupKind::All => Expr::All(items),
                GroupKind::Any => Expr::Any(items),
            }
        }
        Node::Raw { value, .. } => Expr::Raw(value.clone()),
    }
}

/// The label of an operator in the rule row.
pub fn op_label(op: &Op, value_type: ValueType) -> String {
    let label = match op {
        Op::Is => "is",
        Op::IsNot => "is not",
        Op::Gt => match value_type {
            ValueType::Date => "is after",
            _ => "is greater than",
        },
        Op::Lt => match value_type {
            ValueType::Date => "is before",
            _ => "is less than",
        },
        Op::Contains => "contains",
        Op::NotContains => "does not contain",
        Op::StartsWith => "starts with",
        Op::EndsWith => "ends with",
        Op::InTheRange => "is in the range",
        Op::Before => "is before",
        Op::After => "is after",
        Op::InTheLast => "is in the last (days)",
        Op::NotInTheLast => "is not in the last (days)",
        Op::InPlaylist => "is in playlist",
        Op::NotInPlaylist => "is not in playlist",
        Op::IsMissing => "is missing",
        Op::IsPresent => "is present",
        Op::Unknown(name) => name,
    };
    label.to_owned()
}

/// The label of a field in the rule row.
pub fn field_label(field: &Field) -> String {
    match field.resolve() {
        Some(known) => known.label().to_owned(),
        None => field.name().to_owned(),
    }
}

/// The built-in fields in picker order, with the heading that starts each group.
pub struct FieldOptions {
    /// Every field, grouped.
    pub fields: Vec<KnownField>,
    /// `(index of the first field of a group, group heading)`.
    pub headings: Vec<(usize, &'static str)>,
}

/// The field picker's contents: fields grouped by [`ndp_smart::PickerGroup`].
pub fn field_options() -> FieldOptions {
    let mut fields = Vec::new();
    let mut headings = Vec::new();
    for group in ndp_smart::PickerGroup::ALL {
        let start = fields.len();
        fields.extend(KnownField::in_group(group));
        if fields.len() > start {
            headings.push((start, group.label()));
        }
    }
    FieldOptions { fields, headings }
}

/// Sort options of the picker: every known field, by catalog order.
pub fn sort_fields() -> impl Iterator<Item = KnownField> {
    KnownField::ALL
        .iter()
        .copied()
        .filter(|f| f.value_type() != ValueType::Playlist)
}

/// A one-line description of the sort for the select: `None` when it is a custom key.
pub fn sort_label(sort: &SortChoice) -> String {
    match sort {
        SortChoice::Default => "Default".to_owned(),
        SortChoice::Random => "Random".to_owned(),
        SortChoice::Field(name) => {
            KnownField::from_name_ci(name).map_or_else(|| name.clone(), |f| f.label().to_owned())
        }
        SortChoice::Custom(raw, _) => format!("Custom ({raw})"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndp_smart::templates;
    use serde_json::json;

    fn parse(value: Value) -> Criteria {
        Criteria::from_value(value).unwrap()
    }

    #[test]
    fn the_unplayed_jazz_example_round_trips() {
        let json = json!({
            "all": [
                {"is": {"genre": "Jazz"}},
                {"inTheRange": {"year": [1970, 1979]}},
                {"lt": {"playcount": 1}}
            ],
            "sort": "random",
            "limit": 100
        });
        let doc = Doc::from_criteria("Unplayed 70s jazz", false, &parse(json.clone()));
        assert_eq!(doc.name, "Unplayed 70s jazz");
        assert_eq!(doc.root.children.len(), 3);
        assert_eq!(doc.sort, SortChoice::Random);
        assert_eq!(doc.limit, Limit::Count("100".into()));
        assert_eq!(doc.to_criteria().to_value(), json);
        assert!(doc.issues().is_empty(), "{:?}", doc.issues());
    }

    #[test]
    fn building_the_rules_by_edits_gives_the_expected_criteria() {
        let mut doc = Doc::blank();
        doc.set_value(&[0], RuleValue::Text("Jazz".into()));
        doc.add_rule(&[]);
        doc.set_field(&[1], Field::Known(KnownField::Year));
        doc.set_op(&[1], Op::InTheRange);
        doc.set_value(&[1], RuleValue::Range("1970".into(), "1979".into()));
        doc.add_rule(&[]);
        doc.set_field(&[2], Field::Known(KnownField::PlayCount));
        doc.set_op(&[2], Op::Lt);
        doc.set_value(&[2], RuleValue::Number("1".into()));
        assert_eq!(
            doc.to_criteria().to_value(),
            json!({"all": [
                {"is": {"genre": "Jazz"}},
                {"inTheRange": {"year": [1970, 1979]}},
                {"lt": {"playcount": 1}}
            ]})
        );
    }

    #[test]
    fn nested_groups_edit_by_path_and_alternate_kind() {
        let mut doc = Doc::blank();
        doc.add_group(&[]);
        assert_eq!(doc.group(&[1]).unwrap().kind, GroupKind::Any);
        doc.add_group(&[1]);
        assert_eq!(doc.group(&[1, 1]).unwrap().kind, GroupKind::All);
        doc.add_rule(&[1, 1]);
        doc.set_value(&[1, 1, 1], RuleValue::Text("x".into()));
        let value = doc.to_criteria().to_value();
        assert_eq!(
            value["all"][1]["any"][1]["all"][1],
            json!({"is": {"genre": "x"}})
        );
        doc.remove(&[1, 1]);
        assert_eq!(doc.group(&[1]).unwrap().children.len(), 1);
        doc.set_group_kind(&[1], GroupKind::All);
        assert_eq!(doc.group(&[1]).unwrap().kind, GroupKind::All);
        // The root cannot be removed.
        doc.remove(&[]);
        assert_eq!(doc.root.children.len(), 2);
    }

    #[test]
    fn changing_field_keeps_the_operator_and_value_only_when_they_fit() {
        let mut doc = Doc::blank();
        doc.set_value(&[0], RuleValue::Text("Jazz".into()));
        doc.set_op(&[0], Op::Contains);
        // Another text field keeps the operator and the text.
        doc.set_field(&[0], Field::Known(KnownField::Artist));
        let rule = doc.rule(&[0]).unwrap();
        assert_eq!(rule.op, Op::Contains);
        assert_eq!(rule.value, RuleValue::Text("Jazz".into()));
        // A number field cannot `contain`, so the operator resets and the value empties.
        doc.set_field(&[0], Field::Known(KnownField::Year));
        let rule = doc.rule(&[0]).unwrap();
        assert_eq!(rule.op, Op::Is);
        assert_eq!(rule.value, RuleValue::Number(String::new()));
        // Boolean and playlist values.
        doc.set_field(&[0], Field::Known(KnownField::Loved));
        assert_eq!(doc.rule(&[0]).unwrap().value, RuleValue::Bool(true));
        doc.set_field(&[0], Field::Known(KnownField::Id));
        let rule = doc.rule(&[0]).unwrap();
        assert_eq!(rule.op, Op::InPlaylist);
        assert_eq!(rule.shape(), Shape::Playlist);
        doc.set_value(&[0], RuleValue::Playlist("pl1".into()));
        assert_eq!(doc.playlist_targets(), vec!["pl1".to_owned()]);
        assert_eq!(
            doc.to_criteria().to_value(),
            json!({"all": [{"inPlaylist": {"id": "pl1"}}]})
        );
    }

    #[test]
    fn typed_values_become_the_right_json() {
        let mut doc = Doc::blank();
        doc.set_field(&[0], Field::Known(KnownField::LastPlayed));
        doc.set_op(&[0], Op::InTheLast);
        doc.set_value(&[0], RuleValue::Days("30".into()));
        assert_eq!(
            doc.to_criteria().to_value()["all"][0],
            json!({"inTheLast": {"lastplayed": 30}})
        );
        doc.set_op(&[0], Op::InTheRange);
        doc.set_value(
            &[0],
            RuleValue::Range("2020-01-01".into(), "2020-12-31".into()),
        );
        assert_eq!(
            doc.to_criteria().to_value()["all"][0],
            json!({"inTheRange": {"lastplayed": ["2020-01-01", "2020-12-31"]}})
        );
        doc.set_field(&[0], Field::Known(KnownField::Rating));
        doc.set_op(&[0], Op::Gt);
        doc.set_value(&[0], RuleValue::Rating(3));
        assert_eq!(
            doc.to_criteria().to_value()["all"][0],
            json!({"gt": {"rating": 3}})
        );
        doc.set_op(&[0], Op::IsMissing);
        assert_eq!(
            doc.to_criteria().to_value()["all"][0],
            json!({"isMissing": {"rating": true}})
        );
    }

    #[test]
    fn unfinished_rules_are_reported_not_hidden() {
        let doc = Doc::blank();
        let issues = doc.issues();
        assert!(!issues.is_empty(), "an empty genre rule must be flagged");
        let mut doc = Doc::blank();
        doc.set_value(&[0], RuleValue::Text("Jazz".into()));
        doc.limit = Limit::Count("abc".into());
        assert!(doc.issues().iter().any(|i| i.contains("whole number")));
        doc.limit = Limit::Percent("0".into());
        assert!(doc.issues().iter().any(|i| i.contains("between 1 and 100")));
        doc.limit = Limit::Percent("25".into());
        assert!(doc.issues().is_empty(), "{:?}", doc.issues());
    }

    #[test]
    fn sort_and_limit_round_trip() {
        let c = parse(
            json!({"any": [{"is": {"genre": "Rock"}}], "sort": "year", "order": "desc", "limitPercent": 20}),
        );
        let doc = Doc::from_criteria("n", true, &c);
        assert_eq!(doc.root.kind, GroupKind::Any);
        assert_eq!(doc.sort, SortChoice::Field("year".into()));
        assert!(doc.descending);
        assert_eq!(doc.limit, Limit::Percent("20".into()));
        let back = doc.to_criteria();
        assert_eq!(back.sort.as_deref(), Some("year"));
        assert_eq!(back.order, Some(Order::Desc));
        assert_eq!(back.limit_percent, Some(20));
        assert_eq!(back.limit, None);
    }

    #[test]
    fn a_minus_prefixed_sort_reads_as_descending() {
        let c = parse(json!({"all": [{"is": {"genre": "Rock"}}], "sort": "-year"}));
        let doc = Doc::from_criteria("n", false, &c);
        assert_eq!(doc.sort, SortChoice::Field("year".into()));
        assert!(doc.descending);
    }

    #[test]
    fn what_the_editor_cannot_show_is_kept() {
        let json = json!({
            "all": [
                {"is": {"genre": "Jazz"}},
                {"weirdOp": {"title": 1}},
                {"is": {"title": "a", "album": "b"}},
                {"contains": {"mycustomtag": "x"}}
            ],
            "sort": "-year,title",
            "order": "desc",
            "future": {"k": 1}
        });
        let doc = Doc::from_criteria("n", false, &parse(json.clone()));
        assert!(matches!(doc.sort, SortChoice::Custom(..)));
        assert_eq!(doc.to_criteria().to_value(), json);
    }

    #[test]
    fn playlist_keys_in_json_move_to_the_document() {
        let c = parse(
            json!({"all": [{"is": {"genre": "Jazz"}}], "name": "From file", "comment": "c", "public": true}),
        );
        let doc = Doc::from_criteria("", false, &c);
        assert_eq!(doc.name, "From file");
        assert!(doc.public);
        let out = doc.to_criteria().to_value();
        assert!(
            out.get("name").is_none()
                && out.get("comment").is_none()
                && out.get("public").is_none()
        );
    }

    #[test]
    fn the_field_picker_lists_every_field_once_under_its_group() {
        let options = field_options();
        assert_eq!(options.fields.len(), KnownField::ALL.len());
        for field in KnownField::ALL {
            assert_eq!(
                options.fields.iter().filter(|f| *f == field).count(),
                1,
                "{field:?}"
            );
        }
        assert_eq!(options.headings[0], (0, "Track"));
        assert!(options.headings.len() >= 7);
    }

    #[test]
    fn nodes_are_found_by_id() {
        let mut doc = Doc::blank();
        doc.add_group(&[]);
        doc.add_rule(&[1]);
        let Some(Node::Group(group)) = doc.root.children.get(1) else {
            panic!("a nested group")
        };
        let nested_rule = group.children[1].id();
        assert_eq!(doc.path_of(nested_rule), Some(vec![1, 1]));
        assert_eq!(doc.path_of(doc.root.id), Some(vec![]));
        assert_eq!(doc.path_of(9999), None);
    }

    #[test]
    fn templates_open_without_issues() {
        for criteria in [
            templates::recently_added(),
            templates::never_played(),
            templates::top_rated(),
            templates::forgotten_favourites(),
        ] {
            let doc = Doc::from_criteria("t", false, &criteria);
            assert!(doc.issues().is_empty(), "{:?}", doc.issues());
            assert_eq!(doc.to_criteria().to_value(), criteria.to_value());
        }
    }

    #[test]
    fn json_text_round_trips_through_the_document() {
        let mut doc = Doc::blank();
        doc.set_value(&[0], RuleValue::Text("Jazz".into()));
        doc.sort = SortChoice::Field("title".into());
        doc.limit = Limit::Count("50".into());
        let text = doc.to_criteria().to_json_pretty();
        let back = Doc::from_criteria(
            doc.name.clone(),
            doc.public,
            &Criteria::from_json(&text).unwrap(),
        );
        assert_eq!(back.to_criteria().to_value(), doc.to_criteria().to_value());
        assert!(Criteria::from_json("{ nope").is_err());
        assert!(Criteria::from_json("{}").is_err());
    }
}
