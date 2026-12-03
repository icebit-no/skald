//! Om, drawn: the version with a newer release under it while one is known, the licence and the source,
//! centred over the site's line in runes as a colophon, the credits in two columns, and «Se etter nye
//! versjoner» with «Oppdater Skald automatisk» and «Se etter ny versjon nå» under them. The wordmark stands
//! in the band above, so the tab has none.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, div, px, relative};

use super::controls::{Kind, SMALL_SIZE, button, disabled, link, list, section, switch_row, tag};
use super::general::tab_column;
use super::view::SettingsView;
use crate::about::{
    AboutTab, Credit, NewVersion, SOURCE, Update, check_label, check_now_label, file_label,
    licence, new_versions_heading, new_versions_help, restart_label, update_help, update_label,
};
use crate::action::Action;
use crate::agents::Command;
use crate::model::CheckByHand;
use skald_core::config::Language;
use skald_ui::Palette;
use skald_ui::look::{self, TITLE_SIZE};

/// The site's tagline in the interface's language, carved under the title as ornament (docs/design.md,
/// Words).
fn tagline(say: Language) -> &'static str {
    say.pick("Du snakker. Skalden skriver.", "Du snakkar. Skalden skriv.")
}

impl SettingsView {
    pub(super) fn render_about(&mut self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let tab = AboutTab::of(&self.model);
        let say = self.model.config.language;
        let notice = tab
            .new_version
            .as_ref()
            .map(|new_version| self.new_version(new_version, p, cx));
        let toggle = tab.toggle_check();
        let check = switch_row(
            "check-for-new-versions",
            check_label(say),
            tab.check_for_new_versions,
            p,
            self.on_click(cx, move |view, _, cx| view.change(Some(toggle.clone()), cx)),
        );
        // Greyed while the check is off, since then no release is found to download.
        let update = tab.update_automatically.map(|on| {
            let toggle = tab.toggle_update();
            let row = switch_row(
                "update-automatically",
                update_label(say),
                on,
                p,
                self.on_click(cx, move |view, _, cx| view.change(toggle.clone(), cx)),
            );
            let row = if tab.check_for_new_versions {
                row.into_any_element()
            } else {
                row.disabled(true).opacity(0.4).into_any_element()
            };
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(row)
                .child(look::help(update_help(say), p))
                .into_any_element()
        });
        let check_now = self.check_now(&tab, p, cx);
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
            .children(notice)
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
            .child(section(
                new_versions_heading(say),
                Some(new_versions_help(say)),
                p,
                std::iter::once(check.into_any_element())
                    .chain(update)
                    .chain(std::iter::once(check_now)),
            ))
            .into_any_element()
    }

    /// «Se etter ny versjon nå», greyed while it asks, with what came of it beside it in the quiet colour
    /// of help (D-105). The answer stands by the button rather than under the version, which is scrolled
    /// out of sight from here while Om is taller than the window.
    fn check_now(&self, tab: &AboutTab, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let label = check_now_label(self.model.config.language);
        let action = tab.check_now();
        let on_click = self.on_click(cx, move |view, _, cx| {
            if let Some(action) = action.clone() {
                // Greyed at once, before the app's answer comes back, so a second click asks nothing.
                view.model.checked_by_hand = Some(CheckByHand::Asking);
                view.send(action, cx);
            }
        });
        let button = button("check-now", label, Kind::Secondary, p)
            .accessibility_label(label)
            .on_click(move |event, window, cx| on_click(event, window, cx));
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(12.0))
            .gap_y(px(4.0))
            .pt(px(4.0))
            .child(if tab.asking { disabled(button) } else { button })
            .children(tab.answer.clone().map(|answer| {
                div()
                    .text_size(px(SMALL_SIZE))
                    .line_height(relative(1.25))
                    .text_color(p.quiet)
                    .child(answer)
            }))
            .into_any_element()
    }

    /// Under the version: a gold dot, as on the tab, with the line that names the release, then the package
    /// manager's command with «Kopier» or the release's page (D-98), nothing while Skald downloads it, or
    /// «Start på nytt» once it is downloaded (D-99).
    fn new_version(
        &self,
        new_version: &NewVersion,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let update = match &new_version.update {
            Update::Command(command) => div()
                .w(px(360.0))
                .max_w_full()
                .child(self.command_box(Command::Update, (*command).into(), p, cx))
                .into_any_element(),
            Update::Page(page) => div()
                .flex()
                .max_w_full()
                .child(link("release-page", page.clone(), 13.5, p))
                .into_any_element(),
            Update::Wait => div().into_any_element(),
            Update::Restart => {
                let on_click =
                    self.on_click(cx, |view, _, cx| view.send(Action::RestartToUpdate, cx));
                button(
                    "restart-to-update",
                    restart_label(self.model.config.language),
                    Kind::Primary,
                    p,
                )
                .on_click(move |event, window, cx| on_click(event, window, cx))
                .into_any_element()
            }
        };
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(6.0))
            .pt(px(4.0))
            .pb(px(8.0))
            .max_w_full()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .child(new_version_dot(p))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .text_color(p.text)
                            .child(new_version.line.clone()),
                    ),
            )
            .child(update)
            .into_any_element()
    }
}

/// The gold dot that marks a newer release, on Om's tab and before its line in Om.
pub(super) fn new_version_dot(p: &Palette) -> AnyElement {
    div()
        .flex_none()
        .size(px(7.0))
        .rounded_full()
        .bg(p.gold_edge)
        .into_any_element()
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
