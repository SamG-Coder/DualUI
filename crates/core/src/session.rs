use crate::*;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Scope {
    #[default]
    All,
    Unread,
    Starred,
}

/// Owns data, navigation and cached projections. The renderer only asks for visible rows.
pub struct Session {
    spec: AppSpec,
    ids: HashMap<String, usize>,
    search_index: Vec<String>,
    counts: Vec<usize>,
    order: Vec<usize>,
    rows: Vec<usize>,
    /// Filtered row numbers for each workflow lane. Empty for flat lists.
    lanes: Vec<Vec<usize>>,
    view: usize,
    selected: Option<usize>,
    opened: bool,
    scope: Scope,
    query: String,
    needle: String,
    reversed: bool,
    sort: Option<String>,
    secondary: Vec<(String, bool)>,
    column_filters: std::collections::BTreeMap<String, String>,
    grouping: Option<String>,
    pub form: Option<Form>,
}

#[derive(Clone, Debug)]
pub struct Form {
    pub command: usize,
    item: Option<String>,
    pub values: Values,
}

fn index(item: &Item) -> String {
    let mut text = [
        &item.title,
        &item.lead,
        &item.preview,
        &item.body,
        &item.byline,
    ]
    .map(String::as_str)
    .join("\n");
    for v in item.values.values() {
        text.push('\n');
        text.push_str(v.text());
    }
    text.to_lowercase()
}

impl Session {
    pub fn new(mut spec: AppSpec) -> Result<Self, String> {
        if let Some(grid) = &spec.grid
            && !grid.formulas.is_empty()
        {
            for item in &mut spec.items {
                grid.calculate(item)?;
            }
        }
        spec.validate()?;
        let mut session = Self {
            ids: spec
                .items
                .iter()
                .enumerate()
                .map(|(i, x)| (x.id.clone(), i))
                .collect(),
            counts: spec
                .views
                .iter()
                .map(|v| spec.items.iter().filter(|x| v.counted(x)).count())
                .collect(),
            search_index: spec.items.iter().map(index).collect(),
            order: (0..spec.items.len()).collect(),
            rows: Vec::new(),
            lanes: Vec::new(),
            spec,
            view: 0,
            selected: None,
            opened: false,
            scope: Scope::All,
            query: String::new(),
            needle: String::new(),
            reversed: false,
            sort: None,
            secondary: Vec::new(),
            column_filters: Default::default(),
            grouping: None,
            form: None,
        };
        session.rebuild();
        Ok(session)
    }

