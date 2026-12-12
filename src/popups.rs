use super::*;
use egui::{Align2, Frame, Modal, Rect, ScrollArea, pos2, vec2};

impl DualUi {
    pub(crate) fn overlays(&mut self, ui: &mut Ui, r: Rect, intent: &mut Intent) {
        let pal = self.palette;
        if let Some((text, deadline)) = &self.local.notice {
            let remaining = deadline - ui.input(|i| i.time);
            if remaining > 0. {
                let w = (text.chars().count() as f32 * 7.5 + 48.).min(r.width() - 28.);
                let b = rect(r.center().x - w / 2., r.bottom() - 81., w, 44.);
                fill(ui, b, 9, pal.ink);
                line(ui, b.shrink2(vec2(15., 0.)), text, 14., false, pal.surface);
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(remaining));
            } else {
                self.local.notice = None;
            }
        }
        let overlay = self.local.overlay;
        let form = self.session.form.is_some();
        if !form && matches!(overlay, Overlay::None) {
            return;
        }
        let (name, width, height) = if form {
            let cmd = self.session.form.as_ref().unwrap().command;
            let height = match &self.session.spec().commands[cmd].effect {
                Effect::Form { fields, .. }
                    if fields.iter().any(|f| f.input == Input::Password) =>
                {
                    (164. + fields.len() as f32 * 74.).min(640.)
                }
                Effect::Form { fields, .. } if fields.len() > 4 => {
                    (164. + fields.len() as f32 * 74.).min(700.)
                }
                _ => 485.,
            };
            ("form", 570., height)
        } else {
            match overlay {
                Overlay::Navigation => ("nav", 320., 592.),
                Overlay::Deck(_) => ("deck", 810., 420.),
                Overlay::Commands => ("commands", 320., 360.),
                Overlay::None => return,
            }
        };
        let w = (r.width() - 20.).clamp(110., width);
        let h = (r.height() - 24.)
            .clamp(150., height)
            .min(if name == "deck" {
                w * 0.44 + 139.
            } else {
                height
            });
        let id = egui::Id::unique(("dualui-overlay", name));
        let mut area = Modal::default_area(id);
        if self.plan.layout == Layout::Stack && name == "commands" {
            area = area.anchor(Align2::CENTER_BOTTOM, vec2(0., -10.));
        }
        let response = Modal::new(id)
            .area(area)
            .frame(Frame::NONE.fill(pal.surface).corner_radius(14))
            .backdrop_color(Color::from_rgba_unmultiplied(11, 23, 50, 105))
            .show(ui.ctx(), |ui| {
                let (_, bounds) = ui.allocate_space(vec2(w, h));
                let x = bounds.left();
                let y = bounds.top();
                let title = if let Some(f) = &self.session.form {
                    self.session.spec().commands[f.command].label.as_str()
                } else if name == "nav" {
                    &self.session.spec().name
                } else if name == "commands" {
                    self.local
                        .quick_item
                        .as_deref()
                        .and_then(|id| self.session.item(id))
                        .map_or("Actions", |it| it.title.as_str())
                } else {
                    "Presentation"
                };
                line(
                    ui,
                    rect(x + 20., y, w - 74., 58.),
                    title,
                    18.,
                    true,
                    pal.ink,
                );
                if tool(
                    ui,
                    rect(x + w - 52., y + 6., 44., 44.),
                    "close",
                    "Close",
                    Icon::X,
                    pal.body,
                ) {
                    *intent = Intent::Cancel;
                }
                hline(ui, x, y + 57., w);
                let body = rect(x, y + 58., w, h - 68.);
                if form {
                    self.form_ui(ui, body, intent);
                } else {
                    match overlay {
                        Overlay::Navigation => {
                            let mut render = Render {
                                palette: pal,
                                density: self.density,
                                s: &self.session,
                                state: &mut self.local,
                                intent,
                                plan: self.plan,
                                options: self.options,
                            };
                            render.navigation(ui, body);
                        }
                        Overlay::Commands => {
                            let mut sub = child(ui, body, "actions");
                            ScrollArea::vertical().show(&mut sub, |ui| {
                                let quick = self.local.quick_item.as_deref();
                                if let Some(item) = quick
                                    .and_then(|id| self.session.item(id))
                                    .or_else(|| self.session.selected())
                                {
                                    ui.spacing_mut().interact_size.y = 46.;
                                    if let Some(id) = quick
                                        && ui
                                            .add_sized([w, 46.], egui::Button::new("Open record"))
                                            .clicked()
                                        && let Some(row) = (0..self.session.len()).find(|&i| {
                                            self.session.row(i).is_some_and(|x| x.id == id)
                                        })
                                    {
                                        *intent = Intent::Open(row);
                                    }
                                    if ui
                                        .add_sized([w, 46.], egui::Button::new("Copy title"))
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(item.title.clone());
                                        *intent = Intent::Cancel;
                                    }
                                    for c in &self.session.spec().commands {
                                        if c.placement != Placement::Create && c.available(item) {
                                            let (_, b) = ui.allocate_space(vec2(w, 48.));
                                            let (g, label, color) = detail::action(pal, c, item);
                                            let resp = hit(ui, b, &c.id, &label);
                                            if resp.hovered() {
                                                fill(ui, b, 6, pal.soft);
                                            }
                                            icon(
                                                ui,
                                                b.left_center() + vec2(28., 0.),
                                                g,
                                                18.,
                                                color,
                                            );
                                            line(
                                                ui,
                                                b.shrink2(vec2(54., 0.)),
                                                &label,
                                                15.,
                                                false,
                                                pal.body,
                                            );
                                            if resp.clicked() {
                                                *intent =
                                                    Intent::ActOn(item.id.clone(), c.id.clone());
                                            }
                                        }
                                    }
                                }
                            });
                        }
                        Overlay::Deck(n) => {
                            if let Some(d) = self
                                .session
                                .selected()
                                .and_then(|x| x.deck.as_ref())
                                .filter(|d| n < d.slides.len())
                            {
                                let slide =
                                    rect(x + 12., body.top() + 10., w - 24., body.height() - 66.);
                                detail::slide(ui, slide, d, n);
                                let cy = body.bottom() - 22.;
                                let count = d.slides.len();
                                label(
                                    ui,
                                    pos2(body.center().x, cy),
                                    Align2::CENTER_CENTER,
                                    &format!("{} / {count}", n + 1),
                                    14.,
                                    true,
                                    pal.body,
                                );
                                let prev = tool(
                                    ui,
                                    rect(x + 10., cy - 22., 44., 44.),
                                    "prev",
                                    "Previous slide",
                                    Icon::ChevronLeft,
                                    pal.accent,
                                );
                                let next = tool(
                                    ui,
                                    rect(x + w - 54., cy - 22., 44., 44.),
                                    "next",
                                    "Next slide",
                                    Icon::ChevronRight,
                                    pal.accent,
                                );
                                if prev || ui.input(|i| i.key_pressed(Key::ArrowLeft)) {
                                    self.local.overlay = Overlay::Deck((n + count - 1) % count);
                                    ui.ctx().request_repaint();
                                }
                                if next || ui.input(|i| i.key_pressed(Key::ArrowRight)) {
                                    self.local.overlay = Overlay::Deck((n + 1) % count);
                                    ui.ctx().request_repaint();
                                }
                            } else {
                                *intent = Intent::Cancel;
                            }
                        }
                        Overlay::None => {}
                    }
                }
            });
        if response.should_close() {
            *intent = Intent::Cancel;
        }
    }

    fn form_ui(&mut self, ui: &mut Ui, r: Rect, intent: &mut Intent) {
        let pal = self.palette;
        let command = self.session.form.as_ref().unwrap().command;
        let Effect::Form { fields, submit } = self.session.spec().commands[command].effect.clone()
        else {
            return;
        };
        let form = self.session.form.as_mut().unwrap();
        let w = r.width() - 40.;
        let area = rect(r.left() + 20., r.top() + 8., w, r.height() - 76.);
        let send = rect(r.right() - 148., r.bottom() - 52., 128., 42.);
        // A browser can deliver the last keystroke and a press on Apply in one pass.
        // Let the focused text field consume the queued input before validation.
        let applying = ui.input(|i| {
            i.pointer.interact_pos().is_some_and(|p| send.contains(p))
                && (i.pointer.primary_pressed() || i.pointer.primary_released())
        });
        let focus_policy = ui.ctx().options(|o| o.input_options.surrender_focus_on);
        if applying {
            ui.ctx().options_mut(|o| {
                o.input_options.surrender_focus_on = egui::SurrenderFocusOn::Never
            });
        }
        let mut pane = child(ui, area, "inputs");
        ScrollArea::vertical()
            .id_salt(command)
            .show(&mut pane, |ui| {
                for f in &fields {
                    let (_, t) = ui.allocate_space(vec2(w, 29.));
                    let value = form.values.get_mut(&f.id).unwrap();
                    let invalid = !matches!(f.input, Input::Checkbox | Input::Switch)
                        && !value.trim().is_empty()
                        && !f.valid(value);
                    let caption = if invalid {
                        match f.input {
                            Input::Positive => "Enter a positive whole number",
                            Input::Email => "Enter an email address",
                            Input::Date => "Enter a valid date (YYYY-MM-DD)",
                            Input::Time => "Enter a valid time (HH:MM)",
                            Input::Color => "Use a hex colour (#RRGGBB)",
                            Input::Masked => &f.mask,
                            _ => &f.label,
                        }
                    } else {
                        &f.label
                    };
                    line(
                        ui,
                        t,
                        caption,
                        13.,
                        true,
                        if invalid {
                            colors(ui, Tone::Rose).1
                        } else {
                            pal.body
                        },
                    );
                    controls::field(ui, f, value, w, pal, self.local.form_generation);
                    ui.add_space(6.);
                }
            });
        if applying {
            ui.ctx()
                .options_mut(|o| o.input_options.surrender_focus_on = focus_policy);
        }
        if self.session.can_submit() {
            if button(pal, ui, send, "submit", &submit, Icon::Check, true) {
                *intent = Intent::Submit;
            }
        } else {
            // egui hit-tests the previous frame. Keep the same target while disabled so
            // input completing a field and a click arriving together reach the valid branch.
            let disabled = ui.interact(send, ui.make_persistent_id("submit"), egui::Sense::click());
            disabled.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, false, &submit));
            fill(ui, send, 7, pal.field);
            label(
                ui,
                send.center(),
                Align2::CENTER_CENTER,
                &submit,
                14.,
                true,
                pal.sub,
            );
        }
        let discard = rect(r.left() + 12., send.top(), 85., 42.);
        let response = hit(ui, discard, "cancel", "Cancel");
        label(
            ui,
            discard.center(),
            Align2::CENTER_CENTER,
            "Cancel",
            14.,
            true,
            if response.hovered() {
                pal.accent
            } else {
                pal.body
            },
        );
        if response.clicked() {
            *intent = Intent::Cancel;
        }
    }
}
