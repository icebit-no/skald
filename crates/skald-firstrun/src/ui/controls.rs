//! The window's controls in the windows' shared look (skald-ui, Linosnitt): gpui-kit's headless button,
//! checkbox, radio button, progress bar and text input, the steps' markers and the boxes a step is laid out
//! in.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::input::{Input, InputState};
use gpui_kit::base::{Button, Checkbox, Progress, Radio};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, App, ClickEvent, Div, ElementId, Entity, FocusHandle, Focusable,
    FontWeight, KeyDownEvent, SharedString, Window, div, px, relative,
};

use crate::button::ButtonSpec;
use skald_ui::Palette;
use skald_ui::look::{self, Kind, focus_ring};

pub(crate) use skald_ui::look::{SMALL_SIZE, TEXT_SIZE, heading, tag, warning};

pub(crate) type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Choosing an option of a radio group, by its place among the options.
pub(crate) type OnChoose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

pub(crate) fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
    enabled: bool,
    palette: &Palette,
    on_click: OnClick,
) -> Button {
    let kind = if primary {
        Kind::Primary
    } else {
        Kind::Secondary
    };
    let button = look::button(id, label, kind, palette).px(px(14.0));
    if enabled {
        button.on_click(move |event, window, cx| on_click(event, window, cx))
    } else {
        look::disabled(button)
    }
}

pub(crate) fn spec_button(
    id: impl Into<ElementId>,
    spec: &ButtonSpec,
    palette: &Palette,
    on_click: OnClick,
) -> Button {
    button(id, spec.label, spec.primary, true, palette, on_click)
}

/// How much is done, carved as the token meter is; while `busy`, the chisel moves across the notches still
/// to cut, without a measure.
pub(crate) fn progress_bar(
    id: &'static str,
    fraction: f32,
    busy: bool,
    label: SharedString,
    palette: &Palette,
) -> Progress {
    let fraction = fraction.clamp(0.0, 1.0);
    let bar = Progress::new(id)
        .value(fraction * 100.0)
        .indeterminate(busy)
        .accessibility_label(label)
        .relative()
        .w_full()
        .child(look::carved_meter(
            fraction,
            palette.gold_edge,
            !busy,
            palette,
        ));
    if !busy {
        return bar;
    }
    bar.child(look::chisel(palette).with_animation(
        (id, 1usize),
        Animation::new(Duration::from_millis(1400)).repeat(),
        move |chisel, delta| chisel.left(relative(fraction + (1.0 - fraction) * delta)),
    ))
}

/// A disc with the step's number, gold with a tick once it is done, ringed while it is shown.
pub(crate) fn step_marker(number: usize, done: bool, current: bool, palette: &Palette) -> Div {
    let p = *palette;
    let disc = div()
        .flex_none()
        .size(px(22.0))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .font_family(skald_ui::fonts::TEXT)
        .text_size(px(SMALL_SIZE))
        .line_height(px(SMALL_SIZE))
        .font_weight(FontWeight::BOLD);
    match (done, current) {
        (true, _) => disc
            .bg(p.gold)
            .border_1()
            .border_color(p.gold_edge)
            .text_color(p.on_gold)
            .child("✓"),
        (false, true) => disc
            .border_2()
            .border_color(p.gold_edge)
            .text_color(p.text)
            .child(number.to_string()),
        (false, false) => disc
            .border_1()
            .border_color(p.edge)
            .text_color(p.quiet)
            .child(number.to_string()),
    }
}

/// The box a step's main content stands in.
pub(crate) fn card(palette: &Palette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .p(px(14.0))
        .rounded(px(5.0))
        .bg(palette.surface)
        .border_1()
        .border_color(palette.line)
}

pub(crate) fn quiet(text: impl Into<SharedString>, palette: &Palette) -> Div {
    look::help(text, palette)
}

/// A note set apart from the step, as the one about the clipboard.
pub(crate) fn note(text: impl Into<SharedString>, palette: &Palette) -> Div {
    look::aside(palette).child(
        div()
            .text_size(px(SMALL_SIZE))
            .line_height(relative(1.25))
            .text_color(palette.quiet)
            .child(text.into()),
    )
}

