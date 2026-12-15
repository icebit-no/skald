//! Linosnitt, the look the settings and first-run windows share (docs/design.md, Settings; D-62): flat
//! fills, 1 pt lines and type, Eczar headings with their rune echo, rules after them, and plain controls
//! with a visible focus ring. The drawings are direction A of the sketch round «Skald – innstillinger».

use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Bounds, BoxShadow, Div, ElementId, FontWeight, Hsla, SharedString, canvas, div,
    point, px, relative, size,
};
use skald_core::futhark::{Mark, transliterate};

use crate::fonts::{self, DISPLAY, RUNIC, TEXT};
use crate::marks::{TabRune, tab_rune};
use crate::palette::{Palette, with_alpha};

pub const TEXT_SIZE: f32 = 15.0;
/// Help, details and the secondary line of a row.
pub const SMALL_SIZE: f32 = 13.0;
pub const BUTTON_SIZE: f32 = 14.0;
pub const HEADING_SIZE: f32 = 16.0;
/// A window's own title, as Om's «Versjon 0.1.0».
pub const TITLE_SIZE: f32 = 19.0;
pub const TAG_SIZE: f32 = 11.5;
/// The space beside a window's content and between its columns.
pub const GUTTER: f32 = 22.0;

/// A window's root: its ground and text, set in Alegreya Sans with lining figures.
pub fn window(p: &Palette) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .bg(p.ground)
        .text_color(p.text)
        .font_family(TEXT)
        .font_features(fonts::figures())
        .text_size(px(TEXT_SIZE))
        .line_height(relative(1.3))
}

/// The band along a window's top: the wordmark at its left and the tabs or steps at its right.
pub fn band(p: &Palette) -> Div {
    div()
        .flex_none()
        .flex()
        .items_stretch()
        .justify_between()
        .gap(px(16.0))
        .h(px(62.0))
        .px(px(GUTTER))
        .bg(p.surface)
        .border_b_1()
        .border_color(p.line)
        .child(
            div()
                .flex()
                .items_center()
                .child(crate::marks::wordmark(92.0, p.text)),
        )
}

/// A tab in the band: its marker and name in Eczar, a gold line under the chosen one.
pub fn tab(
    id: impl Into<ElementId>,
    marker: impl IntoElement,
    label: &'static str,
    selected: bool,
    p: &Palette,
) -> Button {
    let pp = *p;
    Button::new(id)
        .selected(selected)
        .role(gpui_kit::Role::Tab)
        .accessibility_label(label)
        .h_full()
        .gap(px(8.0))
        .px(px(11.0))
        .pt(px(3.0))
        .border_b(px(3.0))
        .border_color(if selected {
            p.gold
        } else {
            gpui_kit::transparent_black()
        })
        .font_family(DISPLAY)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(16.5))
        .text_color(if selected { p.text } else { p.quiet })
        .cursor_pointer()
        .when(!selected, |tab| {
            tab.hover(move |style| style.text_color(pp.text))
        })
        .focus_visible(move |style| style.shadow(focus_ring(&pp)))
        .child(marker)
        .child(label)
}

/// A tab's rune, painted ochre when the tab is chosen.
pub fn tab_marker(rune: TabRune, selected: bool, p: &Palette) -> impl IntoElement {
    tab_rune(rune, if selected { p.paint } else { p.quiet })
}

/// A section's heading: its title in Eczar, the title in runes beside it as far as there is room, and the
/// carved rule to the end of the line.
pub fn heading(title: impl Into<SharedString>, p: &Palette) -> Div {
    let title = title.into();
    let words = echo(&title);
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .flex_none()
                .max_w_full()
                .font_family(DISPLAY)
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(HEADING_SIZE))
                .line_height(px(20.0))
                .child(title),
        )
        .child(runes(words, 11.0, p).flex_shrink(1.0).min_w(px(0.0)))
        .child(rule(p).flex_1().min_w(px(12.0)))
}

/// A rule with words in runes at its middle, as under Om's title.
pub fn rune_rule(text: &str, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(rule(p).flex_1())
        .child(runes(echo(text), 12.0, p).flex_none())
        .child(rule(p).flex_1())
}

/// The carved line: ornament, so in the colour of the lines between rows.
pub fn rule(p: &Palette) -> Div {
    div().h(px(1.0)).bg(p.line)
}

