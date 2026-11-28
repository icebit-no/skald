//! The windows' type (docs/design.md, Identity): Eczar for headings and tabs, Alegreya Sans for text and
//! Noto Sans Runic for the rune echo, carried in the program (`assets/fonts/README.md`) and loaded into
//! GPUI once.

use std::borrow::Cow;
use std::sync::Arc;

use gpui_kit::{App, FontFeatures};

/// Headings and tabs; only its SemiBold is carried.
pub const DISPLAY: &str = "Eczar";
/// Everything else, in Regular, Medium and Bold.
pub const TEXT: &str = "Alegreya Sans";
/// The rune echo.
pub const RUNIC: &str = "Noto Sans Runic";

const FILES: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/Eczar-SemiBold.ttf"),
    include_bytes!("../assets/fonts/AlegreyaSans-Regular.ttf"),
    include_bytes!("../assets/fonts/AlegreyaSans-Medium.ttf"),
    include_bytes!("../assets/fonts/AlegreyaSans-Bold.ttf"),
    include_bytes!("../assets/fonts/NotoSansRunic-Regular.ttf"),
];

pub(crate) fn load(cx: &mut App) {
    let fonts = FILES.iter().map(|&file| Cow::Borrowed(file)).collect();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("skald-ui: the windows' fonts did not load, the system font stands in: {error}");
    }
}

/// Lining figures of one width; Alegreya Sans's default figures are old-style.
pub fn figures() -> FontFeatures {
    FontFeatures(Arc::new(vec![("lnum".into(), 1), ("tnum".into(), 1)]))
}
