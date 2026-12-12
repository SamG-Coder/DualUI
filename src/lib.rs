//! Dual UI. Describe application concepts once, then mount on native or WebGPU WASM.
pub use dualui_core::*;
pub use egui;
mod collections;
mod detail;
#[cfg(not(target_arch = "wasm32"))]
mod native;
mod paint;
mod popups;
mod properties;
mod shell;
mod theme;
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
        self.local.rows_painted = 0;
        self.local.frames += 1;
        let r = ui.max_rect();
        self.plan = Plan::resolve(self.options.platform, self.options.phone, r.width());
        let mut intent = Intent::None;
        let active = self.session.form.is_none() && matches!(self.local.overlay, Overlay::None);
        if active && !self.ctx.egui_wants_keyboard_input() {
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
        match intent {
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