/// Words in runes on one line, as many whole words as there is room for. A word that does not fit wraps
/// onto a second line, which is cut off; the empty box first keeps even the first word off the line when it
/// does not fit.
fn runes(words: Vec<String>, size: f32, p: &Palette) -> Div {
    let height = px(size + 4.0);
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .h(height)
        .overflow_hidden()
        .font_family(RUNIC)
        .font_weight(FontWeight::NORMAL)
        .text_size(px(size))
        .line_height(height)
        .text_color(p.rune)
        .child(div().w(px(0.0)).h(height))
        .children(
            words
                .into_iter()
                .map(|word| div().flex_none().whitespace_nowrap().child(word)),
        )
}

/// A text in the Younger Futhark by the overlay's table, word by word, each word after the first with the
/// divider ᛫ in front.
pub fn echo(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    for mark in transliterate(text) {
        match mark {
            Mark::Rune(rune) => word.push(rune.char()),
            Mark::WordDivider => {
                words.push(std::mem::take(&mut word));
                word.push('᛫');
            }
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// A line of help under a heading.
pub fn help(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .text_size(px(SMALL_SIZE))
        .line_height(relative(1.25))
        .text_color(p.quiet)
        .child(text.into())
}

/// A section: its heading, an optional line of help, and what it holds.
pub fn section(
    title: impl Into<SharedString>,
    help_text: Option<&str>,
    p: &Palette,
    content: impl IntoIterator<Item = AnyElement>,
) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(7.0))
        .child(heading(title, p))
        .when_some(help_text, |section, text| {
            section.child(help(text.to_owned(), p).mt(px(-2.0)))
        })
        .children(content)
}

/// Sections in two columns side by side, one under the other when the window is too narrow for two.
pub fn columns(left: impl IntoElement, right: impl IntoElement) -> Div {
    let column = |content| {
        div()
            .flex_1()
            .flex_basis(px(270.0))
            .min_w(px(0.0))
            .child(content)
    };
    div()
        .flex()
        .flex_wrap()
        .items_start()
        .gap(px(GUTTER))
        .child(column(left.into_any_element()))
        .child(column(right.into_any_element()))
}

/// Sections one under the other.
pub fn stack(gap: f32) -> Div {
    div().flex().flex_col().gap(px(gap))
}

/// The ring round what has the keyboard's focus: 2 pt, 2 pt outside the control.
pub fn focus_ring(p: &Palette) -> Vec<BoxShadow> {
    vec![shadow(p.focus, 4.0, false), shadow(p.ground, 2.0, false)]
}

fn shadow(color: Hsla, spread: f32, inset: bool) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(spread),
        inset,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The one thing a row is for: gold, in bold.
    Primary,
    Secondary,
    /// Underlined text, for small things beside a row.
    Quiet,
}

pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: Kind,
    p: &Palette,
) -> Button {
    let pp = *p;
    let button = Button::new(id)
        .h(px(28.0))
        .px(px(11.0))
        .rounded(px(4.0))
        .text_size(px(BUTTON_SIZE))
        .cursor_pointer()
        .focus_visible(move |style| style.shadow(focus_ring(&pp)))
        .child(label.into());
    match kind {
        Kind::Primary => button
            .bg(p.gold)
            .border_1()
            .border_color(p.gold_edge)
            .text_color(p.on_gold)
            .font_weight(FontWeight::BOLD)
            .hover(move |style| style.bg(with_alpha(pp.gold, 0.85))),
        Kind::Secondary => button
            .bg(p.raised)
            .border_1()
            .border_color(p.edge)
            .text_color(p.text)
            .hover(move |style| style.border_color(pp.quiet)),
        Kind::Quiet => button
            .h(px(26.0))
            .px(px(5.0))
            .text_size(px(13.5))
            .text_color(p.quiet)
            .underline()
            .text_decoration_color(p.edge)
            .hover(move |style| style.text_color(pp.text)),
    }
}

/// A button that cannot be pressed now, greyed.
pub fn disabled(button: Button) -> Button {
    button.disabled(true).opacity(0.4).cursor_default()
}

/// The box a row of segments stands in, one choice of several.
pub fn segments(p: &Palette) -> Div {
    div()
        .flex()
        .rounded(px(4.0))
        .border_1()
        .border_color(p.edge)
        .bg(p.raised)
        .overflow_hidden()
}

