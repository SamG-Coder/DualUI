//! Measures CPU-side frame preparation only, including tessellation, without a GPU or vsync.
use dualui::{AppSpec, DualUi, Options, Platform, egui::*};
use std::{hint::black_box, time::Instant};

fn main() -> Result<(), String> {
    let mut spec = AppSpec::from_json(include_str!("../web/mail.json"))?;
    let templates = std::mem::take(&mut spec.items);
    spec.items = (0..100_000)
        .map(|i| {
            let mut item = templates[i % 12].clone();
            item.id = i.to_string();
            item.title = format!("{} #{i}", item.title);
            item
        })
        .collect();
    let ctx = Context::default();
    let start = Instant::now();
    let mut app = DualUi::new(&ctx, spec, Options::default())?;
    println!(
        "100,000 items indexed in {:.2} ms",
        start.elapsed().as_secs_f64() * 1000.
    );
    let start = Instant::now();
    app.session.search("#99999".into());
    assert_eq!(app.session.len(), 1);
    println!("Search in {:.2} ms", start.elapsed().as_secs_f64() * 1000.);
    app.session.search(String::new());
    assert_eq!(app.session.len(), 100_000);
    app.session.open(0);
    app.session.back();
    for (mode, size) in [
        (Platform::Desktop, vec2(1440., 900.)),
        (Platform::Ios, vec2(390., 844.)),
        (Platform::Android, vec2(390., 844.)),
    ] {
        app.set_platform(mode);
        let mut times = Vec::new();
        let mut rows = 0;
        for n in 0..1050 {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                events: vec![
                    Event::PointerMoved(pos2(size.x * 0.34, 400.)),
                    Event::MouseWheel {
                        unit: MouseWheelUnit::Point,
                        delta: vec2(0., -32.),
                        phase: TouchPhase::Move,
                        source: MouseWheelSource::Unknown,
                        modifiers: Modifiers::NONE,
                    },
                ],
                ..Default::default()
            };
            let start = Instant::now();
            let mut out = ctx.run_ui(input, |ui| {
                app.show(ui);
            });
            out.textures_delta.clear();
            black_box(ctx.tessellate(out.shapes, out.pixels_per_point));
            if n >= 50 {
                times.push(start.elapsed().as_secs_f64() * 1000.);
                rows = rows.max(app.rows_painted());
            }
        }
        times.sort_by(f64::total_cmp);
        assert!((1..=13).contains(&rows));
        println!(
            "{mode:?}: median {:.3} ms, p95 {:.3} ms, max {rows} rows per pass",
            times[500], times[949]
        );
    }
    Ok(())
}
