//! Popover editors keep typed input and pointer selection on the same field value.
use super::*;
use egui::{Id, Popup, Response, RichText, vec2};

pub(crate) fn month_days(year: i32, month: i32) -> i32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
pub(crate) fn monday_offset(year: i32, month: i32) -> i32 {
    let last = year - 1;
    (365 * last + last / 4 - last / 100
        + last / 400
        + (1..month).map(|m| month_days(year, m)).sum::<i32>())
        % 7
}
pub(crate) const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub(crate) fn picker(ui: &mut Ui, id: Id, w: f32, f: &Field, value: &mut String, pal: Palette) {
    let p = ui.cursor().left_top();
    let r = rect(p.x + w - 40., p.y, 40., 38.);
    let response = hit(ui, r, &format!("picker-{}", f.id), &f.label);
    fill(
        ui,
        r.shrink(2.),
        7,
        if response.hovered() {
            pal.tint
        } else {
            pal.field
        },
    );
    if f.input == Input::Color {
        let mut color =
            rgb(u32::from_str_radix(value.trim_start_matches('#'), 16).unwrap_or(0x2563eb));
        let mut pane = child(ui, r, &format!("color-picker-{}", f.id));
        pane.spacing_mut().interact_size = vec2(40., 38.);
        if egui::widgets::color_picker::color_edit_button_srgba(
            &mut pane,
            &mut color,
            egui::widgets::color_picker::Alpha::Opaque,
        )
        .changed()
        {
            *value = format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b());
        }
        return;
    }
    icon(
        ui,
        r.center(),
        if f.input == Input::Date {
            Icon::CalendarDays
        } else {
            Icon::Clock
        },
        18.,
        pal.accent,
    );
    Popup::menu(&response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.spacing_mut().item_spacing = vec2(2., 2.);
            ui.spacing_mut().button_padding = vec2(4., 4.);
            if f.input == Input::Time {
                let (mut hour, mut minute) = value
                    .split_once(':')
                    .map(|(h, m)| {
                        (
                            h.parse::<u8>().unwrap_or(9).min(23),
                            m.parse::<u8>().unwrap_or_default().min(59),
                        )
                    })
                    .unwrap_or((9, 0));
                ui.label("Hours");
                egui::Grid::new(id.with("hours"))
                    .spacing(vec2(3., 3.))
                    .show(ui, |ui| {
                        for h in 0..24 {
                            if ui
                                .add_sized(
                                    [37., 32.],
                                    egui::Button::new(format!("{h:02}")).selected(h == hour),
                                )
                                .clicked()
                            {
                                hour = h;
                                *value = format!("{hour:02}:{minute:02}");
                            }
                            if h % 6 == 5 {
                                ui.end_row();
                            }
                        }
                    });
                ui.label("Minutes");
                egui::Grid::new(id.with("minutes"))
                    .spacing(vec2(3., 3.))
                    .show(ui, |ui| {
                        for m in (0..60).step_by(5) {
                            if ui
                                .add_sized(
                                    [37., 32.],
                                    egui::Button::new(format!("{m:02}")).selected(m == minute),
                                )
                                .clicked()
                            {
                                minute = m;
                                *value = format!("{hour:02}:{minute:02}");
                                ui.close();
                            }
                            if m % 30 == 25 {
                                ui.end_row();
                            }
                        }
                    });
                return;
            }
            let mut parts = value.split('-').map(|s| s.parse::<i32>().ok());
            let year = parts.next().flatten().unwrap_or(2026).clamp(1, 9999);
            let month = parts.next().flatten().unwrap_or(1).clamp(1, 12);
            let key = id.with("month");
            let mut page = ui
                .data(|d| d.get_temp::<i32>(key))
                .unwrap_or(year * 12 + month - 1);
            ui.horizontal(|ui| {
                if ui.add_sized([32., 32.], egui::Button::new("‹")).clicked() {
                    page = (page - 1).max(12);
                }
                ui.add_sized(
                    [162., 32.],
                    egui::Label::new(
                        RichText::new(format!("{}  {}", MONTHS[(page % 12) as usize], page / 12))
                            .strong(),
                    ),
                );
                if ui.add_sized([32., 32.], egui::Button::new("›")).clicked() {
                    page = (page + 1).min(119999);
                }
            });
            ui.data_mut(|d| d.insert_temp(key, page));
            let (y, m) = (page / 12, page % 12 + 1);
            egui::Grid::new(id.with("calendar"))
                .spacing(vec2(1., 2.))
                .min_col_width(32.)
                .show(ui, |ui| {
                    for name in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
                        ui.add_sized([32., 24.], egui::Label::new(name));
                    }
                    ui.end_row();
                    let offset = monday_offset(y, m);
                    for i in 0..42 {
                        let day = i + 1 - offset;
                        if (1..=month_days(y, m)).contains(&day) {
                            let date = format!("{y:04}-{m:02}-{day:02}");
                            if ui
                                .add_sized(
                                    [32., 32.],
                                    egui::Button::new(day.to_string()).selected(*value == date),
                                )
                                .clicked()
                            {
                                *value = date;
                                ui.close();
                            }
                        } else {
                            ui.label("");
                        }
                        if i % 7 == 6 {
                            ui.end_row();
                        }
                    }
                });
        });
}

