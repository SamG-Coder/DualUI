use dualui_core::Tone;
use egui::{
    text::{LayoutJob, TextWrapping},
    *,
};
pub use lucide_icons::Icon;

pub type Color = Color32;
pub const fn rgb(v: u32) -> Color {
    Color::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
pub const INK: Color = rgb(0x15223a);
pub const BODY: Color = rgb(0x35445d);
pub const SUB: Color = rgb(0x66758c);
pub const MUTED: Color = rgb(0x8794a8);
pub const RULE: Color = rgb(0xe1e6ee);
pub const SOFT: Color = rgb(0xf5f7fb);
pub const WHITE: Color = Color::WHITE;
pub const BLUE: Color = rgb(0x1261db);
pub const TINT: Color = rgb(0xe9f2ff);
pub const GOLD: Color = rgb(0xe19313);

pub fn colors(tone: Tone) -> (Color, Color) {
    let (bg, fg) = match tone {
        Tone::Blue => (0xdbeaff, 0x155bbf),
        Tone::Violet => (0xeee5ff, 0x7141bb),
        Tone::Teal => (0xcdf3ee, 0x007669),
        Tone::Rose => (0xffdfe9, 0xb33063),
        Tone::Amber => (0xffebd3, 0xab560e),
        Tone::Indigo => (0xe0e5ff, 0x4755b6),
        Tone::Green => (0xddf3da, 0x297940),
        Tone::Slate => (0xe3ebf5, 0x435671),
    };
    (rgb(bg), rgb(fg))
}

pub fn setup(ctx: &Context) {
    let mut fonts = FontDefinitions::empty();
    for (name, bytes, family) in [
        (
            "Inter",
            include_bytes!("../assets/Inter-Regular.ttf").as_slice(),
            FontFamily::Proportional,
        ),
        (
            "Strong",
            include_bytes!("../assets/Inter-SemiBold.ttf").as_slice(),
            FontFamily::Name("Strong".into()),
        ),
        (
            "Lucide",
            lucide_icons::LUCIDE_FONT_BYTES,
            FontFamily::Name("Lucide".into()),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        fonts.families.insert(family, vec![name.into()]);
    }
    fonts
        .families
        .insert(FontFamily::Monospace, vec!["Inter".into()]);
    ctx.set_fonts(fonts);
    ctx.set_theme(Theme::Light);
    ctx.global_style_mut(|s| {
        s.visuals.selection.bg_fill = rgb(0xb9d6ff);
        s.visuals.selection.stroke.color = BLUE;
        s.visuals.override_text_color = Some(INK);
        s.spacing.item_spacing = Vec2::ZERO;
        s.animation_time = 0.12;
    });
}

pub fn font(size: f32, bold: bool) -> FontId {
    if bold {
        FontId::new(size, FontFamily::Name("Strong".into()))
    } else {
        FontId::proportional(size)
    }
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w.max(0.), h.max(0.)))
}
pub fn child(ui: &mut Ui, r: Rect, id: &str) -> Ui {
    let mut pane = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(r)
            .layout(Layout::top_down(Align::Min)),
    );
    pane.set_clip_rect(ui.clip_rect().intersect(r));
    pane
}
pub fn fill(ui: &Ui, r: Rect, radius: u8, color: Color) {
    ui.painter().rect_filled(r, radius, color);
}
pub fn outline(ui: &Ui, r: Rect, radius: u8, color: Color) {
    ui.painter()
        .rect_stroke(r, radius, (1., color), StrokeKind::Inside);
}
pub fn hline(ui: &Ui, x: f32, y: f32, w: f32) {
    fill(ui, rect(x, y, w, 1.), 0, RULE);
}
pub fn vline(ui: &Ui, x: f32, y: f32, h: f32) {
    fill(ui, rect(x, y, 1., h), 0, RULE);
}
pub fn label(
    ui: &Ui,
    at: Pos2,
    anchor: Align2,
    value: &str,
    size: f32,
    bold: bool,
    color: Color,
) -> Rect {
    ui.painter()
        .text(at, anchor, value, font(size, bold), color)
}
pub fn line(ui: &Ui, bounds: Rect, value: &str, size: f32, bold: bool, color: Color) {
    if bounds.width() < 4. || value.is_empty() {
        return;
    }
    let mut job = LayoutJob::simple_singleline(value.to_owned(), font(size, bold), color);
    job.wrap = TextWrapping::truncate_at_width(bounds.width());
    let text = ui.painter().layout_job(job);
    ui.painter().galley(
        bounds.left_center() - vec2(0., text.size().y * 0.5),
        text,
        color,
    );
}
pub fn icon(ui: &Ui, at: Pos2, glyph: Icon, size: f32, color: Color) {
    ui.painter().text(
        at,
        Align2::CENTER_CENTER,
        char::from(glyph),
        FontId::new(size, FontFamily::Name("Lucide".into())),
        color,
    );
}
pub fn glyph(s: &str) -> Icon {
    Icon::try_from(s).unwrap_or(Icon::Circle)
}
pub fn hit(ui: &Ui, r: Rect, key: &str, name: &str) -> Response {
    let response = ui
        .interact(r, ui.make_persistent_id(key), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    if response.has_focus() && !response.hovered() {
        outline(ui, r.shrink(1.), 5, BLUE);
    }
    response
}

pub fn tool(ui: &Ui, r: Rect, key: &str, name: &str, glyph: Icon, color: Color) -> bool {
    let resp = hit(ui, r, key, name).on_hover_text(name);
    if resp.hovered() {
        fill(ui, r.shrink(3.), 6, SOFT);
    }
    icon(
        ui,
        r.center(),
        glyph,
        if r.width() >= 44. { 21. } else { 17. },
        color,
    );
    resp.clicked()
}
pub fn button(ui: &Ui, r: Rect, key: &str, name: &str, glyph: Icon, primary: bool) -> bool {
    let resp = hit(ui, r, key, name);
    let bg = match (primary, resp.hovered()) {
        (true, true) => rgb(0x0b51be),
        (true, false) => BLUE,
        (false, true) => SOFT,
        (false, false) => WHITE,
    };
    let fg = if primary { WHITE } else { BODY };
    fill(ui, r, 7, bg);
    if !primary {
        outline(ui, r, 7, rgb(0xd1dae7));
    }
    let w = ui
        .painter()
        .layout_no_wrap(name.to_owned(), font(14., true), fg)
        .size()
        .x;
    let x = (r.center().x - (w + 26.) * 0.5).max(r.left() + 10.);
    icon(ui, pos2(x + 9., r.center().y), glyph, 17., fg);
    line(
        ui,
        rect(x + 26., r.top(), r.right() - x - 32., r.height()),
        name,
        14.,
        true,
        fg,
    );
    resp.clicked()
}

pub fn avatar(ui: &Ui, at: Pos2, size: f32, name: &str, tone: Tone) {
    let (bg, fg) = colors(tone);
    ui.painter().circle_filled(at, size * 0.5, bg);
    let initials: String = name
        .split_whitespace()
        .take(2)
        .filter_map(|s| s.chars().next())
        .collect();
    label(
        ui,
        at,
        Align2::CENTER_CENTER,
        &initials.to_uppercase(),
        size * 0.36,
        true,
        fg,
    );
}

pub fn gradient(ui: &Ui, r: Rect, tl: Color, tr: Color, br: Color, bl: Color) {
    let mut mesh = Mesh::default();
    for (p, c) in [
        (r.left_top(), tl),
        (r.right_top(), tr),
        (r.right_bottom(), br),
        (r.left_bottom(), bl),
    ] {
        mesh.colored_vertex(p, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
}
pub fn logo(ui: &Ui, at: Pos2, scale: f32, a: Color, b: Color) {
    for (offset, c) in [(vec2(0., 0.), a), (vec2(11., 5.), b)] {
        let pts = [vec2(0., 5.), vec2(14., 0.), vec2(14., 21.), vec2(0., 26.)]
            .map(|p| at + (p + offset) * scale);
        ui.painter()
            .add(Shape::convex_polygon(pts.to_vec(), c, Stroke::NONE));
    }
}
