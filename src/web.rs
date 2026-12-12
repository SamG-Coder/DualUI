use super::*;
use wasm_bindgen::prelude::*;

struct Web {
    app: DualUi,
    dispatch: js_sys::Function,
}
impl eframe::App for Web {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if let Some(event) = self.app.show(ui)
            && let Ok(json) = serde_json::to_string(&event)
        {
            let _ = self
                .dispatch
                .call1(&JsValue::NULL, &JsValue::from_str(&json));
        }
    }
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }
}

fn platform(value: &str) -> Result<Platform, JsValue> {
    match value {
        "auto" => Ok(Platform::Auto),
        "desktop" => Ok(Platform::Desktop),
        "ios" => Ok(Platform::Ios),
        "android" => Ok(Platform::Android),
        _ => Err(JsValue::from_str("Expected auto, desktop, ios or android")),
    }
}

/// Low-level WASM adapter. The JS wrapper dispatches events outside the frame borrow.
#[wasm_bindgen]
pub struct WebHost(eframe::WebRunner);

impl WebHost {
    fn app(&self) -> Result<std::cell::RefMut<'_, Web>, JsValue> {
        self.0
            .app_mut::<Web>()
            .ok_or_else(|| JsValue::from_str("Dual UI is busy or unmounted"))
    }
}

#[wasm_bindgen]
impl WebHost {
    #[wasm_bindgen(js_name = mount)]
    pub async fn mount(
        canvas: web_sys::HtmlCanvasElement,
        json: &str,
        mode: &str,
        preview: bool,
        dispatch: js_sys::Function,
    ) -> Result<WebHost, JsValue> {
        // Session::new validates the decoded model once, before any UI can use it.
        let spec: AppSpec =
            serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let ua = web_sys::window()
            .and_then(|w| w.navigator().user_agent().ok())
            .unwrap_or_default();
        let apple = ["iPhone", "iPad", "iPod"].iter().any(|s| ua.contains(s));
        let options = Options {
            platform: platform(mode)?,
            phone: if apple {
                Platform::Ios
            } else {
                Platform::Android
            },
            preview,
        };
        let runner = eframe::WebRunner::new();
        runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |cc| {
                    let app = DualUi::new(&cc.egui_ctx, spec, options)?;
                    Ok(Box::new(Web { app, dispatch }))
                }),
            )
            .await?;
        Ok(Self(runner))
    }
    pub fn platform(&self, mode: &str) -> Result<(), JsValue> {
        self.app()?.app.set_platform(platform(mode)?);
        Ok(())
    }
    pub fn theme(&self, mode: &str) -> Result<(), JsValue> {
        let theme = serde_json::from_value(serde_json::Value::String(mode.into()))
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.app()?.app.set_theme(theme);
        Ok(())
    }
    pub fn reduced_motion(&self, reduced: bool) -> Result<(), JsValue> {
        self.app()?.app.set_reduced_motion(reduced);
        Ok(())
    }
    pub fn density(&self, mode: &str) -> Result<(), JsValue> {
        let density = serde_json::from_value(serde_json::Value::String(mode.into()))
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.app()?.app.set_density(density);
        Ok(())
    }
    pub fn item(&self, id: &str) -> Result<String, JsValue> {
        serde_json::to_string(&self.app()?.app.session.item(id))
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
    pub fn upsert(&self, json: &str) -> Result<(), JsValue> {
        let item = serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.app()?
            .app
            .upsert(item)
            .map_err(|e| JsValue::from_str(&e))
    }
    pub fn upsert_many(&self, json: &str) -> Result<(), JsValue> {
        let items = serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        self.app()?
            .app
            .upsert_many(items)
            .map_err(|e| JsValue::from_str(&e))
    }
    pub fn load(&self, json: &str) -> Result<(), JsValue> {
        let spec = serde_json::from_str(json).map_err(|e| JsValue::from_str(&e.to_string()))?;
        let mut web = self.app()?;
        let mut next =
            DualUi::new(&web.app.ctx, spec, web.app.options).map_err(|e| JsValue::from_str(&e))?;
        next.set_reduced_motion(web.app.local.reduced_motion);
        web.app = next;
        web.app.ctx.request_repaint();
        Ok(())
    }
    pub fn notify(&self, text: &str) -> Result<(), JsValue> {
        self.app()?.app.notify(text);
        Ok(())
    }
    pub fn snapshot(&self) -> Result<String, JsValue> {
        Ok(self.app()?.app.snapshot().to_string())
    }
    pub fn rows(&self) -> Result<String, JsValue> {
        let app = self.app()?;
        let session = &app.app.session;
        let rows: Vec<_> = (0..session.len()).filter_map(|i| session.row(i)).collect();
        serde_json::to_string(&rows).map_err(|e| JsValue::from_str(&e.to_string()))
    }
    pub fn cancel_interaction(&self) -> Result<(), JsValue> {
        self.app()?.app.cancel_interaction();
        Ok(())
    }
    pub fn repaint(&self) -> Result<(), JsValue> {
        self.app()?.app.ctx.request_repaint();
        Ok(())
    }
    pub fn destroy(&self) {
        self.0.destroy();
    }
}
