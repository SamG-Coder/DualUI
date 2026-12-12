//! Calendar and time-line views edit the same typed cells as the grid.
use super::*;
use editors::{MONTHS, monday_offset, month_days};
use egui::{Align2, Rect, ScrollArea, Sense, pos2, vec2};
use interaction::DragObject;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Date(i32, i32, i32);
impl Date {
    fn read(s: &str) -> Self {
        let mut n = s.split('-').filter_map(|p| p.parse().ok());
        Self(
            n.next().unwrap_or(2026),
            n.next().unwrap_or(1),
            n.next().unwrap_or(1),
        )
    }
    fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.0, self.1, self.2)
    }
    fn month(self, n: i32) -> Self {
        let m = (self.0 * 12 + self.1 - 1 + n).clamp(12, 119999);
        Self(m / 12, m % 12 + 1, 1)
    }
    fn add(mut self, n: i32) -> Self {
        self.2 += n;
        while self.2 < 1 {
            if self.0 == 1 && self.1 == 1 {
                return Self(1, 1, 1);
            }
            let d = self.2;
            self = self.month(-1);
            self.2 = month_days(self.0, self.1) + d;
        }
        while self.2 > month_days(self.0, self.1) {
            if self.0 == 9999 && self.1 == 12 {
                return Self(9999, 12, 31);
            }
            let d = self.2 - month_days(self.0, self.1);
            self = self.month(1);
            self.2 = d;
        }
        self
    }
    fn monday(self) -> Self {
        self.add(-((monday_offset(self.0, self.1) + self.2 - 1) % 7))
    }
}

#[derive(Default)]
pub(crate) struct Planner {
    pub mode: usize,
    focus: Option<Date>,
}
const VIEWS: [&str; 5] = ["Gantt", "Day", "Week", "Month", "Table"];
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

