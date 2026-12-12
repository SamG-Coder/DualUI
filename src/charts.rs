//! Chart and grid use the same filtered row order and stable item identities.
use super::*;
use egui::{Align2, CursorIcon, Pos2, Rect, Sense, Shape, Stroke, Vec2, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Default)]
pub(crate) struct ChartState {
    pub kind: Option<ChartKind>,
    pub metric: Option<String>,
    pub start: usize,
    pub zoom: usize,
    pub inspecting: Option<String>,
    since: Option<f64>,
    lifted: Option<String>,
}

impl ChartState {
    pub(crate) fn cancel(&mut self) {
        self.lifted = None;
        self.inspecting = None;
    }
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number { number, .. } => Some(*number as f64),
        Value::Progress { percent } => Some(*percent as f64),
        _ => None,
    }
}
fn exact(v: &Value) -> String {
    match v {
        Value::Number {
            prefix,
            suffix,
            number,
        } => {
            let raw = number.unsigned_abs().to_string();
            let mut s = String::new();
            for (i, c) in raw.chars().enumerate() {
                if i > 0 && (raw.len() - i).is_multiple_of(3) {
                    s.push(',');
                }
                s.push(c);
            }
            format!("{prefix}{}{s}{suffix}", if *number < 0 { "−" } else { "" })
        }
        Value::Progress { percent } => format!("{percent}%"),
        _ => v.text().to_owned(),
    }
}
fn compact(n: f64) -> String {
    if n.abs() >= 1e9 {
        format!("{:.1}B", n / 1e9)
    } else if n.abs() >= 1e6 {
        format!("{:.1}M", n / 1e6)
    } else if n.abs() >= 1e3 {
        format!("{:.1}k", n / 1e3)
    } else if n.fract().abs() > 0.01 {
        format!("{n:.1}")
    } else {
        format!("{n:.0}")
    }
}

/// Fill an annular sector with transparent inner and outer fringe vertices.
/// Hit testing uses the same radial boundaries, angular gap and animated endpoints.
#[derive(Clone, Copy)]
struct Sector {
    center: Pos2,
    radius: f32,
    lo: f32,
    hi: f32,
}
impl Sector {
    fn contains(self, p: Pos2) -> bool {
        let d = p - self.center;
        let a = (d.angle() + FRAC_PI_2).rem_euclid(TAU);
        (self.radius * 0.62..=self.radius).contains(&d.length()) && a >= self.lo && a < self.hi
    }
    fn draw(self, ui: &Ui, color: Color) {
        if self.hi <= self.lo {
            return;
        }
        let n = ((self.hi - self.lo) * self.radius / 4.)
            .ceil()
            .clamp(3., 200.) as u32;
        let mut mesh = egui::Mesh::default();
        let aa = 1. / ui.ctx().pixels_per_point();
        for step in 0..=n {
            let a = self.lo + (self.hi - self.lo) * step as f32 / n as f32;
            let dir = Vec2::angled(a - FRAC_PI_2);
            for (r, c) in [
                (self.radius * 0.62 - aa, Color::TRANSPARENT),
                (self.radius * 0.62, color),
                (self.radius, color),
                (self.radius + aa, Color::TRANSPARENT),
            ] {
                mesh.colored_vertex(self.center + dir * r, c);
            }
            if step != 0 {
                for j in 0..3 {
                    let k = 4 * (step - 1) + j;
                    mesh.add_triangle(k, k + 1, k + 4);
                    mesh.add_triangle(k + 1, k + 5, k + 4);
                }
            }
        }
        ui.painter().add(Shape::mesh(mesh));
    }
}
struct Point<'a> {
    index: usize,
    row: &'a Item,
    v: &'a Value,
    n: f64,
    other: Option<&'a Value>,
}