/// One choice in a row of segments: the chosen one gold, every label the same weight, so choosing moves
/// nothing. The focus ring is drawn inside it, since the box cuts off what lies outside.
pub fn segment(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    first: bool,
    p: &Palette,
) -> Button {
    let pp = *p;
    let ring = if selected { p.on_gold } else { p.focus };
    Button::new(id)
        .selected(selected)
        .h(px(28.0))
        .px(px(12.0))
        .text_size(px(BUTTON_SIZE))
        .whitespace_nowrap()
        .cursor_pointer()
        .when(!first, |segment| segment.border_l_1().border_color(p.edge))
        .map(|segment| {
            if selected {
                let edge = shadow(p.gold_edge, 1.0, true);
                segment.bg(p.gold).text_color(p.on_gold).shadow(vec![edge])
            } else {
                segment
                    .text_color(p.text)
                    .hover(move |style| style.bg(with_alpha(pp.gold, 0.12)))
            }
        })
        .focus_visible(move |style| style.shadow(vec![shadow(ring, 2.0, true)]))
        .child(label.into())
}

/// A switch's track and knob, at the end of the row the switch is.
pub fn switch_track(on: bool, p: &Palette) -> Div {
    div()
        .flex_none()
        .flex()
        .w(px(36.0))
        .h(px(20.0))
        .p(px(2.0))
        .rounded_full()
        .when(on, |track| {
            track
                .justify_end()
                .bg(p.gold)
                .shadow(vec![shadow(p.gold_edge, 1.0, true)])
        })
        .when(!on, |track| track.bg(p.edge))
        .child(
            div()
                .size(px(16.0))
                .rounded_full()
                .bg(if on { p.on_gold } else { p.thumb_off }),
        )
}

/// The style of a row that is a switch: its label, the track at its end, a rule under it.
pub fn switch_row_style<E: Styled + InteractiveElement + StatefulInteractiveElement>(
    row: E,
    p: &Palette,
) -> E {
    let pp = *p;
    row.flex()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .w_full()
        .min_h(px(38.0))
        .py(px(5.0))
        .border_b_1()
        .border_color(p.line)
        .cursor_pointer()
        .focus_visible(move |style| style.shadow(focus_ring(&pp)))
}

/// A checkbox's box, ticked or empty.
pub fn check_box(checked: bool, p: &Palette) -> Div {
    div()
        .flex_none()
        .size(px(16.0))
        .rounded(px(3.0))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(12.0))
        .line_height(px(12.0))
        .map(|tick| {
            if checked {
                tick.bg(p.gold)
                    .border_1()
                    .border_color(p.gold_edge)
                    .text_color(p.on_gold)
                    .font_weight(FontWeight::BOLD)
                    .child("✓")
            } else {
                tick.border(px(1.5)).border_color(p.edge)
            }
        })
}

/// A radio button's disc, filled when chosen; dimmed when it cannot be chosen.
pub fn radio(selected: bool, enabled: bool, p: &Palette) -> Div {
    div()
        .flex_none()
        .size(px(15.0))
        .rounded_full()
        .border(px(1.5))
        .border_color(if selected { p.gold_edge } else { p.edge })
        .when(!enabled && !selected, |radio| radio.opacity(0.35))
        .flex()
        .items_center()
        .justify_center()
        .when(selected, |radio| {
            radio.child(div().size(px(7.0)).rounded_full().bg(p.gold_edge))
        })
}

/// The box round a text field, with the focus ring while it has the focus.
pub fn field(focused: bool, p: &Palette) -> Div {
    div()
        .flex()
        .items_center()
        .h(px(30.0))
        .px(px(9.0))
        .rounded(px(4.0))
        .bg(p.raised)
        .border_1()
        .border_color(p.edge)
        .text_size(px(TEXT_SIZE))
        .when(focused, |field| field.shadow(focus_ring(p)))
}

/// A meter carved as a row of notches, as the token meter and a download: the notches up to `fraction`
/// are cut full height in `fill`, the rest are scored short in the edge colour, and while the work is under
/// way the chisel stands at the edge between them. The overlay's Runepinne cuts its level bars as knife
/// notches the same way, and Rister's chisel crosses the take.
pub fn meter(fraction: f32, fill: Hsla, p: &Palette) -> Div {
    carved_meter(fraction, fill, true, p)
}

