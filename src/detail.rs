use super::*;
use egui::{Align2, Pos2, Rect, ScrollArea, Shape, Stroke, pos2, text::LayoutJob, vec2};

pub(crate) fn action(pal: Palette, c: &Command, item: &Item) -> (Icon, String, Color) {
    match c.effect {
        Effect::ToggleRead if item.unread => (Icon::MailOpen, "Mark read".into(), pal.body),
        Effect::ToggleRead => (Icon::Mail, "Mark unread".into(), pal.body),
        Effect::ToggleStar if item.starred => (Icon::Star, "Unstar".into(), pal.gold),
        _ => (glyph(&c.icon), c.label.clone(), pal.body),
    }
}

impl Render<'_> {
    pub(crate) fn detail(&mut self, ui: &mut Ui, r: Rect) {
        let pal = self.palette;
        let mut pane = child(ui, r, "detail");
        let ui = &mut pane;
        let Some(item) = self.s.selected() else {
            icon(
                ui,
                r.center() - vec2(0., 29.),
                glyph(&self.s.view().icon),
                38.,
                pal.muted,
            );
            label(
                ui,
                r.center() + vec2(0., 17.),
                Align2::CENTER_CENTER,
                "No selection",
                17.,
                true,
                pal.sub,
            );
            return;
        };
        let mobile = self.stacked();
        let bar = rect(r.left(), r.top(), r.width(), if mobile { 56. } else { 57. });
        self.toolbar(ui, bar, item);
        hline(ui, r.left(), bar.bottom(), r.width());
        let content = Rect::from_min_max(bar.left_bottom() + vec2(0., 1.), r.max);
        let mut body = child(ui, content, "document");
        let padding = if mobile {
            20.
        } else {
            (r.width() * 0.055).clamp(24., 52.)
        };
        let width = (content.width() - 2. * padding).clamp(40., 790.);
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .id_salt(&item.id)
            .show(&mut body, |ui| {
                let left = ui.max_rect().left() + padding;
                let start = ui.cursor().top();
                let mut y = start + if mobile { 18. } else { 26. };
                let fg = pal.ink;
                let title = ui.painter().layout(
                    item.title.clone(),
                    font(if mobile { 23. } else { 25. }, true),
                    fg,
                    width,
                );
                let size = title.size();
                ui.painter().galley(pos2(left, y), title, fg);
                if let Some(tag) = self.s.spec().views.iter().find(|v| v.id == item.tag) {
                    let (bg, fg) = colors(ui, tag.tone.unwrap_or_default());
                    let w = ui
                        .painter()
                        .layout_no_wrap(tag.label.clone(), font(12., true), fg)
                        .size()
                        .x
                        + 21.;
                    let b = if size.x + w + 14. <= width && size.y <= 40. {
                        rect(left + size.x + 14., y + size.y * 0.5 - 11., w, 23.)
                    } else {
                        y += 32.;
                        rect(left, y + size.y - 24., w, 23.)
                    };
                    fill(ui, b, 6, bg);
                    line(ui, b.shrink2(vec2(10., 0.)), &tag.label, 12., true, fg);
                }
                y += size.y + 24.;
                if !item.lead.is_empty() {
                    let radius = if mobile { 21. } else { 22. };
                    avatar(
                        ui,
                        pos2(left + radius, y + radius),
                        radius * 2.,
                        &item.lead,
                        item.tone,
                    );
                    let x = left + radius * 2. + 13.;
                    let end = left + width;
                    let meta_width = ui
                        .painter()
                        .layout_no_wrap(item.meta.clone(), font(13., false), pal.sub)
                        .size()
                        .x
                        .min(width * 0.34);
                    line(
                        ui,
                        rect(x, y, end - x - meta_width - 10., 21.),
                        &item.lead,
                        15.5,
                        true,
                        pal.ink,
                    );
                    line(
                        ui,
                        rect(end - meta_width - 1., y, meta_width + 1., 21.),
                        &item.meta,
                        13.,
                        false,
                        pal.sub,
                    );
                    line(
                        ui,
                        rect(x, y + 23., end - x, 21.),
                        &item.byline,
                        13.,
                        false,
                        pal.sub,
                    );
                    y += 65.;
                }
                y = self.facts(ui, rect(left, y, width, 0.), item);
                let fs = if mobile { 16. } else { 15. };
                let rich=self.s.spec().commands.iter().any(|c|matches!(&c.effect,Effect::Form{fields,..} if fields.iter().any(|f|f.input==Input::Richtext && matches!(f.source,Source::Body))));
                for p in item.body.split("\n\n") {
                    let mut job = if rich{editors::rich_job(p,pal,fs)}else{LayoutJob::simple(p.into(), font(fs, false), pal.body, width)};
                    job.wrap.max_width=width;
                    for section in &mut job.sections{section.format.line_height=Some(fs*1.53)}
                    let text = ui.painter().layout_job(job);
                    let h = text.size().y;
                    ui.painter().galley(pos2(left, y), text, pal.body);
                    y += h + 14.;
                }
                if let Some(deck) = &item.deck {
                    let w = width.min(540.);
                    let h = (w * 0.356).clamp(118., 193.);
                    let file = rect(left, y + 6., w, h + 56.);
                    let response = hit(ui, file, "slides", "Open presentation");
                    let cover = rect(left + 1., y + 7., w - 2., h - 1.);
                    slide(ui, cover, deck, 0);
                    let cy = file.bottom() - 28.;
                    let doc = rect(left + 13., cy - 16., 31., 32.);
                    fill(ui, doc, 6, rgb(0xffe8de));
                    icon(ui, doc.center(), Icon::Presentation, 19., rgb(0xc84920));
                    line(
                        ui,
                        rect(left + 55., cy - 19., w - 100., 21.),
                        &deck.name,
                        13.5,
                        true,
                        pal.ink,
                    );
                    line(
                        ui,
                        rect(left + 55., cy + 1., w - 100., 18.),
                        &format!("{} slides", deck.slides.len()),
                        12.,
                        false,
                        pal.sub,
                    );
                    icon(ui, pos2(left + w - 25., cy), Icon::Maximize2, 16., pal.sub);
                    outline(
                        ui,
                        file,
                        8,
                        if response.hovered() {
                            pal.accent
                        } else {
                            pal.rule
                        },
                    );
                    if response.clicked() {
                        self.overlay(ui, Overlay::Deck(0));
                    }
                    y = file.bottom() + 23.;
                } else {
                    y += 10.;
                }
                let mut x = left;
                for c in self
                    .s
                    .spec()
                    .commands
                    .iter()
                    .filter(|x| x.placement == Placement::Detail && x.available(item))
                {
                    let w = (ui
                        .painter()
                        .layout_no_wrap(c.label.clone(), font(14., true), pal.body)
                        .size()
                        .x
                        + 59.)
                        .min(width);
                    if x + w > left + width + 0.5 {
                        y += 52.;
                        x = left;
                    }
                    if button(
                        pal,
                        ui,
                        rect(x, y, w, if mobile { 46. } else { 38. }),
                        &c.id,
                        &c.label,
                        glyph(&c.icon),
                        false,
                    ) {
                        self.invoke(c);
                    }
                    x += w + 10.;
                }
                ui.set_min_height(y - start + 75.);
            });
    }

    fn toolbar(&mut self, ui: &Ui, r: Rect, item: &Item) {
        let pal = self.palette;
        let mobile = self.stacked();
        let mut x = r.left() + if mobile { 6. } else { 16. };
        let y = r.center().y;
        let limit = r.right() - if mobile { 8. } else { 98. };
        if mobile {
            let g = if self.ios() {
                Icon::ChevronLeft
            } else {
                Icon::ArrowLeft
            };
            if tool(
                ui,
                rect(x, y - 23., 46., 46.),
                "back",
                "Back",
                g,
                if self.ios() { pal.accent } else { pal.ink },
            ) {
                *self.intent = Intent::Back;
            }
            x += 50.;
        }
        let commands: Vec<_> = self
            .s
            .spec()
            .commands
            .iter()
            .filter(|c| c.placement == Placement::Toolbar && c.available(item))
            .collect();
        let full = !mobile
            && commands
                .iter()
                .map(|c| {
                    let (_, name, _) = action(pal, c, item);
                    ui.painter()
                        .layout_no_wrap(name, font(13.5, false), pal.body)
                        .size()
                        .x
                        + 50.
                })
                .sum::<f32>()
                < limit - x;
        let cell = if mobile { 46. } else { 39. };
        let count = commands.len();
        if mobile {
            x = x.max(limit - cell * count as f32);
        }
        for (i, c) in commands.iter().enumerate() {
            let (g, name, color) = action(pal, c, item);
            if !full && x + cell + if i + 1 < count { cell } else { 0. } > limit {
                if tool(
                    ui,
                    rect(x, y - cell / 2., cell, cell),
                    "more",
                    "More actions",
                    Icon::Ellipsis,
                    pal.body,
                ) {
                    self.overlay(ui, Overlay::Commands);
                }
                break;
            }
            let clicked = if full {
                let width = ui
                    .painter()
                    .layout_no_wrap(name.clone(), font(13.5, false), pal.body)
                    .size()
                    .x
                    + 44.;
                let b = rect(x, y - 18., width, 36.);
                let resp = hit(ui, b, &c.id, &name);
                if resp.hovered() {
                    fill(ui, b, 6, pal.soft);
                }
                icon(ui, pos2(x + 18., y), g, 17., color);
                label(
                    ui,
                    pos2(x + 34., y),
                    Align2::LEFT_CENTER,
                    &name,
                    13.5,
                    false,
                    color,
                );
                x += width + 5.;
                resp.clicked()
            } else {
                let b = rect(x, y - cell / 2., cell, cell);
                x += cell;
                tool(
                    ui,
                    b,
                    &c.id,
                    &name,
                    g,
                    if self.ios() && color == pal.body {
                        pal.accent
                    } else {
                        color
                    },
                )
            };
            if clicked {
                self.invoke(c);
            }
        }
        if !mobile {
            for (j, (name, g)) in [("Previous", Icon::ChevronUp), ("Next", Icon::ChevronDown)]
                .into_iter()
                .enumerate()
            {
                let b = rect(r.right() - 89. + j as f32 * 37., y - 18., 36., 36.);
                if tool(ui, b, name, name, g, pal.sub)
                    && let Some(i) = self.s.selected_row()
                {
                    let next = if j == 0 {
                        i.saturating_sub(1)
                    } else {
                        (i + 1).min(self.s.len().saturating_sub(1))
                    };
                    if next != i {
                        *self.intent = Intent::Open(next);
                        self.state.scroll_to = Some(next);
                    }
                }
            }
        }
    }
}

