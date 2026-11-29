//! The overlay: the pill near the bottom of the active screen that shows a take as it happens, in the
//! theme chosen under «Overleggets utseende» (docs/design.md, Overlay). The app drives it through
//! [`Overlay`], one call per thing that happens in a take. The settings window shows each theme as a
//! [`ThemePreview`], drawn by the same code.

mod assets;
mod bars;
mod chisel;
mod draw;
mod geometry;
mod native;
mod overlay;
mod paint;
mod pill;
mod preview;
mod text;
mod texture;
mod theme;

pub use overlay::Overlay;
pub use pill::Motion;
pub use preview::ThemePreview;