/// The test's text field, larger than a setting's, with the focus ring while it has the focus.
pub(crate) fn field(
    input: &Entity<InputState>,
    palette: &Palette,
    window: &Window,
    cx: &App,
) -> Div {
    let focused = input.read(cx).focus_handle(cx).is_focused(window);
    look::field(focused, palette)
        .w_full()
        .h(px(38.0))
        .px(px(11.0))
        .text_size(px(17.0))
        .child(Input::new(input))
}

/// A step in the band: its marker and name, as the settings window's tabs.
pub(crate) fn step_tab(
    id: impl Into<ElementId>,
    marker: Div,
    label: &'static str,
    accessibility: String,
    selected: bool,
    palette: &Palette,
) -> Button {
    look::tab(id, marker, label, selected, palette).accessibility_label(accessibility)
}

/// A choice of several as a row of segments, the chosen one gold, as Skriftspråk is in Settings. Each is a
/// button: Tab reaches it, and Space or Enter chooses it.
pub(crate) fn segmented(
    id: &'static str,
    options: impl IntoIterator<Item = (&'static str, bool)>,
    palette: &Palette,
    on_choose: impl Fn(usize) -> OnClick,
) -> Div {
    div().flex().child(
        look::segments(palette).children(options.into_iter().enumerate().map(
            |(index, (label, selected))| {
                let on_click = on_choose(index);
                look::segment((id, index), label, selected, index == 0, palette)
                    .on_click(move |event, window, cx| on_click(event, window, cx))
            },
        )),
    )
}

/// A checkbox with its label; Space toggles it, and the label is what a screen reader reads.
pub(crate) fn checkbox_row(
    id: impl Into<ElementId>,
    label: &'static str,
    checked: bool,
    palette: &Palette,
    on_click: OnClick,
) -> Checkbox {
    let p = *palette;
    Checkbox::new(id)
        .checked(checked)
        .accessibility_label(label)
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

/// Where an arrow key moves the choice in a radio group of `size` options: Down and Right to the next, Up
/// and Left to the previous, round from the last to the first, as in Settings.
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

/// One option of a radio group with the group's behaviour, as Settings' radio groups have it: a click,
/// Space or Enter chooses it; an arrow key chooses the next or the previous and takes the focus there; Tab
/// stops only at the chosen one. A screen reader reads `label` with its place among the options. While
/// `enabled` is false nothing chooses it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn radio_option(
    id: &'static str,
    index: usize,
    size: usize,
    selected: bool,
    enabled: bool,
    label: impl Into<SharedString>,
    focus: &Rc<[FocusHandle]>,
    on_choose: &OnChoose,
) -> Radio {
    let click = on_choose.clone();
    let step = on_choose.clone();
    let handles = focus.clone();
    Radio::new((id, index))
        .checked(selected)
        .disabled(!enabled)
        .set_position(index + 1, size)
        .accessibility_label(label)
        .track_focus(&focus[index])
        .tab_stop(selected)
        .on_change(move |_, _, window, cx| {
            if enabled {
                click(index, window, cx);
            }
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let held = &event.keystroke.modifiers;
            if !enabled || held.control || held.alt || held.platform || held.shift {
                return;
            }
            if let Some(next) = arrow_step(&event.keystroke.key, index, size) {
                cx.stop_propagation();
                window.focus(&handles[next], cx);
                step(next, window, cx);
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_walk_a_radio_group_round() {
        assert_eq!(arrow_step("down", 0, 4), Some(1));
        assert_eq!(arrow_step("down", 3, 4), Some(0));
        assert_eq!(arrow_step("up", 0, 4), Some(3));
        assert_eq!(arrow_step("left", 2, 4), Some(1));
        assert_eq!(arrow_step("space", 2, 4), None);
        assert_eq!(arrow_step("down", 0, 0), None);
    }
}
