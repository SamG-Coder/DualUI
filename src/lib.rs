//! Dual UI. Describe application concepts once, then mount on native or WebGPU WASM.
pub use dualui_core::*;
pub use egui;
mod charts;
mod collections;
mod controls;
mod detail;
#[cfg(not(target_arch = "wasm32"))]
mod native;
mod paint;
mod popups;
mod properties;
mod shell;
mod theme;
mod worksheet;
use theme::Palette;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(not(target_arch = "wasm32"))]
pub use native::run;

use egui::{Context, Key, Ui};
use paint::*;

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub platform: Platform,
    pub phone: Platform,
    /// Enable the interactive platform picker and phone-sized preview on wide windows.
    pub preview: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            platform: Platform::Auto,
            phone: if cfg!(target_os = "ios") {
                Platform::Ios
            } else {
                Platform::Android
            },
            preview: false,
        }
    }
}

#[derive(Default, Clone, Copy)]
enum Overlay {
    #[default]
    None,
    Navigation,
    Deck(usize),
    Commands,
}

#[derive(Default)]
struct Local {
    sheet: worksheet::Sheet,
    chart: charts::ChartState,
    reduced_motion: bool,
    form_generation: u64,
    transition: Option<(f64, bool)>,
    card_drop: Option<(String, egui::Pos2, f64)>,
    collapsed: std::collections::HashSet<String>,
    overlay: Overlay,
    search: String,
    focus_search: bool,
    reset_scroll: bool,
    scroll_to: Option<usize>,
    notice: Option<(String, f64)>,
    rows_painted: usize,
    frames: usize,
}

#[derive(Default)]
enum Intent {
    #[default]
    None,
    Navigate(String),
    Command(String),
    Open(usize),
    ActOn(String, String),
    Edit(Vec<CellEdit>),
    Undo,
    Filter(Scope),
    Search,
    Reverse,
    Sort(String),
    Back,
    Cancel,
    Submit,
    Switch(Platform),
}

/// Persistent renderer. Call `show` once per frame and consume any returned event.
pub struct DualUi {
    theme: Theme,
    density: Density,
    palette: Palette,
    pub session: Session,
    pub options: Options,
    local: Local,
    ctx: Context,
    plan: Plan,
}

impl DualUi {
    pub fn new(ctx: &Context, spec: AppSpec, options: Options) -> Result<Self, String> {
        let theme = spec.theme;
        let density = spec.density;
        let palette = Palette::resolve(theme, ctx);
        let session = Session::new(spec)?;
        setup(ctx);
        palette.apply(ctx);
        Ok(Self {
            theme,
            density,
            palette,
            session,
            options,
            local: Local::default(),
            ctx: ctx.clone(),
            plan: Plan::resolve(options.platform, options.phone, 1280.),
        })
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.palette = Palette::resolve(theme, &self.ctx);
        self.palette.apply(&self.ctx);
        self.set_reduced_motion(self.local.reduced_motion);
        self.ctx.request_repaint();
    }
    pub fn set_reduced_motion(&mut self, reduced: bool) {
        self.local.reduced_motion = reduced;
        self.ctx
            .global_style_mut(|style| style.animation_time = if reduced { 0. } else { 0.12 });
        self.ctx.request_repaint();
    }
    pub fn set_density(&mut self, density: Density) {
        self.density = density;
        self.ctx.request_repaint();
    }
    pub fn set_platform(&mut self, platform: Platform) {
        self.options.platform = platform;
        self.local.overlay = Overlay::None;
        self.ctx.request_repaint();
    }

    pub fn notify(&mut self, message: impl Into<String>) {
        self.local.notice = Some((message.into(), self.ctx.input(|i| i.time) + 2.6));
        self.ctx.request_repaint();
    }

    pub fn upsert(&mut self, item: Item) -> Result<(), String> {
        self.session.upsert(item)?;
        self.local.sheet.totals = None;
        self.local.sheet.undo.clear();
        self.ctx.request_repaint();
        Ok(())
    }

    pub fn rows_painted(&self) -> usize {
        self.local.rows_painted
    }
    pub fn plan(&self) -> Plan {
        self.plan
    }
    pub fn snapshot(&self) -> serde_json::Value {
        let s = &self.session;
        serde_json::json!({
            "reducedMotion":self.local.reduced_motion, "checked":self.local.sheet.checked.len(),
            "columnWidths":self.local.sheet.widths, "columns":self.local.sheet.order,
            "chart":self.local.chart.kind.or(s.spec().chart.as_ref().map(|c|c.kind)),
            "metric":self.local.chart.metric.as_ref().or(s.spec().chart.as_ref().map(|c|&c.metric)),
            "theme": self.theme, "density":self.density, "presentation":s.spec().presentation, "platform": self.plan.platform, "layout":format!("{:?}",self.plan.layout),
            "view":s.view().id, "query": s.query(), "count":s.len(),
            "selected":s.selected().map(|x| &x.id), "open":s.is_open(),
            "form":s.form.as_ref().map(|f| &s.spec().commands[f.command].id),
            "deck":if let Overlay::Deck(n)=self.local.overlay { Some(n) } else { None },
            "rowsPainted":self.rows_painted(), "frames":self.local.frames,
            "sort":s.sort_key(),"reversed":s.reversed(),"first":s.row(0).map(|x|&x.id)
        })
    }