pub(crate) fn apply_mask(value: &mut String, mask: &str) {
    let mut chars = value.chars().filter(char::is_ascii_alphanumeric).peekable();
    let mut formatted = String::new();
    for token in mask.chars() {
        if chars.peek().is_none() {
            break;
        }
        match token {
            '#' | 'A' => {
                if let Some(c) = chars.find(|c| {
                    if token == '#' {
                        c.is_ascii_digit()
                    } else {
                        c.is_ascii_alphabetic()
                    }
                }) {
                    formatted.push(c.to_ascii_uppercase());
                } else {
                    break;
                }
            }
            _ => formatted.push(token),
        }
    }
    *value = formatted;
}
pub(crate) fn suggest(
    ui: &mut Ui,
    id: Id,
    response: &Response,
    value: &mut String,
    options: &[String],
) {
    let query = value.to_lowercase();
    let suggestions: Vec<_> = options
        .iter()
        .filter(|v| v.to_lowercase().contains(&query) && **v != *value)
        .take(6)
        .collect();
    let key = id.with("suggestions");
    if response.has_focus() {
        ui.data_mut(|d| d.insert_temp(key, true));
    }
    if ui.data(|d| d.get_temp::<bool>(key)) != Some(true) || suggestions.is_empty() {
        return;
    }
    let popup = Popup::from_response(response).open(true).show(|ui| {
        ui.set_min_width(response.rect.width() - 12.);
        for s in suggestions {
            if ui
                .add_sized([response.rect.width() - 12., 36.], egui::Button::new(s))
                .clicked()
            {
                *value = s.clone();
                ui.data_mut(|d| d.insert_temp(key, false));
            }
        }
    });
    if !response.has_focus() && !popup.is_some_and(|p| p.response.contains_pointer()) {
        ui.data_mut(|d| d.insert_temp(key, false));
    }
}
pub(crate) fn format_bar(ui: &mut Ui, id: Id, value: &mut String) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.;
        for (name, mark) in [("Bold", "**"), ("Italic", "_"), ("Code", "`")] {
            if ui.add_sized([64., 30.], egui::Button::new(name)).clicked() {
                let selection = egui::TextEdit::load_state(ui.ctx(), id)
                    .and_then(|s| s.cursor.char_range())
                    .map(|r| r.as_sorted_char_range())
                    .map(|r| usize::from(r.start)..usize::from(r.end));
                let n = value.chars().count();
                let range = selection
                    .filter(|r| !r.is_empty() && r.end <= n)
                    .unwrap_or(0..n);
                let at = |i| value.char_indices().nth(i).map_or(value.len(), |v| v.0);
                let (a, b) = (at(range.start), at(range.end));
                value.replace_range(a..b, &format!("{mark}{}{mark}", &value[a..b]));
            }
        }
    });
    ui.add_space(4.);
}
pub(crate) fn preview(ui: &mut Ui, value: &str, pal: Palette) {
    ui.add_space(5.);
    ui.label(rich_job(value, pal, 14.));
}
pub(crate) fn rich_job(value: &str, pal: Palette, size: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let mut text = value;
    while !text.is_empty() {
        let next = ["**", "_", "`"]
            .into_iter()
            .filter_map(|mark| text.find(mark).map(|i| (i, mark)))
            .min_by_key(|x| x.0);
        let Some((at, mark)) = next else {
            job.append(
                text,
                0.,
                egui::TextFormat::simple(font(size, false), pal.body),
            );
            break;
        };
        let rest = &text[at + mark.len()..];
        job.append(
            &text[..at],
            0.,
            egui::TextFormat::simple(font(size, false), pal.body),
        );
        if let Some(end) = rest.find(mark) {
            let mut fmt = egui::TextFormat::simple(font(size, mark == "**"), pal.body);
            fmt.italics = mark == "_";
            if mark == "`" {
                fmt.background = pal.tint;
                fmt.color = pal.accent;
            }
            job.append(&rest[..end], 0., fmt);
            text = &rest[end + mark.len()..];
        } else {
            job.append(
                mark,
                0.,
                egui::TextFormat::simple(font(size, false), pal.body),
            );
            text = rest;
        }
    }
    job
}
