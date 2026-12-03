//! The window's controls: gpui-kit's headless button, switch, checkbox and text input in the windows'
//! shared look (skald-ui, Linosnitt), and what only this window has.

use std::rc::Rc;

use gpui_kit::base::input::InputState;
use gpui_kit::base::{Button, Checkbox, Input, Radio, RadioGroup, Switch};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Axis, ClickEvent, Div, ElementId, Entity, FocusHandle, Focusable, KeyDownEvent,
    SharedString, Window, div, px, relative,
};

use crate::general::Choices;
use skald_ui::Palette;
use skald_ui::look::{self, focus_ring};

pub(crate) use skald_ui::look::{
    Kind, SMALL_SIZE, button, disabled, list, row, section, tag, warning as message,
};

pub(crate) type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One setting's options as a row of segments, the chosen one gold.
pub(crate) fn segmented<T>(
    id: &'static str,
    choices: &Choices<T>,
    palette: &Palette,
    on_choose: impl Fn(usize) -> OnClick,
) -> Div {
    div().flex().child(
        look::segments(palette).children(choices.options.iter().enumerate().map(
            |(index, choice)| {
                let on_click = on_choose(index);
                look::segment(
                    (id, index),
                    choice.label.clone(),
                    choice.selected,
                    index == 0,
                    palette,
                )
                .on_click(move |event, window, cx| on_click(event, window, cx))
            },
        )),
    )
}

/// Choosing an option of a radio group, by its place among the options.
pub(crate) type OnChoose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Where an arrow key moves the choice in a radio group of `size` options: Down and Right to the next, Up
/// and Left to the previous, round from the last to the first, as radio groups do on every system.
pub(crate) fn arrow_step(key: &str, index: usize, size: usize) -> Option<usize> {
    if size == 0 {
        return None;
    }
    match key {
        "down" | "right" => Some((index + 1) % size),
        "up" | "left" => Some((index + size - 1) % size),
        _ => None,
    }
}

/// A focus handle for each option of the radio group `id`, kept from frame to frame, so the arrow keys can
/// take the focus to the option they choose.
pub(crate) fn focus_handles(
    id: &'static str,
    size: usize,
    window: &mut Window,
    cx: &mut App,
) -> Rc<[FocusHandle]> {
    (0..size)
        .map(|index| {
            window
                .use_keyed_state(
                    ElementId::named_usize(format!("{id}-focus"), index),
                    cx,
                    |_, cx| cx.focus_handle(),
                )
                .read(cx)
                .clone()
        })
        .collect()
}

/// One option of a radio group, with the group's behaviour; how it looks is the caller's. A click, Space
/// or Enter chooses it; an arrow key chooses the next or the previous option and takes the focus there; Tab
/// stops only at the chosen option, so the whole group is one stop. VoiceOver reads it by `label`, with its
/// place among the options.
pub(crate) fn radio_option<T>(
    id: &'static str,
    index: usize,
    choices: &Choices<T>,
    label: impl Into<SharedString>,
    focus: &Rc<[FocusHandle]>,
    on_choose: &OnChoose,
) -> Radio {
    let size = choices.options.len();
    let selected = choices
        .options
        .get(index)
        .is_some_and(|choice| choice.selected);
    let click = on_choose.clone();
    let step = on_choose.clone();
    let handles = focus.clone();
    Radio::new((id, index))
        .checked(selected)
        .set_position(index + 1, size)
        .accessibility_label(label)
        .track_focus(&focus[index])
        // With none chosen, as never happens here, the first takes the stop.
        .tab_stop(selected || (index == 0 && choices.options.iter().all(|choice| !choice.selected)))
        .on_change(move |_, _, window, cx| click(index, window, cx))
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let held = &event.keystroke.modifiers;
            if held.control || held.alt || held.platform || held.shift {
                return;
            }
            if let Some(next) = arrow_step(&event.keystroke.key, index, size) {
                cx.stop_propagation();
                window.focus(&handles[next], cx);
                step(next, window, cx);
            }
        })
}

