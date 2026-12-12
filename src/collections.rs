//! Different projections of the same filtered rows. Lanes contain indices, never item copies.
use super::*;
use egui::{Align2, Rect, ScrollArea, pos2, vec2};

struct Card(String);

impl Render<'_> {
    pub(crate) fn presentation(&self) -> Presentation {
        if self.s.view().filter == Filter::All {
            self.s.spec().presentation
        } else {
            Presentation::Records
        }
    }

    pub(crate) fn summary(&mut self, ui: &Ui, r: Rect) {
        let pal = self.palette;
        let lanes = self
            .s
            .spec()
            .views
            .iter()
            .enumerate()
            .filter(|(_, v)| v.filter == Filter::Bucket);
        let mut x = r.left() + 12.;
        let w = (r.width() - 24.) / lanes.clone().count().max(1) as f32;
        for (idx, view) in lanes {
            let count = self.s.lane(idx).len();
            let share = count as f32 / self.s.len().max(1) as f32;
            let b = rect(x + 4., r.top() + 6., w - 8., r.height() - 18.);
            let resp = hit(ui, b, &format!("metric-{idx}"), &view.label);
            let (bg, fg) = colors(ui, view.tone.unwrap_or_default());
            fill(ui, b, 9, if resp.hovered() { pal.tint } else { pal.soft });
            outline(ui, b, 9, if resp.hovered() { pal.accent } else { pal.rule });
            let left = b.left() + 11.;
            let span = b.width() - 22.;
            line(
                ui,
                rect(left, b.top() + 8., span, 20.),
                &view.label,
                13.,
                true,
                pal.body,
            );
            label(
                ui,
                pos2(left, b.top() + 44.),
                Align2::LEFT_CENTER,
                &count.to_string(),
                22.,
                true,
                pal.ink,
            );
            if span > 74. {
                label(
                    ui,
                    pos2(b.right() - 11., b.top() + 45.),
                    Align2::RIGHT_CENTER,
                    &format!("{:.0}%", 100. * share),
                    12.5,
                    false,
                    pal.sub,
                );
            }
            let track = rect(left, b.bottom() - 14., span, 5.);
            fill(ui, track, 3, bg);
            fill(ui, rect(track.left(), track.top(), span * share, 5.), 3, fg);
            if resp.clicked() {
                *self.intent = Intent::Navigate(view.id.clone());
            }
            x += w;
        }
    }

    pub(crate) fn groups(&mut self, ui: &mut Ui, r: Rect) {
        let mode = self.presentation();
        let pal = self.palette;
        let lanes = self
            .s
            .spec()
            .views
            .iter()
            .enumerate()
            .filter(|(_, v)| v.filter == Filter::Bucket);
        let n = lanes.clone().count().max(1);
        let columns =
            mode == Presentation::Board && r.width() / n as f32 >= 172. && !self.stacked();
        let card_h = if columns {
            if self.density == Density::Compact {
                87.
            } else {
                112.
            }
        } else if mode == Presentation::Tree {
            60.
        } else {
            78.
        };
        let width = if columns {
            (r.width() - 16.) / n as f32
        } else {
            r.width()
        };
        let mut area = child(ui, r, "grouped");
        let mut scroll = ScrollArea::vertical()
            .id_salt(self.s.view().id.as_str())
            .auto_shrink([false, false]);
        if std::mem::take(&mut self.state.reset_scroll) {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        let reveal = self.state.scroll_to.take();
        scroll.show(&mut area, |ui| {
            let start = ui.cursor().top();
            let mut y = start + if columns { 10. } else { 0. };
            let mut end = start;
            let drag = egui::DragAndDrop::payload::<Card>(ui.ctx());
            let pointer = ui.input(|i| i.pointer.interact_pos());
            for (col, (idx, v)) in lanes.enumerate() {
                let rows = self.s.lane(idx);
                let collapsed = self.state.collapsed.contains(&v.id) && self.s.query().is_empty();
                let mut x = r.left();
                if columns {
                    x += 8. + col as f32 * width;
                    y = start + 10.;
                }
                let lane = rect(
                    x + 4.,
                    y,
                    width - 8.,
                    (r.height() - 20.).max(rows.len() as f32 * card_h + 54.),
                );
                let header = rect(x + 4., y, width - 8., 46.);
                let (_, tone) = colors(ui, v.tone.unwrap_or_default());
                if columns {
                    fill(ui, lane, 10, pal.soft);
                } else {
                    fill(ui, header, 5, pal.soft);
                }
                if columns
                    && let Some(drag) = &drag
                    && let Some(item) = self.s.item(&drag.0)
                {
                    let cmd = self.s.spec().commands.iter().find(|c| {
                        c.available(item) && matches!(&c.effect,Effect::Move{to,..} if *to==v.id)
                    });
                    let over =
                        pointer.is_some_and(|p| lane.contains(p) && ui.clip_rect().contains(p));
                    if let Some(c) = cmd {
                        fill(ui, lane, 10, if over { pal.tint } else { pal.hover });
                        outline(ui, lane, 10, pal.accent);
                        if over && ui.input(|i| i.pointer.primary_released()) {
                            *self.intent = Intent::ActOn(drag.0.clone(), c.id.clone());
                            if let Some(p) = pointer
                                && !self.state.reduced_motion
                            {
                                self.state.card_drop =
                                    Some((drag.0.clone(), p, ui.input(|i| i.time)));
                            }
                            self.state.collapsed.remove(&v.id);
                        }
                    } else if over {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::NotAllowed);
                    }
                }
                let resp = hit(ui, header, &format!("group-{}", v.id), &v.label);
                icon(
                    ui,
                    pos2(x + 25., y + 23.),
                    if mode == Presentation::Tree && !collapsed {
                        Icon::FolderOpen
                    } else {
                        glyph(&v.icon)
                    },
                    17.,
                    tone,
                );
                line(
                    ui,
                    rect(x + 42., y, width - 106., 46.),
                    &v.label,
                    13.5,
                    true,
                    pal.ink,
                );
                label(
                    ui,
                    pos2(x + width - 44., y + 23.),
                    Align2::RIGHT_CENTER,
                    &rows.len().to_string(),
                    12.,
                    true,
                    pal.sub,
                );
                icon(
                    ui,
                    pos2(x + width - 24., y + 23.),
                    if collapsed {
                        Icon::ChevronRight
                    } else {
                        Icon::ChevronDown
                    },
                    15.,
                    pal.sub,
                );
                if resp.clicked() && self.s.query().is_empty() {
                    if collapsed {
                        self.state.collapsed.remove(&v.id);
                    } else {
                        self.state.collapsed.insert(v.id.clone());
                    }
                    ui.ctx().request_repaint();
                }
                y += 46.;
                if !collapsed {
                    let visible = ui.clip_rect();
                    let first =
                        (((visible.top() - y) / card_h).floor().max(0.) as usize).min(rows.len());
                    let last =
                        (((visible.bottom() - y) / card_h).ceil().max(0.) as usize).min(rows.len());
                    if let Some(i) = reveal
                        && let Some(at) = rows.iter().position(|&row| row == i)
                    {
                        ui.scroll_to_rect(rect(x, y + at as f32 * card_h, width, card_h), None);
                    }
                    for (j, &i) in rows[first..last].iter().enumerate() {
                        let item = self.s.row(i).expect("lane contains a projected row");
                        let b = rect(x, y + (first + j) as f32 * card_h, width, card_h);
                        self.grouped_row(ui, b, i, item, columns);
                        self.state.rows_painted += 1;
                    }
                    y += rows.len() as f32 * card_h;
                }
                end = end.max(y);
            }
            if columns
                && let Some(drag) = drag
                && let Some(p) = pointer
                && let Some(item) = self.s.item(&drag.0)
            {
                let painter = ui.ctx().layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    ui.scope_id().with("card-ghost"),
                ));
                let b = rect((p.x + 9.).min(r.right() - 194.), p.y + 10., 190., 40.);
                painter.rect_filled(b, 8, pal.accent);
                painter.with_clip_rect(b.shrink(4.)).text(
                    b.left_center() + vec2(9., 0.),
                    Align2::LEFT_CENTER,
                    &item.title,
                    font(14., true),
                    pal.on_accent,
                );
            }
            ui.set_min_height(end - start + if self.stacked() { 90. } else { 20. });
        });
    }

    fn grouped_row(&mut self, ui: &Ui, r: Rect, i: usize, item: &Item, columns: bool) {
        let pal = self.palette;
        let selected = !self.stacked() && self.s.selected().is_some_and(|it| it.id == item.id);
        let (bg, fg) = colors(ui, item.tone);
        let mut b = if columns { r.shrink2(vec2(11., 4.)) } else { r };
        if columns
            && let Some((id, p, start)) = &self.state.card_drop
            && *id == item.id
        {
            let t = ((ui.input(|i| i.time) - start) / 0.18).clamp(0., 1.) as f32;
            if t < 1. && !self.state.reduced_motion {
                b = b.translate((*p - b.center()) * (1. - t).powi(3));
                ui.ctx().request_repaint();
            } else {
                self.state.card_drop = None;
            }
        }
        let resp = if columns
            && self
                .s
                .spec()
                .commands
                .iter()
                .any(|c| c.available(item) && matches!(c.effect, Effect::Move { .. }))
        {
            let resp = ui
                .interact(
                    b,
                    ui.make_persistent_id(&item.id),
                    egui::Sense::click_and_drag(),
                )
                .on_hover_cursor(egui::CursorIcon::Grab);
            if resp.drag_started() {
                resp.dnd_set_drag_payload(Card(item.id.clone()));
            }
            resp
        } else {
            hit(ui, b, &item.id, &item.title)
        };
        self.item_menu(&resp, i, item);
        let hover = ui
            .ctx()
            .animate_bool_responsive(resp.id.with("hover"), resp.hovered());
        fill(
            ui,
            b,
            if columns { 8 } else { 0 },
            if selected {
                pal.tint
            } else {
                pal.surface.lerp_to_gamma(pal.hover, hover)
            },
        );
        if resp.clicked() {
            *self.intent = Intent::Open(i);
        }
        let y = b.center().y;
        if columns {
            outline(ui, b, 8, if selected { pal.accent } else { pal.rule });
            let x = b.left() + 12.;
            let w = b.width() - 24.;
            let compact = self.density == Density::Compact;
            line(
                ui,
                rect(x, b.top() + 11., w, 20.),
                &item.title,
                14.,
                true,
                pal.ink,
            );
            line(
                ui,
                rect(x, b.top() + 34., w, 18.),
                &item.byline,
                12.5,
                false,
                pal.sub,
            );
            if !compact {
                let meta = rect(x, b.bottom() - 36., w.min(112.), 24.);
                fill(ui, meta, 5, bg);
                line(ui, meta.shrink2(vec2(7., 0.)), &item.meta, 12., true, fg);
                if w > 145. {
                    avatar(
                        ui,
                        pos2(b.right() - 25., meta.center().y),
                        25.,
                        &item.byline,
                        item.tone,
                    );
                }
            } else {
                line(
                    ui,
                    rect(x, b.bottom() - 24., w, 18.),
                    &item.meta,
                    12.,
                    true,
                    fg,
                );
            }
        } else {
            let mut left = b.left() + 19.;
            if self.presentation() == Presentation::Agenda {
                line(
                    ui,
                    rect(left, y - 12., 58., 24.),
                    &item.meta,
                    13.,
                    true,
                    pal.body,
                );
                left += 62.;
                fill(ui, rect(left, b.top() + 14., 3., b.height() - 28.), 2, fg);
                left += 15.;
            } else if self.presentation() == Presentation::Tree {
                vline(ui, left + 7., r.top(), r.height());
                hline(ui, left + 7., y, 17.);
                icon(ui, pos2(left + 42., y), Icon::FileText, 17., fg);
                left += 63.;
            } else {
                avatar(ui, pos2(left + 16., y), 32., &item.byline, item.tone);
                left += 46.;
            }
            let w = b.right() - left - 28.;
            line(
                ui,
                rect(left, y - 21., w, 21.),
                &item.title,
                14.5,
                true,
                pal.ink,
            );
            let sub = if self.presentation() == Presentation::Agenda {
                item.byline.clone()
            } else {
                format!("{}  ·  {}", item.byline, item.meta)
            };
            line(ui, rect(left, y + 2., w, 19.), &sub, 13., false, pal.sub);
            hline(ui, left, b.bottom() - 1., w + 28.);
        }
    }
}
