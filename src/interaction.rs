//! Interaction primitives shared by the built-in views and custom egui controls.
use super::*;
use egui::{Align2, CursorIcon, Id, LayerId, Order, Pos2, Rect, Response, Sense, vec2};
use std::collections::BTreeMap;
use std::time::Duration;

#[derive(Clone)]
struct Tip {
    id: Id,
    anchor: Pos2,
    title: String,
    detail: String,
    touch: bool,
    instant: bool,
}
#[derive(Clone, Default)]
struct Tips {
    custom: BTreeMap<String, String>,
    current: Option<Tip>,
    waiting: Option<(Id, f64)>,
    visible: Option<String>,
}
fn hints_key() -> Id {
    Id::unique("DualUI::tips")
}
pub(crate) fn configure(ctx: &Context, map: &BTreeMap<String, String>) {
    ctx.data_mut(|d| {
        d.insert_temp(
            hints_key(),
            Tips {
                custom: map.clone(),
                ..Default::default()
            },
        )
    });
}
pub(crate) fn visible_hint(ctx: &Context) -> Option<String> {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Tips>(hints_key())
            .visible
            .clone()
    })
}
pub(crate) fn begin_hints(ctx: &Context) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Tips>(hints_key()).current = None);
}

/// Attach help to any egui control. Use a stable key to allow per-application overrides.
/// Only describe the control here. Never pass a password or a form's text buffer.
pub fn hint(response: &Response, key: &str, title: &str, detail: &str) {
    let keyboard = response.has_focus()
        && !response.hovered()
        && response
            .ctx
            .input(|i| !i.pointer.any_down() && i.pointer.time_since_last_movement() > 0.55);
    if !(response.hovered() || response.is_pointer_button_down_on() || keyboard) {
        return;
    }
    let ctx = &response.ctx;
    let (anchor, touch) = ctx.input(|i| {
        (
            if keyboard {
                response.rect.center()
            } else {
                i.pointer.interact_pos().unwrap_or(response.rect.center())
            },
            i.any_touches(),
        )
    });
    if touch && !response.rect.expand(6.).contains(anchor) {
        return;
    }
    offer(
        ctx,
        Tip {
            id: response.id,
            anchor,
            title: title.to_owned(),
            detail: detail.to_owned(),
            touch,
            instant: false,
        },
        key,
        keyboard,
    );
}

fn offer(ctx: &Context, mut tip: Tip, key: &str, keyboard: bool) {
    ctx.data_mut(|d| {
        let tips = d.get_temp_mut_or_default::<Tips>(hints_key());
        if keyboard && tips.current.is_some() {
            return;
        }
        if let Some(custom) = tips.custom.get(key) {
            tip.detail.clone_from(custom);
        }
        tips.current = Some(tip);
    });
}

pub(crate) fn inspect(ui: &Ui, id: Id, anchor: Pos2, title: String, detail: String) {
    offer(
        ui.ctx(),
        Tip {
            id,
            anchor,
            title,
            detail,
            touch: ui.input(|i| i.any_touches()),
            instant: true,
        },
        "",
        false,
    );
}

