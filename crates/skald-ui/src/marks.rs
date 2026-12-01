//! What the windows draw as strokes rather than type: the wordmark and the runes that mark the tabs
//! (docs/design.md, Identity and Settings). A stroke that meets another ends butt on its centre line; a
//! free end is square (CLAUDE.md).

use gpui_kit::prelude::*;
use gpui_kit::{
    Hsla, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, Window, canvas, point, px,
};
use skald_core::futhark::{End, Rune, Stroke};

/// The rune that marks a tab: ᚴ Generelt and ᚼ Historikk, the first letter's rune from the overlay's table;
/// ᛋ Kenningar, the rune that opens «skald», since Kenningar's own ᚴ is Generelt's (D-67); and the icon's ᚨ
/// for Om.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabRune {
    Kaun,
    Sol,
    Hagall,
    /// ᛅ, the first letter's rune for Agenter (D-70).
    Ar,
    Ansuz,
}

impl TabRune {
    /// The strokes in the unit box the futhark's runes are drawn in.
    pub fn strokes(self) -> &'static [Stroke] {
        match self {
            TabRune::Kaun => Rune::Kaun.strokes(),
            TabRune::Sol => Rune::Sol.strokes(),
            TabRune::Hagall => Rune::Hagall.strokes(),
            TabRune::Ar => Rune::Ar.strokes(),
            TabRune::Ansuz => &ANSUZ,
        }
    }
}

/// ᚨ, which the Younger Futhark lacks: the stave, and two twigs that start on it and slope down to the
/// right, as the menu bar icon has it.
const ANSUZ: [Stroke; 3] = [
    Stroke {
        start: End::Free,
        end: End::Free,
        points: &[(0.24, 1.0), (0.24, 0.0)],
    },
    Stroke {
        start: End::Meets,
        end: End::Free,
        points: &[(0.24, 0.06), (0.82, 0.34)],
    },
    Stroke {
        start: End::Meets,
        end: End::Free,
        points: &[(0.24, 0.34), (0.82, 0.62)],
    },
];

/// A tab's rune is 10 × 24 units with a stroke of 2.4, drawn in an 11 × 22 pt box with 2 units round it.
const RUNE_BOX: (f32, f32) = (11.0, 22.0);
const RUNE_SCALE: f32 = 22.0 / 28.0;

/// The tab's rune in one colour.
pub fn tab_rune(rune: TabRune, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let (width, height, stroke) = (10.0 * RUNE_SCALE, 24.0 * RUNE_SCALE, 2.4 * RUNE_SCALE);
            let inset = 2.0 * RUNE_SCALE;
            let lines: Vec<Vec<(f32, f32)>> = rune
                .strokes()
                .iter()
                .map(|line| {
                    line.outline(width, height, stroke)
                        .into_iter()
                        .map(|(x, y)| (x + inset, y + inset))
                        .collect()
                })
                .collect();
            paint_strokes(window, bounds.origin, &lines, stroke, color);
        },
    )
    .flex_none()
    .w(px(RUNE_BOX.0))
    .h(px(RUNE_BOX.1))
}

/// The drawing-pin box: a small glyph, 13 × 16 pt, drawn in a unit box with y running down.
const PIN_BOX: (f32, f32) = (13.0, 16.0);
const PIN_STROKE: f32 = 1.5;