/// One setting's options side by side as radio buttons, wrapping onto a new line where the column ends.
/// The radio's disc marks the chosen one; every label keeps one weight, so choosing moves nothing.
pub(crate) fn radio_row<T>(
    id: &'static str,
    label: &'static str,
    choices: &Choices<T>,
    palette: &Palette,
    window: &mut Window,
    cx: &mut App,
    on_choose: OnChoose,
) -> RadioGroup {
    let p = *palette;
    let focus = focus_handles(id, choices.options.len(), window, cx);
    RadioGroup::new(id)
        .axis(Axis::Horizontal)
        .aria_label(label)
        .flex()
        .flex_wrap()
        .gap_x(px(16.0))
        .gap_y(px(2.0))
        .children(choices.options.iter().enumerate().map(|(index, choice)| {
            radio_option(id, index, choices, choice.label.clone(), &focus, &on_choose)
                .flex()
                .items_center()
                .gap(px(7.0))
                .py(px(3.0))
                .px(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .focus_visible(move |style| style.shadow(focus_ring(&p)))
                .child(look::radio(choice.selected, true, palette))
                .child(
                    div()
                        .text_color(palette.text)
                        .whitespace_nowrap()
                        .child(SharedString::from(choice.label.clone())),
                )
        }))
}

/// A setting that is on or off: the label, and the switch at the row's end. The whole row toggles.
pub(crate) fn switch_row(
    id: &'static str,
    label: &'static str,
    on: bool,
    palette: &Palette,
    on_click: OnClick,
) -> Switch {
    let switch = Switch::new(id)
        .checked(on)
        .accessibility_label(label)
        .on_change(move |_, event, window, cx| on_click(event, window, cx));
    look::switch_row_style(switch, palette)
        .child(div().text_color(palette.text).child(label))
        .child(look::switch_track(on, palette))
}

pub(crate) fn checkbox_row(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    checked: bool,
    palette: &Palette,
    on_click: OnClick,
) -> impl IntoElement {
    let p = *palette;
    let label = label.into();
    Checkbox::new(id)
        .checked(checked)
        .accessibility_label(label.clone())
        .on_change(move |_, event, window, cx| on_click(event, window, cx))
        .flex()
        .items_center()
        .gap(px(8.0))
        .py(px(2.0))
        .rounded(px(3.0))
        .cursor_pointer()
        .focus_visible(move |style| style.shadow(focus_ring(&p)))
        .child(look::check_box(checked, palette))
        .child(div().text_color(palette.text).child(label))
}

/// A text field: the input in its box, with the focus ring while it has the focus.
pub(crate) fn field(
    input: &Entity<InputState>,
    palette: &Palette,
    window: &Window,
    cx: &App,
) -> Div {
    let focused = input.read(cx).focus_handle(cx).is_focused(window);
    look::field(focused, palette).child(Input::new(input))
}

/// A link's line, in em: the line gpui-kit's Button gives its text, so a link stands no taller than its
/// letters.
const LINK_LINE: f32 = 1.0;

/// How far a link's box reaches past its line, above and below, in em. The box cuts off what lies outside
/// it, so that a long address ends in «…», and GPUI centres the font's ascent and descent in the line.
/// Alegreya Sans's ascent and descent come to 1.2 em, so a tenth of an em hangs out on each side of a
/// one-em line. On Windows, DirectWrite also puts the font's 0.2 em line gap above the ascent, which sets
/// the baseline another tenth lower. Without the reach, Windows cut off the bottom of «g», and every
/// platform cut off the underline.
const LINK_REACH: f32 = 0.25;

/// A link: the address without its scheme, opened in the browser.
pub(crate) fn link(
    id: impl Into<ElementId>,
    url: impl Into<SharedString>,
    size: f32,
    palette: &Palette,
) -> impl IntoElement {
    let p = *palette;
    let url: SharedString = url.into();
    let shown = SharedString::from(url.trim_start_matches("https://").to_owned());
    let reach = size * LINK_REACH;
    Button::new(id)
        .role(gpui_kit::Role::Link)
        .accessibility_label(shown.clone())
        .justify_start()
        .max_w_full()
        .min_w(px(0.0))
        .rounded(px(2.0))
        .text_size(px(size))
        .text_color(p.link)
        .cursor_pointer()
        .focus_visible(move |style| style.shadow(focus_ring(&p)))
        // An address too long for its box is cut with «…»; GPUI breaks lines only between words. The
        // padding lets the box reach past the line so that the descenders and the underline stay inside
        // what it cuts, and the margin takes the same amount back, so the link stays where its line puts it.
        .child(
            div()
                .min_w(px(0.0))
                .truncate()
                .line_height(relative(LINK_LINE))
                .py(px(reach))
                .my(px(-reach))
                .underline()
                .text_decoration_color(p.edge)
                .child(shown),
        )
        .on_click(move |_, _, cx| cx.open_url(&url))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_walk_a_radio_group_round() {
        assert_eq!(arrow_step("right", 0, 4), Some(1));
        assert_eq!(
            arrow_step("down", 3, 4),
            Some(0),
            "round from the last to the first"
        );
        assert_eq!(arrow_step("left", 0, 4), Some(3));
        assert_eq!(arrow_step("up", 2, 4), Some(1));
        assert_eq!(arrow_step("space", 2, 4), None, "Space is the radio's own");
        assert_eq!(arrow_step("right", 0, 0), None);
    }

    /// Alegreya Sans's ascent and descent as GPUI gets them on each platform, in em: from `hhea` on
    /// macOS; on Linux from the typographic metrics, which the font asks for; on Windows the same, with
    /// the font's 0.2 em line gap that DirectWrite puts above the ascent.
    const PLATFORMS: [(&str, f32, f32); 3] = [
        ("macOS", 0.9, 0.3),
        ("Linux", 0.8, 0.2),
        ("Windows", 1.0, 0.2),
    ];
    /// How far «g» reaches below the baseline and «Å» above it, in em.
    const G_DEPTH: f32 = 0.193;
    const RING_HEIGHT: f32 = 0.880;

    /// The baseline of a line `line` px tall, in px from its top, as GPUI paints it: the ascent and
    /// descent centred in the line.
    fn baseline(line: f32, size: f32, ascent: f32, descent: f32) -> f32 {
        (line - (ascent + descent) * size) / 2.0 + ascent * size
    }

    #[test]
    fn a_link_keeps_its_descenders_and_underline_on_every_platform() {
        for size in (22..=32).map(|half| half as f32 / 2.0) {
            let line = (size * LINK_LINE).round();
            let reach = size * LINK_REACH;
            for (platform, ascent, descent) in PLATFORMS {
                let baseline = baseline(line, size, ascent, descent);
                // GPUI draws the underline 1 px thick, 0.618 of the descent below the baseline.
                let underline = baseline + 0.618 * descent * size + 1.0;
                assert!(
                    baseline + G_DEPTH * size <= line + reach,
                    "«g» is cut on {platform} at {size} px"
                );
                assert!(
                    underline <= line + reach,
                    "the underline is cut on {platform} at {size} px"
                );
                assert!(
                    baseline - RING_HEIGHT * size >= -reach,
                    "«Å» is cut on {platform} at {size} px"
                );
            }
        }
        // Without the reach, Windows cuts «g» in a credit's 12.5 px link (0.1.1).
        let (ascent, descent) = (PLATFORMS[2].1, PLATFORMS[2].2);
        assert!(baseline(13.0, 12.5, ascent, descent) + G_DEPTH * 12.5 > 13.0);
    }
}
