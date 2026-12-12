//! Small multiples of the same records as the grid. Bound chart work by the viewport.
use super::*;
use egui::{Align2, Rect, Shape, Stroke, pos2, vec2};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Default)]
pub(crate) struct ChartState {
    pub kind: Option<ChartKind>,
    pub metric: Option<String>,
    start: usize,
    since: Option<f64>,
}

fn number(value: &Value) -> Option<f64> {
    match value {
        Value::Number { number, .. } => Some(*number as f64),
        Value::Progress { percent } => Some(*percent as f64),
        _ => None,
    }
}
fn compact(n: f64) -> String {
    if n.abs() >= 1e6 {
        format!("{:.1}M", n / 1e6)
    } else if n.abs() >= 1e3 {
        format!("{:.1}k", n / 1e3)
    } else {
        format!("{n:.0}")
    }
}

impl Render<'_> {
    pub(crate) fn chart(&mut self, ui: &mut Ui, bounds: Rect) {
        let pal = self.palette;
        let r = bounds.shrink2(vec2(14., 6.));
        fill(ui, r, 12, pal.soft);
        outline(ui, r, 12, pal.rule);
        let chart = self.s.spec().chart.as_ref().unwrap();
        let state = &mut self.state.chart;
        let mut mode = state.kind.unwrap_or(chart.kind);
        let mut key = state.metric.clone().unwrap_or_else(|| chart.metric.clone());
        let first = self.s.row(0).unwrap();
        let entries: Vec<_> = self
            .s
            .spec()
            .properties
            .iter()
            .filter(|prop| first.values.get(&prop.id).and_then(number).is_some())
            .collect();
        let count = if mode == ChartKind::Donut { 6 } else { 12 };
        if self.state.reset_scroll || state.start >= self.s.len() {
            state.start = 0;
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
            if mode == kind {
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
        if self.s.len() > count {
            x -= 32.;
            if tool(
                ui,
                rect(x, y - 16., 32., 32.),
                "next-data",
                "Next points",
                Icon::ChevronRight,
                pal.body,
            ) {
                state.start = if state.start + count >= self.s.len() {
                    0
                } else {
                    state.start + count
                };
                state.since = None;
            }
            x -= 32.;
            if tool(
                ui,
                rect(x, y - 16., 32., 32.),
                "prev-data",
                "Previous points",
                Icon::ChevronLeft,
                pal.body,
            ) {
                state.start = if state.start == 0 {
                    (self.s.len() - 1) / count * count
                } else {
                    state.start.saturating_sub(count)
                };
                state.since = None;
            }
        }
        let b = rect(r.left() + 7., y - 17., x - r.left() - 11., 34.);
        let name = entries
            .iter()
            .find(|p| p.id == key)
            .map_or("Metric", |p| &p.label);
        if entries.len() > 1 {
            let response = hit(ui, b, "metric", name).on_hover_text("Switch metric");
            if response.hovered() {
                fill(ui, b, 6, pal.hover)
            }
            icon(
                ui,
                b.left_center() + vec2(14., 0.),
                Icon::ArrowLeftRight,
                15.,
                pal.accent,
            );
            if response.clicked() {
                let n = entries.iter().position(|p| p.id == key).unwrap_or(0);
                key = entries[(n + 1) % entries.len()].id.clone();
                state.since = None;
                ui.ctx().request_repaint();
            }
        }
        line(
            ui,
            rect(
                b.left() + if entries.len() > 1 { 30. } else { 8. },
                b.top(),
                b.width() - 34.,
                34.,
            ),
            name,
            14.,
            true,
            pal.ink,
        );
        state.kind = Some(mode);
        state.metric = Some(key.clone());
        let time = ui.input(|i| i.time);
        let progress = if self.state.reduced_motion {
            1.
        } else {
            ((time - *state.since.get_or_insert(time)) / 0.28).clamp(0., 1.) as f32
        };
        if progress < 1. {
            ui.ctx().request_repaint();
        }
        let t = 1. - (1. - progress).powi(3);
        let end = (state.start + if mode == ChartKind::Donut { 6 } else { 12 }).min(self.s.len());
        let data: Vec<_> = (state.start..end)
            .filter_map(|i| {
                let row = self.s.row(i)?;
                let v = row.values.get(&key)?;
                Some((i, row, number(v)?, v))
            })
            .collect();
        if data.is_empty() {
            return;
        }
        let area = rect(
            r.left() + 12.,
            r.top() + 49.,
            r.width() - 24.,
            r.height() - 60.,
        );
        if mode == ChartKind::Donut {
            let total: f64 = data.iter().map(|d| d.2).sum();
            if total <= 0. || data.iter().any(|d| d.2 < 0.) {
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
            let radius = (area.height() * 0.45).min(area.width() * 0.22);
            let center = pos2(area.left() + area.width() * 0.245, area.center().y);
            let mut angle = 0.;
            let pointer = ui.input(|i| i.pointer.hover_pos()).map(|p| p - center);
            let height = (area.height() / data.len() as f32).min(37.);
            for (j, &(i, row, n, _)) in data.iter().enumerate() {
                let share = (n / total) as f32;
                let span = share * TAU;
                let (_, color) = colors(ui, row.tone);
                let legend = rect(
                    area.left() + area.width() * 0.50,
                    area.center().y + (j as f32 - data.len() as f32 / 2.) * height,
                    area.width() * 0.5,
                    height,
                );
                let resp = hit(ui, legend, &format!("legend-{i}"), &row.title);
                let over = pointer.is_some_and(|p| {
                    let a = (p.angle() + FRAC_PI_2).rem_euclid(TAU);
                    p.length() > radius * 0.57
                        && p.length() <= radius
                        && a >= angle
                        && a < angle + span
                });
                let selected = self.s.selected().is_some_and(|x| x.id == row.id);
                let highlight = selected || resp.hovered() || over;
                if highlight {
                    fill(ui, legend, 5, pal.tint);
                }
                if over {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if resp.clicked()
                    || (over
                        && ui.rect_contains_pointer(area)
                        && ui.input(|p| p.pointer.primary_clicked()))
                {
                    *self.intent = Intent::Open(i);
                    self.state.scroll_to = Some(i);
                }
                let steps = (span * 16.).ceil().max(2.) as usize;
                let points = (0..=steps)
                    .map(|k| {
                        let a = angle + (span - 0.024).max(0.) * k as f32 / steps as f32;
                        center + egui::Vec2::angled(a * t - FRAC_PI_2) * radius * 0.78
                    })
                    .collect();
                if span > 0. && t > 0. {
                    ui.painter().add(Shape::line(
                        points,
                        Stroke::new(radius * if highlight { 0.43 } else { 0.32 }, color),
                    ));
                }
                angle += span;
                ui.painter()
                    .circle_filled(legend.left_center() + vec2(9., 0.), 4., color);
                line(
                    ui,
                    rect(
                        legend.left() + 20.,
                        legend.top(),
                        legend.width() - 66.,
                        height,
                    ),
                    &row.title,
                    12.,
                    highlight,
                    pal.body,
                );
                label(
                    ui,
                    legend.right_center() - vec2(5., 0.),
                    Align2::RIGHT_CENTER,
                    &format!("{:.0}%", share * 100.),
                    12.,
                    true,
                    pal.ink,
                );
            }
            label(
                ui,
                center,
                Align2::CENTER_CENTER,
                &compact(total),
                if radius < 65. { 12. } else { 18. },
                true,
                pal.ink,
            );
            return;
        }
        let plot = rect(
            area.left() + 44.,
            area.top() + 10.,
            area.width() - 51.,
            area.height() - 35.,
        );
        let low = data.iter().fold(0f64, |a, x| a.min(x.2));
        let high = data.iter().fold(0f64, |a, x| a.max(x.2)).max(low + 1.);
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
        let mut previous: Option<egui::Pos2> = None;
        for (j, &(i, row, n, v)) in data.iter().enumerate() {
            let b = rect(
                plot.left() + j as f32 * step,
                plot.top() - 6.,
                step,
                plot.height() + 31.,
            );
            let resp = hit(ui, b, &format!("point-{i}"), &row.title);
            let selected = self.s.selected().is_some_and(|x| x.id == row.id);
            let active = resp.hovered() || selected;
            let p = pos2(b.center().x, to_y(n * f64::from(t)));
            if resp.hovered() {
                fill(ui, b, 4, pal.tint);
            }
            if mode == ChartKind::Bar {
                let bar = rect(
                    p.x - step * 0.31,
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
                        pal.accent.lerp_to_gamma(pal.surface, 0.25)
                    },
                );
            } else {
                if let Some(q) = previous {
                    let mut mesh = egui::Mesh::default();
                    for pt in [q, p, pos2(p.x, base), pos2(q.x, base)] {
                        mesh.colored_vertex(pt, pal.accent.gamma_multiply(0.12));
                    }
                    mesh.add_triangle(0, 1, 2);
                    mesh.add_triangle(0, 2, 3);
                    ui.painter().add(Shape::mesh(mesh));
                    ui.painter().line_segment([q, p], (2.5, pal.accent));
                }
                previous = Some(p);
                ui.painter().circle(
                    p,
                    if active { 5. } else { 3. },
                    pal.surface,
                    (2.5, pal.accent),
                );
            }
            if step >= 38. || j % 2 == 0 {
                let text: String = if row.meta.is_empty() {
                    row.title.chars().take(3).collect()
                } else {
                    row.meta.chars().take(4).collect()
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
            if resp.clicked() {
                *self.intent = Intent::Open(i);
                self.state.scroll_to = Some(i);
            }
            if resp.hovered() {
                let value = match v {
                    Value::Number {
                        number,
                        prefix,
                        suffix,
                    } => format!("{prefix}{number}{suffix}"),
                    _ => format!("{n}%"),
                };
                resp.on_hover_text_at_pointer(format!("{}  ·  {value}", row.title));
            }
        }
    }
}
