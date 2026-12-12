//! Structured items share one typed value painter across the grid, phone list and detail.
use super::*;
use egui::{Align2, Rect, pos2, vec2};

pub(crate) fn value(pal: Palette, ui: &Ui, b: Rect, v: Option<&Value>, size: f32) {
    match v {
        Some(Value::Number {
            number,
            prefix,
            suffix,
        }) => line(
            ui,
            b,
            &format!("{prefix}{number}{suffix}"),
            size,
            false,
            pal.body,
        ),
        None => line(ui, b, "—", size, false, pal.muted),
        Some(Value::Text(text)) => line(ui, b, text, size, false, pal.body),
        Some(Value::Badge { label, tone }) => {
            let (bg, fg) = colors(ui, *tone);
            let width = (ui
                .painter()
                .layout_no_wrap(label.clone(), font(size - 1., true), fg)
                .size()
                .x
                + 18.)
                .min(b.width());
            let badge = rect(b.left(), b.center().y - 12., width, 24.);
            fill(ui, badge, 6, bg);
            line(ui, badge.shrink2(vec2(8., 0.)), label, size - 1., true, fg);
        }
        Some(Value::Progress { percent }) => {
            let w = (b.width() - 44.).max(0.);
            if w > 8. {
                let bar = rect(b.left(), b.center().y - 3., w, 6.);
                fill(ui, bar, 3, pal.rule);
                fill(
                    ui,
                    rect(bar.left(), bar.top(), w * f32::from(*percent) / 100., 6.),
                    3,
                    if *percent == 100 {
                        rgb(0x009978)
                    } else {
                        pal.accent
                    },
                );
            }
            label(
                ui,
                b.right_center(),
                Align2::RIGHT_CENTER,
                &format!("{percent}%"),
                size - 1.,
                false,
                pal.body,
            );
        }
    }
}

impl Render<'_> {
    pub(crate) fn grid(&self, r: Rect) -> bool {
        !self.stacked()
            && matches!(
                self.presentation(),
                Presentation::Records | Presentation::Dashboard
            )
            && !self.s.spec().properties.is_empty()
            && r.width() >= 462.
    }
    fn columns(&self, r: Rect) -> (Rect, usize, f32) {
        let n = self
            .s
            .spec()
            .properties
            .len()
            .min(((r.width() - 185.) / 105.).floor() as usize);
        let width = ((r.width() - 36.) * 0.6 / n as f32).max(100.);
        let title = rect(
            r.left() + 18.,
            r.top(),
            r.width() - 36. - n as f32 * width,
            r.height(),
        );
        (title, n, width)
    }

    pub(crate) fn header(&mut self, ui: &Ui, r: Rect) {
        let pal = self.palette;
        fill(ui, r, 0, pal.soft);
        hline(ui, r.left(), r.top(), r.width());
        let (title, n, width) = self.columns(r);
        for j in 0..=n {
            let (key, name, cell) = if j == 0 {
                ("", "Title", title)
            } else {
                let prop = &self.s.spec().properties[j - 1];
                (
                    prop.id.as_str(),
                    prop.label.as_str(),
                    rect(
                        title.right() + (j - 1) as f32 * width,
                        r.top(),
                        width,
                        r.height(),
                    ),
                )
            };
            let resp = hit(ui, cell, &format!("sort-{j}"), name);
            let active = self.s.sort_key() == Some(key);
            let color = if active || resp.hovered() {
                pal.accent
            } else {
                pal.sub
            };
            line(
                ui,
                rect(cell.left(), cell.top(), cell.width() - 21., cell.height()),
                name,
                12.5,
                true,
                color,
            );
            if active || resp.hovered() {
                icon(
                    ui,
                    cell.right_center() - vec2(14., 0.),
                    if active && self.s.reversed() {
                        Icon::ArrowDown
                    } else {
                        Icon::ArrowUp
                    },
                    14.,
                    color,
                );
            }
            if resp.clicked() {
                *self.intent = Intent::Sort(key.into());
            }
        }
    }

    pub(crate) fn record(&self, ui: &Ui, r: Rect, item: &Item) {
        let pal = self.palette;
        if self.grid(r) {
            let (title, n, width) = self.columns(r);
            let x = title.left();
            let y = r.center().y;
            line(
                ui,
                rect(x, y - 21., title.width() - 10., 22.),
                &item.title,
                14.,
                true,
                pal.ink,
            );
            line(
                ui,
                rect(x, y + 2., title.width() - 10., 20.),
                &item.byline,
                12.5,
                false,
                pal.sub,
            );
            for (i, p) in self.s.spec().properties[..n].iter().enumerate() {
                let cell = rect(
                    title.right() + width * i as f32,
                    r.top(),
                    width - 12.,
                    r.height(),
                );
                value(pal, ui, cell, item.values.get(&p.id), 13.5);
            }
        } else {
            let x = r.left() + 18.;
            let w = r.width() - 36.;
            let y = r.top() + 12.;
            line(ui, rect(x, y, w, 22.), &item.title, 16., true, pal.ink);
            line(
                ui,
                rect(x, y + 24., w, 20.),
                &item.byline,
                13.,
                false,
                pal.sub,
            );
            let n = self
                .s
                .spec()
                .properties
                .len()
                .min(if w < 310. { 2 } else { 3 });
            let width = w / n as f32;
            for (i, p) in self.s.spec().properties[..n].iter().enumerate() {
                value(
                    pal,
                    ui,
                    rect(x + width * i as f32, y + 51., width - 6., 24.),
                    item.values.get(&p.id),
                    13.,
                );
            }
        }
        hline(ui, r.left(), r.bottom() - 1., r.width());
    }

    pub(crate) fn facts(&self, ui: &Ui, r: Rect, item: &Item) -> f32 {
        let pal = self.palette;
        let mut y = r.top();
        if !item.byline.is_empty() && item.lead.is_empty() {
            avatar(
                ui,
                pos2(r.left() + 16., y + 16.),
                32.,
                &item.byline,
                item.tone,
            );
            line(
                ui,
                rect(r.left() + 44., y, r.width() - 44., 32.),
                &item.byline,
                14.,
                true,
                pal.body,
            );
            y += 50.;
        }
        if !self.s.spec().properties.is_empty() {
            let h = if self.stacked() { 48. } else { 40. };
            let total = h * self.s.spec().properties.len() as f32;
            let block = rect(r.left(), y, r.width(), total);
            if self.stacked() {
                fill(ui, block, 12, pal.soft);
            } else {
                hline(ui, r.left(), y, r.width());
            }
            for (i, p) in self.s.spec().properties.iter().enumerate() {
                let pad = if self.stacked() { 14. } else { 0. };
                let split = r.width() * 0.43;
                line(
                    ui,
                    rect(r.left() + pad, y, split - pad - 6., h),
                    &p.label,
                    13.,
                    false,
                    pal.sub,
                );
                value(
                    pal,
                    ui,
                    rect(r.left() + split, y, r.width() - split - pad, h),
                    item.values.get(&p.id),
                    14.,
                );
                y += h;
                if !self.stacked() || i + 1 < self.s.spec().properties.len() {
                    hline(ui, r.left() + pad, y, r.width() - 2. * pad);
                }
            }
            y += 22.;
        }
        y
    }
}