    pub fn spec(&self) -> &AppSpec {
        &self.spec
    }
    pub fn item(&self, id: &str) -> Option<&Item> {
        self.ids.get(id).map(|&i| &self.spec.items[i])
    }
    pub fn lane(&self, view: usize) -> &[usize] {
        self.lanes.get(view).map_or(&[], Vec::as_slice)
    }
    fn group_rows(&mut self) {
        if self.spec.presentation == Presentation::Records {
            return;
        }
        self.lanes.resize_with(self.spec.views.len(), Vec::new);
        for (view, lane) in self.spec.views.iter().zip(&mut self.lanes) {
            lane.clear();
            if view.filter == Filter::Bucket {
                lane.extend(
                    self.rows
                        .iter()
                        .enumerate()
                        .filter_map(|(r, &i)| view.matches(&self.spec.items[i]).then_some(r)),
                );
            }
        }
    }
    pub fn view(&self) -> &View {
        &self.spec.views[self.view]
    }
    pub fn count(&self, view: usize) -> usize {
        self.counts[view]
    }
    pub fn query(&self) -> &str {
        &self.query
    }
    pub fn scope(&self) -> Scope {
        self.scope
    }
    pub fn is_open(&self) -> bool {
        self.opened
    }
    pub fn reversed(&self) -> bool {
        self.reversed
    }
    pub fn sort_key(&self) -> Option<&str> {
        self.sort.as_deref()
    }
    pub fn len(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
    pub fn row(&self, row: usize) -> Option<&Item> {
        self.rows.get(row).map(|&i| &self.spec.items[i])
    }
    pub fn selected(&self) -> Option<&Item> {
        self.selected.map(|i| &self.spec.items[i])
    }
    pub fn selected_row(&self) -> Option<usize> {
        let i = self.selected?;
        self.rows.iter().position(|&j| j == i)
    }

    fn matches(&self, i: usize) -> bool {
        let x = &self.spec.items[i];
        self.view().matches(x)
            && match self.scope {
                Scope::All => true,
                Scope::Unread => x.unread,
                Scope::Starred => x.starred,
            }
            && self
                .column_filters
                .iter()
                .all(|(k, q)| x.values.get(k).is_some_and(|v| matches_filter(v, q)))
            && (self.needle.is_empty() || self.search_index[i].contains(&self.needle))
    }

    fn rebuild(&mut self) {
        self.rows.clear();
        for &i in &self.order {
            if self.matches(i) {
                self.rows.push(i);
            }
        }
        if self.sort.is_some() || self.grouping.is_some() {
            self.rows.sort_by(|&a, &b| {
                let (a, b) = (&self.spec.items[a], &self.spec.items[b]);
                let compare = |key: &str| {
                    if key.is_empty() {
                        return a.title.cmp(&b.title);
                    }
                    match (a.values.get(key), b.values.get(key)) {
                        (Some(a), Some(b)) => a.compare(b),
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (Some(_), None) => std::cmp::Ordering::Less,
                        _ => std::cmp::Ordering::Equal,
                    }
                };
                let mut order = self
                    .grouping
                    .as_ref()
                    .map_or(std::cmp::Ordering::Equal, |k| compare(k));
                if let Some(k) = &self.sort {
                    order = order.then_with(|| compare(k));
                }
                for (key, reverse) in &self.secondary {
                    order = order.then_with(|| {
                        if *reverse {
                            compare(key).reverse()
                        } else {
                            compare(key)
                        }
                    });
                }
                order
            });
        }
        if self.reversed {
            self.rows.reverse();
        }
        self.group_rows();
        if !self.selected.is_some_and(|i| self.matches(i)) {
            self.selected = self.rows.first().copied();
            self.opened = false;
        }
    }

    pub fn navigate(&mut self, id: &str) -> Option<Event> {
        self.view = self.spec.views.iter().position(|v| v.id == id)?;
        self.selected = None;
        self.scope = Scope::All;
        self.column_filters.clear();
        self.query.clear();
        self.needle.clear();
        self.rebuild();
        Some(Event::Navigate {
            view: id.to_owned(),
        })
    }

    pub fn search(&mut self, query: String) {
        if self.query != query {
            self.needle = query.trim().to_lowercase();
            self.query = query;
            self.rebuild();
        }
    }

    pub fn filter(&mut self, scope: Scope) {
        self.scope = scope;
        self.rebuild();
    }

    /// Reorder visible peers by stable ID, leaving the workflow stage untouched.
    pub fn reorder(&mut self, item: &str, target: &str, after: bool) -> Option<Event> {
        if self.grouping.is_some()
            || !self.spec.reorderable
            || self.sort.is_some()
            || item == target
        {
            return None;
        }
        let a = *self.ids.get(item)?;
        let b = *self.ids.get(target)?;
        if !self.rows.contains(&a)
            || !self.rows.contains(&b)
            || self.spec.items[a].bucket != self.spec.items[b].bucket
                && matches!(
                    self.spec.presentation,
                    Presentation::Board | Presentation::Tree | Presentation::Agenda
                )
        {
            return None;
        }
        let old = self.order.iter().position(|&i| i == a)?;
        self.order.remove(old);
        let at = self
            .order
            .iter()
            .position(|&i| i == b)
            .expect("validated peer");
        self.order
            .insert(at + usize::from(after != self.reversed), a);
        self.rebuild();
        Some(Event::Reorder {
            item: item.into(),
            target: target.into(),
            after,
        })
    }
    pub fn secondary(&self) -> &[(String, bool)] {
        &self.secondary
    }
    pub fn then_by(&mut self, key: &str) -> Result<(), String> {
        if self.sort.is_none() || self.sort_key() == Some(key) {
            return self.sort_by(key);
        }
        self.check_column(key)?;
        if let Some((_, desc)) = self.secondary.iter_mut().find(|(k, _)| k == key) {
            *desc = !*desc;
        } else {
            self.secondary.push((key.into(), self.reversed));
        }
        self.rebuild();
        Ok(())
    }
    fn check_column(&self, k: &str) -> Result<(), String> {
        self.spec
            .properties
            .iter()
            .any(|p| p.id == k)
            .then_some(())
            .ok_or_else(|| format!("Unknown column {k}"))
    }
    pub fn filter_column(&mut self, key: &str, value: &str) -> Result<(), String> {
        self.check_column(key)?;
        if value.trim().is_empty() {
            self.column_filters.remove(key);
        } else {
            self.column_filters
                .insert(key.into(), value.trim().to_lowercase());
        }
        self.rebuild();
        Ok(())
    }
    pub fn column_filters(&self) -> &std::collections::BTreeMap<String, String> {
        &self.column_filters
    }
    pub fn group_by(&mut self, key: Option<&str>) -> Result<(), String> {
        if let Some(k) = key {
            self.check_column(k)?;
        }
        self.grouping = key.map(String::from);
        self.rebuild();
        Ok(())
    }
    pub fn grouping(&self) -> Option<&str> {
        self.grouping.as_deref()
    }
    pub fn reset_columns(&mut self) {
        self.column_filters.clear();
        self.grouping = None;
        self.clear_sort();
    }
    pub fn clear_sort(&mut self) {
        self.secondary.clear();
        self.sort = None;
        self.reversed = false;
        self.rebuild();
    }
    pub fn reverse(&mut self) {
        self.reversed = !self.reversed;
        self.rows.reverse();
        self.group_rows();
    }

    /// The empty key sorts by title. A second selection reverses the same ordering.
    pub fn sort_by(&mut self, key: &str) -> Result<(), String> {
        if self.sort_key() == Some(key) {
            self.reverse();
            return Ok(());
        }
        if !key.is_empty() && !self.spec.properties.iter().any(|p| p.id == key) {
            return Err(format!("unknown sort key {key}"));
        }
        self.secondary.clear();
        self.sort = Some(key.to_owned());
        self.reversed = false;
        self.rebuild();
        Ok(())
    }

    pub fn back(&mut self) {
        self.opened = false;
    }

    pub fn open(&mut self, row: usize) -> Option<Event> {
        let i = *self.rows.get(row)?;
        self.selected = Some(i);
        self.opened = true;
        // A snapshot of an unread list stays navigable until the next filter change.
        if self.spec.items[i].unread {
            self.edit(i, |x| x.unread = false);
        }
        Some(Event::Open {
            item: self.spec.items[i].id.clone(),
        })
    }

    fn edit(&mut self, i: usize, f: impl FnOnce(&mut Item)) {
        let x = &mut self.spec.items[i];
        for (v, n) in self.spec.views.iter().zip(&mut self.counts) {
            *n -= usize::from(v.counted(x));
        }
        f(x);
        for (v, n) in self.spec.views.iter().zip(&mut self.counts) {
            *n += usize::from(v.counted(x));
        }
    }

    /// New items appear first. Replacements preserve identity and pane selection.
    pub fn upsert(&mut self, item: Item) -> Result<(), String> {
        self.upsert_many(vec![item])
    }

    /// Apply a validated batch and rebuild filters and sort order once.
    pub fn upsert_many(&mut self, mut batch: Vec<Item>) -> Result<(), String> {
        let mut ids = std::collections::HashSet::new();
        for item in &mut batch {
            if let Some(grid) = &self.spec.grid {
                grid.calculate(item)?;
            }
            self.spec.validate_item(item)?;
            if !ids.insert(&item.id) {
                return Err("duplicate batch id".into());
            }
        }
        let mut added = Vec::new();
        for item in batch {
            let text = index(&item);
            if let Some(&i) = self.ids.get(&item.id) {
                self.search_index[i] = text;
                self.edit(i, |x| *x = item);
            } else {
                let i = self.spec.items.len();
                for (v, n) in self.spec.views.iter().zip(&mut self.counts) {
                    *n += usize::from(v.counted(&item));
                }
                self.search_index.push(text);
                self.ids.insert(item.id.clone(), i);
                self.spec.items.push(item);
                added.push(i);
            }
        }
        self.order.splice(0..0, added);
        self.rebuild();
        Ok(())
    }

    /// Target a context action without marking the record read as a side effect.
    pub fn invoke_on(&mut self, item: &str, action: &str) -> Option<Event> {
        let &i = self.ids.get(item)?;
        let command = self.spec.commands.iter().find(|c| c.id == action)?;
        if command.placement == Placement::Create
            || !command.available(&self.spec.items[i])
            || !self.rows.contains(&i)
        {
            return None;
        }
        self.selected = Some(i);
        self.invoke(action)
    }

    /// Execute a named command. A form emits its event only after a valid submit.
    pub fn invoke(&mut self, id: &str) -> Option<Event> {
        let command = self.spec.commands.iter().position(|c| c.id == id)?;
        let c = &self.spec.commands[command];
        let item = if c.placement == Placement::Create {
            None
        } else {
            let selected = self.selected()?;
            if !c.available(selected) {
                return None;
            }
            Some(selected.id.clone())
        };
        match &c.effect {
            Effect::Form { fields, .. } => {
                let source = item.as_ref().and_then(|_| self.selected());
                let mut values = Values::new();
                for f in fields {
                    let s = source.map_or("", |x| match f.source {
                        Source::Title => &x.title,
                        Source::Lead => &x.lead,
                        Source::Body => &x.body,
                        Source::Byline => &x.byline,
                        Source::Empty => "",
                    });
                    let mut value = f
                        .property
                        .as_ref()
                        .and_then(|key| source?.values.get(key))
                        .map(Value::clipboard)
                        .unwrap_or_else(|| format!("{}{s}", f.prefix));
                    if value.is_empty() {
                        match f.input {
                            Input::Switch | Input::Checkbox => value = "false".into(),
                            Input::Slider | Input::Stepper => value = f.range().start().to_string(),
                            _ => {}
                        }
                    }
                    values.insert(f.id.clone(), value);
                }
                self.form = Some(Form {
                    command,
                    item,
                    values,
                });
                return None;
            }
            Effect::ToggleRead => self.edit(self.selected?, |x| x.unread = !x.unread),
            Effect::ToggleStar => {
                self.edit(self.selected?, |x| x.starred = !x.starred);
                if self.view().filter == Filter::Starred || self.scope == Scope::Starred {
                    self.rebuild();
                }
            }
            Effect::Move { to, set } => {
                let target = to.clone();
                let changes = set.clone();
                let changed = !changes.is_empty();
                let i = self.selected?;
                let old = self.selected_row().unwrap_or_default();
                self.edit(i, |x| {
                    x.bucket = target;
                    x.values.extend(changes);
                });
                if changed {
                    self.search_index[i] = index(&self.spec.items[i]);
                }
                if !self.matches(i) {
                    self.rows.remove(old);
                    self.selected = self.rows.get(old).or_else(|| self.rows.last()).copied();
                    self.opened = false;
                } else if changed && (self.sort.is_some() || self.grouping.is_some()) {
                    self.rebuild();
                }
                self.group_rows();
            }
            Effect::Emit => {}
        }
        Some(Event::Command {
            action: id.to_owned(),
            item,
            values: Values::new(),
        })
    }

    pub fn can_submit(&self) -> bool {
        let Some(f) = &self.form else {
            return false;
        };
        let Effect::Form { fields, .. } = &self.spec.commands[f.command].effect else {
            return false;
        };
        fields
            .iter()
            .all(|x| x.valid(f.values.get(&x.id).map_or("", String::as_str)))
    }

    pub fn submit(&mut self) -> Option<Event> {
        if !self.can_submit() {
            return None;
        }
        let f = self.form.take()?;
        Some(Event::Command {
            action: self.spec.commands[f.command].id.clone(),
            item: f.item,
            values: f.values,
        })
    }
}

/// One cell of a validated worksheet edit. Row identity is independent of sort order.
#[derive(Clone, Debug)]
pub struct CellEdit {
    pub item: String,
    pub key: String,
    pub text: String,
}
impl Value {
    pub fn clipboard(&self) -> String {
        match self {
            Self::Number { number, .. } => number.to_string(),
            Self::Progress { percent } => percent.to_string(),
            _ => self.text().replace(['\r', '\n', '\t'], " "),
        }
    }
    fn parse_cell(&self, text: &str) -> Result<Self, String> {
        match self {
            Self::Text(_) => Ok(Self::Text(text.to_owned())),
            Self::Number { prefix, suffix, .. } => {
                let s = text.trim();
                let s = s.strip_prefix(prefix).unwrap_or(s);
                let s = s.strip_suffix(suffix).unwrap_or(s);
                let number = s
                    .trim()
                    .parse::<i64>()
                    .map_err(|_| "Expected a whole number")?;
                Ok(Self::Number {
                    number,
                    prefix: prefix.clone(),
                    suffix: suffix.clone(),
                })
            }
            Self::Progress { .. } => {
                let percent = text
                    .trim()
                    .trim_end_matches('%')
                    .parse::<u8>()
                    .ok()
                    .filter(|v| *v <= 100)
                    .ok_or("Expected 0 to 100")?;
                Ok(Self::Progress { percent })
            }
            Self::Badge { .. } => Err("Status badges are read-only".into()),
        }
    }
}
impl Session {
    /// Prepare a rectangular tab-separated paste in the current visible row and column order.
    pub fn paste_cells(
        &self,
        item: &str,
        columns: &[String],
        text: &str,
    ) -> Result<Vec<CellEdit>, String> {
        let start = self
            .rows
            .iter()
            .position(|&i| self.spec.items[i].id == item)
            .ok_or("Row is no longer visible")?;
        let mut edits = Vec::new();
        let mut width = None;
        for (i, line) in text.lines().enumerate() {
            let row = self.row(start + i).ok_or("Paste exceeds visible rows")?;
            let mut cells = 0;
            for (j, value) in line.split('\t').enumerate() {
                if edits.len() >= 10000 {
                    return Err("Paste up to 10,000 cells at once".into());
                }
                let key = columns.get(j).ok_or("Paste exceeds available columns")?;
                edits.push(CellEdit {
                    item: row.id.clone(),
                    key: key.clone(),
                    text: value.into(),
                });
                cells += 1;
            }
            if *width.get_or_insert(cells) != cells {
                return Err("Paste a rectangular range".into());
            }
        }
        if edits.is_empty() {
            return Err("Clipboard is empty".into());
        }
        Ok(edits)
    }