impl Render<'_> {
    pub(crate) fn chart(&mut self, ui: &mut Ui, bounds: Rect) {
        let pal = self.palette;
        let r = bounds.shrink2(vec2(14., 6.));
        fill(ui, r, 12, pal.soft);
        outline(ui, r, 12, pal.rule);
        let spec = self.s.spec().chart.as_ref().unwrap();
        let state = &mut self.state.chart;
        state.inspecting = None;
        let mut mode = state.kind.unwrap_or(spec.kind);
        let mut key = state.metric.clone().unwrap_or_else(|| spec.metric.clone());
        let first = self.s.row(0).unwrap();
        let entries: Vec<_> = self
            .s
            .spec()
            .properties
            .iter()
            .filter(|p| first.values.get(&p.id).and_then(number).is_some())
            .collect();
        if !entries.iter().any(|p| p.id == key) {
            key = spec.metric.clone();
        }
        if self.state.reset_scroll || state.start >= self.s.len() {
            state.start = 0;
            state.since = None;
        }
        let mut x = r.right() - 7.;
        let y = r.top() + 24.;
        for (kind, name, g) in [
            (ChartKind::Donut, "Donut", Icon::ChartPie),
            (ChartKind::Bar, "Bars", Icon::ChartColumn),
            (ChartKind::Line, "Line", Icon::ChartLine),
        ] {
            x -= 36.;
            let b = rect(x, y - 17., 34., 34.);
            if kind == mode {
                fill(ui, b, 7, pal.tint);
            }
            if tool(
                ui,
                b,
                name,
                name,
                g,
                if mode == kind { pal.accent } else { pal.sub },
            ) {
                mode = kind;
                state.start = 0;
                state.since = None;
                ui.ctx().request_repaint();
            }
        }
        let page = |kind: ChartKind, zoom: usize| {
            if kind == ChartKind::Donut {
                6
            } else {
                12 >> zoom.min(2)
            }
        };
        let old_count = page(mode, state.zoom);
        x -= 36.;
        let more = rect(x, y - 17., 34., 34.);
        let extra = hit(ui, more, "chart-options", "More charts, zoom and pan");
        if extra.hovered()
            || matches!(
                mode,
                ChartKind::Multi | ChartKind::Stacked | ChartKind::Scatter
            )
        {
            fill(ui, more, 7, pal.tint);
        }
        icon(ui, more.center(), Icon::Ellipsis, 19., pal.accent);
        egui::Popup::menu(&extra).show(|ui| {
            controls::menu_style(ui);
            if entries.len() > 1 {
                for (kind, label) in [
                    (ChartKind::Multi, "Compare lines"),
                    (ChartKind::Stacked, "Stacked bars"),
                    (ChartKind::Scatter, "Scatter plot"),
                ] {
                    if ui.selectable_label(kind == mode, label).clicked() {
                        mode = kind;
                        state.since = None;
                        state.start = 0;
                        ui.close();
                    }
                }
                ui.separator();
            }
            if mode != ChartKind::Donut {
                if ui
                    .add_enabled(state.zoom < 2, egui::Button::new("Zoom in"))
                    .clicked()
                {
                    state.zoom += 1;
                    ui.close();
                }
                if ui
                    .add_enabled(state.zoom > 0, egui::Button::new("Zoom out"))
                    .clicked()
                {
                    state.zoom -= 1;
                    ui.close();
                }
            }
            if ui.button("Reset view").clicked() {
                state.start = 0;
                state.zoom = 0;
                mode = spec.kind;
                key = spec.metric.clone();
                state.since = None;
                ui.close();
            }
        });
        let count = page(mode, state.zoom);
        if old_count != count {
            state.start = 0;
        }
        if self.s.len() > count {
            for (next, g) in [(true, Icon::ChevronRight), (false, Icon::ChevronLeft)] {
                x -= if r.width() < 350. { 26. } else { 32. };
                if tool(
                    ui,
                    rect(x, y - 16., if r.width() < 350. { 26. } else { 32. }, 32.),
                    if next { "next-data" } else { "prev-data" },
                    if next {
                        "Next points"
                    } else {
                        "Previous points"
                    },
                    g,
                    pal.body,
                ) {
                    state.start = if next {
                        if state.start + count >= self.s.len() {
                            0
                        } else {
                            state.start + count
                        }
                    } else if state.start == 0 {
                        (self.s.len() - 1) / count * count
                    } else {
                        state.start.saturating_sub(count)
                    };
                    state.since = None;
                }
            }
        }
        let b = rect(r.left() + 7., y - 17., x - r.left() - 9., 34.);
        if entries.len() > 1 {
            let response = hit(ui, b, "metric", "Switch metric");
            if response.hovered() {
                fill(ui, b, 6, pal.hover);
            }
            if b.width() > 103. {
                icon(
                    ui,
                    b.left_center() + vec2(14., 0.),
                    Icon::ArrowLeftRight,
                    15.,
                    pal.accent,
                );
            }
            if response.clicked() {
                let n = entries.iter().position(|p| p.id == key).unwrap_or(0);
                key = entries[(n + 1) % entries.len()].id.clone();
                state.since = None;
                ui.ctx().request_repaint();
            }
        }
        let name = entries
            .iter()
            .find(|p| p.id == key)
            .map_or("Metric", |p| p.label.as_str());
        let paired = matches!(
            mode,
            ChartKind::Multi | ChartKind::Stacked | ChartKind::Scatter
        );
        let second = entries
            .iter()
            .find(|p| p.id != key)
            .copied()
            .filter(|_| paired);
        let alt = colors(ui, Tone::Teal).1;
        let pad = if entries.len() > 1 && b.width() > 103. {
            30.
        } else {
            5.
        };
        let text = if let Some(other) = second {
            format!("{name}  /  {}", other.label)
        } else {
            name.to_owned()
        };
        line(
            ui,
            rect(b.left() + pad, b.top(), b.width() - pad, 34.),
            &text,
            13.5,
            true,
            pal.ink,
        );
        state.kind = Some(mode);
        state.metric = Some(key.clone());
        let time = ui.input(|i| i.time);
        let progress = if self.state.reduced_motion {
            1.
        } else {
            ((time - *state.since.get_or_insert(time)) / 0.26).clamp(0., 1.) as f32
        };
        if progress < 1. {
            ui.ctx().request_repaint();
        }
        let t = 1. - (1. - progress).powi(3);
        let area = rect(
            r.left() + 12.,
            r.top() + 49.,
            r.width() - 24.,
            r.height() - 60.,
        );
        let plot = rect(
            area.left() + 44.,
            area.top() + 10.,
            area.width() - 51.,
            area.height() - 35.,
        );
        let chart_rect = if mode == ChartKind::Donut {
            rect(area.left(), area.top(), area.width() * 0.495, area.height())
        } else {
            area
        };
        let resp = ui.interact(
            chart_rect,
            ui.make_persistent_id("chart-data"),
            Sense::click_and_drag(),
        );
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &text));
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let inside = pointer.filter(|p| {
            chart_rect.contains(*p) && (resp.contains_pointer() || resp.dragged() || resp.clicked())
        });
        if self.s.len() > count && inside.is_some() {
            let advance = ui.input(|i| i.smooth_scroll_delta.x);
            if advance.abs() > 2. {
                state.start = state
                    .start
                    .saturating_add_signed(if advance > 0. { -1 } else { 1 })
                    .min(self.s.len() - count);
            }
        }
        let end = (state.start + count).min(self.s.len());
        let points: Vec<_> = (state.start..end)
            .filter_map(|i| {
                let row = self.s.row(i)?;
                let v = row.values.get(&key)?;
                Some(Point {
                    index: i,
                    row,
                    v,
                    n: number(v)?,
                    other: second.and_then(|p| row.values.get(&p.id)),
                })
            })
            .collect();
        if points.is_empty() {
            return;
        }
        let mut hovered = None;
        let mut clicked = None;
        let mut share = None;
        let data = &points;

        if mode == ChartKind::Donut {
            let total: f64 = data.iter().map(|d| d.n).sum();
            if total <= 0. || data.iter().any(|d| d.n < 0.) {
                line(
                    ui,
                    area,
                    "Choose bars for zero or negative totals",
                    13.,
                    false,
                    pal.sub,
                );
                return;
            }
            let radius = (area.height() * 0.46).min(area.width() * 0.217);
            let center = chart_rect.center();
            let height = (area.height() / data.len() as f32).min(40.);
            let mut angle = 0.;
            let mut used = Vec::new();
            let distinct = [
                Tone::Blue,
                Tone::Teal,
                Tone::Violet,
                Tone::Amber,
                Tone::Rose,
                Tone::Indigo,
                Tone::Slate,
            ];
            for (j, p) in data.iter().enumerate() {
                let row = p.row;
                let ratio = (p.n / total) as f32;
                let tone = if used.contains(&row.tone) {
                    *distinct
                        .iter()
                        .find(|c| !used.contains(c))
                        .unwrap_or(&row.tone)
                } else {
                    row.tone
                };
                used.push(tone);
                let color = colors(ui, tone).1;
                let span = ratio * TAU;
                let gap = if ratio >= 1. {
                    0.
                } else {
                    (1.3 / radius).min(span * 0.12)
                };
                let sector = Sector {
                    center,
                    radius,
                    lo: (angle + gap) * t,
                    hi: (angle + span - gap) * t,
                };
                angle += span;
                let legend = rect(
                    area.left() + area.width() * 0.5,
                    area.center().y + (j as f32 - data.len() as f32 / 2.) * height,
                    area.width() * 0.5,
                    height,
                );
                let action = ui
                    .interact(
                        legend,
                        ui.make_persistent_id(("legend", &row.id)),
                        Sense::click_and_drag(),
                    )
                    .on_hover_cursor(CursorIcon::Grab);
                action.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, &row.title)
                });
                self.state
                    .drag
                    .source(&action, || interaction::DragObject::record(row));
                let over = inside.is_some_and(|pos| sector.contains(pos));
                let hot = over || action.hovered() || action.is_pointer_button_down_on();
                if hot {
                    hovered = Some(j);
                    share = Some(ratio);
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if action.clicked() {
                    clicked = Some(j);
                }
                let selected = self.s.selected().is_some_and(|x| x.id == row.id);
                let active = selected || hot;
                if active {
                    fill(ui, legend.shrink2(vec2(0., 1.)), 6, pal.tint);
                }
                interaction::reorder_target(
                    &mut self.state.drag,
                    self.s,
                    ui,
                    legend,
                    row,
                    self.intent,
                    pal,
                );
                let weight = ui
                    .ctx()
                    .animate_bool_responsive(action.id.with("over"), hot);
                sector.draw(ui, color.lerp_to_gamma(pal.ink, weight * 0.17));
                if active && span > 0. {
                    let steps = (span * 26.).ceil().max(3.) as usize;
                    let path = (0..=steps)
                        .map(|k| {
                            center
                                + Vec2::angled(
                                    sector.lo + (sector.hi - sector.lo) * k as f32 / steps as f32
                                        - FRAC_PI_2,
                                ) * (radius + 3.5)
                        })
                        .collect();
                    ui.painter().add(Shape::line(
                        path,
                        Stroke::new(if hot { 3. } else { 1.7 }, color),
                    ));
                }
                ui.painter()
                    .circle_filled(legend.left_center() + vec2(9., 0.), 4.5, color);
                line(
                    ui,
                    rect(
                        legend.left() + 20.,
                        legend.top(),
                        legend.width() - 68.,
                        height,
                    ),
                    &row.title,
                    12.5,
                    active,
                    pal.body,
                );
                label(
                    ui,
                    legend.right_center() - vec2(6., 0.),
                    Align2::RIGHT_CENTER,
                    &format!("{:.0}%", ratio * 100.),
                    12.,
                    true,
                    pal.ink,
                );
            }
            let middle = hovered.map_or(total, |j| data[j].n);
            let prefix = match data[0].v {
                Value::Number { prefix, .. } if prefix.len() < 3 => prefix.as_str(),
                _ => "",
            };
            let text = format!("{prefix}{}", compact(middle));
            let size = (radius * 1.03 / (text.chars().count() as f32 * 0.58)).clamp(9., 19.);
            label(
                ui,
                center - vec2(0., if radius > 50. { 7. } else { 0. }),
                Align2::CENTER_CENTER,
                &text,
                size,
                true,
                pal.ink,
            );
            if radius > 50. {
                let sub = if let Some(ratio) = share {
                    format!("{:.1}%", ratio * 100.)
                } else {
                    "Total".into()
                };
                label(
                    ui,
                    center + vec2(0., 12.),
                    Align2::CENTER_CENTER,
                    &sub,
                    11.,
                    false,
                    pal.sub,
                );
            }
        } else {
            let stack = mode == ChartKind::Stacked;
            let scatter = mode == ChartKind::Scatter;
            let bounds = |d: &Point<'_>| {
                let b = d.other.and_then(number).unwrap_or_default();
                if scatter {
                    [0., d.n, 0.]
                } else if stack {
                    [0., d.n, d.n + b]
                } else {
                    [0., d.n, b]
                }
            };
            let low = data.iter().flat_map(bounds).fold(0f64, f64::min);
            let high = data.iter().flat_map(bounds).fold(low + 1., f64::max);
            let to_y = |v: f64| plot.bottom() - ((v - low) / (high - low)) as f32 * plot.height();
            let base = to_y(0.);
            let ticks = if plot.height() < 120. { 2 } else { 4 };
            for j in 0..=ticks {
                let v = low + (high - low) * f64::from(j) / f64::from(ticks);
                let y = to_y(v);
                hline(ui, plot.left(), y, plot.width());
                label(
                    ui,
                    pos2(plot.left() - 7., y),
                    Align2::RIGHT_CENTER,
                    &compact(v),
                    11.,
                    false,
                    pal.sub,
                );
            }
            let step = plot.width() / data.len() as f32;
            let min_x = data
                .iter()
                .filter_map(|d| d.other.and_then(number))
                .fold(f64::INFINITY, f64::min);
            let max_x = data
                .iter()
                .filter_map(|d| d.other.and_then(number))
                .fold(f64::NEG_INFINITY, f64::max);
            if scatter && second.is_some() {
                for n in 0..=4 {
                    let f = n as f64 / 4.;
                    label(
                        ui,
                        pos2(
                            plot.left() + 9. + f as f32 * (plot.width() - 18.),
                            plot.bottom() + 15.,
                        ),
                        Align2::CENTER_CENTER,
                        &compact(min_x + f * (max_x - min_x)),
                        11.,
                        false,
                        pal.sub,
                    );
                }
            }
            let mut previous: Option<Pos2> = None;
            let mut prior_alt = None;
            let mut closest = 26.;
            for (j, d) in data.iter().enumerate() {
                let b = rect(
                    plot.left() + j as f32 * step,
                    plot.top() - 7.,
                    step,
                    plot.height() + 29.,
                );
                let second_value = d.other.and_then(number).unwrap_or_default();
                let x = if scatter && d.other.is_some() {
                    plot.left()
                        + 9.
                        + ((second_value - min_x) / (max_x - min_x).max(1.)) as f32
                            * (plot.width() - 18.)
                } else {
                    b.center().x
                };
                let p = pos2(x, to_y(d.n * f64::from(t)));
                let q = pos2(
                    x,
                    to_y((second_value + if stack { d.n } else { 0. }) * f64::from(t)),
                );
                let hot = inside.is_some_and(|pointer| {
                    if scatter {
                        let dist = p.distance(pointer);
                        if dist < closest {
                            closest = dist;
                            true
                        } else {
                            false
                        }
                    } else {
                        b.contains(pointer)
                    }
                });
                if hot {
                    hovered = Some(j);
                    ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                    if !scatter {
                        ui.painter().line_segment(
                            [pos2(x, plot.top()), pos2(x, plot.bottom())],
                            (1., pal.muted),
                        );
                    }
                }
                let active = hot
                    || self
                        .s
                        .selected()
                        .is_some_and(|selected| selected.id == d.row.id);
                if mode == ChartKind::Bar || stack {
                    let bar = rect(
                        x - step * 0.31,
                        p.y.min(base),
                        step * 0.62,
                        (base - p.y).abs(),
                    );
                    fill(
                        ui,
                        bar,
                        4,
                        if active {
                            pal.accent
                        } else {
                            pal.accent.lerp_to_gamma(pal.surface, 0.27)
                        },
                    );
                    if stack {
                        fill(
                            ui,
                            rect(bar.left(), q.y.min(p.y), bar.width(), (q.y - p.y).abs()),
                            3,
                            alt,
                        );
                    }
                } else {
                    if let Some(last) = previous
                        && !scatter
                    {
                        if !paired {
                            let mut mesh = egui::Mesh::default();
                            for v in [last, p, pos2(p.x, base), pos2(last.x, base)] {
                                mesh.colored_vertex(v, pal.accent.gamma_multiply(0.12));
                            }
                            mesh.add_triangle(0, 1, 2);
                            mesh.add_triangle(0, 2, 3);
                            ui.painter().add(Shape::mesh(mesh));
                        }
                        ui.painter().line_segment([last, p], (2.5, pal.accent));
                    }
                    if mode == ChartKind::Multi {
                        if let Some(last) = prior_alt {
                            ui.painter().line_segment([last, q], (2., alt));
                        }
                        ui.painter().circle(q, 3., pal.surface, (2., alt));
                        prior_alt = Some(q);
                    }
                    previous = Some(p);
                    ui.painter().circle(
                        p,
                        if active {
                            5.5
                        } else if scatter {
                            4.
                        } else {
                            3.
                        },
                        if scatter { pal.accent } else { pal.surface },
                        (2.5, pal.accent),
                    );
                }
                if !scatter && (step >= 38. || j % 2 == 0) {
                    let text: String = if d.row.meta.is_empty() {
                        if d.row.title.len() == 5 && d.row.title.as_bytes()[2] == b':' {
                            d.row.title.chars().take(2).collect()
                        } else {
                            d.row.title.chars().take(3).collect()
                        }
                    } else {
                        d.row.meta.chars().take(4).collect()
                    };
                    label(
                        ui,
                        pos2(p.x, plot.bottom() + 15.),
                        Align2::CENTER_CENTER,
                        &text,
                        11.,
                        active,
                        if active { pal.accent } else { pal.sub },
                    );
                }
            }
        }
        if let Some(j) = hovered {
            let d = &data[j];
            state.inspecting = Some(d.row.id.clone());
            let mut detail = format!("{name}   {}", exact(d.v));
            if let Some(ratio) = share {
                detail.push_str(&format!("   ·   {:.1}% of total", ratio * 100.));
            }
            if let (Some(col), Some(v)) = (second, d.other) {
                detail.push_str(&format!("\n{}   {}", col.label, exact(v)));
            }
            if let Some(pos) = pointer {
                interaction::inspect(ui, resp.id.with(j), pos, d.row.title.clone(), detail);
            }
            if resp.clicked() {
                clicked = Some(j);
            }
            if resp.is_pointer_button_down_on() && state.lifted.is_none() {
                state.lifted = Some(d.row.id.clone());
            }
        }
        if resp.dragged()
            && pointer.is_some_and(|p| !area.expand(6.).contains(p))
            && let Some(item) = state.lifted.as_ref().and_then(|id| self.s.item(id))
        {
            self.state.drag.lift(interaction::DragObject::record(item));
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            state.lifted = None;
        }
        if resp.has_focus()
            && ui.input(|i| i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowRight))
        {
            let current = data
                .iter()
                .position(|d| self.s.selected().is_some_and(|x| d.row.id == x.id))
                .unwrap_or(0);
            clicked = Some(if ui.input(|i| i.key_pressed(Key::ArrowLeft)) {
                current.saturating_sub(1)
            } else {
                (current + 1).min(data.len() - 1)
            });
        }
        if let Some(j) = clicked {
            *self.intent = Intent::Open(data[j].index);
            self.state.scroll_to = Some(data[j].index);
        }
    }
}
