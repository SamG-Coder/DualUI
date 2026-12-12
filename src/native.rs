use super::*;

struct Native<F> {
    app: DualUi,
    handler: F,
}
impl<F: FnMut(&mut DualUi, Event)> eframe::App for Native<F> {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if let Some(event) = self.app.show(ui) {
            (self.handler)(&mut self.app, event);
        }
    }
}

/// Run a native WebGPU window on the main thread until it closes.
pub fn run(
    spec: AppSpec,
    options: Options,
    handler: impl FnMut(&mut DualUi, Event) + 'static,
) -> Result<(), String> {
    spec.validate()?;
    let title = spec.name.clone();
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400., 900.])
            .with_min_inner_size([320., 390.]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        &title,
        native,
        Box::new(move |cc| {
            let app = DualUi::new(&cc.egui_ctx, spec, options)?;
            Ok(Box::new(Native { app, handler }))
        }),
    )
    .map_err(|e| e.to_string())
}

type Callback = unsafe extern "C" fn(*const u8, usize, *mut std::ffi::c_void);

/// # Safety
/// The caller supplies a readable UTF-8 slice and a callback/context valid until return.
/// Event bytes are borrowed only for the duration of the callback.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dualui_run(
    data: *const u8,
    len: usize,
    cb: Option<Callback>,
    user: *mut std::ffi::c_void,
) -> i32 {
    if data.is_null() || len > isize::MAX as usize {
        return 1;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    let Ok(spec) = std::str::from_utf8(bytes)
        .map_err(|e| e.to_string())
        .and_then(AppSpec::from_json)
    else {
        return 1;
    };
    std::panic::catch_unwind(move || {
        let result = run(spec, Options::default(), move |_, event| {
            if let Some(cb) = cb
                && let Ok(bytes) = serde_json::to_vec(&event)
            {
                unsafe { cb(bytes.as_ptr(), bytes.len(), user) };
            }
        });
        if result.is_ok() { 0 } else { 2 }
    })
    .unwrap_or(3)
}