    /// Validate the complete batch before writing. Returns the event and inverse edit for undo.
    pub fn edit_cells(&mut self, edits: &[CellEdit]) -> Result<(Event, Vec<CellEdit>), String> {
        let grid = self.spec.grid.as_ref().ok_or("No worksheet configured")?;
        if edits.is_empty() {
            return Err("No changes".into());
        }
        let mut changes = Vec::with_capacity(edits.len());
        let mut inverse = Vec::with_capacity(edits.len());
        let mut seen = std::collections::HashSet::new();
        let mut touched = std::collections::HashSet::new();
        let mut items = Vec::new();
        for edit in edits {
            if !grid.editable.contains(&edit.key) {
                return Err(format!("{} is read-only", edit.key));
            }
            let &i = self.ids.get(&edit.item).ok_or("Unknown row")?;
            if !seen.insert((i, &edit.key)) {
                return Err("Repeated cell".into());
            }
            let old = self.spec.items[i]
                .values
                .get(&edit.key)
                .ok_or("Missing cell")?;
            changes.push((i, edit.key.clone(), old.parse_cell(&edit.text)?));
            inverse.push(CellEdit {
                item: edit.item.clone(),
                key: edit.key.clone(),
                text: match old {
                    Value::Text(x) => x.clone(),
                    _ => old.clipboard(),
                },
            });
            if touched.insert(i) {
                items.push(edit.item.clone());
            }
        }
        if grid.formulas.is_empty() && self.spec.schedule.is_none() {
            for (i, key, value) in changes {
                self.spec.items[i].values.insert(key, value);
            }
        } else {
            let mut staged = HashMap::new();
            for (i, key, value) in changes {
                staged
                    .entry(i)
                    .or_insert_with(|| self.spec.items[i].clone())
                    .values
                    .insert(key, value);
            }
            for row in staged.values_mut() {
                grid.calculate(row)?;
                self.spec.validate_item(row)?;
            }
            for (i, row) in staged {
                self.spec.items[i] = row;
            }
        }
        for i in touched {
            self.search_index[i] = index(&self.spec.items[i]);
        }
        self.rebuild();
        Ok((Event::Edit { items }, inverse))
    }
}

fn matches_filter(v: &Value, q: &str) -> bool {
    let value = v.clipboard();
    for op in [">=", "<=", ">", "<"] {
        if let Some(b) = q.strip_prefix(op) {
            let (Ok(a), Ok(b)) = (value.parse::<i64>(), b.trim().parse::<i64>()) else {
                return false;
            };
            return match op {
                ">=" => a >= b,
                "<=" => a <= b,
                ">" => a > b,
                _ => a < b,
            };
        }
    }
    if let Some(exact) = q.strip_prefix('=') {
        return value.to_lowercase() == exact.trim();
    }
    value.to_lowercase().contains(q)
}