pub(crate) fn end_hints(ctx: &Context, pal: Palette, dragging: bool) {
    let (now, cancel) = ctx.input(|i| {
        (
            i.time,
            i.key_pressed(Key::Escape)
                || i.pointer.primary_released()
                || i.pointer.secondary_down()
                || i.multi_touch().is_some(),
        )
    });
    let mut delay = None;
    let tip = ctx.data_mut(|d| {
        let tips = d.get_temp_mut_or_default::<Tips>(hints_key());
        tips.visible = None;
        let Some(t) = tips.current.take().filter(|_| !dragging && !cancel) else {
            tips.waiting = None;
            return None;
        };
        let since = match tips.waiting {
            Some((id, at)) if id == t.id => at,
            _ => now,
        };
        tips.waiting = Some((t.id, since));
        let remaining = if t.instant {
            0.
        } else if t.touch {
            0.36
        } else {
            0.48
        } - (now - since);
        if remaining > 0. {
            delay = Some(remaining);
            return None;
        }
        tips.visible = Some(if t.detail.is_empty() {
            t.title.clone()
        } else {
            format!("{} · {}", t.title, t.detail)
        });
        Some(t)
    });
    if let Some(wait) = delay {
        ctx.request_repaint_after(Duration::from_secs_f64(wait));
    }
    if let Some(t) = tip {
        bubble(ctx, ctx.content_rect(), pal, t, None);
    }
}
fn bubble(ctx: &Context, bounds: Rect, pal: Palette, t: Tip, tone: Option<Tone>) {
    let painter = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("DualUI::feedback")));
    let width = (bounds.width() - 48.).clamp(62., 290.);
    let fg = pal.surface;
    let title = painter.layout(
        t.title.chars().take(85).collect(),
        font(13.5, true),
        fg,
        width,
    );
    let sub = (!t.detail.is_empty()).then(|| {
        painter.layout(
            t.detail.chars().take(180).collect(),
            font(12.5, false),
            fg.gamma_multiply(0.92),
            width,
        )
    });
    let w = title.size().x.max(sub.as_ref().map_or(0., |s| s.size().x)) + 28.;
    let h = title.size().y + sub.as_ref().map_or(0., |s| s.size().y + 5.) + 20.;
    let shift = if t.touch { 42. } else { 17. };
    let left = if t.touch {
        t.anchor.x - w * 0.5
    } else {
        t.anchor.x + 12.
    };
    let mut y = t.anchor.y - h - shift;
    if y < bounds.top() + 5. {
        y = t.anchor.y + shift;
    }
    let b = rect(
        left.clamp(
            bounds.left() + 5.,
            (bounds.right() - w - 5.).max(bounds.left() + 5.),
        ),
        y.clamp(
            bounds.top() + 5.,
            (bounds.bottom() - h - 5.).max(bounds.top() + 5.),
        ),
        w,
        h,
    );
    painter.rect_filled(
        b.translate(vec2(0., 3.)).expand(2.),
        11,
        Color::from_black_alpha(33),
    );
    painter.rect_filled(b, 9, pal.ink);
    if let Some(tone) = tone {
        let c = match tone {
            Tone::Blue => 0x78bcff,
            Tone::Violet => 0xbaa6ff,
            Tone::Teal | Tone::Green => 0x48d6b3,
            Tone::Rose => 0xff89b8,
            Tone::Amber => 0xffbe70,
            _ => 0x9cabff,
        };
        painter.rect_filled(rect(b.left() + 4., b.top() + 8., 3., h - 16.), 2, rgb(c));
    }
    let p = b.min + vec2(14., 10.);
    let height = title.size().y;
    painter.galley(p, title, fg);
    if let Some(s) = sub {
        painter.galley(p + vec2(0., height + 5.), s, fg);
    }
}

/// A typed payload keeps the dragged object stable across scrolling and data refreshes.
#[derive(Clone, Debug)]
pub struct DragObject {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub detail: String,
    pub tone: Tone,
}
impl DragObject {
    pub fn record(item: &Item) -> Self {
        Self {
            kind: "record".into(),
            id: item.id.clone(),
            title: item.title.clone(),
            detail: item.byline.clone(),
            tone: item.tone,
        }
    }
}