    pub fn show(&mut self, ui: &mut Ui) -> Option<Event> {
        if self.options.preview && ui.input(|i| i.key_pressed(Key::F6)) {
            self.set_theme(match self.theme {
                Theme::Light => Theme::Dark,
                Theme::Dark => Theme::Forest,
                Theme::Forest => Theme::Plum,
                Theme::Plum => Theme::Contrast,
                Theme::Contrast => Theme::System,
                Theme::System => Theme::Light,
            });
        }
        if self.options.preview && ui.input(|i| i.key_pressed(Key::F7)) {
            self.set_density(if self.density == Density::Compact {
                Density::Comfortable
            } else {
                Density::Compact
            });
        }
        if self.theme == Theme::System
            && self.palette.dark != (self.ctx.system_theme() == Some(egui::Theme::Dark))
        {
            self.set_theme(Theme::System);
        }
        if let Some(message) = controls::receive_paste(ui.ctx(), self.local.sheet.active.as_ref()) {
            self.notify(message);
        }
        self.local.rows_painted = 0;
        self.local.frames += 1;
        let r = ui.max_rect();
        self.plan = Plan::resolve(self.options.platform, self.options.phone, r.width());
        let mut intent = Intent::None;
        let active = self.session.form.is_none() && matches!(self.local.overlay, Overlay::None);
        if active && self.local.sheet.editor.is_none() && !self.ctx.egui_wants_keyboard_input() {
            if self
                .ctx
                .input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Slash))
            {
                self.local.focus_search = true;
            } else if self.ctx.input(|i| i.key_pressed(Key::Escape)) {
                intent = Intent::Back;
            } else if self
                .ctx
                .input(|i| i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::ArrowUp))
            {
                let current = self.session.selected_row().unwrap_or(0);
                let next = if self.ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
                    current + 1
                } else {
                    current.saturating_sub(1)
                };
                if next < self.session.len() {
                    intent = Intent::Open(next);
                    self.local.scroll_to = Some(next);
                }
            }
        }

        let surface = {
            let mut view = Render {
                palette: self.palette,
                density: self.density,
                s: &self.session,
                state: &mut self.local,
                intent: &mut intent,
                plan: self.plan,
                options: self.options,
            };
            view.shell(ui, r)
        };
        self.overlays(ui, surface, &mut intent);
        self.apply(intent)
    }

    fn apply(&mut self, intent: Intent) -> Option<Event> {
        if matches!(intent, Intent::None) {
            return None;
        }
        self.ctx.request_repaint();
        if matches!(intent, Intent::Open(_) | Intent::Back | Intent::Navigate(_)) {
            self.local.transition =
                Some((self.ctx.input(|i| i.time), matches!(intent, Intent::Back)));
        }
        if matches!(intent, Intent::Edit(_) | Intent::Undo) {
            self.local.sheet.totals = None;
        }
        if matches!(
            intent,
            Intent::Navigate(_)
                | Intent::Search
                | Intent::Filter(_)
                | Intent::Command(_)
                | Intent::ActOn(..)
        ) {
            self.local.sheet.clear_selection();
        }
        if matches!(intent, Intent::Command(_) | Intent::ActOn(..)) {
            self.local.form_generation += 1;
            self.local.sheet.undo.clear();
        }
        match intent {
            Intent::Edit(edits) => match self.session.edit_cells(&edits) {
                Ok((event, undo)) => {
                    self.local.sheet.undo = undo;
                    if edits.len() == 1 {
                        self.notify("Cell updated");
                    } else {
                        self.notify(format!("Updated {} cells", edits.len()));
                    }
                    return Some(event);
                }
                Err(err) => self.notify(err),
            },
            Intent::Undo => {
                let inverse = std::mem::take(&mut self.local.sheet.undo);
                match self.session.edit_cells(&inverse) {
                    Ok((event, _)) => {
                        self.notify("Undid worksheet change");
                        return Some(event);
                    }
                    Err(err) => self.notify(err),
                }
            }
            Intent::ActOn(i, id) => {
                return self.session.invoke_on(&i, &id);
            }
            Intent::None => {}
            Intent::Switch(p) => self.set_platform(p),
            Intent::Back => self.session.back(),
            Intent::Search => {
                self.session.search(self.local.search.clone());
                self.local.reset_scroll = true;
            }
            Intent::Navigate(id) => {
                self.local.search.clear();
                self.local.reset_scroll = true;
                self.local.overlay = Overlay::None;
                return self.session.navigate(&id);
            }
            Intent::Filter(scope) => {
                self.session.filter(scope);
                self.local.reset_scroll = true;
            }
            Intent::Open(i) => return self.session.open(i),
            Intent::Reverse => {
                self.session.reverse();
                self.local.reset_scroll = true;
            }
            Intent::Sort(key) => {
                let _ = self.session.sort_by(&key);
                self.local.reset_scroll = true;
            }
            Intent::Command(id) => {
                self.local.overlay = Overlay::None;
                return self.session.invoke(&id);
            }
            Intent::Cancel => {
                self.session.form = None;
                self.local.overlay = Overlay::None;
            }
            Intent::Submit => return self.session.submit(),
        }
        None
    }
}

struct Render<'a> {
    palette: Palette,
    density: Density,
    s: &'a Session,
    state: &'a mut Local,
    intent: &'a mut Intent,
    plan: Plan,
    options: Options,
}

impl Render<'_> {
    fn invoke(&mut self, c: &Command) {
        *self.intent = Intent::Command(c.id.clone());
    }
    fn overlay(&mut self, ui: &Ui, overlay: Overlay) {
        self.state.overlay = overlay;
        ui.ctx().request_repaint();
    }
    fn ios(&self) -> bool {
        self.plan.platform == Platform::Ios
    }
    fn stacked(&self) -> bool {
        self.plan.layout == Layout::Stack
    }
    fn create(&self) -> Option<&Command> {
        self.s
            .spec()
            .commands
            .iter()
            .find(|c| c.placement == Placement::Create)
    }
}
