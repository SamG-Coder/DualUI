//! Preview any example specification with the native renderer.
use dualui::{AppSpec, Event, Options, run};

fn main() -> Result<(), String> {
    let source = std::env::args()
        .nth(1)
        .map(std::fs::read_to_string)
        .transpose()
        .map_err(|e| e.to_string())?;
    let spec = AppSpec::from_json(
        source
            .as_deref()
            .unwrap_or(include_str!("../web/examples/forecast.json")),
    )?;
    run(
        spec,
        Options {
            preview: true,
            ..Default::default()
        },
        |ui, event| {
            if let Event::Command { action, .. } = event {
                ui.notify(format!("Command received · {action}"));
            }
        },
    )
}
