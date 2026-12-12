use super::*;
use egui::{Align2, Frame, Id, Response, TextEdit, pos2, vec2};

#[cfg(target_arch = "wasm32")]
fn paste_id() -> Id {
    Id::unique("dualui-clipboard")
}

type Cell = (String, String);
#[cfg(target_arch = "wasm32")]
type ClipboardResult = (Option<Id>, Option<Cell>, Option<String>);
pub(crate) fn request_paste(ctx: &Context, target: Option<Id>, cell: Option<Cell>) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (target, cell);
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let ctx = ctx.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let Some(window) = web_sys::window() else {
                return;
            };
            let clipboard = window.navigator().clipboard();
            let text = if clipboard.is_undefined() {
                None
            } else {
                wasm_bindgen_futures::JsFuture::from(clipboard.read_text())
                    .await
                    .ok()
                    .and_then(|s| s.as_string())
            };
            ctx.data_mut(|d| d.insert_temp(paste_id(), (target, cell, text)));
            ctx.request_repaint();
        });
    }
}
pub(crate) fn receive_paste(_ctx: &Context, _active: Option<&Cell>) -> Option<&'static str> {
    #[cfg(target_arch = "wasm32")]
    if let Some((id, cell, text)) = _ctx.data_mut(|d| d.remove_temp::<ClipboardResult>(paste_id()))
    {
        if id != _ctx.memory(|m| m.focused()) || (cell.is_some() && cell.as_ref() != _active) {
            return Some("Paste cancelled after changing focus");
        }
        let Some(text) = text else {
            return Some("Use your keyboard paste shortcut");
        };
        _ctx.input_mut(|i| i.events.push(egui::Event::Paste(text)));
    }
    None
}

pub(crate) fn text_menu(response: &Response, value: &mut String, secret: bool) -> bool {
    let mut changed = false;
    response.context_menu(|ui| {
        menu_style(ui);
        if !secret && ui.button("Copy field").clicked() {
            ui.ctx().copy_text(value.clone());
            ui.close();
        }
        if ui.button("Paste").clicked() {
            response.request_focus();
            request_paste(ui.ctx(), Some(response.id), None);
            ui.close();
        }
        if ui.button("Clear field").clicked() {
            value.clear();
            changed = true;
            ui.close();
        }
    });
    changed
}

pub(crate) fn menu_style(ui: &mut Ui) {
    ui.set_min_width(165.);
    ui.spacing_mut().button_padding = vec2(12., 7.);
    ui.spacing_mut().interact_size.y = 32.;
}

