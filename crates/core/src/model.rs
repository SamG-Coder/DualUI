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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChartKind {
    #[default]
    Line,
    Bar,
    Donut,
    Multi,
    Stacked,
    Scatter,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chart {
    pub metric: String,
    #[serde(default)]
    pub kind: ChartKind,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Grid {
    /// Explicit allow list. Values outside this list are read-only.
    pub editable: Vec<String>,
    pub formulas: Vec<Formula>,
    pub rules: Vec<FormatRule>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Formula {
    pub column: String,
    pub left: String,
    pub op: Arithmetic,
    pub right: String,
    #[serde(default)]
    pub prefix: String,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Arithmetic {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormatRule {
    pub column: String,
    pub below: Option<i64>,
    pub above: Option<i64>,
    pub tone: Tone,
}
impl FormatRule {
    pub fn matches(&self, key: &str, value: &Value) -> bool {
        let n = match value {
            Value::Number { number, .. } => *number,
            Value::Progress { percent } => i64::from(*percent),
            _ => return false,
        };
        self.column == key && self.below.is_none_or(|x| n < x) && self.above.is_none_or(|x| n > x)
    }
}
impl Grid {
    pub(crate) fn calculate(&self, item: &mut Item) -> Result<(), String> {
        for f in &self.formulas {
            let input = |k: &str| match item.values.get(k) {
                Some(Value::Number { number, .. }) => Ok(*number),
                _ => Err(format!("{} requires integer values for {k}", f.column)),
            };
            let a = input(&f.left)?;
            let b = input(&f.right)?;
            let number = match f.op {
                Arithmetic::Add => a.checked_add(b),
                Arithmetic::Subtract => a.checked_sub(b),
                Arithmetic::Multiply => a.checked_mul(b),
                Arithmetic::Divide => a.checked_div(b),
            }
            .ok_or_else(|| format!("Invalid arithmetic in {}", f.column))?;
            item.values.insert(
                f.column.clone(),
                Value::Number {
                    number,
                    prefix: f.prefix.clone(),
                    suffix: String::new(),
                },
            );
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    pub date: String,
    pub time: String,
    pub duration: String,
    pub resource: String,
}

/// One specification is shared by all hosts. The first view is the initial destination.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppSpec {
    pub theme: Theme,
    pub density: Density,
    pub presentation: Presentation,
    pub chart: Option<Chart>,
    pub grid: Option<Grid>,
    pub schedule: Option<Schedule>,
    pub workspace: bool,
    /// Allow manual reordering of records when there is no column sort.
    pub reorderable: bool,
    /// Additional hover, focus or touch-hold help, keyed by control id.
    pub tooltips: BTreeMap<String, String>,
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
    /// Also present this item command in the drag action tray.
    pub drop_target: bool,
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
    /// Read the initial value from a property on the selected record.
    pub property: Option<String>,
    pub options: Vec<String>,
    pub mask: String,
    pub min: Option<i32>,
    pub max: Option<i32>,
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
    Password,
    Checkbox,
    Switch,
    Select,
    Radio,
    Slider,
    Stepper,
    Date,
    Time,
    Color,
    Autocomplete,
    Masked,
    Richtext,
}
impl Field {
    pub fn range(&self) -> std::ops::RangeInclusive<i32> {
        self.min.unwrap_or(0)..=self.max.unwrap_or(100)
    }

    pub fn valid(&self, value: &str) -> bool {
        if self.input == Input::Password {
            return !self.required || !value.is_empty();
        }
        let value = value.trim();
        if value.is_empty() {
            return !self.required;
        }
        match self.input {
            Input::Text | Input::Password | Input::Richtext | Input::Autocomplete => true,
            Input::Color => {
                value.len() == 7
                    && value.starts_with('#')
                    && value[1..].bytes().all(|b| b.is_ascii_hexdigit())
            }
            Input::Masked => {
                value.chars().count() == self.mask.chars().count()
                    && self.mask.chars().zip(value.chars()).all(|(k, c)| match k {
                        '#' => c.is_ascii_digit(),
                        'A' => c.is_ascii_alphabetic(),
                        _ => k == c,
                    })
            }
            Input::Switch | Input::Checkbox => {
                value == "true" || (!self.required && value == "false")
            }
            Input::Select | Input::Radio => self.options.iter().any(|o| o == value),
            Input::Slider | Input::Stepper => value
                .parse::<i32>()
                .is_ok_and(|n| self.range().contains(&n)),
            Input::Time => {
                value.len() == 5
                    && value.split_once(':').is_some_and(|(h, m)| {
                        h.len() == 2
                            && m.len() == 2
                            && h.bytes().chain(m.bytes()).all(|c| c.is_ascii_digit())
                            && h < "24"
                            && m < "60"
                    })
            }
            Input::Date => valid_date(value),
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

fn valid_date(s: &str) -> bool {
    let mut parts = s.split('-');
    let (Some(y), Some(m), Some(d), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    if (y.len(), m.len(), d.len()) != (4, 2, 2)
        || !y
            .bytes()
            .chain(m.bytes())
            .chain(d.bytes())
            .all(|c| c.is_ascii_digit())
    {
        return false;
    }
    let y = y.parse::<u32>().unwrap_or(0);
    let leap = y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let limit = match m {
        "02" => {
            if leap {
                29
            } else {
                28
            }
        }
        "04" | "06" | "09" | "11" => 30,
        "01" | "03" | "05" | "07" | "08" | "10" | "12" => 31,
        _ => 0,
    };
    y > 0 && d.parse::<u32>().is_ok_and(|d| (1..=limit).contains(&d))
}

pub type Values = BTreeMap<String, String>;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    Refresh {
        view: String,
    },
    Reorder {
        item: String,
        target: String,
        after: bool,
    },
    Edit {
        items: Vec<String>,
    },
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
        let has_key = |key: &str| self.properties.iter().any(|p| p.id == key);
        if self.chart.as_ref().is_some_and(|c| !has_key(&c.metric)) {
            return Err("unknown chart metric".into());
        }
        if let Some(s) = &self.schedule {
            let grid = self
                .grid
                .as_ref()
                .ok_or("A schedule needs an editable grid")?;
            if !has_key(&s.resource)
                || [&s.date, &s.time, &s.duration]
                    .iter()
                    .any(|k| !grid.editable.contains(k))
            {
                return Err("Invalid schedule columns".into());
            }
        }
        if let Some(grid) = &self.grid {
            unique(
                "formula column",
                grid.formulas.iter().map(|f| f.column.as_str()),
            )?;
            for (i, f) in grid.formulas.iter().enumerate() {
                if !has_key(&f.column)
                    || !has_key(&f.left)
                    || !has_key(&f.right)
                    || grid.editable.contains(&f.column)
                    || grid.formulas[i..]
                        .iter()
                        .any(|g| g.column == f.left || g.column == f.right)
                {
                    return Err(format!("invalid formula or dependency for {}", f.column));
                }
            }
            if grid.rules.iter().any(|r| !has_key(&r.column)) {
                return Err("unknown format column".into());
            }
            unique("editable column", grid.editable.iter().map(String::as_str))?;
            if self.properties.is_empty() || grid.editable.iter().any(|p| !has_key(p)) {
                return Err("invalid worksheet columns".into());
            }
        }
        if (self.chart.is_some() || self.grid.is_some())
            && !matches!(
                self.presentation,
                Presentation::Records | Presentation::Dashboard
            )
        {
            return Err("charts and worksheets require records or dashboard".into());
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
                    if let Some(chart) = &self.chart
                        && set.get(&chart.metric).is_some_and(|v| {
                            !matches!(v, Value::Number { .. } | Value::Progress { .. })
                        })
                    {
                        return Err("a transition must preserve the chart metric".into());
                    }
                    if self.grid.as_ref().is_some_and(|grid| {
                        grid.formulas.iter().any(|f| {
                            [&f.column, &f.left, &f.right]
                                .iter()
                                .any(|k| set.contains_key(*k))
                        })
                    }) {
                        return Err(
                            "change formula inputs through worksheet edits or upsert".into()
                        );
                    }
                    if self.schedule.as_ref().is_some_and(|s| {
                        [&s.date, &s.time, &s.duration, &s.resource]
                            .iter()
                            .any(|k| set.contains_key(*k))
                    }) {
                        return Err(
                            "Change scheduled values through worksheet edits or upsert".into()
                        );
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
                    for f in fields {
                        if f.property.as_ref().is_some_and(|k| !has_key(k)) {
                            return Err(format!("unknown source property on {}", f.id));
                        }
                        match f.input {
                            Input::Password
                                if f.multiline
                                    || f.property.is_some()
                                    || !matches!(f.source, Source::Empty)
                                    || !f.prefix.is_empty() =>
                            {
                                return Err(
                                    "passwords must start empty and use a single line".into()
                                );
                            }
                            Input::Masked if f.mask.is_empty() => {
                                return Err("provide a field mask".into());
                            }
                            Input::Select | Input::Radio | Input::Autocomplete => {
                                if f.options.is_empty() {
                                    return Err("provide choices".into());
                                }
                                unique("choice", f.options.iter().map(String::as_str))?;
                            }
                            Input::Slider | Input::Stepper if f.range().is_empty() => {
                                return Err("invalid limits".into());
                            }
                            _ => {}
                        }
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
        if let Some(chart) = &self.chart
            && !matches!(
                item.values.get(&chart.metric),
                Some(Value::Number { .. } | Value::Progress { .. })
            )
        {
            return Err(format!("{} needs a numeric chart metric", item.id));
        }
        if let Some(s) = &self.schedule {
            let text = |k: &str| item.values.get(k).map(Value::text).unwrap_or_default();
            if !valid_date(text(&s.date))
                || text(&s.time).len() != 5
                || !(Field {
                    input: Input::Time,
                    required: true,
                    ..Default::default()
                })
                .valid(text(&s.time))
                || !matches!(item.values.get(&s.duration),Some(Value::Number{number,..}) if (1..=366).contains(number))
                || text(&s.resource).trim().is_empty()
            {
                return Err(
                    "Expected a date, time, resource and duration of 1–366 whole days".into(),
                );
            }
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