/// A drawing pin, as straight strokes in the windows' style: a cap over a needle, the cap filled when the
/// pin is `set` and an outline when it is not. It marks the microphone Skald uses ahead of the order
/// (docs/design.md, Settings, Microphones).
pub fn pin(set: bool, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let (w, h) = PIN_BOX;
            let at =
                |x: f32, y: f32| point(bounds.origin.x + px(x * w), bounds.origin.y + px(y * h));
            // An umbrella cap over a needle, in a unit box with y down.
            let cap = [
                (0.5, 0.05),
                (0.84, 0.27),
                (0.63, 0.48),
                (0.37, 0.48),
                (0.16, 0.27),
            ];
            let needle = [(0.5, 0.48), (0.5, 0.95)];

            // The needle is always a stroke.
            let options = StrokeOptions::default()
                .with_line_width(PIN_STROKE)
                .with_miter_limit(6.0);
            let mut line =
                PathBuilder::stroke(px(PIN_STROKE)).with_style(PathStyle::Stroke(options));
            line.move_to(at(needle[0].0, needle[0].1));
            line.line_to(at(needle[1].0, needle[1].1));
            if let Ok(line) = line.build() {
                window.paint_path(line, color);
            }

            if set {
                // A filled cap: a closed polygon.
                let mut path = PathBuilder::fill();
                path.move_to(at(cap[0].0, cap[0].1));
                for &(x, y) in &cap[1..] {
                    path.line_to(at(x, y));
                }
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            } else {
                // An outlined cap: a closed polyline, its first point repeated to close it.
                let options = StrokeOptions::default()
                    .with_line_width(PIN_STROKE)
                    .with_miter_limit(6.0);
                let mut path =
                    PathBuilder::stroke(px(PIN_STROKE)).with_style(PathStyle::Stroke(options));
                path.move_to(at(cap[0].0, cap[0].1));
                for &(x, y) in cap[1..].iter().chain(std::iter::once(&cap[0])) {
                    path.line_to(at(x, y));
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .flex_none()
    .w(px(PIN_BOX.0))
    .h(px(PIN_BOX.1))
}

/// One stroke of the wordmark in its 364 × 100 box: a polyline, square at both ends or butt at both.
struct Part {
    x: f32,
    square: bool,
    points: &'static [(f32, f32)],
}

/// SKALD as docs/design.md, Identity, draws it, letter by letter.
const WORDMARK: [Part; 10] = [
    Part {
        x: 0.0,
        square: true,
        points: &[(60.0, 6.0), (12.0, 40.0), (54.0, 62.0), (6.0, 94.0)],
    },
    Part {
        x: 84.0,
        square: true,
        points: &[(6.0, 4.0), (6.0, 96.0)],
    },
    Part {
        x: 84.0,
        square: false,
        points: &[(6.0, 56.0), (59.9, 2.1)],
    },
    Part {
        x: 84.0,
        square: false,
        points: &[(26.0, 36.0), (60.6, 100.85)],
    },
    Part {
        x: 166.0,
        square: true,
        points: &[(4.0, 96.0), (30.0, 16.5), (56.0, 96.0)],
    },
    Part {
        x: 166.0,
        square: false,
        points: &[(11.85, 72.0), (42.9, 56.0)],
    },
    Part {
        x: 244.0,
        square: true,
        points: &[(8.0, 4.0), (8.0, 94.0)],
    },
    Part {
        x: 244.0,
        square: false,
        points: &[(8.0, 92.0), (48.9, 71.5)],
    },
    Part {
        x: 310.0,
        square: true,
        points: &[(6.0, 4.0), (6.0, 96.0)],
    },
    Part {
        x: 310.0,
        square: false,
        points: &[(6.0, 6.0), (54.0, 50.0), (6.0, 94.0)],
    },
];

const WORDMARK_STROKE: f32 = 11.0;
/// Room round the box for the square ends and the mitres, as the site's drawing leaves.
const WORDMARK_MARGIN: f32 = 8.0;

/// The wordmark `width` points wide, margin included, in one colour.
pub fn wordmark(width: f32, color: Hsla) -> impl IntoElement {
    let scale = width / (364.0 + 2.0 * WORDMARK_MARGIN);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let lines: Vec<Vec<(f32, f32)>> = WORDMARK
                .iter()
                .map(|part| {
                    let mut points: Vec<(f32, f32)> = part
                        .points
                        .iter()
                        .map(|&(x, y)| {
                            (
                                (part.x + x + WORDMARK_MARGIN) * scale,
                                (y + WORDMARK_MARGIN) * scale,
                            )
                        })
                        .collect();
                    if part.square {
                        square_ends(&mut points, WORDMARK_STROKE * scale / 2.0);
                    }
                    points
                })
                .collect();
            paint_strokes(
                window,
                bounds.origin,
                &lines,
                WORDMARK_STROKE * scale,
                color,
            );
        },
    )
    .flex_none()
    .w(px(width))
    .h(px((100.0 + 2.0 * WORDMARK_MARGIN) * scale))
}

/// Carries both ends of a polyline `reach` further along their segments, so butt caps read as square.
fn square_ends(points: &mut [(f32, f32)], reach: f32) {
    let last = points.len() - 1;
    for (end, inner) in [(0, 1), (last, last - 1)] {
        let (ex, ey) = points[end];
        let (ix, iy) = points[inner];
        let length = (ex - ix).hypot(ey - iy).max(f32::EPSILON);
        points[end] = (
            ex + (ex - ix) * reach / length,
            ey + (ey - iy) * reach / length,
        );
    }
}

/// Open polylines with butt ends and mitred joins.
fn paint_strokes(
    window: &mut Window,
    origin: Point<Pixels>,
    lines: &[Vec<(f32, f32)>],
    width: f32,
    color: Hsla,
) {
    let options = StrokeOptions::default()
        .with_line_width(width)
        .with_miter_limit(6.0);
    let mut path = PathBuilder::stroke(px(width)).with_style(PathStyle::Stroke(options));
    for line in lines {
        let Some(&(x0, y0)) = line.first() else {
            continue;
        };
        path.move_to(point(origin.x + px(x0), origin.y + px(y0)));
        for &(x, y) in &line[1..] {
            path.line_to(point(origin.x + px(x), origin.y + px(y)));
        }
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_end_reaches_half_the_stroke_past_its_point() {
        let mut stave = [(6.0, 4.0), (6.0, 96.0)];
        square_ends(&mut stave, 5.5);
        assert_eq!(stave, [(6.0, -1.5), (6.0, 101.5)]);
    }

    /// The stroke rule for ᚨ: each twig starts on the stave's centre line.
    #[test]
    fn ansuz_twigs_start_on_the_stave() {
        let stave = ANSUZ[0].points[0].0;
        for twig in &ANSUZ[1..] {
            assert_eq!(twig.start, End::Meets);
            assert_eq!(twig.points[0].0, stave);
        }
    }
}
