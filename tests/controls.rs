use dualui::*;

fn model(data: &str) -> Session {
    Session::new(AppSpec::from_json(data).unwrap()).unwrap()
}

#[test]
fn paste_rejects_incomplete_invalid_or_read_only_ranges_before_writing() {
    let mut s = model(include_str!("../web/examples/production.json"));
    let keys = [
        "units", "hours", "progress", "station", "owner", "site", "priority",
    ]
    .map(String::from);
    let id = "production-1";
    let original = serde_json::to_value(&s.spec().items).unwrap();
    for input in [
        "12\t2\t97\n13\t3\t101",
        "4\t3\n2",
        "3\t1\t64\tL\tS\tM\tUrgent",
        "5\t3\n6\tx",
        "",
        "4\t3\t10\tX\tT\tM\tS\tQ",
    ] {
        assert!(
            s.paste_cells(id, &keys, input)
                .and_then(|c| s.edit_cells(&c))
                .is_err()
        );
        assert_eq!(serde_json::to_value(&s.spec().items).unwrap(), original);
    }
    s.sort_by("units").unwrap();
    let first = s.row(0).unwrap().id.clone();
    let second = s.row(1).unwrap().id.clone();
    let changes = s
        .paste_cells(&first, &keys, "320\t8 h\t98%\r\n319\t13\t99")
        .unwrap();
    let (event, inverse) = s.edit_cells(&changes).unwrap();
    assert_eq!(
        event,
        Event::Edit {
            items: vec![first.clone(), second.clone()]
        }
    );
    assert_eq!(s.item(&second).unwrap().values["hours"].clipboard(), "13");
    assert_eq!(s.row(s.len() - 1).unwrap().id, first);
    s.edit_cells(&inverse).unwrap();
    assert_eq!(serde_json::to_value(&s.spec().items).unwrap(), original);
}

#[test]
fn edited_text_is_searchable_and_selection_tracks_identity() {
    let mut s = model(include_str!("../web/examples/forecast.json"));
    let changes = s
        .paste_cells("forecast-1", &["owner".into()], "New Assignee")
        .unwrap();
    s.edit_cells(&changes).unwrap();
    s.search("new assignee".into());
    assert_eq!(s.len(), 1);
    assert_eq!(s.selected().unwrap().id, "forecast-1");
}

#[test]
fn context_actions_use_the_target_without_opening_it() {
    let mut s = model(include_str!("../web/mail.json"));
    assert!(s.item("m2").unwrap().unread);
    let action = s
        .spec()
        .commands
        .iter()
        .find(|c| matches!(c.effect, Effect::ToggleRead))
        .unwrap()
        .id
        .clone();
    s.invoke_on("m2", &action).unwrap();
    assert!(!s.item("m2").unwrap().unread);
    assert!(!s.is_open());
    let mut s = model(include_str!("../web/examples/pipeline.json"));
    assert!(s.invoke_on("pipeline-1", "move-c").is_none());
    assert_eq!(s.item("pipeline-1").unwrap().bucket, "a");
    s.invoke_on("pipeline-1", "move-b").unwrap();
    assert_eq!(s.item("pipeline-1").unwrap().bucket, "b");
}

#[test]
fn field_types_and_form_defaults_are_validated() {
    let mut s = model(include_str!("../web/examples/automation.json"));
    s.invoke("configure");
    let f = s.form.as_ref().unwrap();
    assert_eq!(f.values["percent"], "70");
    assert!(s.can_submit());
    for (key, invalid) in [
        ("start", "2027-02-29"),
        ("time", "24:00"),
        ("time", "9:01"),
        ("mode", "Other"),
        ("route", "Sms"),
        ("limit", "13"),
        ("percent", "0"),
    ] {
        s.invoke("configure");
        s.form
            .as_mut()
            .unwrap()
            .values
            .insert(key.into(), invalid.into());
        assert!(s.submit().is_none());
    }
    let date = Field {
        input: Input::Date,
        required: true,
        ..Default::default()
    };
    assert!(date.valid("2000-02-29") && !date.valid("1900-02-29"));
    let mut s = model(include_str!("../web/examples/credential.json"));
    s.invoke("credential");
    assert!(!s.can_submit());
    s.form
        .as_mut()
        .unwrap()
        .values
        .insert("password".into(), " Fictional ".into());
    assert!(!s.can_submit());
    s.form
        .as_mut()
        .unwrap()
        .values
        .insert("confirm".into(), "true".into());
    assert!(s.submit().is_some());
    s.invoke("credential");
    assert_eq!(s.form.unwrap().values["password"], "");
    let json = include_str!("../web/examples/credential.json").replace(
        "\"input\": \"password\"",
        "\"input\": \"password\", \"source\": \"title\"",
    );
    assert!(AppSpec::from_json(&json).is_err());
}

#[test]
fn worksheet_virtualizes_large_data_and_honours_motion_preference() {
    let mut spec = AppSpec::from_json(include_str!("../web/examples/production.json")).unwrap();
    spec.items = (0..10000)
        .map(|i| Item {
            id: format!("record-{i}"),
            ..spec.items[i % spec.items.len()].clone()
        })
        .collect();
    let ctx = egui::Context::default();
    let mut app = DualUi::new(&ctx, spec, Options::default()).unwrap();
    app.set_reduced_motion(true);
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1440., 900.),
            )),
            ..Default::default()
        },
        |ui| {
            app.show(ui);
        },
    );
    out.textures_delta.clear();
    assert!(app.rows_painted() > 0 && app.rows_painted() < 22);
    assert_eq!(app.snapshot()["reducedMotion"], true);
}

