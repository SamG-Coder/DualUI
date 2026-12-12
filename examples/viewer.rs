//! Preview any example specification with the native renderer.
use dualui::{AppSpec, Event, Options, run};

fn main() -> Result<(), String> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "web/examples/pipeline.json".into());
    let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let spec = AppSpec::from_json(&json)?;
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
