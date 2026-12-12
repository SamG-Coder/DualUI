use dualui::*;

fn mail() -> Session {
    Session::new(AppSpec::from_json(include_str!("../web/mail.json")).unwrap()).unwrap()
}

#[test]
fn breakpoints_and_platform_overrides() {
    use Layout::*;
    use Platform::*;
    for (width, platform, layout) in [
        (390., Ios, Stack),
        (759., Ios, Stack),
        (760., Desktop, Split),
        (1079., Desktop, Split),
        (1080., Desktop, ThreePane),
    ] {
        assert_eq!(Plan::resolve(Auto, Ios, width), Plan { platform, layout });
    }
    assert_eq!(Plan::resolve(Android, Ios, 1800.).layout, Stack);
    assert_eq!(Plan::resolve(Auto, Auto, 350.).platform, Android);
}

#[test]
fn typed_rust_spec_needs_no_json_or_mail_conventions() {
    let spec = AppSpec {
        name: "Library".into(),
        views: vec![View {
            id: "books".into(),
            label: "Books".into(),
            filter: Filter::All,
            ..Default::default()
        }],
        items: vec![Item {
            id: "1".into(),
            title: "One book".into(),
            ..Default::default()
        }],
        commands: vec![Command {
            id: "save".into(),
            label: "Save".into(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut s = Session::new(spec).unwrap();
    assert_eq!(s.len(), 1);
    assert_eq!(
        s.invoke("save"),
        Some(Event::Command {
            action: "save".into(),
            item: Some("1".into()),
            values: Values::new()
        })
    );
}

#[test]
fn stable_identity_counts_and_empty_collections() {
    let mut s = mail();
    assert_eq!(s.count(0), 6);
    s.open(1);
    s.open(1);
    assert_eq!(s.count(0), 5);
    s.invoke("read");
    assert_eq!(s.count(0), 6);
    s.invoke("archive");
    assert_eq!(s.count(0), 5);
    assert_eq!(s.selected().unwrap().id, "m3");
    s.navigate("trash");
    assert!(s.is_empty());
    assert!(s.open(0).is_none());
    assert_eq!(s.invoke("delete"), None);
    assert!(s.navigate("missing").is_none());
    assert_eq!(s.view().id, "trash");
    s.navigate("archive");
    assert_eq!(s.row(0).unwrap().id, "m2");
}

#[test]
fn search_updates_and_star_filter() {
    let mut s = mail();
    s.search("  NORTHwind ".into());
    assert_eq!(s.len(), 1);
    let mut item = s.row(0).unwrap().clone();
    item.title = "Review".into();
    item.body = "New material".into();
    s.upsert(item).unwrap();
    assert!(s.is_empty());
    s.search("material".into());
    assert_eq!(s.len(), 1);
    s.invoke("star");
    s.filter(Scope::Starred);
    assert_eq!(s.len(), 1);
    s.invoke("star");
    assert!(s.is_empty());
    s.navigate("product");
    assert!(s.len() > 1);
    assert_eq!(s.query(), "");
}

#[test]
fn required_form_fields_and_event_target() {
    let mut s = mail();
    s.invoke("reply");
    assert!(!s.can_submit());
    assert_eq!(s.form.as_ref().unwrap().values["to"], "Sofia Chen");
    assert!(s.submit().is_none());
    s.form
        .as_mut()
        .unwrap()
        .values
        .insert("body".into(), "Ready".into());
    let Some(Event::Command {
        item,
        action,
        values,
    }) = s.submit()
    else {
        panic!("missing submit")
    };
    assert_eq!(item.as_deref(), Some("m1"));
    assert_eq!(action, "reply");
    assert_eq!(values["subject"], "Re: Q3 product roadmap");
    assert!(s.form.is_none());
    s.invoke("compose");
    assert!(
        s.form
            .as_ref()
            .unwrap()
            .values
            .values()
            .all(String::is_empty)
    );
}

#[test]
fn grid_sorts_numerically_and_updates_related_values() {
    let mut s =
        Session::new(AppSpec::from_json(include_str!("../web/projects.json")).unwrap()).unwrap();
    s.sort_by("progress").unwrap();
    assert_eq!(s.row(0).unwrap().id, "t7");
    assert_eq!(s.selected().unwrap().id, "alpha");
    s.invoke("complete");
    s.navigate("done");
    assert_eq!(s.len(), 2);
    for i in 0..s.len() {
        assert_eq!(
            s.row(i).unwrap().values["progress"],
            Value::Progress { percent: 100 }
        );
    }
    s.invoke("reopen");
    s.navigate("active");
    s.search("reopened".into());
    assert_eq!(s.len(), 1);
    assert_eq!(
        s.row(0).unwrap().values["progress"],
        Value::Progress { percent: 0 }
    );
    assert!(s.sort_by("unknown").is_err());
}

#[test]
fn invalid_data_cannot_corrupt_cached_views() {
    let mut s = mail();
    let mut item = s.row(0).unwrap().clone();
    item.bucket = "unknown".into();
    assert!(s.upsert(item).is_err());
    assert_eq!(s.len(), 12);
    assert_eq!(s.count(0), 6);
    assert!(AppSpec::from_json("{}").is_err());
    let mut spec = s.spec().clone();
    spec.items[1].id = spec.items[0].id.clone();
    assert!(spec.validate().unwrap_err().contains("duplicate"));
    let mut spec = s.spec().clone();
    spec.items[0].deck.as_mut().unwrap().slides.clear();
    assert!(spec.validate().is_err());
    assert!(
        AppSpec::from_json(r#"{"name":"Bad","views":[{"id":"a","label":"A"}],"typo":1}"#).is_err()
    );
}

#[test]
fn large_list_only_prepares_visible_rows() {
    let mut spec = mail().spec().clone();
    let item = spec.items[1].clone();
    spec.items = (0..10000)
        .map(|i| Item {
            id: i.to_string(),
            ..item.clone()
        })
        .collect();
    let ctx = egui::Context::default();
    let mut app = DualUi::new(&ctx, spec, Options::default()).unwrap();
    for w in [320., 390., 750., 760., 1079., 1080., 1440.] {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(w, 850.),
            )),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            app.show(ui);
        });
        // This layout-only test has no GPU texture consumer.
        output.textures_delta.clear();
        assert!((1..=12).contains(&app.rows_painted()));
    }
}