/// One pointer-driven session per viewport. Start each frame with begin, register a source
/// and compatible targets, and call finish after drawing them.
#[derive(Default)]
pub struct DragSession {
    object: Option<DragObject>,
    pointer: Option<Pos2>,
    releasing: bool,
    touch: bool,
    target: Option<(String, bool)>,
    cancelled: bool,
    swipe: Option<(String, Pos2)>,
    pub(crate) quick: Option<String>,
}
impl DragSession {
    pub fn begin(&mut self, ctx: &Context) {
        self.target = None;
        let (p, release, touch, cancel) = ctx.input(|i| {
            (
                i.pointer.interact_pos().or_else(|| {
                    i.events.iter().rev().find_map(|e| match e {
                        egui::Event::PointerButton { pos, .. } => Some(*pos),
                        _ => None,
                    })
                }),
                i.pointer.primary_released(),
                i.any_touches(),
                i.key_pressed(Key::Escape)
                    || !i.focused
                    || i.multi_touch().is_some()
                    || i.events.iter().any(|e| {
                        matches!(
                            e,
                            egui::Event::Touch {
                                phase: egui::TouchPhase::Cancel,
                                ..
                            }
                        )
                    })
                    || (!i.pointer.primary_down()
                        && !i.pointer.primary_released()
                        && self.object.is_some()),
            )
        });
        self.cancelled = cancel;
        self.quick = None;
        if ctx.input(|i| i.pointer.primary_pressed()) {
            self.swipe = None;
        }
        if cancel {
            if self.object.is_some() {
                ctx.stop_dragging();
                ctx.input_mut(|i| {
                    i.consume_key(egui::Modifiers::NONE, Key::Escape);
                });
            }
            self.cancel();
            return;
        }
        if release
            && self.object.is_none()
            && let Some((id, start)) = self.swipe.take()
            && let Some(pos) = p
        {
            let delta = pos - start;
            if delta.x < -65. && delta.y.abs() < 35. {
                self.quick = Some(id);
            }
        }
        self.releasing = release;
        self.pointer = p;
        if !release {
            self.touch = touch;
        }
    }
    pub fn cancel(&mut self) {
        self.object = None;
        self.swipe = None;
        self.target = None;
        self.releasing = false;
    }
    pub fn object(&self) -> Option<&DragObject> {
        self.object.as_ref()
    }
    pub fn pointer(&self) -> Option<Pos2> {
        self.pointer
    }
    pub fn lift(&mut self, object: DragObject) {
        if !self.cancelled && self.object.is_none() {
            self.object = Some(object);
        }
    }
    pub fn source(&mut self, resp: &Response, payload: impl FnOnce() -> DragObject) {
        if !self.cancelled
            && resp.drag_started_by(egui::PointerButton::Primary)
            && self.object.is_none()
        {
            self.object = Some(payload());
            resp.ctx.request_repaint();
        }
    }
    /// Set drop feedback and return true exactly when the primary pointer releases over an allowed target.
    pub fn target(&mut self, ui: &Ui, area: Rect, allowed: bool, caption: &str) -> bool {
        if self.object.is_none()
            || !self
                .pointer
                .is_some_and(|p| area.intersect(ui.clip_rect()).contains(p))
        {
            return false;
        }
        self.target = Some((caption.to_owned(), allowed));
        allowed && self.releasing
    }
    pub fn scroll_edges(&self, ui: &Ui, bounds: Rect) {
        if self.object.is_none() || self.releasing {
            return;
        }
        if let Some(p) = self.pointer.filter(|p| bounds.contains(*p)) {
            let speed = if p.y < bounds.top() + 30. {
                1.
            } else if p.y > bounds.bottom() - 30. {
                -1.
            } else {
                0.
            };
            if speed != 0. {
                let dt = ui.input(|i| i.stable_dt.min(0.04));
                ui.scroll_with_delta_animation(
                    vec2(0., speed * 560. * dt),
                    egui::style::ScrollAnimation::none(),
                );
                ui.ctx().request_repaint();
            }
        }
    }
    pub fn finish(&mut self, ui: &Ui, bounds: Rect) {
        let pal = Palette::resolve(
            if ui.visuals().dark_mode {
                Theme::Dark
            } else {
                Theme::Light
            },
            ui.ctx(),
        );
        self.finish_with_palette(ui, bounds, pal);
    }
    fn finish_with_palette(&mut self, ui: &Ui, bounds: Rect, pal: Palette) {
        if self.releasing {
            self.cancel();
            ui.ctx().request_repaint();
            return;
        }
        if let (Some(obj), Some(p)) = (&self.object, self.pointer) {
            let valid = self.target.as_ref().is_none_or(|t| t.1);
            ui.ctx().set_cursor_icon(if valid {
                CursorIcon::Grabbing
            } else {
                CursorIcon::NotAllowed
            });
            let detail = self
                .target
                .as_ref()
                .map_or_else(|| obj.detail.clone(), |t| t.0.clone());

            bubble(
                ui.ctx(),
                bounds,
                pal,
                Tip {
                    id: Id::unique("drag"),
                    anchor: p,
                    title: obj.title.clone(),
                    detail,
                    touch: self.touch,
                    instant: true,
                },
                Some(obj.tone),
            );
        }
    }
    pub fn snapshot(&self) -> Option<serde_json::Value> {
        self.object.as_ref().map(|o|serde_json::json!({"kind":o.kind,"id":o.id,"target":self.target.as_ref().map(|t|&t.0),"allowed":self.target.as_ref().is_some_and(|t|t.1)}))
    }
}

