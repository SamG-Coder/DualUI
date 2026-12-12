//! Render and capture a real native frame. Run with cargo run --release --example native_probe.
use dualui::{AppSpec, DualUi, Options, egui};
use std::{fs::File, sync::mpsc, time::Instant};

struct Probe {
    app: DualUi,
    frames: u32,
    started: Instant,
    receiver: mpsc::Receiver<()>,
    sender: mpsc::Sender<()>,
}

impl eframe::App for Probe {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        self.app.show(ui);
        let ctx = ui.ctx();
        self.frames += 1;
        if self.frames == 5 {
            let done = self.sender.clone();
            ctx.request_screenshot(move |image| {
                let path = "target/native.png";
                let data: Vec<u8> = image.pixels().iter().flat_map(|px| px.to_array()).collect();
                let file = File::create(path).unwrap();
                let mut png = png::Encoder::new(file, image.width() as u32, image.height() as u32);
                png.set_color(png::ColorType::Rgba);
                png.set_depth(png::BitDepth::Eight);
                png.write_header().unwrap().write_image_data(&data).unwrap();
                println!("Native frame {:?} written to {path}", image.resolution());
                done.send(()).unwrap();
            });
        }
        if self.receiver.try_recv().is_ok() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else {
            assert!(
                self.started.elapsed().as_secs() < 12,
                "native capture timed out"
            );
            ctx.request_repaint();
        }
    }
}
fn main() -> eframe::Result {
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1366., 860.])
            .with_active(false),
        ..Default::default()
    };
    eframe::run_native(
        "Dual UI",
        native,
        Box::new(|cc| {
            let info = cc.wgpu_render_state.as_ref().unwrap().adapter.get_info();
            println!("Native GPU: {} ({:?})", info.name, info.backend);
            let source = std::env::args()
                .nth(1)
                .map(std::fs::read_to_string)
                .transpose()?;
            let spec = AppSpec::from_json(
                source
                    .as_deref()
                    .unwrap_or(include_str!("../web/mail.json")),
            )?;
            let mut app = DualUi::new(
                &cc.egui_ctx,
                spec,
                Options {
                    preview: true,
                    ..Default::default()
                },
            )?;
            app.set_reduced_motion(true);
            let (sender, receiver) = mpsc::channel();
            Ok(Box::new(Probe {
                app,
                frames: 0,
                started: Instant::now(),
                receiver,
                sender,
            }))
        }),
    )
}
