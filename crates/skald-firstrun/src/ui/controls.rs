//! The window's controls in the windows' shared look (skald-ui, Linosnitt): gpui-kit's headless button,
//! progress bar and text input, the steps' markers and the boxes a step is laid out in.

use std::time::Duration;

use gpui_kit::base::input::{Input, InputState};
use gpui_kit::base::{Button, Progress};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, App, ClickEvent, Div, ElementId, Entity, Focusable, FontWeight,
    SharedString, Window, div, px, relative,
};

use crate::button::ButtonSpec;
use skald_ui::look::{self, Kind};
use skald_ui::{Palette, with_alpha};

pub(crate) use skald_ui::look::{SMALL_SIZE, TEXT_SIZE, heading, tag, warning};

pub(crate) type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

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

/// A bar of how much is done, framed as the token meter is; while `busy`, a segment that moves without a
/// measure.
pub(crate) fn progress_bar(
    id: &'static str,
    fraction: f32,
    busy: bool,
    label: SharedString,
    palette: &Palette,
) -> Progress {
    let p = *palette;
    let fill = div()
        .absolute()
        .top_0()
        .left_0()
        .h_full()
        .w(relative(fraction.clamp(0.0, 1.0)))
        .bg(p.gold_edge);
    let bar = Progress::new(id)
        .value(fraction * 100.0)
        .indeterminate(busy)
        .accessibility_label(label)
        .relative()
        .w_full()
        .h(px(8.0))
        .rounded(px(2.0))
        .border_1()
        .border_color(p.edge)
        .overflow_hidden()
        .child(fill);
    if !busy {
        return bar;
    }
    bar.child(
        div()
            .absolute()
            .top_0()
            .h_full()
            .w(relative(0.25))
            .bg(with_alpha(p.gold_edge, 0.55))
            .with_animation(
                (id, 1usize),
                Animation::new(Duration::from_millis(1400)).repeat(),
                |segment, delta| segment.left(relative(-0.25 + 1.25 * delta)),
            ),
    )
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