pub(crate) fn record_response(
    ui: &Ui,
    r: Rect,
    item: &Item,
    stacked: bool,
    drag: &mut DragSession,
) -> Response {
    let touch = stacked || ui.input(|i| i.has_touch_screen());
    let id = ui.make_persistent_id(("record", &item.id));
    let mut main = r;
    if touch {
        main.max.x -= 42.;
    }
    let response = ui
        .interact(
            main,
            id,
            if touch {
                Sense::click()
            } else {
                Sense::click_and_drag()
            },
        )
        .on_hover_cursor(if touch {
            CursorIcon::PointingHand
        } else {
            CursorIcon::Grab
        });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &item.title));
    if response.hovered() || response.has_focus() || response.is_pointer_button_down_on() {
        hint(
            &response,
            &item.id,
            &item.title,
            &if touch {
                format!("{}  ·  Drag the grip for actions", item.byline)
            } else {
                format!("{}  ·  Drag for actions", item.byline)
            },
        );
    }
    if touch {
        let grip = ui
            .interact(
                rect(main.right(), r.top(), 42., r.height()),
                id.with("grip"),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::Grab);
        hint(
            &grip,
            &item.id,
            &item.title,
            "Drag to a highlighted destination",
        );
        if grip.clicked() {
            drag.quick = Some(item.id.clone());
        }
        if response.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed()) {
            drag.swipe = Some((
                item.id.clone(),
                ui.input(|i| i.pointer.press_origin())
                    .unwrap_or(main.center()),
            ));
        }
        drag.source(&grip, || DragObject::record(item));
    } else {
        drag.source(&response, || DragObject::record(item));
    }
    response
}
pub(crate) fn grip(ui: &Ui, r: Rect, stacked: bool, pal: Palette) {
    if stacked || ui.input(|i| i.has_touch_screen()) {
        icon(
            ui,
            r.right_center() - vec2(21., 0.),
            Icon::GripVertical,
            18.,
            pal.muted,
        );
    }
}

