use super::*;
use egui::{Align2, Rect, ScrollArea, TextEdit, pos2, vec2};

impl Render<'_> {
    pub(crate) fn shell(&mut self, ui: &mut Ui, r: Rect) -> Rect {
        let pal = self.palette;
        fill(ui, r, 0, pal.surface);
        let preview = self.options.preview && r.width() >= 760.;
        let mut surface = r;
        if !self.stacked() || preview {
            self.topbar(ui, rect(r.left(), r.top(), r.width(), 60.), preview);
            surface.min.y += 60.;
        }
        if self.stacked() && preview {
            gradient(
                ui,
                surface,
                rgb(0xe6ecf8),
                rgb(0xf3f6fc),
                rgb(0xd9e4f6),
                rgb(0xe7eef8),
            );
            surface = Rect::from_center_size(
                surface.center(),
                vec2(402., (surface.height() - 44.).clamp(110., 874.)),
            );
            fill(ui, surface.expand(7.), 10, rgb(0x263650));
        }
        let mut main = child(ui, surface, "main");
        fill(&main, surface, 0, pal.surface);
        if self.stacked()
            && !self.state.reduced_motion
            && let Some((start, back)) = self.state.transition
        {
            let t = ((ui.input(|i| i.time) - start) / 0.16).clamp(0., 1.) as f32;
            if t < 1. {
                let ease = (1. - t).powi(3);
                surface = surface.translate(vec2(if back { -26. } else { 34. } * ease, 0.));
                main.multiply_opacity(1. - 0.45 * ease);
                ui.ctx().request_repaint();
            } else {
                self.state.transition = None;
            }
        }
        let mut list = surface;
        if self.plan.layout == Layout::ThreePane {
            let width = (r.width() * 0.166).clamp(208., 268.).round();
            let rail = rect(surface.left(), surface.top(), width, surface.height());
            self.navigation(&mut main, rail);
            list.min.x += width;
            vline(&main, list.left() - 1., list.top(), list.height());
        }
        if !self.stacked() {
            let workspace = self.s.spec().workspace;
            if workspace {
                self.workspace_bar(&main, rect(list.left(), list.top(), list.width(), 46.));
                list.min.y += 46.;
            }
            let left = workspace && self.state.dock == 1;
            if workspace && self.state.dock == 2 {
                self.list(&mut main, list);
                let mut open = true;
                egui::Window::new("Inspector")
                    .id(egui::Id::unique("inspector"))
                    .open(&mut open)
                    .default_pos(list.left_top() + vec2(list.width() * 0.48, 18.))
                    .default_size(vec2(435., 490.))
                    .min_size(vec2(300., 240.))
                    .resizable(true)
                    .show(ui.ctx(), |ui| {
                        let r = ui.available_rect_before_wrap();
                        ui.allocate_space(r.size());
                        self.detail(ui, r);
                    });
                if !open {
                    self.state.dock = 0
                }
                return surface;
            }
            let w = if self.worksheet_enabled() {
                if self.state.sheet.details && list.width() > 800. {
                    list.width() - 350.
                } else {
                    list.width()
                }
            } else if self.presentation() == Presentation::Board {
                (list.width() * 0.65).min(list.width() - 335.)
            } else if !self.s.spec().properties.is_empty()
                || self.presentation() != Presentation::Records
            {
                (list.width() * 0.57).min(list.width() - 355.)
            } else if self.plan.layout == Layout::ThreePane {
                (r.width() * 0.279).clamp(336., 466.)
            } else {
                (r.width() * 0.39).clamp(308., 364.)
            };
            let w = if w < list.width() {
                self.state
                    .splitter
                    .unwrap_or(w)
                    .clamp(270., (list.width() - 285.).max(270.))
            } else {
                w
            };
            let full = list;
            if left {
                list.min.x = list.max.x - w.round()
            } else {
                list.max.x = list.min.x + w.round()
            }
            let split_x = if left { list.left() - 1. } else { list.right() };
            let detail = rect(
                if left { full.left() } else { split_x + 1. },
                list.top(),
                full.width() - w.round() - 1.,
                list.height(),
            );
            self.list(&mut main, list);
            if detail.width() > 1. {
                self.detail(&mut main, detail);
                vline(&main, split_x, list.top(), list.height());
                let divider = rect(split_x - 4., list.top(), 9., list.height());
                let split = main
                    .interact(
                        divider,
                        main.make_persistent_id("splitter"),
                        egui::Sense::click_and_drag(),
                    )
                    .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
                interaction::hint(
                    &split,
                    "splitter",
                    "Resize panes",
                    "Drag the divider or double-click to reset",
                );
                if split.dragged() {
                    self.state.splitter = Some(
                        (w + split.drag_delta().x * if left { -1. } else { 1. })
                            .clamp(270., (full.width() - 285.).max(270.)),
                    );
                }
                if split.double_clicked() {
                    self.state.splitter = None;
                }
                fill(
                    &main,
                    rect(split_x - 1., list.center().y - 20., 3., 40.),
                    2,
                    if split.dragged() || split.hovered() {
                        pal.accent
                    } else {
                        pal.muted
                    },
                );
            }
        } else if self.s.is_open() {
            self.detail(&mut main, surface);
        } else {
            self.list(&mut main, list);
        }
        surface
    }

    fn workspace_bar(&mut self, ui: &Ui, r: Rect) {
        let p = self.palette;
        fill(ui, r, 0, p.soft);
        let selected = self
            .s
            .selected()
            .map(|it| it.id.as_str())
            .unwrap_or_default();
        let tabs = &mut self.state.tabs;
        if self.state.last_tab != selected {
            self.state.last_tab = selected.into();
            if !selected.is_empty() && !tabs.iter().any(|id| id == selected) {
                tabs.push(selected.into())
            }
        }
        let limit = ((r.width() - 155.) / 124.).floor().clamp(1., 7.) as usize;
        if tabs.len() > limit {
            let keep = selected.to_owned();
            tabs.retain(|x| x != selected);
            if !keep.is_empty() {
                tabs.push(keep)
            }
            tabs.drain(..tabs.len().saturating_sub(limit));
        }
        let w = ((r.width() - 155.) / (tabs.len().max(1) as f32)).min(216.);
        let mut close = None;
        for (i, id) in tabs.iter().enumerate() {
            if let Some(it) = self.s.item(id) {
                let b = rect(r.left() + 7. + w * i as f32, r.top() + 4., w - 3., 42.);
                let title = rect(b.left() + 9., b.top(), b.width() - 42., b.height());
                let resp = hit(ui, title, &format!("tab-{id}"), &it.title);
                if selected == id || resp.hovered() {
                    fill(ui, b, 5, p.surface)
                }
                if selected == id {
                    fill(
                        ui,
                        rect(b.left(), b.bottom() - 3., b.width(), 3.),
                        1,
                        p.accent,
                    )
                }
                line(ui, title, &it.title, 13., selected == id, p.ink);
                if resp.clicked() {
                    if let Some(row) = (0..self.s.len())
                        .find(|row| self.s.row(*row).is_some_and(|it| it.id == *id))
                    {
                        *self.intent = Intent::Open(row);
                        self.state.scroll_to = Some(row);
                    } else {
                        *self.intent = Intent::OpenTab(id.clone())
                    }
                }
                if tabs.len() > 1
                    && tool(
                        ui,
                        rect(b.right() - 32., b.top() + 5., 32., 32.),
                        &format!("close-{id}"),
                        "Close tab",
                        Icon::X,
                        p.sub,
                    )
                {
                    close = Some(i)
                }
            }
        }
        if let Some(i) = close {
            let gone = tabs.remove(i);
            if gone == selected {
                *self.intent = Intent::OpenTab(tabs[i.min(tabs.len() - 1)].clone())
            }
        }
        for (i, (name, g)) in [
            ("Dock right", Icon::PanelRight),
            ("Dock left", Icon::PanelLeft),
            ("Float inspector", Icon::PanelsTopLeft),
        ]
        .into_iter()
        .enumerate()
        {
            let b = rect(r.right() - 137. + i as f32 * 43., r.top() + 3., 41., 40.);
            if self.state.dock == i {
                fill(ui, b, 6, p.tint)
            }
            if tool(
                ui,
                b,
                name,
                name,
                g,
                if self.state.dock == i {
                    p.accent
                } else {
                    p.sub
                },
            ) {
                self.state.dock = i;
                ui.ctx().request_repaint()
            }
        }
        hline(ui, r.left(), r.bottom(), r.width());
    }

    fn topbar(&mut self, ui: &mut Ui, r: Rect, preview: bool) {
        let pal = self.palette;
        gradient(
            ui,
            r,
            pal.header[0],
            pal.header[1],
            pal.header[1],
            pal.header[0],
        );
        let y = r.center().y;
        let mut x = r.left() + 22.;
        if self.plan.layout == Layout::Split {
            let b = rect(x - 15., y - 22., 42., 44.);
            if hit(ui, b, "navigation", "Navigation").clicked() {
                self.overlay(ui, Overlay::Navigation);
            }
            icon(ui, b.center(), Icon::Menu, 21., Color::WHITE);
            x += 38.;
        }
        logo(ui, pos2(x, y - 14.), 0.9, rgb(0x69cbff), Color::WHITE);
        let start = if self.plan.layout == Layout::ThreePane {
            (r.width() * 0.166).clamp(208., 268.).round() + 16.
        } else {
            198.
        };
        line(
            ui,
            rect(x + 35., r.top(), start - x - 42., r.height()),
            &self.s.spec().name,
            20.,
            true,
            Color::WHITE,
        );
        let right = r.right() - 36.;
        if !self.s.spec().account.is_empty() {
            avatar(ui, pos2(right, y), 34., &self.s.spec().account, Tone::Blue);
        }
        let mut end = right - 40.;
        if preview {
            let w = if r.width() > 970. { 98. } else { 46. };
            end -= 3. * w;
            let bar = rect(end, y - 18., 3. * w, 36.);
            fill(ui, bar, 8, Color::from_black_alpha(37));
            for (i, (p, title, g)) in [
                (Platform::Desktop, "Desktop", Icon::Monitor),
                (Platform::Ios, "iOS", Icon::Smartphone),
                (Platform::Android, "Android", Icon::Tablet),
            ]
            .into_iter()
            .enumerate()
            {
                let b = rect(end + i as f32 * w, y - 18., w, 36.);
                let h = hit(ui, b, title, title);
                let on = self.plan.platform == p;
                if on || h.hovered() {
                    fill(
                        ui,
                        b.shrink(3.),
                        6,
                        Color::from_white_alpha(if on { 53 } else { 24 }),
                    );
                }
                let c = if on { Color::WHITE } else { rgb(0xcbdcff) };
                if w > 46. {
                    let pad = if p == Platform::Ios { 23. } else { 12. };
                    icon(ui, pos2(b.left() + pad + 8., y), g, 16., c);
                    label(
                        ui,
                        pos2(b.left() + pad + 22., y),
                        Align2::LEFT_CENTER,
                        title,
                        12.5,
                        true,
                        c,
                    );
                } else {
                    icon(ui, b.center(), g, 18., c);
                }
                if h.clicked() {
                    *self.intent = Intent::Switch(if p == Platform::Desktop {
                        Platform::Auto
                    } else {
                        p
                    });
                }
            }
        }
        if !self.stacked() {
            self.search(
                ui,
                rect(
                    r.left() + start,
                    y - 18.,
                    (end - start - 24.).min(530.),
                    36.,
                ),
                true,
            );
        }
    }

    fn search(&mut self, ui: &mut Ui, r: Rect, top: bool) {
        let pal = self.palette;
        let android = !self.ios() && !top;
        let round = if top {
            7
        } else if android {
            25
        } else {
            11
        };
        fill(ui, r, round, pal.field);
        let center = r.center();
        if android {
            let b = rect(r.left() + 2., r.top(), 46., r.height());
            if tool(ui, b, "nav", "Navigation", Icon::Menu, pal.body) {
                self.overlay(ui, Overlay::Navigation);
            }
        } else {
            icon(
                ui,
                pos2(r.left() + 20., center.y),
                Icon::Search,
                17.,
                pal.sub,
            );
        }
        let x = r.left() + if android { 50. } else { 37. };
        let h = if top { 22. } else { 26. };
        let v = rect(x, center.y - h * 0.5, r.right() - x - 40., h);
        let hint = if self.s.spec().search_hint.is_empty() {
            "Search"
        } else {
            &self.s.spec().search_hint
        };
        let size = if top { 14. } else { 16. };
        let response = ui.place(
            v,
            TextEdit::singleline(&mut self.state.search)
                .id(ui.make_persistent_id("search"))
                .font(font(size, false))
                .frame(egui::Frame::NONE)
                .text_color(pal.ink)
                .hint_text(
                    egui::RichText::new(hint)
                        .font(font(size, false))
                        .color(pal.sub),
                ),
        );
        interaction::hint(&response, "search", hint, "Press / to focus search");
        if self.state.focus_search {
            response.request_focus();
            self.state.focus_search = false;
        }
        if controls::text_menu(&response, &mut self.state.search, false) || response.changed() {
            *self.intent = Intent::Search;
        }
        if !self.state.search.is_empty() {
            if tool(
                ui,
                rect(r.right() - 38., r.top(), 36., r.height()),
                "clear",
                "Clear search",
                Icon::X,
                pal.sub,
            ) {
                self.state.search.clear();
                *self.intent = Intent::Search;
            }
        } else if top {
            let key = rect(r.right() - 31., center.y - 10., 21., 20.);
            outline(ui, key, 4, pal.rule);
            label(
                ui,
                key.center(),
                Align2::CENTER_CENTER,
                "/",
                12.,
                false,
                pal.sub,
            );
        } else if android && !self.s.spec().account.is_empty() {
            avatar(
                ui,
                pos2(r.right() - 25., center.y),
                32.,
                &self.s.spec().account,
                Tone::Blue,
            );
        }
    }

    pub(crate) fn navigation(&mut self, ui: &mut Ui, r: Rect) {
        let pal = self.palette;
        let mobile = self.stacked();
        fill(ui, r, 0, if mobile { pal.surface } else { pal.soft });
        let mut pane = child(ui, r, "nav");
        ScrollArea::vertical()
            .id_salt("folders")
            .auto_shrink([false, false])
            .show(&mut pane, |ui| {
                let x = ui.max_rect().left() + 14.;
                let w = r.width() - 28.;
                let start = ui.cursor().top();
                let mut y = start + 18.;
                if !mobile && let Some(c) = self.create() {
                    if button(
                        pal,
                        ui,
                        rect(x, y, w, 41.),
                        &c.id,
                        &c.label,
                        glyph(&c.icon),
                        true,
                    ) {
                        *self.intent = Intent::Command(c.id.clone());
                    }
                    y += 56.;
                }
                let mut group = "";
                for (i, v) in self.s.spec().views.iter().enumerate() {
                    if v.group != group {
                        if !group.is_empty() {
                            hline(ui, x + 6., y + 11., w - 12.);
                            y += 23.;
                        }
                        group = &v.group;
                        line(
                            ui,
                            rect(x + 12., y, w - 20., 36.),
                            group,
                            12.5,
                            true,
                            pal.sub,
                        );
                        y += 37.;
                    }
                    let b = rect(x, y, w, if mobile { 48. } else { 39. });
                    let resp = hit(ui, b, &v.id, &v.label);
                    let active = v.id == self.s.view().id;
                    if active || resp.hovered() {
                        fill(
                            ui,
                            b,
                            if mobile { 18 } else { 7 },
                            if active { pal.tint } else { pal.hover },
                        );
                    }
                    self.drop_bucket(ui, b, v);
                    let fg = if active { pal.accent } else { pal.body };
                    let cy = b.center().y;
                    let tone = v.tone.map(|t| colors(ui, t).1).unwrap_or(fg);
                    icon(ui, pos2(x + 22., cy), glyph(&v.icon), 18., tone);
                    let count = self.s.count(i);
                    line(
                        ui,
                        rect(
                            x + 44.,
                            y,
                            w - if count > 0 { 90. } else { 48. },
                            b.height(),
                        ),
                        &v.label,
                        if mobile { 16. } else { 14. },
                        active,
                        fg,
                    );
                    if count > 0 {
                        label(
                            ui,
                            pos2(b.right() - 14., cy),
                            Align2::RIGHT_CENTER,
                            &count.to_string(),
                            13.,
                            true,
                            if active { pal.accent } else { pal.sub },
                        );
                    }
                    if resp.clicked() {
                        *self.intent = Intent::Navigate(v.id.clone());
                    }
                    y += b.height() + 2.;
                }
                ui.set_min_height(y - start + 12.);
            });
    }

    fn list(&mut self, ui: &mut Ui, r: Rect) {
        let pal = self.palette;
        let mut list = child(ui, r, "list");
        let ui = &mut list;
        let mobile = self.stacked();
        let ios = self.ios();
        let android = mobile && !ios;
        let mut y = r.top();
        let x = r.left();
        let w = r.width();
        let title = &self.s.view().label;
        let heading = if ios { 66. } else { 56. };
        if android {
            self.search(ui, rect(x + 14., y + 12., w - 28., 52.), false);
            y += 68.;
        }
        let tx = x + if mobile { 18. } else { 21. };
        let cy = y + heading * 0.5 + if ios { 1. } else { 0. };
        let fs = if ios {
            31.
        } else if android {
            24.
        } else {
            22.
        };
        let width = ui
            .painter()
            .layout_no_wrap(title.clone(), font(fs, true), pal.ink)
            .size()
            .x
            .min((w - 130.).max(30.));
        line(
            ui,
            rect(tx, cy - 22., width + 2., 44.),
            title,
            fs,
            true,
            pal.ink,
        );
        if !mobile {
            let n = self.s.len().to_string();
            let badge = rect(
                tx + width + 11.,
                cy - 10.,
                (n.len() as f32 * 8. + 13.).max(24.),
                21.,
            );
            fill(ui, badge, 10, pal.field);
            label(
                ui,
                badge.center(),
                Align2::CENTER_CENTER,
                &n,
                12.,
                true,
                pal.sub,
            );
        }
        if ios && let Some(c) = self.create() {
            if tool(
                ui,
                rect(r.right() - 57., cy - 22., 44., 44.),
                &c.id,
                &c.label,
                glyph(&c.icon),
                pal.accent,
            ) {
                *self.intent = Intent::Command(c.id.clone());
            }
        } else if !mobile
            && self.plan.layout == Layout::Split
            && let Some(c) = self.create()
            && tool(
                ui,
                rect(r.right() - 88., cy - 18., 36., 36.),
                &c.id,
                &c.label,
                glyph(&c.icon),
                pal.accent,
            )
        {
            *self.intent = Intent::Command(c.id.clone());
        }
        if !ios {
            let size = if mobile { 44. } else { 36. };
            if tool(
                ui,
                rect(r.right() - size - 10., cy - size * 0.5, size, size),
                "reverse",
                "Reverse order",
                if self.s.reversed() {
                    Icon::ArrowUpNarrowWide
                } else {
                    Icon::ArrowDownWideNarrow
                },
                pal.sub,
            ) {
                *self.intent = Intent::Reverse;
            }
        }
        y += heading;
        if ios {
            self.search(ui, rect(x + 16., y, w - 32., 40.), false);
            y += 49.;
        }
        let mut tabs = vec![(Scope::All, "All")];
        if self
            .s
            .spec()
            .commands
            .iter()
            .any(|c| matches!(c.effect, Effect::ToggleRead))
        {
            tabs.push((Scope::Unread, "Unread"));
        }
        if self
            .s
            .spec()
            .commands
            .iter()
            .any(|c| matches!(c.effect, Effect::ToggleStar))
            && self.s.view().filter != Filter::Starred
        {
            tabs.push((Scope::Starred, "Starred"));
        }
        if tabs.len() > 1 {
            let height = if mobile { 44. } else { 38. };
            let mut xx = if mobile {
                x + if ios { 16. } else { 0. }
            } else {
                x + 12.
            };
            if ios {
                fill(ui, rect(xx, y + 5., w - 32., 34.), 9, pal.field);
            }
            for &(scope, name) in &tabs {
                let tw = if mobile {
                    (w - if ios { 32. } else { 0. }) / tabs.len() as f32
                } else if scope == Scope::All {
                    43.
                } else {
                    79.
                };
                let b = rect(xx, y, tw, height);
                let resp = hit(ui, b, name, name);
                let active = self.s.scope() == scope;
                if active && ios {
                    fill(ui, b.shrink2(vec2(2., 7.)), 7, pal.surface);
                } else if active {
                    let pad = if mobile { tw * 0.18 } else { 8. };
                    fill(
                        ui,
                        rect(xx + pad, b.bottom() - 3., tw - 2. * pad, 3.),
                        2,
                        pal.accent,
                    );
                }
                label(
                    ui,
                    b.center(),
                    Align2::CENTER_CENTER,
                    name,
                    if mobile { 14. } else { 13.5 },
                    active,
                    if ios {
                        pal.ink
                    } else if active || resp.hovered() {
                        pal.accent
                    } else {
                        pal.sub
                    },
                );
                if resp.clicked() {
                    *self.intent = Intent::Filter(scope);
                }
                xx += tw + if mobile { 0. } else { 4. };
            }
            y += height + if ios { 9. } else { 0. };
        }
        if self
            .s
            .spec()
            .grid
            .as_ref()
            .is_some_and(|g| !g.formulas.is_empty())
        {
            let views = &self.s.spec().views;
            let tab_width = ((w - 16.) / (views.len().max(1) as f32)).min(150.);
            for (i, v) in views.iter().enumerate() {
                let b = rect(x + 8. + i as f32 * tab_width, y, tab_width, 42.);
                let resp = hit(ui, b, &format!("sheet-{}", v.id), &v.label);
                let on = self.s.view().id == v.id;
                if on || resp.hovered() {
                    fill(ui, b.shrink(2.), 6, pal.tint)
                }
                line(
                    ui,
                    b.shrink2(vec2(10., 0.)),
                    &v.label,
                    13.,
                    on,
                    if on { pal.accent } else { pal.sub },
                );
                if resp.clicked() {
                    *self.intent = Intent::Navigate(v.id.clone())
                }
            }
            y += 46.;
        }
        if self.presentation() == Presentation::Dashboard && r.height() > 360. {
            self.summary(ui, rect(x, y, w, 100.));
            y += 100.;
        }
        if mobile && self.s.spec().grid.is_some() && self.s.spec().schedule.is_none() {
            let b = rect(r.right() - 99., cy - 22., 44., 44.);
            if tool(
                ui,
                b,
                "phone-table",
                "Switch between records and worksheet",
                if self.state.sheet.phone {
                    Icon::List
                } else {
                    Icon::Table2
                },
                pal.accent,
            ) {
                self.state.sheet.phone = !self.state.sheet.phone;
                self.state.sheet.clear_selection();
                ui.ctx().request_repaint();
            }
        }
        if self.s.spec().chart.is_some()
            && !(mobile && self.state.sheet.phone)
            && r.height() > 340.
            && !self.s.is_empty()
        {
            let height = (r.height() * 0.36).clamp(174., 310.);
            self.chart(ui, rect(x, y, w, height));
            y += height;
        }
        if self.worksheet_enabled() || self.s.spec().schedule.is_some() {
            let mut bottom = r.bottom();
            if ios {
                bottom -= 64.;
                self.bottom_nav(ui, rect(x, bottom, w, 64.));
            }
            if self.s.spec().schedule.is_some() {
                self.planner(ui, rect(x, y, w, bottom - y));
            } else {
                self.worksheet(ui, rect(x, y, w, bottom - y));
            }
            return;
        }
        if self.grid(r) {
            self.header(ui, rect(x, y, w, 38.));
            y += 38.;
        }
        hline(ui, x, y, w);
        y += 1.;
        let mut bottom = r.bottom();
        if ios {
            bottom -= 64.;
            self.bottom_nav(ui, rect(x, bottom, w, 64.));
        }
        let body = rect(x, y, w, bottom - y);
        if body.height() < 1. {
            return;
        }
        if self.s.is_empty() {
            icon(
                ui,
                body.center() - vec2(0., 27.),
                Icon::Search,
                28.,
                pal.muted,
            );
            label(
                ui,
                body.center() + vec2(0., 10.),
                Align2::CENTER_CENTER,
                if self.s.query().is_empty() {
                    "Nothing here yet"
                } else {
                    "No results"
                },
                16.,
                true,
                pal.sub,
            );
        } else if matches!(
            self.presentation(),
            Presentation::Board | Presentation::Agenda | Presentation::Tree
        ) {
            self.groups(ui, body);
        } else {
            let mut viewport = child(ui, body, "items");
            viewport.spacing_mut().item_spacing.y = 0.;
            let mut scroll = ScrollArea::vertical()
                .auto_shrink([false, false])
                .id_salt("rows");
            let height = if self.grid(r) {
                if self.density == Density::Compact {
                    48.
                } else {
                    68.
                }
            } else if mobile || !self.s.spec().properties.is_empty() {
                99.
            } else {
                if self.density == Density::Compact {
                    76.
                } else {
                    94.
                }
            };
            if std::mem::take(&mut self.state.reset_scroll) {
                scroll = scroll.vertical_scroll_offset(0.);
            }
            if let Some(idx) = self.state.scroll_to.take() {
                scroll = scroll
                    .vertical_scroll_offset((idx as f32 * height - body.height() * 0.5).max(0.));
            }
            let extra = usize::from(android && self.create().is_some());
            scroll.show_rows(&mut viewport, height, self.s.len() + extra, |ui, rows| {
                self.state.drag.scroll_edges(ui, body);
                for i in rows {
                    let (_, row) = ui.allocate_space(vec2(w, height));
                    if let Some(item) = self.s.row(i) {
                        self.state.rows_painted += 1;
                        self.row(ui, row, item, i);
                    }
                }
            });
        }
        if android && let Some(c) = self.create() {
            let b = rect(r.right() - 76., bottom - 78., 58., 58.);
            let resp = hit(ui, b, &c.id, &c.label);
            fill(
                ui,
                b.translate(vec2(0., 3.)).expand(1.),
                18,
                Color::from_black_alpha(20),
            );
            fill(ui, b, 17, if resp.hovered() { pal.hover } else { pal.tint });
            icon(ui, b.center(), glyph(&c.icon), 23., pal.accent);
            if resp.clicked() {
                *self.intent = Intent::Command(c.id.clone());
            }
        }
    }

    fn bottom_nav(&mut self, ui: &Ui, r: Rect) {
        let pal = self.palette;
        let views = &self.s.spec().views;
        let more = views.len() > 4;
        let n = if more { 3 } else { views.len() };
        let tw = r.width() / (n + usize::from(more)) as f32;
        fill(ui, r, 0, pal.soft);
        hline(ui, r.left(), r.top(), r.width());
        for i in 0..(n + usize::from(more)) {
            let b = rect(r.left() + i as f32 * tw, r.top(), tw, r.height());
            let (name, g, on) = if i == n {
                (
                    "More",
                    Icon::Ellipsis,
                    !views[..n].iter().any(|v| v.id == self.s.view().id),
                )
            } else {
                (
                    views[i].label.as_str(),
                    glyph(&views[i].icon),
                    views[i].id == self.s.view().id,
                )
            };
            let fg = if on { pal.accent } else { pal.sub };
            let resp = hit(ui, b, &format!("tab-{i}"), name);
            icon(ui, b.center_top() + vec2(0., 21.), g, 22., fg);
            label(
                ui,
                b.center_top() + vec2(0., 44.),
                Align2::CENTER_CENTER,
                name,
                11.5,
                on,
                fg,
            );
            if resp.clicked() {
                if i == n {
                    self.overlay(ui, Overlay::Navigation);
                } else {
                    *self.intent = Intent::Navigate(views[i].id.clone());
                }
            }
        }
    }

    fn row(&mut self, ui: &Ui, r: Rect, item: &Item, i: usize) {
        let pal = self.palette;
        let selected = !self.stacked() && self.s.selected().is_some_and(|a| a.id == item.id);
        let response =
            interaction::record_response(ui, r, item, self.stacked(), &mut self.state.drag);
        self.item_menu(&response, i, item);
        if selected {
            fill(ui, r, 0, pal.tint);
            fill(ui, rect(r.left(), r.top(), 3., r.height()), 0, pal.accent);
        } else if !self.stacked() && response.hovered() {
            fill(ui, r, 0, pal.soft);
        }
        interaction::reorder_target(&mut self.state.drag, self.s, ui, r, item, self.intent, pal);
        interaction::grip(ui, r, self.stacked(), pal);
        let mut r = r;
        if self.stacked() || ui.input(|i| i.has_touch_screen()) {
            r.max.x -= 34.;
        }
        if response.clicked() {
            *self.intent = Intent::Open(i);
        }
        if !self.s.spec().properties.is_empty() {
            self.record(ui, r, item);
            return;
        }
        let mobile = self.stacked();
        let y = r.top()
            + if mobile {
                23.
            } else if self.density == Density::Compact {
                14.
            } else {
                22.
            };
        let x = r.left();
        let end = r.right() - 18.;
        let tx = x + if mobile { 75. } else { 72. };
        if item.unread {
            ui.painter()
                .circle_filled(pos2(x + 11., y), 3.5, pal.accent);
        }
        avatar(
            ui,
            pos2(x + 41., y + 10.),
            if mobile { 42. } else { 38. },
            item.heading(),
            item.tone,
        );
        let ts = if mobile { 12.5 } else { 12. };
        let width = ui
            .painter()
            .layout_no_wrap(item.meta.clone(), font(ts, item.unread), pal.sub)
            .size()
            .x
            .min(79.);
        line(
            ui,
            rect(end - width - 1., y - 10., width + 2., 20.),
            &item.meta,
            ts,
            item.unread,
            if item.unread { pal.accent } else { pal.sub },
        );
        line(
            ui,
            rect(tx, y - 11., end - width - tx - 7., 22.),
            item.heading(),
            if mobile { 16. } else { 14.5 },
            item.unread || selected,
            pal.ink,
        );
        let mut right = end;
        if item.starred {
            icon(ui, pos2(right - 7., y + 23.), Icon::Star, 15., pal.gold);
            right -= 21.;
        }
        if item.deck.is_some() {
            icon(ui, pos2(right - 7., y + 23.), Icon::Paperclip, 14., pal.sub);
            right -= 21.;
        }
        let ty = y + if mobile { 23. } else { 22. };
        line(
            ui,
            rect(tx, ty - 10., right - tx, 20.),
            if item.lead.is_empty() {
                &item.byline
            } else {
                &item.title
            },
            if mobile { 14.5 } else { 13.5 },
            item.unread || selected,
            pal.ink,
        );
        line(
            ui,
            rect(tx, ty + 12., end - tx, 20.),
            item.excerpt(),
            if mobile { 14. } else { 13. },
            false,
            pal.sub,
        );
        hline(
            ui,
            if mobile { tx } else { x },
            r.bottom() - 1.,
            if mobile { r.right() - tx } else { r.width() },
        );
    }
}
