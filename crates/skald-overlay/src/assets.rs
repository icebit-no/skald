//! What the themes draw with that is made once per app: the Viking themes' type, loaded into GPUI, and the
//! plates' faces, rendered once per scale. The overlay and the settings window's previews share them.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use gpui_kit::{App, Global, RenderImage};

use crate::draw::Face;
use crate::texture;
use crate::theme::Theme;

#[derive(Default)]
struct Assets {
    fonts_loaded: bool,
    faces: HashMap<(texture::Face, u32), Arc<RenderImage>>,
}

impl Global for Assets {}

/// Loads the Viking themes' type into GPUI, the first time only.
pub(crate) fn load_fonts(cx: &mut App) {
    if cx.default_global::<Assets>().fonts_loaded {
        return;
    }
    cx.global_mut::<Assets>().fonts_loaded = true;
    let fonts = vec![
        Cow::Borrowed(ALEGREYA_SANS_REGULAR),
        Cow::Borrowed(ALEGREYA_SANS_MEDIUM),
    ];
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("skald-overlay: Alegreya Sans did not load, the system font stands in: {error}");
    }
}

const ALEGREYA_SANS_REGULAR: &[u8] = include_bytes!("../assets/fonts/AlegreyaSans-Regular.ttf");
const ALEGREYA_SANS_MEDIUM: &[u8] = include_bytes!("../assets/fonts/AlegreyaSans-Medium.ttf");

/// The theme's plate face at `scale` pixels per point, rendered the first time it is needed; Rund and
/// System have none.
pub(crate) fn face(theme: Theme, scale: f32, cx: &mut App) -> Option<Face> {
    let face = match theme {
        Theme::Runepinne => texture::Face::Oak,
        Theme::SmiddJern => texture::Face::Iron,
        Theme::Rund | Theme::Omarchy(_) | Theme::Windows(_) | Theme::MacOs(_) => return None,
    };
    let key = (face, (scale * 100.0).round() as u32);
    let image = cx
        .default_global::<Assets>()
        .faces
        .entry(key)
        .or_insert_with(|| render_face(face, scale))
        .clone();
    Some(Face { image })
}

fn render_face(face: texture::Face, scale: f32) -> Arc<RenderImage> {
    let picture = texture::render(face, scale);
    // GPUI's images hold BGRA in the buffer `image` calls RGBA.
    let buffer = image::RgbaImage::from_raw(picture.width, picture.height, picture.bgra)
        .expect("the picture's buffer matches its size");
    Arc::new(RenderImage::new(vec![image::Frame::new(buffer)]))
}