impl Render<'_> {
    pub(crate) fn drop_bucket(&mut self, ui: &Ui, r: Rect, view: &View) {
        if view.filter != Filter::Bucket {
            return;
        }
        let Some(obj) = self.state.drag.object().filter(|o| o.kind == "record") else {
            return;
        };
        let Some(item) = self.s.item(&obj.id) else {
            return;
        };
        let command =
            self.s.spec().commands.iter().find(|c| {
                c.available(item) && matches!(&c.effect,Effect::Move{to,..} if *to==view.id)
            });
        let over = self
            .state
            .drag
            .pointer()
            .is_some_and(|p| r.intersect(ui.clip_rect()).contains(p));
        if command.is_some() {
            if over {
                fill(ui, r, 8, self.palette.tint);
            }
            outline(ui, r, 8, self.palette.accent);
        }
        let name = command.map_or("Move unavailable", |c| c.label.as_str());
        if self.state.drag.target(ui, r, command.is_some(), name)
            && let Some(c) = command
        {
            self.commit_drop(ui, item, c, &view.id);
        }
    }
    fn commit_drop(&mut self, ui: &Ui, item: &Item, cmd: &Command, bucket: &str) {
        *self.intent = Intent::ActOn(item.id.clone(), cmd.id.clone());
        if let Some(p) = self.state.drag.pointer()
            && !self.state.reduced_motion
        {
            self.state.card_drop = Some((item.id.clone(), p, ui.input(|i| i.time)));
        }
        self.state.collapsed.remove(bucket);
    }
    pub(crate) fn drop_overlay(&mut self, ui: &mut Ui, surface: Rect) {
        if let Some(obj) = self.state.drag.object().filter(|o| o.kind == "record")
            && let Some(item) = self.s.item(&obj.id)
        {
            // A fixed tray keeps every permitted stage reachable even when the lane is offscreen.
            let moves: Vec<_> = self
                .s
                .spec()
                .commands
                .iter()
                .filter(|c| {
                    c.placement != Placement::Create
                        && (c.drop_target || matches!(c.effect, Effect::Move { .. }))
                        && c.available(item)
                })
                .collect();
            let width = (surface.width() - 20.).clamp(120., 620.);
            let cols = ((width / 104.).floor() as usize)
                .max(1)
                .min(moves.len() + 2);
            let rows = (moves.len() + 2).div_ceil(cols);
            let cols = (moves.len() + 2).div_ceil(rows);
            let h = rows as f32 * 50. + 12.;
            let bar = rect(
                surface.center().x - width * 0.5,
                surface.bottom() - h - 10.,
                width,
                h,
            );
            if self.state.drag.releasing && self.state.drag.pointer.is_some_and(|p| bar.contains(p))
            {
                *self.intent = Intent::None;
            }
            let overlay = ui
                .ctx()
                .layer_painter(LayerId::new(Order::Foreground, Id::unique("DualUI::drop")));
            let pal = self.palette;
            overlay.rect_filled(
                bar.translate(vec2(0., 3.)).expand(4.),
                13,
                Color::from_black_alpha(32),
            );
            overlay.rect_filled(bar, 12, pal.surface);
            overlay.rect_stroke(bar, 12, (1., pal.rule), egui::StrokeKind::Inside);
            for n in 0..moves.len() + 2 {
                let (name, tone) = if let Some(c) = moves.get(n)
                    && let Effect::Move { to, .. } = &c.effect
                {
                    self.s
                        .spec()
                        .views
                        .iter()
                        .find(|v| v.id == *to)
                        .map_or((c.label.as_str(), pal.accent), |v| {
                            (v.label.as_str(), colors(ui, v.tone.unwrap_or_default()).1)
                        })
                } else if let Some(c) = moves.get(n) {
                    (c.label.as_str(), pal.accent)
                } else if n == moves.len() {
                    ("Open", pal.accent)
                } else {
                    ("Copy title", pal.sub)
                };
                let step = (width - 12.) / cols as f32;
                let b = rect(
                    bar.left() + 9. + (n % cols) as f32 * step,
                    bar.top() + 9. + (n / cols) as f32 * 50.,
                    step - 6.,
                    44.,
                );
                let over = self.state.drag.pointer().is_some_and(|p| b.contains(p));
                overlay.rect_filled(b, 8, if over { pal.accent } else { pal.soft });
                let text = overlay.layout_no_wrap(name.to_owned(), font(13., true), tone);
                let factor = ((b.width() - 10.) / text.size().x).min(1.);
                overlay.with_clip_rect(b).text(
                    b.center(),
                    Align2::CENTER_CENTER,
                    name,
                    font((factor * 13.).max(10.), true),
                    if over { pal.on_accent } else { tone },
                );
                if self.state.drag.target(ui, b, true, name) {
                    *self.intent = Intent::None;
                    if let Some(c) = moves.get(n)
                        && let Effect::Move { to, .. } = &c.effect
                    {
                        self.commit_drop(ui, item, c, to);
                    } else if let Some(c) = moves.get(n) {
                        *self.intent = Intent::ActOn(item.id.clone(), c.id.clone());
                    } else if n == moves.len() {
                        if let Some(i) = (0..self.s.len())
                            .find(|&i| self.s.row(i).is_some_and(|v| v.id == item.id))
                        {
                            *self.intent = Intent::Open(i);
                        }
                    } else {
                        ui.ctx().copy_text(item.title.clone());
                        self.state.notice =
                            Some(("Copied title".into(), ui.input(|i| i.time) + 2.));
                    }
                }
            }
        }
        if let Some(item) = self.state.drag.quick.take() {
            self.state.quick_item = Some(item);
            self.overlay(ui, Overlay::Commands);
        }
        self.state
            .drag
            .finish_with_palette(ui, surface, self.palette);
    }
}

pub(crate) fn reorder_target(
    drag: &mut DragSession,
    s: &Session,
    ui: &Ui,
    b: Rect,
    item: &Item,
    intent: &mut Intent,
    pal: Palette,
) {
    if !s.spec().reorderable || s.sort_key().is_some() || s.grouping().is_some() {
        return;
    }
    let Some(source) = drag
        .object()
        .filter(|o| o.kind == "record" && o.id != item.id)
    else {
        return;
    };
    if matches!(
        s.spec().presentation,
        Presentation::Board | Presentation::Tree | Presentation::Agenda
    ) && s.item(&source.id).is_none_or(|v| v.bucket != item.bucket)
    {
        return;
    }
    if let Some(p) = drag
        .pointer()
        .filter(|p| b.intersect(ui.clip_rect()).contains(*p))
    {
        let id = source.id.clone();
        let after = p.y >= b.center().y;
        let y = if after { b.bottom() - 2. } else { b.top() };
        fill(
            ui,
            rect(b.left() + 4., y, b.width() - 8., 3.),
            2,
            pal.accent,
        );
        let msg = format!(
            "Insert {} {}",
            if after { "after" } else { "before" },
            item.title
        );
        if drag.target(ui, b, true, &msg) {
            *intent = Intent::Reorder(id, item.id.clone(), after);
        }
    }
}