/// The meter with or without its chisel at the edge, for a caller that moves the chisel itself.
pub fn carved_meter(fraction: f32, fill: Hsla, with_chisel: bool, p: &Palette) -> Div {
    let (scored, chisel) = (p.edge, p.text);
    let fraction = fraction.clamp(0.0, 1.0);
    div().relative().h(px(METER_HEIGHT)).w_full().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let width = f32::from(bounds.size.width);
                let at = |x: f32, y: f32| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
                // The groove the notches stand in: cut to the edge, scored beyond it.
                let edge = fraction * width;
                let middle = METER_HEIGHT / 2.0;
                window.paint_quad(gpui_kit::fill(
                    Bounds::new(at(0.0, middle - 1.0), size(px(edge), px(2.0))),
                    fill,
                ));
                window.paint_quad(gpui_kit::fill(
                    Bounds::new(at(edge, middle - 0.5), size(px(width - edge), px(1.0))),
                    scored,
                ));
                for notch in notches(width, fraction) {
                    let (height, color) = if notch.cut {
                        (CUT_HEIGHT, fill)
                    } else {
                        (SCORED_HEIGHT, scored)
                    };
                    let top = (METER_HEIGHT - height) / 2.0;
                    window.paint_quad(gpui_kit::fill(
                        Bounds::new(at(notch.x, top), size(px(NOTCH_WIDTH), px(height))),
                        color,
                    ));
                }
                if with_chisel && fraction > 0.0 && fraction < 1.0 {
                    let x =
                        (fraction * width - CHISEL_WIDTH / 2.0).clamp(0.0, width - CHISEL_WIDTH);
                    window.paint_quad(gpui_kit::fill(
                        Bounds::new(at(x, 0.0), size(px(CHISEL_WIDTH), px(METER_HEIGHT))),
                        chisel,
                    ));
                }
            },
        )
        .size_full(),
    )
}

/// A whole shared between several, carved as one row of notches: each part's share, from 0 to 1, cut full height
/// in its colour one after the other, and what is left only scored. For how much of something each takes; a
/// [`meter`] shows one thing on its way to being full.
pub fn shares(parts: Vec<(f32, Hsla)>, p: &Palette) -> Div {
    let scored = p.edge;
    div().h(px(METER_HEIGHT)).w_full().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let width = f32::from(bounds.size.width);
                let at = |x: f32, y: f32| point(bounds.origin.x + px(x), bounds.origin.y + px(y));
                let middle = METER_HEIGHT / 2.0;
                let ends = ends(parts.iter().map(|(share, _)| *share), width);
                let mut left = 0.0;
                for (&end, &(_, color)) in ends.iter().zip(&parts) {
                    window.paint_quad(gpui_kit::fill(
                        Bounds::new(at(left, middle - 1.0), size(px(end - left), px(2.0))),
                        color,
                    ));
                    left = end;
                }
                window.paint_quad(gpui_kit::fill(
                    Bounds::new(at(left, middle - 0.5), size(px(width - left), px(1.0))),
                    scored,
                ));
                for notch in notches(width, 1.0) {
                    let (height, color) = part_at(notch.x + NOTCH_WIDTH / 2.0, &ends)
                        .map_or((SCORED_HEIGHT, scored), |part| (CUT_HEIGHT, parts[part].1));
                    let top = (METER_HEIGHT - height) / 2.0;
                    window.paint_quad(gpui_kit::fill(
                        Bounds::new(at(notch.x, top), size(px(NOTCH_WIDTH), px(height))),
                        color,
                    ));
                }
            },
        )
        .size_full(),
    )
}

/// Where each part of a shared row ends, in points from its left, never past the row's end.
fn ends(shares: impl Iterator<Item = f32>, width: f32) -> Vec<f32> {
    shares
        .scan(0.0f32, |sum, share| {
            *sum = (*sum + share.max(0.0)).min(1.0);
            Some(*sum * width)
        })
        .collect()
}

/// The part that `x` stands in; `None` past the last.
fn part_at(x: f32, ends: &[f32]) -> Option<usize> {
    ends.iter().position(|end| x <= *end)
}

/// The chisel alone, as a download moves it across the scored notches while it connects or checks the
/// file; the caller places it.
pub fn chisel(p: &Palette) -> Div {
    div()
        .absolute()
        .top_0()
        .w(px(CHISEL_WIDTH))
        .h(px(METER_HEIGHT))
        .bg(p.text)
}

const METER_HEIGHT: f32 = 16.0;
const CUT_HEIGHT: f32 = 10.0;
const SCORED_HEIGHT: f32 = 4.0;
const NOTCH_WIDTH: f32 = 2.0;
const NOTCH_PITCH: f32 = 5.0;
const CHISEL_WIDTH: f32 = 2.0;

/// One notch of a meter, at `x` from its left.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Notch {
    x: f32,
    cut: bool,
}