pub(crate) fn field(
    ui: &mut Ui,
    f: &Field,
    value: &mut String,
    width: f32,
    pal: Palette,
    generation: u64,
) {
    let id = ui.make_persistent_id((generation, &f.id));
    let w = (width - 12.).max(70.);
    ui.spacing_mut().button_padding = vec2(10., 6.);
    ui.visuals_mut().widgets.inactive.weak_bg_fill = pal.field;
    ui.visuals_mut().widgets.inactive.bg_fill = pal.rule;
    ui.visuals_mut().widgets.inactive.fg_stroke.color = pal.accent;
    ui.visuals_mut().widgets.hovered.weak_bg_fill = pal.tint;
    ui.visuals_mut().widgets.active.bg_fill = pal.accent;
    ui.visuals_mut().selection.bg_fill = pal.accent.lerp_to_gamma(pal.surface, 0.45);
    match f.input {
        Input::Switch | Input::Checkbox => {
            let mut on = value == "true";
            let (_, r) = ui.allocate_space(vec2(w, 36.));
            let resp = hit(ui, r, &f.id, &f.label);
            if resp.clicked() {
                on = !on;
                *value = on.to_string();
            }
            let t = ui.ctx().animate_bool_responsive(id, on);
            let color = pal.muted.lerp_to_gamma(pal.accent, t);
            if f.input == Input::Switch {
                let track = rect(r.left(), r.top() + 5., 46., 26.);
                fill(ui, track, 13, color);
                ui.painter().circle_filled(
                    track.left_center() + vec2(13. + 20. * t, 0.),
                    10.,
                    if on { pal.on_accent } else { Color::WHITE },
                );
            } else {
                let b = rect(r.left(), r.top() + 6., 24., 24.);
                if on {
                    fill(ui, b, 6, pal.accent);
                    icon(ui, b.center(), Icon::Check, 17., pal.on_accent);
                } else {
                    outline(ui, b, 6, pal.sub);
                }
            }
            label(
                ui,
                r.left_center() + vec2(if f.input == Input::Switch { 57. } else { 34. }, 0.),
                Align2::LEFT_CENTER,
                if f.input == Input::Checkbox {
                    if on { "Yes" } else { "No" }
                } else if on {
                    "Enabled"
                } else {
                    "Disabled"
                },
                14.,
                false,
                pal.body,
            );
        }
        Input::Select => {
            ui.spacing_mut().interact_size.y = 36.;
            let choice = egui::ComboBox::from_id_salt(id)
                .width(w)
                .selected_text(if value.is_empty() {
                    "Choose an option"
                } else {
                    value.as_str()
                })
                .show_ui(ui, |ui| {
                    ui.spacing_mut().interact_size.y = 35.;
                    for option in &f.options {
                        ui.selectable_value(value, option.clone(), option);
                    }
                });
            interaction::hint(&choice.response, &f.id, &f.label, "Choose a value");
        }
        Input::Radio => {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 15.;
                ui.spacing_mut().interact_size.y = 36.;
                for option in &f.options {
                    let radio = ui.radio_value(value, option.clone(), option);
                    interaction::hint(&radio, &f.id, &f.label, option);
                }
            });
        }
        Input::Slider | Input::Stepper => {
            let mut n = value.parse::<i32>().unwrap_or(*f.range().start());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.;
                ui.spacing_mut().slider_width = (w - 72.).max(45.);
                ui.spacing_mut().interact_size.y = 36.;
                let changed = if f.input == Input::Slider {
                    let slider = ui.add(
                        egui::Slider::new(&mut n, f.range())
                            .trailing_fill(true)
                            .handle_shape(egui::style::HandleShape::Circle),
                    );
                    if slider.dragged() {
                        interaction::inspect(
                            ui,
                            id,
                            slider
                                .interact_pointer_pos()
                                .unwrap_or(slider.rect.center()),
                            f.label.clone(),
                            n.to_string(),
                        );
                    } else {
                        interaction::hint(&slider, &f.id, &f.label, "Drag or type a value");
                    }
                    slider.changed()
                } else {
                    let minus = ui.add_sized([40., 36.], egui::Button::new("−")).clicked();
                    let amount =
                        ui.add_sized([88., 36.], egui::DragValue::new(&mut n).range(f.range()));
                    interaction::hint(
                        &amount,
                        &f.id,
                        &f.label,
                        "Drag horizontally or type a number",
                    );
                    let drag = amount.changed();
                    let plus = ui.add_sized([40., 36.], egui::Button::new("+")).clicked();
                    if minus {
                        n = n.saturating_sub(1).max(*f.range().start());
                    }
                    if plus {
                        n = n.saturating_add(1).min(*f.range().end());
                    }
                    minus || plus || drag
                };
                if changed {
                    *value = n.to_string();
                }
            });
        }
        _ => {
            let secret = f.input == Input::Password;
            let picker = matches!(f.input, Input::Date | Input::Time | Input::Color);
            if picker {
                editors::picker(ui, id, w, f, value, pal);
            }
            if f.input == Input::Richtext {
                editors::format_bar(ui, id, value);
            }
            let mut reveal = false;
            if secret {
                let start = ui.cursor().left_top();
                let b = rect(start.x + w - 40., start.y, 40., 38.);
                let eye = hit(ui, b, &format!("eye-{}", f.id), "Hold to reveal");
                reveal = eye.is_pointer_button_down_on();
                icon(
                    ui,
                    pos2(b.center().x, b.center().y),
                    if reveal { Icon::EyeOff } else { Icon::Eye },
                    19.,
                    pal.sub,
                );
            }
            let hint = match f.input {
                Input::Date => "YYYY-MM-DD",
                Input::Time => "HH:MM",
                Input::Color => "#RRGGBB",
                Input::Masked => &f.mask,
                _ => "",
            };
            let frame = Frame::NONE
                .inner_margin(9)
                .corner_radius(6)
                .fill(pal.surface)
                .stroke((1., pal.rule));
            let edit = if f.multiline || f.input == Input::Richtext {
                TextEdit::multiline(value).desired_rows(5)
            } else {
                TextEdit::singleline(value)
            };
            let response = ui.add(
                edit.id(id)
                    .password(secret && !reveal)
                    .hint_text(hint)
                    .font(font(15., false))
                    .text_color(pal.ink)
                    .frame(frame)
                    .desired_width(w - 20. - if secret || picker { 42. } else { 0. }),
            );
            interaction::hint(
                &response,
                &f.id,
                &f.label,
                if secret {
                    "Hold the eye to reveal"
                } else {
                    hint
                },
            );
            text_menu(&response, value, secret);
            if f.input == Input::Autocomplete {
                editors::suggest(ui, id, &response, value, &f.options);
            }
            if f.input == Input::Richtext {
                editors::preview(ui, value, pal);
            }
            if f.input == Input::Masked && response.changed() {
                // Include automatic separators in the stored caret position before the next keystroke.
                if let Some(mut state) = TextEdit::load_state(ui.ctx(), id)
                    && let Some(mut range) = state.cursor.char_range()
                {
                    let mut prefix: String = value
                        .chars()
                        .take(usize::from(range.primary.index))
                        .collect();
                    editors::apply_mask(&mut prefix, &f.mask);
                    range.primary.index = prefix.chars().count().into();
                    range.secondary = range.primary;
                    state.cursor.set_char_range(Some(range));
                    state.store(ui.ctx(), id);
                }
                editors::apply_mask(value, &f.mask);
            }
        }
    }
}

impl Render<'_> {
    pub(crate) fn item_menu(&mut self, response: &Response, row: usize, item: &Item) {
        response.context_menu(|ui| {
            menu_style(ui);
            if ui.button("Open record").clicked() {
                *self.intent = Intent::Open(row);
                ui.close();
            }
            if ui.button("Copy title").clicked() {
                ui.ctx().copy_text(item.title.clone());
                ui.close();
            }
            if ui.button("Copy details").clicked() {
                ui.ctx()
                    .copy_text(format!("{}\n{}\n{}", item.title, item.byline, item.body));
                ui.close();
            }
            let mut first = true;
            for c in &self.s.spec().commands {
                if c.placement != Placement::Create && c.available(item) {
                    if first {
                        ui.separator();
                        first = false;
                    }
                    let (_, label, _) = detail::action(self.palette, c, item);
                    if ui.button(label).clicked() {
                        *self.intent = Intent::ActOn(item.id.clone(), c.id.clone());
                        ui.close();
                    }
                }
            }
        });
    }
}
