//! Semantic application descriptions, adaptive planning and state. No window or GPU dependency.
mod model;
mod session;
pub use model::*;
pub use session::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    #[default]
    Auto,
    Desktop,
    Ios,
    Android,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    /// Navigation, collection and detail are all visible.
    ThreePane,
    /// Navigation moves into a menu.
    Split,
    /// List and detail have separate navigation history.
    Stack,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub platform: Platform,
    pub layout: Layout,
}

impl Plan {
    /// Width is the available host width in logical points, independent of pixel density.
    pub fn resolve(requested: Platform, phone: Platform, width: f32) -> Self {
        let platform = match requested {
            Platform::Auto if width >= 760.0 => Platform::Desktop,
            Platform::Auto if phone == Platform::Ios => Platform::Ios,
            Platform::Auto => Platform::Android,
            forced => forced,
        };
        let layout = match platform {
            Platform::Desktop if width >= 1080.0 => Layout::ThreePane,
            Platform::Desktop if width >= 760.0 => Layout::Split,
            _ => Layout::Stack,
        };
        Self { platform, layout }
    }
}
