//! Frozen row titles, a column viewport and a virtual row viewport.
use super::*;
use egui::{Align2, CursorIcon, Rect, ScrollArea, Sense, TextEdit, vec2};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(crate) struct Sheet {
    pub order: Vec<String>,
    pub widths: HashMap<String, f32>,
    offset: f32,
    pub checked: HashSet<String>,
    pub totals: Option<String>,
    anchor: Option<String>,
    pub active: Option<(String, String)>,
    pub editor: Option<CellEdit>,
    pub undo: Vec<CellEdit>,
    pub details: bool,
    pub phone: bool,
    filters: HashMap<String, String>,
    pub selection: Option<[usize; 4]>,
    fill: Option<(usize, usize)>,
}

impl Sheet {
    pub fn clear_selection(&mut self) {
        self.checked.clear();
        self.selection = None;
        self.fill = None;
        self.totals = None;
        self.active = None;
        self.anchor = None;
        self.editor = None;
    }

    fn copy_range(&self, s: &Session, ctx: &Context) -> bool {
        let Some([a, b, c, d]) = self.selection else {
            return false;
        };
        if a == c && b == d {
            return false;
        }
        let lines = (a.min(c)..=a.max(c))
            .filter_map(|i| s.row(i))
            .map(|it| {
                self.order[b.min(d)..=b.max(d)]
                    .iter()
                    .map(|k| it.values.get(k).map(Value::clipboard).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>();
        if lines.is_empty() {
            return false;
        }
        ctx.copy_text(lines.join("\n"));
        true
    }
    fn copy_rows(&self, s: &Session, ctx: &Context) {
        let mut lines = Vec::new();
        let mut push = |row: &Item| {
            let mut cells = vec![row.title.replace(['\t', '\r', '\n'], " ")];
            cells.extend(self.order.iter().map(|key| {
                row.values
                    .get(key)
                    .map(Value::clipboard)
                    .unwrap_or_default()
            }));
            lines.push(cells.join("\t"));
        };
        if self.checked.is_empty() {
            if let Some(row) = s.selected() {
                push(row)
            }
        } else {
            for i in 0..s.len() {
                if let Some(row) = s.row(i)
                    && self.checked.contains(&row.id)
                {
                    push(row)
                }
            }
        }
        ctx.copy_text(lines.join("\n"));
    }
}

fn check(ui: &Ui, r: Rect, key: &str, selected: bool, pal: Palette) -> bool {
    let resp = hit(ui, r, key, "Toggle selection");
    let b = Rect::from_center_size(r.center(), vec2(17., 17.));
    if selected {
        fill(ui, b, 4, pal.accent);
        icon(ui, b.center(), Icon::Check, 14., pal.on_accent);
    } else {
        outline(
            ui,
            b,
            4,
            if resp.hovered() {
                pal.accent
            } else {
                pal.muted
            },
        );
    }
    resp.clicked()
}

impl Render<'_> {
    pub(crate) fn worksheet_enabled(&self) -> bool {
        self.s.spec().grid.is_some() && (!self.stacked() || self.state.sheet.phone)
    }
    pub(crate) fn worksheet(&mut self, ui: &mut Ui, r: Rect) {
        if r.height() < 120. {
            return;
        }
        let pal = self.palette;
        let s = self.s;
        let grid = s.spec().grid.as_ref().unwrap();
        let mobile = self.stacked();
        let sheet = &mut self.state.sheet;
        if sheet.order.is_empty() {
            sheet.order = s.spec().properties.iter().map(|p| p.id.clone()).collect();
            for key in &sheet.order {
                sheet
                    .widths
                    .insert(key.clone(), if mobile { 108. } else { 136. });
            }
        }
        let x = r.left();
        let y = r.top();
        let pinned = if mobile {
            (r.width() * 0.38).clamp(116., 180.)
        } else {
            (r.width() * 0.26).clamp(169., 252.)
        };
        let left = x + pinned;
        let right = r.right() - 10.;
        let compact = self.density == Density::Compact;
        let height = if compact { 32. } else { 44. };
        let head = rect(x, y + 43., r.width(), 38.);
        let footer = rect(x, r.bottom() - 36., r.width(), 36.);
        let body = rect(
            x,
            head.bottom(),
            r.width(),
            footer.top() - head.bottom() - 14.,
        );
        let columns = rect(left, head.top(), right - left, body.bottom() - head.top());
        let width: f32 = sheet.widths.values().sum();
        let max = (width - columns.width()).max(0.);
        let mut swaps = None;
        let mut copy = false;
        let mut copy_cells = false;
        let mut paste = false;

        if button(
            pal,
            ui,
            rect(x + 14., y + 1., 129., 34.),
            "copy-rows",
            if sheet.selection.is_some_and(|[a, b, c, d]| a != c || b != d) {
                "Copy cells"
            } else {
                "Copy rows"
            },
            Icon::Copy,
            false,
        ) && !sheet.copy_range(s, ui.ctx())
        {
            copy = true;
        }
        if !sheet.undo.is_empty()
            && tool(
                ui,
                rect(x + 144., y, 36., 36.),
                "undo",
                "Undo edit",
                Icon::Undo2,
                pal.body,
            )
        {
            *self.intent = Intent::Undo;
        }
        let mut end = r.right() - 12.;
        if !mobile && (r.width() > 800. || sheet.details) {
            end -= 106.;
            if button(
                pal,
                ui,
                rect(end, y + 1., 106., 34.),
                "details",
                "Details",
                Icon::PanelRight,
                sheet.details,
            ) {
                sheet.details = !sheet.details;
                ui.ctx().request_repaint();
            }
        }
        if !s.column_filters().is_empty() || s.grouping().is_some() || s.sort_key().is_some() {
            if tool(
                ui,
                rect(end - 40., y, 38., 36.),
                "reset-grid",
                "Clear column filters, groups and sorts",
                Icon::ListRestart,
                pal.accent,
            ) {
                sheet.filters.clear();
                *self.intent = Intent::ResetColumns;
            }
            let message = if let Some(k) = s.grouping() {
                format!(
                    "Grouped by {k}    ·    {} filters",
                    s.column_filters().len()
                )
            } else {
                format!(
                    "{} filters    ·    {} sort keys",
                    s.column_filters().len(),
                    s.secondary().len() + usize::from(s.sort_key().is_some())
                )
            };
            line(
                ui,
                rect(x + 187., y, end - x - 233., 36.),
                &message,
                13.,
                true,
                pal.accent,
            );
        } else if r.width() > 570. {
            line(
                ui,
                rect(x + 187., y, end - x - 199., 36.),
                "Double-click to edit    ·    Drag headers to reorder",
                12.5,
                false,
                pal.sub,
            );
        }
        fill(ui, head, 0, pal.soft);
        hline(ui, x, head.top(), r.width());
        hline(ui, x, head.bottom() - 1., r.width());
        let all = sheet.checked.len() == s.len() && !s.is_empty();
        if check(
            ui,
            rect(x + 4., head.top(), 38., 38.),
            "check-all",
            all,
            pal,
        ) {
            sheet.totals = None;
            sheet.checked.clear();
            if !all {
                sheet
                    .checked
                    .extend((0..s.len()).filter_map(|i| s.row(i).map(|row| row.id.clone())));
            }
        }
        let title = rect(x + 48., head.top(), pinned - 50., 38.);
        let title_label = if s.sort_key() == Some("") {
            if s.reversed() {
                "Title   ↓"
            } else {
                "Title   ↑"
            }
        } else {
            "Title"
        };
        line(ui, title, title_label, 13., true, pal.sub);
        if hit(ui, title, "sort-title", "Sort by title").clicked() {
            *self.intent = Intent::Sort(String::new());
        }

        // Keep the scrollbar outside the vertical scissor so headers, cells and thumb stay aligned.
        if max > 0. {
            let track = rect(left, body.bottom() + 1., columns.width(), 12.);
            let size = (track.width() * track.width() / width).max(20.);
            let travel = (track.width() - size).max(1.);
            let resp = ui
                .interact(
                    track,
                    ui.scope_id().with("scroll-x"),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(CursorIcon::Grab);
            if resp.dragged() {
                sheet.offset += resp.drag_delta().x * max / travel;
            }
            if resp.clicked()
                && let Some(p) = resp.interact_pointer_pos()
            {
                sheet.offset = (p.x - left - size / 2.) * max / travel;
            }
            if ui.rect_contains_pointer(columns) {
                sheet.offset -= ui.input(|i| i.smooth_scroll_delta.x);
            }
            sheet.offset = sheet.offset.clamp(0., max);
            fill(ui, track, 4, pal.soft);
            fill(
                ui,
                rect(
                    left + travel * sheet.offset / max,
                    track.top() + 2.,
                    size,
                    8.,
                ),
                4,
                if resp.hovered() {
                    pal.accent
                } else {
                    pal.muted
                },
            );
        } else {
            sheet.offset = 0.;
        }
        let mut xx = left - sheet.offset;
        let mut visible = Vec::new();
        let header_area = child(ui, columns.intersect(head), "grid-headers");
        for (j, key) in sheet.order.iter().enumerate() {
            let w = sheet.widths[key];
            let cell = rect(xx, head.top(), w, head.height());
            xx += w;
            if !cell.intersects(columns) {
                continue;
            }
            visible.push((key.clone(), cell));
            let p = s.spec().properties.iter().find(|p| p.id == *key).unwrap();
            let h = &header_area;
            let resp = h
                .interact(
                    cell.shrink2(vec2(5., 0.)),
                    h.scope_id().with(key),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(CursorIcon::Grab);
            interaction::hint(
                &resp,
                key,
                &p.label,
                "Sort · drag to reorder · right-click for options",
            );
            egui::Popup::context_menu(&resp)
                .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    controls::menu_style(ui);
                    if ui.button("Sort column").clicked() {
                        *self.intent = Intent::Sort(key.clone());
                        ui.close();
                    }
                    if ui.button("Clear sort").clicked() {
                        *self.intent = Intent::ClearSort;
                        ui.close();
                    }
                    if ui.button("Add to sort").clicked() {
                        *self.intent = Intent::Then(key.clone());
                        ui.close();
                    }
                    let grouped = s.grouping() == Some(key);
                    if ui
                        .button(if grouped {
                            "Ungroup"
                        } else {
                            "Group by column"
                        })
                        .clicked()
                    {
                        *self.intent = Intent::Group((!grouped).then(|| key.clone()));
                        ui.close();
                    }
                    ui.separator();
                    ui.label("Contains, =, >, <, >= or <=");
                    let q = sheet.filters.entry(key.clone()).or_default();
                    let filter = ui.add(
                        TextEdit::singleline(q)
                            .desired_width(175.)
                            .hint_text("Filter this column"),
                    );
                    if ui.button("Apply filter").clicked()
                        || (filter.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
                    {
                        *self.intent = Intent::ColumnFilter(key.clone(), q.clone());
                        ui.close();
                    }
                    if ui.button("Clear filter").clicked() {
                        q.clear();
                        *self.intent = Intent::ColumnFilter(key.clone(), String::new());
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Reset width").clicked() {
                        sheet.widths.insert(key.clone(), 136.);
                        ui.close();
                    }
                });
            self.state.drag.source(&resp, || interaction::DragObject {
                kind: "column".into(),
                id: key.clone(),
                title: p.label.clone(),
                detail: "Move column".into(),
                tone: Tone::Blue,
            });
            let secondary = s.secondary().iter().position(|(k, _)| k == key);
            let sorted = s.sort_key() == Some(key) || secondary.is_some();
            if s.column_filters().contains_key(key) || s.grouping() == Some(key) {
                fill(
                    h,
                    rect(cell.left() + 2., cell.bottom() - 3., w - 4., 3.),
                    1,
                    pal.accent,
                );
            }
            if resp.hovered() || sorted {
                fill(h, cell, 0, pal.tint);
            }
            line(
                h,
                rect(cell.left() + 10., cell.top(), w - 38., 38.),
                &secondary.map_or_else(|| p.label.clone(), |j| format!("{} · {}", p.label, j + 2)),
                13.,
                true,
                if sorted { pal.accent } else { pal.sub },
            );
            if sorted {
                icon(
                    h,
                    cell.right_center() - vec2(18., 0.),
                    if s.reversed() ^ secondary.is_some_and(|i| s.secondary()[i].1) {
                        Icon::ArrowDown
                    } else {
                        Icon::ArrowUp
                    },
                    15.,
                    pal.accent,
                );
            } else if grid.editable.contains(key) {
                icon(
                    h,
                    cell.right_center() - vec2(18., 0.),
                    Icon::Pencil,
                    13.,
                    pal.muted,
                );
            }
            if resp.clicked() {
                *self.intent = if ui.input(|i| i.modifiers.shift) {
                    Intent::Then(key.clone())
                } else {
                    Intent::Sort(key.clone())
                };
            }
            if let Some(obj) = self.state.drag.object().filter(|d| d.kind == "column")
                && let Some(from) = sheet.order.iter().position(|k| *k == obj.id)
            {
                if self.state.drag.pointer().is_some_and(|p| cell.contains(p)) {
                    outline(h, cell, 3, pal.accent);
                }
                if self
                    .state
                    .drag
                    .target(h, cell, true, &format!("Move to column {}", j + 1))
                {
                    swaps = Some((from, j));
                }
            }
            let b = rect(cell.right() - 5., cell.top(), 10., 38.);
            let grip = h
                .interact(b, h.scope_id().with(("resize", key)), Sense::drag())
                .on_hover_cursor(CursorIcon::ResizeHorizontal);
            interaction::hint(&grip, key, &p.label, "Drag to resize");
            if grip.dragged() {
                sheet
                    .widths
                    .insert(key.clone(), (w + grip.drag_delta().x).clamp(88., 420.));
            }
            fill(
                h,
                rect(cell.right() - 1., cell.top() + 8., 2., 22.),
                1,
                if grip.hovered() || grip.dragged() {
                    pal.accent
                } else {
                    pal.rule
                },
            );
        }
        if let Some((from, to)) = swaps {
            sheet.selection = None;
            let key = sheet.order.remove(from);
            sheet.order.insert(to, key);
            ui.ctx().request_repaint();
        }
        let mut viewport = child(ui, body, "grid-body");
        let mut scroll = ScrollArea::vertical()
            .id_salt("worksheet")
            .auto_shrink([false, false]);
        if std::mem::take(&mut self.state.reset_scroll) {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        if let Some(i) = self.state.scroll_to.take() {
            scroll =
                scroll.vertical_scroll_offset((i as f32 * height - body.height() / 2.).max(0.));
        }
        let mut editing = false;
        scroll.show_rows(&mut viewport, height, s.len(), |ui, range| {
            self.state.drag.scroll_edges(ui, body);
            for i in range {
                let (_, row) = ui.allocate_space(vec2(r.width(), height));
                let item = s.row(i).unwrap();
                self.state.rows_painted += 1;
                let checked = sheet.checked.contains(&item.id);
                let selected = s.selected().is_some_and(|x| x.id == item.id);
                let bg = if checked || selected {
                    pal.tint
                } else if ui.rect_contains_pointer(row) {
                    pal.hover
                } else if i % 2 == 1 {
                    pal.soft
                } else {
                    pal.surface
                };
                fill(ui, row, 0, bg);
                if selected {
                    fill(ui, rect(x, row.top(), 3., height), 0, pal.accent);
                }
                if check(
                    ui,
                    rect(x + 4., row.top(), 38., height),
                    &format!("check-{i}"),
                    checked,
                    pal,
                ) {
                    let from = if ui.input(|i| i.modifiers.shift) {
                        sheet
                            .anchor
                            .as_ref()
                            .and_then(|a| (0..s.len()).find(|&n| s.row(n).unwrap().id == *a))
                            .unwrap_or(i)
                    } else {
                        i
                    };
                    for j in from.min(i)..=from.max(i) {
                        let id = &s.row(j).unwrap().id;
                        if checked {
                            sheet.checked.remove(id);
                        } else {
                            sheet.checked.insert(id.clone());
                        }
                    }
                    sheet.totals = None;
                    sheet.anchor = Some(item.id.clone());
                }
                let b = rect(x + 48., row.top(), pinned - 58., height);
                let title_area = if mobile || ui.input(|i| i.has_touch_screen()) {
                    rect(b.left(), b.top(), b.width() - 34., height)
                } else {
                    b
                };
                if let Some(k) = s.grouping()
                    && let Some(v) = item.values.get(k)
                {
                    let group = v.clipboard();
                    let first = i == 0 || s.row(i - 1).and_then(|x| x.values.get(k)) != Some(v);
                    if first {
                        fill(ui, rect(x, row.top(), r.width(), 2.), 1, pal.accent);
                    }
                    line(
                        ui,
                        rect(b.left(), b.top(), title_area.width(), height * 0.45),
                        &group,
                        11.,
                        first,
                        pal.accent,
                    );
                    line(
                        ui,
                        rect(
                            b.left(),
                            b.top() + height * 0.43,
                            title_area.width(),
                            height * 0.56,
                        ),
                        &item.title,
                        12.,
                        true,
                        pal.ink,
                    );
                } else {
                    line(ui, title_area, &item.title, 13.5, true, pal.ink);
                }
                let resp = interaction::record_response(ui, b, item, mobile, &mut self.state.drag);
                interaction::grip(ui, b, mobile, pal);
                interaction::reorder_target(
                    &mut self.state.drag,
                    s,
                    ui,
                    row,
                    item,
                    self.intent,
                    pal,
                );
                if resp.clicked() {
                    *self.intent = Intent::Open(i);
                    sheet.active = None;
                }
                if resp.double_clicked() {
                    sheet.details = true;
                }
                resp.context_menu(|ui| {
                    controls::menu_style(ui);
                    if ui.button("Copy title").clicked() {
                        ui.ctx().copy_text(item.title.clone());
                        ui.close();
                    }
                    if ui.button("Show details").clicked() {
                        *self.intent = Intent::Open(i);
                        sheet.details = true;
                        ui.close();
                    }
                });
                let mut cells = child(ui, columns.intersect(row), &format!("cells-{i}"));
                let ui = &mut cells;
                for (key, header) in &visible {
                    let j = sheet.order.iter().position(|k| k == key).unwrap();
                    let b = rect(header.left(), row.top(), header.width(), height);
                    let value = item.values.get(key);
                    let editable = grid.editable.contains(key)
                        && value.is_some_and(|v| !matches!(v, Value::Badge { .. }));
                    let active = sheet
                        .active
                        .as_ref()
                        .is_some_and(|(a, k)| *a == item.id && k == key);
                    if let Some(edit) = &mut sheet.editor
                        && edit.item == item.id
                        && edit.key == *key
                    {
                        editing = true;
                        let resp = ui.place(
                            b.shrink(2.),
                            TextEdit::singleline(&mut edit.text)
                                .font(font(14., false))
                                .id(ui.scope_id().with("cell-edit")),
                        );
                        if ui.input(|i| i.key_pressed(Key::Escape)) {
                            sheet.editor = None;
                        } else if ui.input(|i| i.key_pressed(Key::Enter)) || resp.lost_focus() {
                            *self.intent = Intent::Edit(vec![edit.clone()]);
                            sheet.editor = None;
                        } else {
                            resp.request_focus();
                        }
                        continue;
                    }
                    if let Some(v) = value
                        && let Some(rule) = grid.rules.iter().find(|rule| rule.matches(key, v))
                    {
                        let (bg, fg) = colors(ui, rule.tone);
                        fill(ui, b.shrink(2.), 4, bg);
                        fill(
                            ui,
                            rect(b.left() + 2., b.top() + 5., 3., height - 10.),
                            2,
                            fg,
                        );
                    }
                    if let Some([a, b0, c, d]) = sheet.selection
                        && (a.min(c)..=a.max(c)).contains(&i)
                        && (b0.min(d)..=b0.max(d)).contains(&j)
                    {
                        fill(ui, b, 0, pal.accent.gamma_multiply(0.13));
                        outline(ui, b, 1, pal.accent);
                    }
                    properties::value(pal, ui, b.shrink2(vec2(10., 0.)), value, 13.);
                    vline(ui, b.right() - 1., b.top(), height);
                    if active {
                        outline(ui, b, 2, pal.accent);
                    }
                    let resp = ui
                        .interact(
                            b,
                            ui.make_persistent_id(key),
                            if mobile && !active {
                                Sense::click()
                            } else {
                                Sense::click_and_drag()
                            },
                        )
                        .on_hover_cursor(CursorIcon::Cell);
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, key));
                    if resp.drag_started() {
                        sheet.selection = Some([i, j, i, j]);
                        sheet.active = Some((item.id.clone(), key.clone()));
                    }
                    self.state.drag.source(&resp, || interaction::DragObject {
                        kind: "range".into(),
                        id: item.id.clone(),
                        title: "Select cells".into(),
                        detail: key.clone(),
                        tone: Tone::Teal,
                    });
                    if active && editable {
                        let size = if mobile { 14. } else { 9. };
                        let handle = Rect::from_min_size(
                            b.right_bottom() - vec2(size + 1., size + 1.),
                            vec2(size, size),
                        );
                        fill(ui, handle, 2, pal.accent);
                        let grip = ui
                            .interact(handle.expand(2.), resp.id.with("fill"), Sense::drag())
                            .on_hover_cursor(CursorIcon::Crosshair);
                        interaction::hint(
                            &grip,
                            "fill",
                            "Fill column",
                            "Drag vertically to repeat this value",
                        );
                        if grip.drag_started() {
                            sheet.fill = Some((i, j));
                        }
                        self.state.drag.source(&grip, || interaction::DragObject {
                            kind: "fill".into(),
                            id: item.id.clone(),
                            title: "Fill cells".into(),
                            detail: key.clone(),
                            tone: Tone::Teal,
                        });
                    }
                    if let Some(obj) = self.state.drag.object()
                        && self
                            .state
                            .drag
                            .pointer()
                            .is_some_and(|p| ui.clip_rect().intersect(b).contains(p))
                    {
                        if obj.kind == "range"
                            && let Some([a, k, _, _]) = sheet.selection
                        {
                            sheet.selection = Some([a, k, i, j]);
                            let text = format!(
                                "{} rows × {} columns",
                                a.abs_diff(i) + 1,
                                k.abs_diff(j) + 1
                            );
                            self.state.drag.target(ui, b, true, &text);
                        } else if obj.kind == "fill"
                            && let Some((a, k)) = sheet.fill
                            && k == j
                            && let Some(v) = s.row(a).and_then(|x| x.values.get(key))
                        {
                            let n = i.abs_diff(a);
                            sheet.selection = Some([a, k, i, k]);
                            if self.state.drag.target(
                                ui,
                                b,
                                n > 0 && n < 10000,
                                &format!("Fill {n} cells"),
                            ) {
                                let edits = (a.min(i)..=a.max(i))
                                    .filter(|idx| *idx != a)
                                    .map(|idx| CellEdit {
                                        item: s.row(idx).unwrap().id.clone(),
                                        key: key.clone(),
                                        text: v.clipboard(),
                                    })
                                    .collect();
                                *self.intent = Intent::Edit(edits);
                            }
                        }
                    }
                    if resp.hovered() || resp.is_pointer_button_down_on() || resp.has_focus() {
                        let label = s.spec().properties.iter().find(|p| p.id == *key).unwrap();
                        let exact = value.map(Value::clipboard).unwrap_or_default();
                        interaction::hint(
                            &resp,
                            key,
                            &format!("{} · {}", label.label, exact),
                            if editable {
                                if mobile {
                                    "Tap again to edit or drag to select cells"
                                } else {
                                    "Double-click or F2 to edit"
                                }
                            } else {
                                "Read-only"
                            },
                        );
                    }
                    if resp.clicked() || resp.secondary_clicked() {
                        if resp.clicked()
                            && ui.input(|i| i.modifiers.shift)
                            && let Some([a, k, _, _]) = sheet.selection
                        {
                            sheet.selection = Some([a, k, i, j]);
                        } else if resp.clicked() || sheet.selection.is_none() {
                            sheet.selection = Some([i, j, i, j]);
                        }
                        sheet.active = Some((item.id.clone(), key.clone()));
                        if !mobile {
                            *self.intent = Intent::Open(i);
                        }
                    }
                    let mut begin = resp.double_clicked()
                        || (mobile && resp.clicked() && active)
                        || (active
                            && !editing
                            && sheet.editor.is_none()
                            && !ui.ctx().egui_wants_keyboard_input()
                            && ui.input(|i| i.key_pressed(Key::F2)));
                    resp.context_menu(|ui| {
                        controls::menu_style(ui);
                        if ui.button("Copy cell").clicked() {
                            if let Some(v) = value {
                                ui.ctx().copy_text(v.clipboard());
                            }
                            ui.close();
                        }
                        if sheet.selection.is_some_and(|[a, b, c, d]| a != c || b != d)
                            && ui.button("Copy range").clicked()
                        {
                            copy_cells = true;
                            ui.close();
                        }
                        if ui.button("Copy rows").clicked() {
                            copy = true;
                            ui.close();
                        }
                        if editable {
                            if ui.button("Edit cell").clicked() {
                                begin = true;
                                ui.close();
                            }
                            if ui.button("Paste here").clicked() {
                                paste = true;
                                ui.close();
                            }
                        }
                        if !sheet.undo.is_empty() && ui.button("Undo edit").clicked() {
                            *self.intent = Intent::Undo;
                            ui.close();
                        }
                    });
                    if begin
                        && editable
                        && let Some(v) = value
                    {
                        sheet.editor = Some(CellEdit {
                            item: item.id.clone(),
                            key: key.clone(),
                            text: v.clipboard(),
                        });
                        editing = true;
                        ui.ctx().request_repaint();
                    }
                }
                hline(&cells, left, row.bottom() - 1., columns.width());
            }
        });
        if !editing {
            sheet.editor = None;
        }
        if paste {
            controls::request_paste(ui.ctx(), ui.memory(|m| m.focused()), sheet.active.clone());
        }
        if !editing && !ui.ctx().egui_wants_keyboard_input() && !ui.ctx().any_popup_open() {
            if ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy))) {
                if sheet.copy_range(s, ui.ctx()) {
                } else if sheet.checked.is_empty()
                    && let Some((id, key)) = &sheet.active
                    && let Some(v) = s.item(id).and_then(|row| row.values.get(key))
                {
                    ui.ctx().copy_text(v.clipboard());
                } else {
                    copy = true;
                }
            }
            if !sheet.undo.is_empty()
                && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Z))
            {
                *self.intent = Intent::Undo;
            }
            if let Some((id, key)) = &sheet.active
                && let Some(start) = sheet.order.iter().position(|p| p == key)
                && let Some(text) = ui.input(|i| {
                    i.events.iter().find_map(|e| {
                        if let egui::Event::Paste(x) = e {
                            Some(x.clone())
                        } else {
                            None
                        }
                    })
                })
            {
                match s.paste_cells(id, &sheet.order[start..], &text) {
                    Ok(edits) => *self.intent = Intent::Edit(edits),
                    Err(err) => self.state.notice = Some((err, ui.input(|i| i.time) + 2.6)),
                }
            }
        }
        if copy_cells {
            sheet.copy_range(s, ui.ctx());
        }
        if copy {
            sheet.copy_rows(s, ui.ctx());
        }
        if s.is_empty() {
            label(
                ui,
                body.center(),
                Align2::CENTER_CENTER,
                "No matching records",
                15.,
                true,
                pal.sub,
            );
        }
        vline(ui, left - 1., head.top(), body.bottom() - head.top());
        fill(ui, footer, 0, pal.soft);
        let n = sheet.checked.len();
        label(
            ui,
            footer.left_center() + vec2(16., 0.),
            Align2::LEFT_CENTER,
            &format!("{} rows     ·     {n} selected", s.len()),
            13.,
            true,
            pal.body,
        );
        if n > 0
            && tool(
                ui,
                rect(x + 211., footer.top(), 36., 36.),
                "clear-checks",
                "Clear selection",
                Icon::X,
                pal.sub,
            )
        {
            sheet.totals = None;
            sheet.checked.clear();
        }
        if n > 0 && r.width() > 450. {
            let summary = sheet.totals.get_or_insert_with(|| {
                s.spec()
                    .properties
                    .iter()
                    .filter_map(|p| {
                        let mut total = 0i128;
                        for id in &sheet.checked {
                            let Value::Number { number, .. } = s.item(id)?.values.get(&p.id)?
                            else {
                                return None;
                            };
                            total += i128::from(*number);
                        }
                        Some(format!("{}  {total}", p.label))
                    })
                    .take(3)
                    .collect::<Vec<_>>()
                    .join("     ·     ")
            });
            line(
                ui,
                rect(x + 260., footer.top(), r.width() - 278., 36.),
                summary,
                13.,
                true,
                pal.accent,
            );
        } else if r.width() > 610. {
            label(
                ui,
                footer.right_center() - vec2(15., 0.),
                Align2::RIGHT_CENTER,
                "Shift-click for a range    ·    Right-click for actions",
                12.,
                false,
                pal.sub,
            );
        }
    }
}
