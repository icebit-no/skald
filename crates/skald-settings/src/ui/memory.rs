//! Talemodell's «Minnet på skjermkortet», drawn (D-111): the memory as one carved row, Skald's part in gold, the
//! other programs' in the quiet colour and what is free only scored.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, FontWeight, div, px};

use super::controls::{Kind, SMALL_SIZE, button, disabled, list, segmented};
use super::view::SettingsView;
use crate::memory::{self, MemorySection, Shares};
use skald_ui::Palette;
use skald_ui::look;

impl SettingsView {
    pub(super) fn memory(&self, p: &Palette, cx: &mut Context<Self>) -> Div {
        let say = self.model.config.language;
        let section = MemorySection::of(&self.model);
        let now = self.memory_now(&section, p, cx);
        let after = segmented("free-memory-after", &section.after, p, |index| {
            self.on_click(cx, move |view, _, cx| {
                let change = MemorySection::of(&view.model).choose_after(index);
                view.change(change, cx);
            })
        });
        let unused = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .px(px(12.0))
            .py(px(8.0))
            .child(told(
                div().child(memory::after_title(say)),
                section.after_help.clone(),
                p,
            ))
            .child(after.flex_none());
        div()
            .flex()
            .flex_col()
            .gap(px(7.0))
            .child(
                look::heading(section.heading, p).children(section.total.clone().map(|total| {
                    div()
                        .flex_none()
                        .text_size(px(look::BUTTON_SIZE))
                        .font_weight(FontWeight::BOLD)
                        .child(total)
                })),
            )
            .child(list(p, [now, unused.into_any_element()]))
    }

    /// Whether the model lies in memory, with the button that changes it, over the bar.
    fn memory_now(
        &self,
        section: &MemorySection,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let face = button("memory", section.button.label, Kind::Secondary, p);
        let pressed = if section.button.enabled {
            let action = section.button.action.clone();
            let on_click = self.on_click(cx, move |view, _, cx| {
                view.send(action.clone(), cx);
            });
            face.on_click(move |event, window, cx| on_click(event, window, cx))
        } else {
            disabled(face)
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .px(px(12.0))
            .py(px(9.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.0))
                    .child(told(
                        div().font_weight(FontWeight::BOLD).child(section.status),
                        section.detail.clone(),
                        p,
                    ))
                    .child(pressed),
            )
            .children(section.shares.as_ref().map(|shares| bar(shares, p)))
            .into_any_element()
    }
}

/// A line, and a quiet one under it that says more.
fn told(line: Div, more: String, p: &Palette) -> Div {
    div().flex_1().min_w(px(0.0)).child(line).child(
        div()
            .text_size(px(SMALL_SIZE))
            .text_color(p.quiet)
            .child(more),
    )
}

/// The memory as one row of notches, and under it each part by name with a few of its notches.
fn bar(shares: &Shares, p: &Palette) -> Div {
    let (skald, others) = (p.gold_edge, p.quiet);
    let keys = [vec![(1.0, skald)], vec![(1.0, others)], Vec::new()];
    div()
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(look::shares(
            vec![(shares.skald, skald), (shares.others, others)],
            p,
        ))
        .child(div().flex().flex_wrap().gap_x(px(22.0)).children(
            shares.parts.iter().zip(keys).map(|((name, size), key)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .text_size(px(SMALL_SIZE))
                    .text_color(p.quiet)
                    .child(look::shares(key, p).w(px(12.0)).flex_none())
                    .child(*name)
                    .child(
                        div()
                            .text_color(p.text)
                            .font_weight(FontWeight::BOLD)
                            .child(size.clone()),
                    )
            }),
        ))
}
