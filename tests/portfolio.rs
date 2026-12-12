use dualui::*;
use std::collections::HashSet;
use std::fs;

fn portfolio() -> Vec<(String, AppSpec)> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("web");
    let entries: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../web/catalog.json")).unwrap();
    let mut ids = HashSet::new();
    let mut categories = HashSet::new();
    assert!(entries.len() >= 40);
    let mut result = Vec::new();
    for e in entries {
        let id = e["id"].as_str().unwrap().to_string();
        assert!(ids.insert(id.clone()));
        categories.insert(e["category"].as_str().unwrap().to_owned());
        assert!(e["guide"].as_str().unwrap().len() > 20);
        assert!(root.join(format!("shots/{id}.jpg")).is_file());
        let data = fs::read_to_string(root.join(e["path"].as_str().unwrap())).unwrap();
        let spec = AppSpec::from_json(&data).unwrap_or_else(|err| panic!("{id}: {err}"));
        assert!(!spec.items.is_empty());
        result.push((id, spec));
    }
    assert!(categories.len() >= 8);
    result
}

#[test]
fn every_action_is_reachable_and_transitions_preserve_identity() {
    for (id, spec) in portfolio() {
        for c in &spec.commands {
            let mut s = Session::new(spec.clone()).unwrap();
            if c.placement != Placement::Create {
                let i = spec
                    .views
                    .iter()
                    .find_map(|v| {
                        s.navigate(&v.id)?;
                        (0..s.len()).find(|&i| c.available(s.row(i).unwrap()))
                    })
                    .unwrap_or_else(|| panic!("{}: {} unavailable", id, c.id));
                s.open(i).unwrap();
            }
            let selected = s.selected().unwrap().id.clone();
            let mut event = s.invoke(&c.id);
            if let Effect::Form { fields, .. } = &c.effect {
                assert!(event.is_none());
                for f in fields {
                    let value = match f.input {
                        Input::Positive => "3",
                        Input::Email => "alex@example.com",
                        Input::Checkbox | Input::Switch => "true",
                        Input::Select | Input::Radio => &f.options[0],
                        Input::Slider | Input::Stepper => &f.range().start().to_string(),
                        Input::Date => "2026-12-04",
                        Input::Time => "14:00",
                        Input::Masked => &f.mask.replace('#', "1"),
                        Input::Color => "#1a42c5",
                        Input::Richtext | Input::Autocomplete | Input::Text | Input::Password => {
                            "Test"
                        }
                    };
                    s.form
                        .as_mut()
                        .unwrap()
                        .values
                        .insert(f.id.clone(), value.into());
                }
                event = s.submit();
            }
            assert!(
                matches!(event, Some(Event::Command { .. })),
                "{id}: {}",
                c.id
            );
            if let Effect::Move { to, .. } = &c.effect {
                assert_eq!(&s.item(&selected).unwrap().bucket, to);
                if spec.presentation != Presentation::Records {
                    let target = spec.views.iter().position(|v| v.id == *to).unwrap();
                    assert!(
                        s.lane(target)
                            .iter()
                            .any(|&i| s.row(i).unwrap().id == selected)
                    );
                }
            }
        }
    }
}

#[test]
fn every_example_renders_across_breakpoints_and_themes() {
    for (id, spec) in portfolio() {
        let ctx = egui::Context::default();
        let mut app = DualUi::new(&ctx, spec, Options::default()).unwrap();
        let selected = app.session.selected().unwrap().id.clone();
        for (w, theme, platform) in [
            (1440., Theme::Dark, Platform::Desktop),
            (1160., Theme::Forest, Platform::Desktop),
            (820., Theme::Plum, Platform::Desktop),
            (390., Theme::Contrast, Platform::Ios),
            (320., Theme::Light, Platform::Android),
        ] {
            app.set_platform(platform);
            app.set_theme(theme);
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(w, 900.),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                app.show(ui);
            });
            // The headless renderer stops at CPU tessellation.
            out.textures_delta.clear();
            assert!(app.rows_painted() > 0, "no rows for {id} at {w}");
            assert!(!ctx.tessellate(out.shapes, out.pixels_per_point).is_empty());
            assert_eq!(app.session.selected().unwrap().id, selected);
        }
    }
}

#[test]
fn invalid_fields_and_disallowed_transitions_are_rejected() {
    let mut s =
        Session::new(AppSpec::from_json(include_str!("../web/examples/time.json")).unwrap())
            .unwrap();
    assert!(s.invoke("move-c").is_none());
    assert_eq!(s.selected().unwrap().bucket, "a");
    s.invoke("hours");
    for invalid in ["", "0", "-1", "3.5", "text"] {
        s.form
            .as_mut()
            .unwrap()
            .values
            .insert("units".into(), invalid.into());
        assert!(!s.can_submit());
    }
    let mut s =
        Session::new(AppSpec::from_json(include_str!("../web/examples/contacts.json")).unwrap())
            .unwrap();
    s.invoke("contact");
    s.form
        .as_mut()
        .unwrap()
        .values
        .insert("byline".into(), "no@domain".into());
    assert!(!s.can_submit());
}
