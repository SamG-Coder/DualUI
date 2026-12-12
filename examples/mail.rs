use dualui::{AppSpec, Event, Item, Options, Tone, run};

fn main() -> Result<(), String> {
    let spec = AppSpec::from_json(include_str!("../web/mail.json"))?;
    let mut serial = 0;
    run(
        spec,
        Options {
            preview: true,
            ..Default::default()
        },
        move |ui, event| {
            if let Event::Command { action, values, .. } = event {
                if matches!(action.as_str(), "compose" | "reply" | "forward") {
                    serial += 1;
                    let item = Item {
                        id: format!("local-{serial}"),
                        bucket: "sent".into(),
                        title: values["subject"].clone(),
                        body: values["body"].clone(),
                        lead: "Alex Morgan".into(),
                        byline: format!("To {}", values["to"]),
                        meta: "Now".into(),
                        tone: Tone::Blue,
                        ..Default::default()
                    };
                    if ui.upsert(item).is_ok() {
                        ui.notify("Saved to Sent in this demo");
                    }
                } else if action == "delete" {
                    ui.notify("Moved to Trash");
                } else if action == "archive" {
                    ui.notify("Moved to Archive");
                }
            }
        },
    )
}