/// The notches across `width`, spread so the row ends flush at both sides; a notch is cut once the edge
/// has passed its middle.
fn notches(width: f32, fraction: f32) -> Vec<Notch> {
    if width < NOTCH_WIDTH {
        return Vec::new();
    }
    let gaps = ((width - NOTCH_WIDTH) / NOTCH_PITCH).floor().max(0.0);
    let pitch = if gaps > 0.0 {
        (width - NOTCH_WIDTH) / gaps
    } else {
        0.0
    };
    let edge = fraction.clamp(0.0, 1.0) * width;
    (0..=gaps as usize)
        .map(|index| {
            let x = index as f32 * pitch;
            Notch {
                x,
                cut: x + NOTCH_WIDTH / 2.0 <= edge,
            }
        })
        .collect()
}

/// A small word beside a name, as «beta», «Festet» or a licence.
pub fn tag(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .flex_none()
        .px(px(5.0))
        .rounded(px(3.0))
        .border_1()
        .border_color(p.edge)
        .text_size(px(TAG_SIZE))
        .line_height(px(15.0))
        .text_color(p.quiet)
        .child(text.into())
}

/// Rows in a box, divided by lines.
pub fn list(p: &Palette, rows: impl IntoIterator<Item = AnyElement>) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded(px(5.0))
        .border_1()
        .border_color(p.line)
        .bg(p.surface)
        .children(rows.into_iter().enumerate().map(|(index, row)| {
            div()
                .when(index > 0, |divided| {
                    divided.border_t_1().border_color(p.line)
                })
                .child(row)
        }))
}

/// A row in a list: what it is at its left, small buttons at its right.
pub fn row() -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(4.0))
        .min_h(px(44.0))
        .pl(px(10.0))
        .pr(px(4.0))
        .py(px(4.0))
}

/// Something set apart, as a result or a note: a gold edge at its left.
pub fn aside(p: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .px(px(10.0))
        .py(px(8.0))
        .border_l(px(3.0))
        .border_color(p.gold_edge)
        .bg(p.surface)
}

/// A line that says what went wrong.
pub fn warning(text: impl Into<SharedString>, p: &Palette) -> Div {
    div()
        .text_size(px(SMALL_SIZE))
        .line_height(relative(1.25))
        .text_color(p.ochre)
        .child(text.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_echo_is_the_overlays_runes_word_by_word() {
        assert_eq!(echo("Skriftspråk"), ["ᛋᚴᚱᛁᚠᛏᛋᛒᚱᚬᚴ"]);
        assert_eq!(echo("Ord og navn"), ["ᚢᚱᛏ", "᛫ᚢᚴ", "᛫ᚾᛅᚢᚾ"]);
        assert_eq!(echo("Prøv på en tekst").concat(), "ᛒᚱᚢᚢ᛫ᛒᚬ᛫ᛁᚾ᛫ᛏᛁᚴᛋᛏ");
    }

    #[test]
    fn a_shared_row_goes_from_part_to_part_and_the_rest_is_free() {
        let row = ends([0.2, 0.1].into_iter(), 200.0);
        assert!((row[0] - 40.0).abs() < 1e-3 && (row[1] - 60.0).abs() < 1e-3);
        assert_eq!(part_at(1.0, &row), Some(0));
        assert_eq!(part_at(50.0, &row), Some(1));
        assert_eq!(part_at(61.0, &row), None, "free");
        assert_eq!(part_at(1.0, &ends([0.0, 0.5].into_iter(), 200.0)), Some(1));
        assert_eq!(
            ends([0.8, 0.9].into_iter(), 100.0)[1],
            100.0,
            "never past the row's end"
        );
        assert_eq!(part_at(5.0, &[]), None);
    }

    #[test]
    fn the_notches_end_flush_and_are_cut_up_to_the_edge() {
        let row = notches(302.0, 0.0);
        assert_eq!(row.len(), 61);
        assert_eq!(row[0].x, 0.0);
        assert_eq!(row[60].x + NOTCH_WIDTH, 302.0);
        assert!(row.iter().all(|notch| !notch.cut));
        assert!(notches(302.0, 1.0).iter().all(|notch| notch.cut));
        let half = notches(302.0, 0.5);
        let cut = half.iter().filter(|notch| notch.cut).count();
        assert_eq!(
            cut, 31,
            "the notch at 150 has its middle at 151, on the edge"
        );
        assert!(half[..cut].iter().all(|notch| notch.cut));
        assert!(notches(1.0, 0.5).is_empty());
    }

    #[test]
    fn what_has_no_rune_leaves_no_word() {
        assert!(echo("…").is_empty());
        assert_eq!(echo("Skald 0.1.0"), ["ᛋᚴᛅᛚᛏ"]);
    }
}
