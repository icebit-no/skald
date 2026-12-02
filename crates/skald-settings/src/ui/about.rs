//! Om, drawn: the version with the licence and the source, centred over the site's line in runes as a
//! colophon, and the credits in two columns. The wordmark stands in the band above, so the tab has none.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, div, px, relative};

use super::controls::{SMALL_SIZE, link, list, section, tag};
use super::general::tab_column;
use super::view::SettingsView;
use crate::about::{AboutTab, Credit, SOURCE, file_label, licence};
use skald_core::config::Language;
use skald_ui::Palette;
use skald_ui::look::{self, TITLE_SIZE};

/// The site's tagline in the interface's language, carved under the title as ornament (docs/design.md,
/// Words).
fn tagline(say: Language) -> &'static str {
    say.pick("Du snakker. Skalden skriver.", "Du snakkar. Skalden skriv.")
}

impl SettingsView {
    pub(super) fn render_about(&mut self, p: &Palette, _: &mut Context<Self>) -> AnyElement {
        let tab = AboutTab::of(&self.model);
        let say = self.model.config.language;
        let colophon = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(1.0))
            .child(
                div()
                    .font_family(skald_ui::fonts::DISPLAY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(TITLE_SIZE))
                    .line_height(relative(1.2))
                    .child(tab.version.clone()),
            )
            .child(
                div()
                    .text_size(px(13.5))
                    .line_height(relative(1.25))
                    .text_color(p.quiet)
                    .child(licence(say)),
            )
            .child(link("source", SOURCE, 13.5, p));
        tab_column()
            .pt(px(4.0))
            .child(colophon)
            .child(look::rune_rule(tagline(say), p))
            .child(look::columns(
                section(
                    say.pick("Talemodeller", "Talemodellar"),
                    None,
                    p,
                    [credits("model", &tab.models, say, p)],
                ),
                section(
                    say.pick("Motoren", "Motoren"),
                    tab.compute.as_deref(),
                    p,
                    [credits("engine", &tab.engine, say, p)],
                ),
            ))
            .into_any_element()
    }
}

fn credits(id: &'static str, credits: &[Credit], say: Language, p: &Palette) -> AnyElement {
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
                .children(credit.file.map(|file| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .min_w(px(0.0))
                        .child(
                            div()
                                .flex_none()
                                .text_size(px(12.5))
                                .text_color(p.quiet)
                                .child(file_label(say)),
                        )
                        .child(link((id, index + credits.len()), file, 12.5, p))
                }))
                .into_any_element()
        }),
    )
    .into_any_element()
}