/// Resolution-independent artwork for the optional presentation concept.
pub(crate) fn slide(ui: &Ui, r: Rect, deck: &Deck, n: usize) {
    let p = ui.painter().with_clip_rect(ui.clip_rect().intersect(r));
    let page = &deck.slides[n];
    let k = (r.width() / 500.).clamp(0.52, 1.62);
    gradient(
        ui,
        r,
        rgb(0xe5efff),
        rgb(0xb8d3ff),
        rgb(0xa3adfb),
        rgb(0xe5eaff),
    );
    let at = |u: f32, v: f32| pos2(r.left() + r.width() * u, r.top() + r.height() * v);
    let sky = Color::from_white_alpha(100);
    for j in -2..13 {
        let u = 0.38 + j as f32 * 0.068;
        p.line_segment([at(u, 0.), at(u + 0.65, 1.)], Stroke::new(0.7, sky));
        p.line_segment([at(u, 0.), at(u - 0.65, 1.)], Stroke::new(0.7, sky));
    }
    // Each tile has a lit top face, two darker bevels and a fine highlight.
    let face = |pts: [Pos2; 4], shades: [u32; 4]| {
        let mut mesh = egui::Mesh::default();
        for (v, c) in pts.into_iter().zip(shades) {
            mesh.colored_vertex(v, rgb(c));
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(Shape::mesh(mesh));
    };
    for (j, (base, a, b, edge)) in [
        (0.76, 0x32309d, 0x6357eb, 0x201877),
        (0.53, 0x1357dc, 0x508dff, 0x1747bd),
        (0.30, 0x008bfa, 0x73e2ff, 0x2866dc),
    ]
    .into_iter()
    .enumerate()
    {
        let c = 0.79 + (n as f32 * 0.8 + j as f32).sin() * 0.025;
        let (l, t, h, d) = (
            at(c - 0.225, base),
            at(c, base - 0.305),
            at(c + 0.225, base),
            at(c, base + 0.305),
        );
        let offset = vec2(0., r.height() * 0.09);
        face([l, d, d + offset, l + offset], [a, edge, edge, a]);
        face([d, h, h + offset, d + offset], [edge, a, a, edge]);
        face([l, t, h, d], [a, b, b, a]);
        p.add(Shape::line(
            vec![l, t, h, d, l],
            Stroke::new(1., Color::from_white_alpha(144)),
        ));
    }
    let x = at(0.06, 0.).x;
    let header = at(0., 0.19).y;
    logo(
        ui,
        pos2(x, header - 9. * k),
        0.58 * k,
        rgb(0x1261db),
        rgb(0x594ee9),
    );
    line(
        ui,
        rect(x + 21. * k, header - 12. * k, r.width() * 0.38, 24. * k),
        &deck.brand,
        13. * k,
        true,
        rgb(0x1e3576),
    );
    line(
        ui,
        rect(x, at(0., 0.47).y, r.width() * 0.50, 39. * k),
        &page.title,
        28. * k,
        true,
        rgb(0x122c63),
    );
    line(
        ui,
        rect(x, at(0., 0.72).y, r.width() * 0.50, 24. * k),
        &page.subtitle,
        14. * k,
        false,
        rgb(0x344e85),
    );
}
