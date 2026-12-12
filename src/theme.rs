use crate::{Theme, paint::*};

/// Tokens for a presentation. Fixed document artwork keeps its original colours.
#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub ink: Color,
    pub body: Color,
    pub sub: Color,
    pub muted: Color,
    pub rule: Color,
    pub soft: Color,
    pub surface: Color,
    pub field: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub tint: Color,
    pub hover: Color,
    pub gold: Color,
    pub header: [Color; 2],
    pub dark: bool,
}

impl Palette {
    pub fn resolve(theme: Theme, ctx: &egui::Context) -> Self {
        let light = Self {
            ink: rgb(0x15223a),
            body: rgb(0x35445d),
            sub: rgb(0x5b6b81),
            muted: rgb(0x718097),
            rule: rgb(0xe1e6ee),
            soft: rgb(0xf5f7fb),
            surface: Color::WHITE,
            field: rgb(0xeaf0f8),
            accent: rgb(0x125bce),
            on_accent: Color::WHITE,
            tint: rgb(0xe4efff),
            hover: rgb(0xe9edf6),
            gold: rgb(0xbb7200),
            header: [rgb(0x10295e), rgb(0x1449a3)],
            dark: false,
        };
        match theme.resolved(ctx.system_theme() == Some(egui::Theme::Dark)) {
            Theme::Dark => Self {
                ink: rgb(0xf0f5ff),
                body: rgb(0xced8e9),
                sub: rgb(0xa4b3cc),
                muted: rgb(0x92a3bf),
                rule: rgb(0x33435b),
                soft: rgb(0x111a2a),
                surface: rgb(0x192437),
                field: rgb(0x27354d),
                accent: rgb(0x85beff),
                on_accent: rgb(0x071c3e),
                tint: rgb(0x203f64),
                hover: rgb(0x26354d),
                gold: rgb(0xffce6b),
                header: [rgb(0x080f1e), rgb(0x163560)],
                dark: true,
            },
            Theme::Forest => Self {
                ink: rgb(0x102f2a),
                body: rgb(0x264a42),
                sub: rgb(0x506d67),
                accent: rgb(0x006a57),
                soft: rgb(0xf1f7f4),
                rule: rgb(0xd5e5df),
                field: rgb(0xe6f1ed),
                tint: rgb(0xd5f2e5),
                hover: rgb(0xe1eee9),
                header: [rgb(0x07352e), rgb(0x006653)],
                ..light
            },
            Theme::Plum => Self {
                ink: rgb(0x2e1c42),
                body: rgb(0x504160),
                sub: rgb(0x6b587e),
                accent: rgb(0x7534b0),
                soft: rgb(0xf8f5fd),
                rule: rgb(0xe5ddef),
                field: rgb(0xefe9f8),
                tint: rgb(0xefe2ff),
                hover: rgb(0xece5f5),
                header: [rgb(0x361956), rgb(0x783d96)],
                ..light
            },
            Theme::Contrast => Self {
                ink: Color::WHITE,
                body: Color::WHITE,
                sub: Color::WHITE,
                muted: Color::WHITE,
                rule: rgb(0xc6ccda),
                soft: rgb(0x0f1113),
                surface: Color::BLACK,
                field: rgb(0x252933),
                accent: rgb(0xffed55),
                on_accent: Color::BLACK,
                tint: rgb(0x253e70),
                hover: rgb(0x333948),
                gold: rgb(0xffed55),
                header: [Color::BLACK, rgb(0x202637)],
                dark: true,
            },
            _ => light,
        }
    }
    pub fn apply(self, ctx: &egui::Context) {
        ctx.set_theme(if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        ctx.global_style_mut(|s| {
            s.visuals.selection.bg_fill = self.tint;
            s.visuals.selection.stroke.color = self.accent;
            s.visuals.override_text_color = Some(self.ink);
            s.visuals.widgets.noninteractive.bg_stroke.color = self.rule;
            s.visuals.faint_bg_color = self.hover;
            s.visuals.panel_fill = self.surface;
            s.spacing.item_spacing = egui::Vec2::ZERO;
            s.animation_time = 0.12;
        });
    }
}
