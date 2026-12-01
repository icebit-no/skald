//! Colours as the desktop's theme gives them, and the contrast rules the windows hold them to: WCAG's
//! relative luminance and contrast ratio, a mix of two colours, and moving a colour toward another until it
//! reads on its ground. No GUI type, so the overlay and the windows can share it.

/// An opaque colour in sRGB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Rgb = Rgb::new(0, 0, 0);
    pub const WHITE: Rgb = Rgb::new(0xff, 0xff, 0xff);

    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// `0xrrggbb`.
    pub const fn from_hex(rgb: u32) -> Self {
        Self::new((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
    }

    pub const fn to_hex(self) -> u32 {
        (self.r as u32) << 16 | (self.g as u32) << 8 | self.b as u32
    }

    /// `#rrggbb` or `#rgb`, in either case; `None` for anything else.
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.trim().strip_prefix('#')?;
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(digits, 16).ok()?;
        match digits.len() {
            6 => Some(Self::from_hex(value)),
            3 => {
                let double = |nibble: u32| (nibble & 0xf) as u8 * 0x11;
                Some(Self::new(
                    double(value >> 8),
                    double(value >> 4),
                    double(value),
                ))
            }
            _ => None,
        }
    }

    /// WCAG's relative luminance, from 0 for black to 1 for white.
    pub fn luminance(self) -> f32 {
        let channel = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(self.r) + 0.7152 * channel(self.g) + 0.0722 * channel(self.b)
    }

    /// WCAG's contrast ratio between the two, from 1:1 to 21:1.
    pub fn contrast(self, other: Rgb) -> f32 {
        let (a, b) = (self.luminance(), other.luminance());
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Whether a light text reads better on it than a dark one.
    pub fn is_dark(self) -> bool {
        self.contrast(Self::WHITE) > self.contrast(Self::BLACK)
    }

    /// The colour `amount` of the way from this one to `other`: itself at 0, `other` at 1.
    pub fn mix(self, other: Rgb, amount: f32) -> Rgb {
        let amount = amount.clamp(0.0, 1.0);
        let channel = |a: u8, b: u8| {
            (f32::from(a) + (f32::from(b) - f32::from(a)) * amount)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self::new(
            channel(self.r, other.r),
            channel(self.g, other.g),
            channel(self.b, other.b),
        )
    }

    /// The lowest contrast it has against any of `grounds`.
    pub fn least_contrast(self, grounds: &[Rgb]) -> f32 {
        grounds
            .iter()
            .map(|ground| self.contrast(*ground))
            .fold(f32::INFINITY, f32::min)
    }

    /// This colour, or as little of the way toward `toward` as it takes to stand `min`:1 against every one
    /// of `grounds`. When even `toward` falls short, it goes toward black or white instead, whichever
    /// stands further from the grounds, and only as far as it must.
    pub fn with_contrast(self, grounds: &[Rgb], min: f32, toward: Rgb) -> Rgb {
        if self.least_contrast(grounds) >= min {
            return self;
        }
        let extreme = [Self::WHITE, Self::BLACK]
            .into_iter()
            .max_by(|a, b| {
                a.least_contrast(grounds)
                    .total_cmp(&b.least_contrast(grounds))
            })
            .unwrap_or(Self::WHITE);
        let target = if toward.least_contrast(grounds) >= min {
            toward
        } else {
            extreme
        };
        // The contrast rises along the way for every colour a theme gives, though not always strictly, so
        // the search keeps the nearest point it has seen that holds.
        let (mut low, mut high) = (0.0_f32, 1.0_f32);
        let mut best = target;
        for _ in 0..20 {
            let middle = (low + high) / 2.0;
            let candidate = self.mix(target, middle);
            if candidate.least_contrast(grounds) >= min {
                best = candidate;
                high = middle;
            } else {
                low = middle;
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_reads_six_or_three_digits_in_either_case() {
        assert_eq!(Rgb::parse("#1a1b26"), Some(Rgb::new(0x1a, 0x1b, 0x26)));
        assert_eq!(Rgb::parse("#FFFCF0"), Some(Rgb::from_hex(0xfffcf0)));
        assert_eq!(Rgb::parse(" #fa0 "), Some(Rgb::from_hex(0xffaa00)));
        for wrong in [
            "1a1b26",
            "#1a1b2",
            "#1a1b26ff",
            "#ggg",
            "",
            "#",
            "#+12345",
            "rgba(1,2,3,4)",
        ] {
            assert_eq!(Rgb::parse(wrong), None, "{wrong}");
        }
        assert_eq!(Rgb::from_hex(0x7aa2f7).to_hex(), 0x7aa2f7);
    }

    #[test]
    fn contrast_is_wcags() {
        assert!((Rgb::BLACK.contrast(Rgb::WHITE) - 21.0).abs() < 0.01);
        assert_eq!(Rgb::WHITE.contrast(Rgb::WHITE), 1.0);
        // The identity's bone on soot, as the settings window draws text in dark mode.
        let ratio = Rgb::from_hex(0xede4d0).contrast(Rgb::from_hex(0x12100d));
        assert!((ratio - 15.02).abs() < 0.01, "{ratio}");
        assert!(Rgb::from_hex(0x1a1b26).is_dark());
        assert!(!Rgb::from_hex(0xeff1f5).is_dark());
    }

    #[test]
    fn a_mix_goes_from_one_to_the_other() {
        let (a, b) = (Rgb::BLACK, Rgb::WHITE);
        assert_eq!(a.mix(b, 0.0), a);
        assert_eq!(a.mix(b, 1.0), b);
        assert_eq!(a.mix(b, 0.5), Rgb::new(128, 128, 128));
        assert_eq!(a.mix(b, 7.0), b);
    }

    #[test]
    fn a_colour_moves_only_as_far_as_its_contrast_needs() {
        let ground = Rgb::from_hex(0x2d353b);
        // Everforest's comment grey stands 1.4:1 on its ground.
        let grey = Rgb::from_hex(0x4f585e);
        let text = Rgb::from_hex(0xd3c6aa);
        let moved = grey.with_contrast(&[ground], 4.5, text);
        let ratio = moved.contrast(ground);
        assert!((4.5..4.7).contains(&ratio), "{ratio}");
        assert_eq!(
            text.with_contrast(&[ground], 4.5, grey),
            text,
            "already enough"
        );
    }

    #[test]
    fn a_colour_goes_toward_black_or_white_when_the_target_falls_short() {
        let ground = Rgb::from_hex(0x808080);
        let near = Rgb::from_hex(0x909090);
        let moved = near.with_contrast(&[ground], 4.5, Rgb::from_hex(0xa0a0a0));
        assert!(moved.contrast(ground) >= 4.5, "{moved:?}");
        let light = Rgb::from_hex(0xeff1f5);
        let on_light = Rgb::from_hex(0xccd0da).with_contrast(&[light], 3.0, light);
        assert!(on_light.contrast(light) >= 3.0);
        assert!(on_light.luminance() < Rgb::from_hex(0xccd0da).luminance());
    }
}
