//! A still miniature of the pill in a theme, for the settings window's choice of theme (D-68). It is drawn
//! by the overlay's own code, so what the settings window shows is what the overlay looks like, at the
//! moment that tells the themes apart best: halfway through the carving, with runes cut behind the chisel
//! and the bars still to come in front of it. System shows the desktop's look when it is handed Omarchy's
//! theme (D-87), Windows' flyout with its acrylic flattened to one colour on Windows (D-92), macOS's
//! capsule with its Liquid Glass flattened to one colour on macOS 26 (D-93), and Rund's otherwise.

use std::time::Duration;

use gpui_kit::{Canvas, IntoElement, Pixels, Styled, canvas, px};
use skald_core::config::{HoldKey, Language, OverlayTheme};
use skald_core::futhark::{Mark, transliterate};
use skald_core::omarchy;

use crate::assets;
use crate::bars::{LIVE_BARS, LiveBar};
use crate::draw::{self, Behind, HeldKey};
use crate::geometry::{H, W};
use crate::overlay::is_dark;
use crate::paint::Painter;
use crate::pill::{Layer, Look, Scene};
use crate::theme::{Choice, Desktop, Style};

/// The pill in a theme, `width` wide and in proportion; Usynlig draws nothing. The pill's shadow reaches
/// about a twentieth of the width beyond the element, so leave that much room around it.
///
/// ```ignore
/// div().child(ThemePreview::new(&OverlayTheme::SmiddJern).width(px(140.0)))
/// ```
pub struct ThemePreview {
    choice: Option<Choice>,
    desktop: Option<omarchy::Theme>,
    width: Pixels,
    dark: Option<bool>,
    language: Language,
}

/// The width a preview takes when none is given.
const DEFAULT_WIDTH: f32 = 140.0;

/// The words carved: the site's tagline, in the interface's language (D-66).
fn words(say: Language) -> &'static str {
    say.pick("Du snakker, skalden skriver", "Du snakkar, skalden skriv")
}

/// How far across the take the chisel stands.
const CHISEL: f32 = 0.55;
const _: () = assert!(
    0.0 < CHISEL && CHISEL < 1.0,
    "the chisel stands inside the take"
);

/// The take, one bar per slot in points: speech in four phrases with a breath between them.
const TAKE: [f32; LIVE_BARS] = [
    5.0, 9.0, 14.0, 11.0, 6.0, 3.5, 8.0, 16.0, 21.0, 18.0, 12.0, 7.0, 4.0, 10.0, 19.0, 23.0, 15.0,
    9.0, 6.0, 3.5, 7.0, 13.0, 20.0, 17.0, 11.0, 14.0, 8.0, 4.0, 6.0, 12.0, 18.0, 22.0, 16.0, 10.0,
    5.0, 3.5, 9.0, 15.0, 11.0, 6.0,
];

impl ThemePreview {
    pub fn new(theme: &OverlayTheme) -> Self {
        Self {
            choice: Choice::of(theme),
            desktop: None,
            width: px(DEFAULT_WIDTH),
            dark: None,
            language: Language::default(),
        }
    }

    /// The written standard of the words carved and shown, bokmål by default (D-66).
    pub fn language(mut self, language: Language) -> Self {
        self.language = language;
        self
    }

    /// How wide the pill is drawn; its height follows.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// Omarchy's current theme, whose look System shows; without one System shows Windows' look on
    /// Windows, macOS's on macOS 26, and Rund elsewhere.
    pub fn desktop(mut self, theme: Option<omarchy::Theme>) -> Self {
        self.desktop = theme;
        self
    }

    /// Light or dark mode for Rund and System, the themes that follow it; otherwise the window's
    /// appearance.
    pub fn dark(mut self, dark: bool) -> Self {
        self.dark = Some(dark);
        self
    }

    /// The height of a preview `width` wide.
    pub fn height_for(width: Pixels) -> Pixels {
        width * (H / W)
    }
}

impl IntoElement for ThemePreview {
    type Element = Canvas<()>;

    fn into_element(self) -> Self::Element {
        let Self {
            choice,
            desktop,
            width,
            dark,
            language,
        } = self;
        canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                let Some(choice) = choice else {
                    return;
                };
                let theme = choice.drawn(desktop.map(Desktop::of));
                assets::load_fonts(cx);
                let scale = bounds.size.width.as_f32() / W;
                let face = assets::face(theme, scale * window.scale_factor(), cx);
                let dark = dark.unwrap_or_else(|| is_dark(window.appearance()));
                let style = Style::of(theme, dark);
                let take = Take::new(language);
                let mut painter = Painter::scaled(window, cx, bounds.origin, scale);
                draw::plate(&mut painter, &style, face.as_ref(), Behind::Window, 0.0);
                draw::states(
                    &mut painter,
                    &take.scene(),
                    &style,
                    theme.carves_runes(),
                    HeldKey::of(&HoldKey::default()),
                    language,
                );
            },
        )
        .w(width)
        .h(Self::height_for(width))
    }
}

/// The still take the preview shows.
struct Take {
    from: Vec<LiveBar>,
    runes: Vec<Mark>,
}

impl Take {
    fn new(say: Language) -> Self {
        let mut runes = transliterate(words(say));
        runes.truncate(LIVE_BARS);
        Self {
            // The bars have folded into the take, so where they came from no longer shows.
            from: TAKE
                .iter()
                .map(|&height| LiveBar {
                    from_right: 0.0,
                    height,
                })
                .collect(),
            runes,
        }
    }

    /// Rister once the text has arrived and the chisel runs out: the dot, the time and the hint have gone
    /// and «rister …» stands at the right.
    fn scene(&self) -> Scene<'_> {
        Scene {
            opacity: 1.0,
            layers: vec![Layer {
                alpha: 1.0,
                look: Look::Carving {
                    hands_free: false,
                    elapsed: Duration::ZERO,
                    head: 0.0,
                    label: 1.0,
                    waits: 0.0,
                    rister: 1.0,
                    fold: 1.0,
                    narrow: 0.0,
                    from: &self.from,
                    to: &TAKE,
                    chisel: CHISEL,
                    runes: Some(&self.runes),
                },
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bars::{HIGHEST_BAR, LOWEST_BAR};

    #[test]
    fn usynlig_draws_nothing_and_every_other_theme_its_pill() {
        assert!(ThemePreview::new(&OverlayTheme::Usynlig).choice.is_none());
        assert_eq!(
            ThemePreview::new(&OverlayTheme::System).choice,
            Some(Choice::System)
        );
        assert_eq!(
            ThemePreview::new(&OverlayTheme::Rund).choice,
            Some(Choice::Rund)
        );
        assert_eq!(
            ThemePreview::new(&OverlayTheme::Unknown("nordlys".into())).choice,
            Some(Choice::Runepinne)
        );
    }

    #[test]
    fn the_preview_keeps_the_pills_proportions() {
        let height = ThemePreview::height_for(px(W));
        assert_eq!(height, px(H));
    }

    #[test]
    fn the_take_is_bars_the_overlay_could_draw_and_runes_behind_the_chisel() {
        assert!(
            TAKE.iter()
                .all(|height| (LOWEST_BAR..=HIGHEST_BAR).contains(height))
        );
        let carved = (CHISEL * LIVE_BARS as f32).ceil() as usize;
        for say in [Language::Bokmal, Language::Nynorsk] {
            let take = Take::new(say);
            assert!(
                take.runes.len() >= carved,
                "{} runes in {say:?}",
                take.runes.len()
            );
        }
    }
}
