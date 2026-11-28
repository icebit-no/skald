//! The window's controls: gpui-kit's headless button, switch, checkbox and text input in the windows'
//! shared look (skald-ui, Linosnitt), and what only this window has.

use gpui_kit::base::input::InputState;
use gpui_kit::base::{Button, Checkbox, Input, Radio, RadioGroup, Switch};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClickEvent, Div, ElementId, Entity, Focusable, FontWeight, SharedString, Window, div, px,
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
                    choice.label,
                    choice.selected,
                    index == 0,
                    palette,
                )
                .on_click(move |event, window, cx| on_click(event, window, cx))
            },
        )),
    )
}

/// One setting's options one under the other, each a radio and its label with any help under it, for more
/// than a row of segments has room for in a column.
pub(crate) fn radio_group<T>(
    id: &'static str,
    choices: &Choices<T>,
    palette: &Palette,
    on_choose: impl Fn(usize) -> OnClick,
) -> RadioGroup {
    let p = *palette;
    let size = choices.options.len();
    RadioGroup::new(id).flex().flex_col().gap(px(2.0)).children(
        choices.options.iter().enumerate().map(|(index, choice)| {
            let on_click = on_choose(index);
            let spoken: SharedString = match choice.help {
                Some(help) => format!("{}. {help}", choice.label).into(),
                None => choice.label.into(),
            };
            Radio::new((id, index))
                .checked(choice.selected)
                .set_position(index + 1, size)
                .accessibility_label(spoken)
                .on_change(move |_, event, window, cx| on_click(event, window, cx))
                .flex()
                .items_start()
                .gap(px(8.0))
                .py(px(3.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .focus_visible(move |style| style.shadow(focus_ring(&p)))
                // Level with the label's first line.
                .child(look::radio(choice.selected, true, palette).mt(px(2.5)))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .min_w(px(0.0))
                        .child(
                            div()
                                .text_color(palette.text)
                                .when(choice.selected, |label| label.font_weight(FontWeight::BOLD))
                                .child(choice.label),
                        )
                        .children(choice.help.map(|help| {
                            div()
                                .text_size(px(SMALL_SIZE))
                                .text_color(palette.quiet)
                                .child(help)
                        })),
                )
        }),
    )
}

/// A setting that is on or off: the label, and the switch at the row's end. The whole row toggles.
pub(crate) fn switch_row(
    id: &'static str,
    label: &'static str,
    on: bool,
    palette: &Palette,
    on_click: OnClick,
) -> impl IntoElement {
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

/// A link: the address without its scheme, opened in the browser.
pub(crate) fn link(
    id: impl Into<ElementId>,
    url: &'static str,
    size: f32,
    palette: &Palette,
) -> impl IntoElement {
    let p = *palette;
    let shown = url.trim_start_matches("https://");
    Button::new(id)
        .role(gpui_kit::Role::Link)
        .accessibility_label(shown)
        .justify_start()
        .max_w_full()
        .min_w(px(0.0))
        .rounded(px(2.0))
        .text_size(px(size))
        .text_color(p.link)
        .cursor_pointer()
        .focus_visible(move |style| style.shadow(focus_ring(&p)))
        // An address too long for its box is cut with «…»; GPUI breaks lines only between words.
        .child(
            div()
                .min_w(px(0.0))
                .truncate()
                .underline()
                .text_decoration_color(p.edge)
                .child(shown),
        )
        .on_click(move |_, _, cx| cx.open_url(url))
}
