use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Light,
    Dark,
    Forest,
    Plum,
    Contrast,
    System,
}
impl Theme {
    pub fn resolved(self, dark: bool) -> Self {
        match self {
            Self::System if dark => Self::Dark,
            Self::System => Self::Light,
            other => other,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Presentation {
    #[default]
    Records,
    Board,
    Dashboard,
    Agenda,
    Tree,
}

/// One specification is shared by all hosts. The first view is the initial destination.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppSpec {
    pub theme: Theme,
    pub density: Density,
    pub presentation: Presentation,
    pub name: String,
    pub account: String,
    pub search_hint: String,
    pub views: Vec<View>,
    /// Structured attributes become sortable columns on wide displays and compact facts on phones.
    pub properties: Vec<Property>,
    pub commands: Vec<Command>,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct View {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub group: String,
    pub filter: Filter,
    pub count: Count,
    pub tone: Option<Tone>,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Filter {
    #[default]
    Bucket,
    All,
    Starred,
    Tag,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Count {
    #[default]
    None,
    Total,
    Unread,
}

impl View {
    pub fn matches(&self, item: &Item) -> bool {
        match self.filter {
            Filter::Bucket => item.bucket == self.id,
            Filter::Tag => item.tag == self.id,
            Filter::Starred => item.starred,
            Filter::All => true,
        }
    }

    pub(crate) fn counted(&self, item: &Item) -> bool {
        self.count != Count::None
            && (self.count == Count::Total || item.unread)
            && self.matches(item)
    }
}

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    #[default]
    Blue,
    Violet,
    Teal,
    Rose,
    Amber,
    Indigo,
    Green,
    Slate,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Property {
    pub id: String,
    pub label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(untagged, deny_unknown_fields)]
pub enum Value {
    Number {
        number: i64,
        #[serde(default)]
        prefix: String,
        #[serde(default)]
        suffix: String,
    },
    Text(String),
    Badge {
        label: String,
        tone: Tone,
    },
    Progress {
        percent: u8,
    },
}

impl Value {
    pub fn text(&self) -> &str {
        match self {
            Self::Text(s) | Self::Badge { label: s, .. } => s,
            Self::Progress { .. } | Self::Number { .. } => "",
        }
    }
    pub(crate) fn compare(&self, other: &Self) -> std::cmp::Ordering {
        match (self, other) {
            (Self::Number { number: a, .. }, Self::Number { number: b, .. }) => a.cmp(b),
            (Self::Number { .. }, _) => std::cmp::Ordering::Greater,
            (_, Self::Number { .. }) => std::cmp::Ordering::Less,
            (Self::Progress { percent: a }, Self::Progress { percent: b }) => a.cmp(b),
            (Self::Progress { .. }, _) => std::cmp::Ordering::Greater,
            (_, Self::Progress { .. }) => std::cmp::Ordering::Less,
            _ => self.text().cmp(other.text()),
        }
    }
}

/// A row, a touch target and a full detail page are projections of the same item.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Item {
    pub id: String,
    pub bucket: String,
    pub title: String,
    pub lead: String,
    pub meta: String,
    pub byline: String,
    pub preview: String,
    pub body: String,
    pub tone: Tone,
    pub tag: String,
    pub starred: bool,
    pub unread: bool,
    pub deck: Option<Deck>,
    pub values: BTreeMap<String, Value>,
}

impl Item {
    pub fn heading(&self) -> &str {
        if self.lead.is_empty() {
            &self.title
        } else {
            &self.lead
        }
    }

    pub fn excerpt(&self) -> &str {
        if self.preview.is_empty() {
            self.body.lines().next().unwrap_or_default()
        } else {
            &self.preview
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deck {
    pub name: String,
    pub brand: String,
    pub slides: Vec<Slide>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slide {
    pub title: String,
    pub subtitle: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Command {
    /// Optional source buckets from which the action is available.
    pub from: Vec<String>,
    pub id: String,
    pub label: String,
    pub icon: String,
    pub placement: Placement,
    pub effect: Effect,
}
impl Command {
    pub fn available(&self, item: &Item) -> bool {
        (self.from.is_empty() || self.from.contains(&item.bucket))
            && !matches!(&self.effect,Effect::Move{to,..} if *to==item.bucket)
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Placement {
    Create,
    #[default]
    Toolbar,
    Detail,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    #[default]
    Emit,
    ToggleRead,
    ToggleStar,
    Move {
        to: String,
        #[serde(default)]
        set: BTreeMap<String, Value>,
    },
    Form {
        submit: String,
        fields: Vec<Field>,
    },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Field {
    pub input: Input,
    pub id: String,
    pub label: String,
    pub required: bool,
    pub multiline: bool,
    pub source: Source,
    pub prefix: String,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Input {
    #[default]
    Text,
    Positive,
    Email,
}
impl Field {
    pub fn valid(&self, value: &str) -> bool {
        let value = value.trim();
        if value.is_empty() {
            return !self.required;
        }
        match self.input {
            Input::Text => true,
            Input::Positive => value.parse::<u32>().is_ok_and(|n| n > 0),
            Input::Email => value.split_once('@').is_some_and(|(a, b)| {
                !a.is_empty()
                    && !b.contains('@')
                    && !value.contains(char::is_whitespace)
                    && b.split_once('.')
                        .is_some_and(|(host, tld)| !host.is_empty() && !tld.is_empty())
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    #[default]
    Empty,
    Title,
    Lead,
    Body,
    Byline,
}

pub type Values = BTreeMap<String, String>;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    Navigate {
        view: String,
    },
    Open {
        item: String,
    },
    Command {
        action: String,
        item: Option<String>,
        values: Values,
    },
}

impl AppSpec {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let spec: Self = serde_json::from_str(json).map_err(|e| e.to_string())?;
        spec.validate()?;
        Ok(spec)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() || self.views.is_empty() {
            return Err("provide an app name and at least one view".into());
        }
        unique("view", self.views.iter().map(|v| v.id.as_str()))?;
        unique("property", self.properties.iter().map(|v| v.id.as_str()))?;
        if self.properties.iter().any(|p| p.label.trim().is_empty()) {
            return Err("property needs a label".into());
        }
        unique("item", self.items.iter().map(|v| v.id.as_str()))?;
        unique("command", self.commands.iter().map(|v| v.id.as_str()))?;
        for v in &self.views {
            if v.label.trim().is_empty() {
                return Err(format!("view {} needs a label", v.id));
            }
        }
        for item in &self.items {
            self.validate_item(item)?;
        }
        if self
            .commands
            .iter()
            .filter(|c| c.placement == Placement::Create)
            .count()
            > 1
        {
            return Err("only one primary create command is supported".into());
        }
        for c in &self.commands {
            if c.from.iter().any(|id| !self.has_view(id, Filter::Bucket))
                || (c.placement == Placement::Create && !c.from.is_empty())
            {
                return Err(format!("invalid source bucket on command {}", c.id));
            }
            if c.label.trim().is_empty() {
                return Err(format!("command {} needs a label", c.id));
            }
            if c.placement == Placement::Create
                && !matches!(c.effect, Effect::Form { .. } | Effect::Emit)
            {
                return Err("a create command has no item to modify".into());
            }
            match &c.effect {
                Effect::Move { to, set } => {
                    if !self.has_view(to, Filter::Bucket) {
                        return Err(format!("unknown bucket {to}"));
                    }
                    self.validate_values(set)?;
                }
                Effect::Form { fields, submit } => {
                    if fields.is_empty()
                        || submit.trim().is_empty()
                        || fields.iter().any(|f| f.label.trim().is_empty())
                    {
                        return Err(format!(
                            "{} requires labelled fields and a submit label",
                            c.id
                        ));
                    }
                    unique("field", fields.iter().map(|f| f.id.as_str()))?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn has_view(&self, id: &str, filter: Filter) -> bool {
        self.views.iter().any(|v| v.id == id && v.filter == filter)
    }

    pub(crate) fn validate_item(&self, item: &Item) -> Result<(), String> {
        if item.id.trim().is_empty() || item.title.trim().is_empty() {
            return Err("item needs an id and title".into());
        }
        if (!item.bucket.is_empty() || self.presentation != Presentation::Records)
            && !self.has_view(&item.bucket, Filter::Bucket)
        {
            return Err(format!("unknown bucket {}", item.bucket));
        }
        if !item.tag.is_empty() && !self.has_view(&item.tag, Filter::Tag) {
            return Err(format!("unknown tag {}", item.tag));
        }
        if item.deck.as_ref().is_some_and(|d| d.slides.is_empty()) {
            return Err(format!("{} has an empty deck", item.id));
        }
        self.validate_values(&item.values)
    }

    fn validate_values(&self, values: &BTreeMap<String, Value>) -> Result<(), String> {
        for (id, value) in values {
            if !self.properties.iter().any(|p| p.id == *id) {
                return Err(format!("unknown property {id}"));
            }
            if matches!(value,Value::Progress{percent} if *percent>100) {
                return Err(format!("invalid percentage for {id}"));
            }
        }
        Ok(())
    }
}

fn unique<'a>(kind: &str, ids: impl Iterator<Item = &'a str>) -> Result<(), String> {
    let mut seen = HashSet::new();
    for id in ids {
        if id.trim().is_empty() || !seen.insert(id) {
            return Err(format!("empty or duplicate {kind} id: {id}"));
        }
    }
    Ok(())
}