impl Render<'_> {
    pub(crate) fn planner(&mut self, ui: &mut Ui, mut r: Rect) {
        let p = self.palette;
        let s = self.s.spec().schedule.as_ref().unwrap();
        if self.state.planner.mode != 4
            && !self.state.sheet.undo.is_empty()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Z))
        {
            *self.intent = Intent::Undo;
        }
        let first = self
            .s
            .row(0)
            .map(|i| Date::read(i.values[&s.date].text()))
            .unwrap_or(Date(2026, 1, 1));
        let focus = *self.state.planner.focus.get_or_insert(first);
        let slim = r.width() < 650.;
        let w = ((r.width() - 20.) / 5.).min(82.);
        for (i, name) in VIEWS.iter().enumerate() {
            let b = rect(r.left() + 10. + i as f32 * w, r.top() + 4., w, 38.);
            let on = i == self.state.planner.mode;
            let resp = hit(ui, b, name, name);
            if on || resp.hovered() {
                fill(ui, b.shrink(2.), 6, if on { p.tint } else { p.hover })
            }
            label(
                ui,
                b.center(),
                Align2::CENTER_CENTER,
                name,
                13.,
                on,
                if on { p.accent } else { p.sub },
            );
            if resp.clicked() {
                self.state.planner.mode = i;
                self.state.sheet.details = false;
                self.state.sheet.clear_selection();
                ui.ctx().request_repaint();
            }
        }
        let mode = self.state.planner.mode;
        r.min.y += 46.;
        if mode == 4 {
            self.worksheet(ui, r);
            return;
        }
        let day = mode == 1;
        let month = mode == 3;
        let start = if day {
            focus
        } else if month {
            focus.month(0).monday()
        } else {
            focus.monday()
        };
        let y = if slim {
            let y = r.top();
            r.min.y += 44.;
            y
        } else {
            r.top() - 46.
        };
        let b = rect(r.right() - 252., y, 250., 44.);
        let title = if day {
            format!("{} {} {}", focus.2, MONTHS[(focus.1 - 1) as usize], focus.0)
        } else if month {
            format!("{} {}", MONTHS[(focus.1 - 1) as usize], focus.0)
        } else {
            format!(
                "{} {} – {} {}",
                start.2,
                &MONTHS[(start.1 - 1) as usize][..3],
                start.add(6).2,
                &MONTHS[(start.add(6).1 - 1) as usize][..3]
            )
        };
        if hit(
            ui,
            b.shrink2(vec2(44., 0.)),
            "reset-period",
            "Jump to first assignment",
        )
        .clicked()
        {
            self.state.planner.focus = Some(first)
        }
        label(
            ui,
            b.center(),
            Align2::CENTER_CENTER,
            &title,
            14.,
            true,
            p.ink,
        );
        for (n, x, g, k) in [
            (-1, b.left(), Icon::ChevronLeft, "Previous"),
            (1, b.right() - 44., Icon::ChevronRight, "Next"),
        ] {
            if tool(ui, rect(x, y, 44., 44.), k, k, g, p.accent) {
                self.state.planner.focus = Some(if month {
                    focus.month(n)
                } else {
                    focus.add(if day { n } else { n * 7 })
                });
            }
        }
        if r.height() < 100. {
            return;
        }
        let n = if day { 24 } else { 7 };
        let left = if mode == 0 {
            (r.width() * 0.27).clamp(100., 260.)
        } else {
            0.
        };
        let x = r.left() + left;
        let w = (r.right() - x) / 7.;
        let head = rect(r.left(), r.top(), r.width(), 38.);
        fill(ui, head, 0, p.soft);
        if mode == 0 {
            line(
                ui,
                rect(r.left() + 12., r.top(), left - 18., 38.),
                if slim { "Task" } else { "Task / resource" },
                13.,
                true,
                p.sub,
            )
        }
        if day {
            line(
                ui,
                head.shrink2(vec2(16., 0.)),
                "Time           Assignments",
                13.,
                true,
                p.sub,
            )
        } else {
            for (col, weekday) in DAYS.iter().enumerate() {
                let text = if month {
                    weekday.to_string()
                } else if slim {
                    start.add(col as i32).2.to_string()
                } else {
                    format!("{} {}", weekday, start.add(col as i32).2)
                };
                label(
                    ui,
                    pos2(x + (col as f32 + 0.5) * w, head.center().y),
                    Align2::CENTER_CENTER,
                    &text,
                    12.,
                    true,
                    p.sub,
                );
            }
        }
        r.min.y += 38.;
        let h = match mode {
            0 => 62.,
            1 => 52.,
            2 => r.height().max(225.),
            _ => (r.height() / 6.).max(84.),
        };
        let mut groups = vec![Vec::new(); if month { 42 } else { n }];
        let mut tasks = vec![];
        for index in 0..self.s.len() {
            let it = self.s.row(index).unwrap();
            let d = Date::read(it.values[&s.date].text());
            let len = match it.values[&s.duration] {
                Value::Number { number, .. } => number as i32,
                _ => 1,
            };
            if mode == 0 {
                if d <= start.add(6) && d.add(len - 1) >= start {
                    tasks.push((index, d, len))
                }
            } else if day {
                if d == start {
                    let hour = it.values[&s.time]
                        .text()
                        .split(':')
                        .next()
                        .and_then(|p| p.parse::<usize>().ok())
                        .unwrap_or_default()
                        .min(23);
                    groups[hour].push(index);
                }
            } else if let Some(col) = (0..groups.len()).find(|i| start.add(*i as i32) == d) {
                groups[col].push(index);
            }
        }
        let mut pane = child(ui, r, "calendar");
        let count = match mode {
            0 => tasks.len(),
            1 => 24,
            2 => 1,
            _ => 6,
        };
        let mut area = ScrollArea::vertical()
            .id_salt(("calendar", mode, start.iso()))
            .auto_shrink([false, false]);
        let scroll_id = ui.make_persistent_id(("day-scroll", start.iso()));
        if day && !ui.data_mut(|d| d.get_temp::<bool>(scroll_id).unwrap_or_default()) {
            area = area.vertical_scroll_offset(7. * h);
            ui.data_mut(|d| d.insert_temp(scroll_id, true));
        }
        area.show(&mut pane, |ui| {
            let top = ui.cursor().top();
            let max_chips = groups.iter().map(Vec::len).max().unwrap_or(0);
            let h = match mode {
                2 => h.max(10. + max_chips as f32 * 57.),
                3 => h.max(26. + max_chips as f32 * 37.),
                _ => h,
            };
            ui.allocate_space(vec2(r.width(), count as f32 * h));
            self.state.drag.scroll_edges(ui, r);
            if mode == 0 {
                for c in 0..7 {
                    let stripe = rect(x + c as f32 * w, top, w, h * count as f32);
                    if c >= 5 {
                        fill(ui, stripe, 0, p.soft)
                    }
                    vline(ui, stripe.left(), top, stripe.height());
                }
            }
            if mode == 0 && tasks.is_empty() {
                line(
                    ui,
                    rect(x, top + 20., r.right() - x, 36.),
                    "No assignments this week",
                    14.,
                    false,
                    p.sub,
                )
            }
            for j in 0..count {
                let y = top + j as f32 * h;
                if y + h < r.top() || y > r.bottom() {
                    continue;
                }
                hline(ui, r.left(), y, r.width());
                if mode == 0 {
                    let Some(&(idx, d, len)) = tasks.get(j) else {
                        continue;
                    };
                    let it = self.s.row(idx).unwrap();
                    let name = rect(r.left() + 12., y + 4., left - 20., 26.);
                    line(ui, name, &it.title, 13., true, p.ink);
                    line(
                        ui,
                        name.translate(vec2(0., 23.)),
                        it.values[&s.resource].text(),
                        12.,
                        false,
                        p.sub,
                    );
                    let from = (0..7).find(|c| start.add(*c) == d).unwrap_or(0);
                    let end = (0..7)
                        .find(|c| start.add(*c) == d.add(len - 1))
                        .unwrap_or(6);
                    let bar = rect(
                        x + w * from as f32 + 2.,
                        y + 10.,
                        w * (end - from + 1) as f32 - 4.,
                        42.,
                    );
                    self.appointment(ui, idx, bar, true);
                } else {
                    let cols = if day { 1 } else { 7 };
                    for col in 0..cols {
                        let slot = j * cols + col;
                        let mut b = rect(x + col as f32 * w, y, w, h);
                        if day {
                            b = rect(x + 68., y, r.width() - 70., h);
                            line(
                                ui,
                                rect(x + 12., y, 55., h),
                                &format!("{j:02}:00"),
                                13.,
                                false,
                                p.sub,
                            );
                        }
                        if month {
                            let d = start.add(slot as i32);
                            if d.1 != focus.1 {
                                fill(ui, b.shrink(1.), 0, p.soft)
                            }
                            line(
                                ui,
                                rect(b.left() + 6., y, b.width() - 8., 24.),
                                &d.2.to_string(),
                                12.,
                                true,
                                p.sub,
                            );
                            b.min.y += 23.;
                        }
                        vline(ui, b.left(), y, h);
                        for (k, index) in groups[slot].iter().enumerate() {
                            let height = if month { 37. } else { 57. };
                            let chip = if day {
                                let cw = b.width() / groups[slot].len() as f32;
                                rect(b.left() + k as f32 * cw, y, cw, h)
                            } else {
                                rect(b.left(), b.top() + k as f32 * height, b.width(), height)
                            };
                            self.appointment(ui, *index, chip.shrink(2.), false);
                        }
                    }
                }
            }
            if let Some(obj) = self
                .state
                .drag
                .object()
                .cloned()
                .filter(|o| matches!(o.kind.as_str(), "appointment" | "duration"))
                && let Some(at) = self
                    .state
                    .drag
                    .pointer()
                    .filter(|pos| r.contains(*pos) && pos.x >= x)
                && let Some(it) = self.s.item(&obj.id)
            {
                let col = (((at.x - x) / w) as i32).min(6);
                let row = ((at.y - top) / h) as i32;
                let slot = if month { row * 7 + col } else { col };
                let dest = start.add(slot);
                let (key, text, caption) = if obj.kind == "duration" {
                    let date = Date::read(it.values[&s.date].text());
                    let len = (1..=366).find(|n| date.add(*n - 1) == dest).unwrap_or(1);
                    (&s.duration, len.to_string(), format!("Duration · {len} d"))
                } else if day {
                    let time = format!("{row:02}:00");
                    (&s.time, time.clone(), format!("Move to {time}"))
                } else {
                    (&s.date, dest.iso(), format!("Move to {}", dest.iso()))
                };
                let target = if day {
                    rect(x, top + row as f32 * h, r.width(), h)
                } else if month {
                    rect(x + col as f32 * w, top + row as f32 * h, w, h)
                } else {
                    rect(x + col as f32 * w, r.top(), w, r.height())
                };
                outline(ui, target.shrink(1.), 4, p.accent);
                if self.state.drag.target(ui, target, true, &caption) {
                    *self.intent = Intent::Edit(vec![CellEdit {
                        item: obj.id,
                        key: key.clone(),
                        text,
                    }]);
                }
            }
        });
    }

    fn appointment(&mut self, ui: &Ui, index: usize, r: Rect, resize: bool) {
        let s = self.s.spec().schedule.as_ref().unwrap();
        let it = self.s.row(index).unwrap();
        let (bg, fg) = colors(ui, it.tone);
        self.state.rows_painted += 1;
        let resource = it.values[&s.resource].text();
        let time = it.values[&s.time].text();
        let info = format!("{} · {} · {}", it.values[&s.date].text(), time, resource);
        fill(ui, r, 6, bg);
        fill(
            ui,
            rect(r.left(), r.top() + 5., 3., r.height() - 10.),
            2,
            fg,
        );
        let grip = resize && r.width() >= 60.;
        let area = rect(
            r.left(),
            r.top(),
            r.width() - if grip { 20. } else { 0. },
            r.height(),
        );
        let resp = ui
            .interact(
                area,
                ui.make_persistent_id(("task", &it.id)),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(egui::CursorIcon::Grab);
        interaction::hint(&resp, &it.id, &it.title, &info);
        if resp.hovered() || resp.has_focus() {
            outline(ui, r, 6, fg)
        }
        let compact = area.width() < 92.;
        let text = if resize && compact {
            format!("{}d", it.values[&s.duration].clipboard())
        } else if compact {
            it.title
                .split_whitespace()
                .filter_map(|s| s.chars().next())
                .take(2)
                .collect::<String>()
                .to_uppercase()
        } else if resize {
            format!("{}  ·  {} d", time, it.values[&s.duration].clipboard())
        } else {
            it.title.clone()
        };
        let mut title = area.shrink2(vec2(if compact { 5. } else { 8. }, 0.));
        if r.height() > 45. {
            title.max.y -= 19.;
            line(
                ui,
                title.translate(vec2(0., 20.)),
                &if compact {
                    time.to_owned()
                } else {
                    format!("{time}  {resource}")
                },
                11.5,
                false,
                fg,
            );
        }
        line(ui, title, &text, 12.5, true, fg);
        self.state.drag.source(&resp, || DragObject {
            kind: "appointment".into(),
            detail: info,
            ..DragObject::record(it)
        });
        if resp.clicked() {
            if !self.stacked() {
                self.state.sheet.details = true;
            }
            *self.intent = Intent::Open(index)
        }
        if grip {
            let b = rect(area.right(), r.top(), 20., r.height());
            let resp = ui
                .interact(b, ui.make_persistent_id(("length", &it.id)), Sense::drag())
                .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
            interaction::hint(
                &resp,
                "duration",
                "Change duration",
                "Drag to the last working day",
            );
            self.state.drag.source(&resp, || DragObject {
                kind: "duration".into(),
                ..DragObject::record(it)
            });
            fill(ui, Rect::from_center_size(b.center(), vec2(3., 16.)), 2, fg);
        }
    }
}

#[test]
fn calendar_rolls_over() {
    assert_eq!(Date(2024, 3, 1).add(-1).iso(), "2024-02-29");
    assert_eq!(Date(2026, 12, 31).add(1).iso(), "2027-01-01");
    assert_eq!(Date(2026, 7, 12).monday().iso(), "2026-07-06");
}