#[test]
fn completing_a_field_and_clicking_apply_in_the_same_pass_submits_once() {
    use egui::{Event as InputEvent, Modifiers, PointerButton, pos2};
    let ctx = egui::Context::default();
    let spec = AppSpec::from_json(include_str!("../web/examples/credential.json")).unwrap();
    let mut app = DualUi::new(&ctx, spec, Options::default()).unwrap();
    app.session.invoke("credential");
    app.session
        .form
        .as_mut()
        .unwrap()
        .values
        .insert("confirm".into(), "true".into());
    let clicks = |x, y| {
        let pos = pos2(x, y);
        let button = |pressed| InputEvent::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        vec![InputEvent::PointerMoved(pos), button(true), button(false)]
    };
    let mut render = |events| {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1366., 850.),
            )),
            events,
            ..Default::default()
        };
        let mut submitted = 0;
        let mut out = ctx.run_ui(input, |ui| {
            if matches!(app.show(ui), Some(Event::Command { .. })) {
                submitted += 1;
            }
        });
        out.textures_delta.clear();
        submitted
    };
    for _ in 0..3 {
        render(vec![]);
    }
    render(clicks(500., 382.));
    assert_eq!(render(clicks(894., 540.)), 0);
    render(clicks(500., 382.));
    let mut events = vec![InputEvent::Text("Example".into())];
    events.extend(clicks(894., 540.));
    assert_eq!(render(events), 1);
    assert_eq!(render(vec![]), 0);
}

#[test]
fn stable_reorders_respect_scope_sort_and_group() {
    let mut s = model(include_str!("../web/examples/production.json"));
    assert!(matches!(
        s.reorder("production-1", "production-3", true),
        Some(Event::Reorder { after: true, .. })
    ));
    assert_eq!(s.row(2).unwrap().id, "production-1");
    s.reverse();
    s.reorder("production-1", "production-3", true).unwrap();
    assert_eq!(s.row(s.len() - 2).unwrap().id, "production-1");
    s.sort_by("station").unwrap();
    s.then_by("units").unwrap();
    s.filter_column("units", ">=50").unwrap();
    s.group_by(Some("owner")).unwrap();
    assert!(s.reorder("production-1", "production-3", false).is_none());
    let filtered = s.len();
    assert!(filtered > 2 && filtered < 36);
    for i in 0..filtered {
        assert!(matches!(s.row(i).unwrap().values["units"],Value::Number{number,..} if number>=50));
    }
    assert_eq!(s.secondary()[0].0, "units");
    s.clear_sort();
    assert_eq!(s.grouping(), Some("owner"));
    assert_eq!(s.len(), filtered);
    s.reset_columns();
    assert_eq!(s.len(), 36);
    let mut board = model(include_str!("../web/examples/pipeline.json"));
    assert!(board.reorder("pipeline-1", "pipeline-7", true).is_none());
}
#[test]
fn formulas_recalculate_and_rollback_as_a_batch() {
    let mut s = model(include_str!("../web/examples/workbook.json"));
    let value = |s: &Session, key: &str| s.item("part-0").unwrap().values[key].clipboard();
    assert_eq!(value(&s, "margin"), "-52");
    let edit = |item: &str, key: &str, text: &str| CellEdit {
        item: item.into(),
        key: key.into(),
        text: text.into(),
    };
    let (_, undo) = s
        .edit_cells(&[edit("part-0", "qty", "11"), edit("part-0", "rate", "50")])
        .unwrap();
    assert_eq!(value(&s, "gross"), "550");
    assert_eq!(value(&s, "margin"), "270");
    assert!(s.edit_cells(&[edit("part-0", "margin", "100")]).is_err());
    assert!(
        s.edit_cells(&[
            edit("part-0", "qty", "1"),
            edit("part-1", "qty", "9223372036854775807")
        ])
        .is_err()
    );
    assert_eq!(value(&s, "margin"), "270");
    s.edit_cells(&undo).unwrap();
    assert_eq!(value(&s, "margin"), "-52");
    let mut spec = s.spec().clone();
    spec.grid.as_mut().unwrap().formulas[0].left = "margin".into();
    assert!(spec.validate().is_err());
}
#[test]
fn scheduled_changes_preserve_every_row_on_failure() {
    let mut s = model(include_str!("../web/examples/planner.json"));
    for (key, text) in [
        ("time", "25:00"),
        ("date", "2026-02-29"),
        ("resource", " "),
        ("duration", "0"),
    ] {
        let invalid = CellEdit {
            item: "task-0".into(),
            key: key.into(),
            text: text.into(),
        };
        let valid = CellEdit {
            item: "task-1".into(),
            key: "duration".into(),
            text: "7".into(),
        };
        assert!(s.edit_cells(&[valid, invalid]).is_err());
        assert_eq!(
            s.item("task-1").unwrap().values["duration"].clipboard(),
            "4"
        );
    }
    let mut a = s.row(0).unwrap().clone();
    a.title = "New assignment".into();
    let mut b = s.row(1).unwrap().clone();
    b.values.insert("time".into(), Value::Text("24:01".into()));
    assert!(s.upsert_many(vec![a.clone(), b]).is_err());
    assert!(s.upsert_many(vec![a.clone(), a.clone()]).is_err());
    assert_eq!(s.row(0).unwrap().title, "Design review");
    s.upsert_many(vec![a]).unwrap();
    s.search("New assignment".into());
    assert_eq!(s.len(), 1);
}
#[test]
fn editor_validation_is_shared_by_native_and_web() {
    let mut f = Field {
        input: Input::Masked,
        mask: "AA-###".into(),
        required: true,
        ..Default::default()
    };
    assert!(f.valid("AA-123"));
    assert!(!f.valid("AA_123"));
    f.input = Input::Color;
    assert!(f.valid("#11AaBB"));
    assert!(!f.valid("#11AAZZ"));
}
