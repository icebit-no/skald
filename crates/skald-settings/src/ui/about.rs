//! Om, drawn: the wordmark with the version and the promise, the site's line in runes, and the credits in
//! two columns.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, div, px, relative};

use super::controls::{SMALL_SIZE, link, list, section, tag};
use super::general::tab_column;
use super::view::SettingsView;
use crate::about::{AboutTab, Credit, LICENCE, NETWORK, NOTHING_LEAVES, SOURCE};
use skald_ui::look::{self, TITLE_SIZE};
use skald_ui::{Palette, wordmark};

/// The site's tagline in bokmål, carved under the title as ornament (docs/design.md, Words).
const TAGLINE: &str = "Du snakker. Skalden skriver.";

impl SettingsView {
    pub(super) fn render_about(&mut self, p: &Palette, _: &mut Context<Self>) -> AnyElement {
        let tab = AboutTab::of(&self.model);
        let title = div()
            .flex_1()
            .min_w(px(200.0))
            .flex()
            .items_center()
            .gap(px(18.0))
            .child(wordmark(138.0, p.text))
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .font_family(skald_ui::fonts::DISPLAY)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(TITLE_SIZE))
                            .line_height(relative(1.2))
                            .child(tab.title.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(13.5))
                            .line_height(relative(1.25))
                            .text_color(p.quiet)
                            .child(LICENCE),
                    )
                    .child(div().flex().child(link("source", SOURCE, 13.5, p))),
            );
        let promise = div()
            .flex_none()
            .w(px(262.0))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .px(px(12.0))
            .pt(px(9.0))
            .pb(px(10.0))
            .rounded(px(5.0))
            .bg(p.surface)
            .border_1()
            .border_color(p.gold_edge)
            .child(div().font_weight(FontWeight::BOLD).child(NOTHING_LEAVES))
            .child(look::help(NETWORK, p));
        tab_column()
            .pt(px(2.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(18.0))
                    .child(title)
                    .child(promise),
            )
            .child(look::rune_rule(TAGLINE, p))
            .child(look::columns(
                section("Talemodeller", None, p, [credits("model", &tab.models, p)]),
                section(
                    "Motoren",
                    tab.compute,
                    p,
                    [credits("engine", &tab.engine, p)],
                ),
            ))
            .into_any_element()
    }
}

fn credits(id: &'static str, credits: &[Credit], p: &Palette) -> AnyElement {
    list(
        p,
        credits.iter().enumerate().map(|(index, credit)| {
            div()
                .flex()
                .flex_col()
                .px(px(10.0))
                .pt(px(7.0))
                .pb(px(8.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(div().font_weight(FontWeight::BOLD).child(credit.name))
                        .child(tag(credit.licence, p)),
                )
                .child(
                    div()
                        .text_size(px(SMALL_SIZE))
                        .line_height(relative(1.25))
                        .text_color(p.quiet)
                        .child(credit.credit),
                )
                .child(div().flex().child(link((id, index), credit.link, 12.5, p)))
                .into_any_element()
        }),
    )
    .into_any_element()
}
