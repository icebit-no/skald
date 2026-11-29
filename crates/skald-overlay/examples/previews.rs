//! Every theme's preview as the settings window shows it, on the window's light ground and on its dark
//! one:
//!
//! ```sh
//! cargo run -p skald-overlay --example previews
//! cargo run -p skald-overlay --example previews -- --width 430
//! ```
//!
//! `--width` draws the pills that wide instead of 140 pt; at 430 they are the overlay's own size. Close
//! the window or press Ctrl-C to end it.

use gpui_kit::{
    App, AppContext, Bounds, Context, FontWeight, IntoElement, ParentElement, Render, Styled,
    Window, WindowBounds, WindowOptions, div, point, px, rgb, size,
};
use skald_core::config::OverlayTheme;
use skald_overlay::ThemePreview;

/// The settings window's grounds and text in light and dark mode (skald-ui's palette).
const LIGHT: (u32, u32) = (0xf3eee3, 0x12100d);
const DARK: (u32, u32) = (0x12100d, 0xede4d0);

const THEMES: [(OverlayTheme, &str); 4] = [
    (OverlayTheme::Runepinne, "Runepinne"),
    (OverlayTheme::SmiddJern, "Smidd jern"),
    (OverlayTheme::System, "System"),
    (OverlayTheme::Usynlig, "Usynlig"),
];

struct Previews {
    width: f32,
}

impl Previews {
    fn row(&self, dark: bool) -> impl IntoElement {
        let (ground, text) = if dark { DARK } else { LIGHT };
        div()
            .flex()
            .gap(px(16.0))
            .p(px(20.0))
            .bg(rgb(ground))
            .text_color(rgb(text))
            .children(THEMES.iter().map(|(theme, name)| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .p(px(8.0))
                    .child(ThemePreview::new(theme).width(px(self.width)).dark(dark))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .child(*name),
                    )
            }))
    }
}

impl Render for Previews {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.row(false))
            .child(self.row(true))
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let width = arguments
        .iter()
        .position(|argument| argument == "--width")
        .and_then(|at| arguments.get(at + 1))
        .and_then(|width| width.parse().ok())
        .unwrap_or(140.0);
    gpui_kit::application().run(move |cx: &mut App| {
        let window = size(
            px(4.0 * (width + 32.0) + 40.0),
            px(2.0 * (width * 0.135 + 82.0)),
        );
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds {
                origin: point(px(80.0), px(80.0)),
                size: window,
            })),
            ..WindowOptions::default()
        };
        cx.open_window(options, |_, cx| cx.new(|_| Previews { width }))
            .expect("the window opens");
        cx.activate(true);
    });
}
