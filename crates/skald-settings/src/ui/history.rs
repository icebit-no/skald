//! Historikk, drawn.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, ClickEvent, ClipboardItem, Context, Window, div, px};

use super::controls::{Kind, SMALL_SIZE, button, checkbox_row, field, list, message, section};
use super::view::SettingsView;
use crate::history::{self, HistoryRow, HistoryTab};
use skald_core::config::Language;
use skald_ui::{Palette, with_alpha};

fn help(say: Language) -> &'static str {
    say.pick(
        "Klikk på et ord som ble feil for å rette det. Hold ⇧ og klikk for å ta med flere ord.",
        "Klikk på eit ord som vart feil, for å rette det. Hald ⇧ og klikk for å ta med fleire ord.",
    )
}

fn latest_texts(say: Language) -> &'static str {
    say.pick("Siste tekster", "Siste tekstar")
}

impl SettingsView {
    pub(super) fn render_history(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tab = HistoryTab::of(&self.model, Self::now_ms());
        let say = tab.say;
        if tab.entries.is_empty() {
            return section(
                latest_texts(say),
                None,
                p,
                [div()
                    .text_color(p.quiet)
                    .child(say.pick("Ingen tekster ennå.", "Ingen tekstar enno."))
                    .into_any_element()],
            )
            .into_any_element();
        }
        let entries: Vec<AnyElement> = tab
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| self.entry(&tab, index, entry, p, window, cx))
            .collect();
        section(
            latest_texts(say),
            Some(help(say)),
            p,
            [list(p, entries).mt(px(2.0)).into_any_element()],
        )
        .into_any_element()
    }

    fn entry(
        &self,
        tab: &HistoryTab,
        index: usize,
        entry: &HistoryRow,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let pick = self.pick.filter(|pick| pick.entry == index);
        let pp = *p;
        let pieces = entry.pieces.iter().enumerate().map(|(at, piece)| {
            let picked = pick.is_some_and(|pick| (pick.first..=pick.last).contains(&at));
            let text = piece.text.replace('\n', " ");
            if !piece.is_word {
                return div()
                    .when(picked, |gap| gap.bg(pp.selection))
                    .child(text)
                    .into_any_element();
            }
            let on_pick = cx.listener(move |view, event: &ClickEvent, window, cx| {
                view.pick_word(index, at, event.modifiers().shift, window, cx);
            });
            div()
                .id(("word", at))
                .rounded(px(3.0))
                .cursor_pointer()
                .map(|word| {
                    if picked {
                        word.bg(pp.selection)
                    } else {
                        word.hover(move |style| style.bg(with_alpha(pp.gold, 0.18)))
                    }
                })
                .on_click(on_pick)
                .child(text)
                .into_any_element()
        });
        let pieces: Vec<AnyElement> = pieces.collect();
        let text = entry.text.clone();
        let unix_ms = entry.unix_ms;
        let on_copy = self.on_click(cx, move |view, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
            view.copied = Some(unix_ms);
            cx.notify();
        });
        let copied = self.copied == Some(entry.unix_ms);
        let picked = pick.is_some();
        // The entry being corrected is raised, with a gold edge at its left.
        div()
            .flex()
            .flex_col()
            .when(picked, |entry| {
                entry
                    .bg(p.raised)
                    .border_l(px(3.0))
                    .border_color(p.gold_edge)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .min_h(px(48.0))
                    .pl(px(if picked { 9.0 } else { 12.0 }))
                    .pr(px(10.0))
                    .py(px(5.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .id(("entry", index))
                                    .flex()
                                    .flex_wrap()
                                    .line_height(px(20.0))
                                    .children(pieces),
                            )
                            .child(
                                div()
                                    .text_size(px(SMALL_SIZE))
                                    .text_color(p.quiet)
                                    .child(entry.details.clone()),
                            ),
                    )
                    .child(
                        button(
                            ("copy", index),
                            if copied {
                                tab.say.pick("Kopiert", "Kopiert")
                            } else {
                                tab.say.pick("Kopier", "Kopier")
                            },
                            Kind::Secondary,
                            p,
                        )
                        .when(picked, |copy| copy.bg(p.surface))
                        .on_click(move |event, window, cx| on_copy(event, window, cx)),
                    ),
            )
            .children(pick.map(|pick| self.fix_panel(tab, pick, p, window, cx)))
            .into_any_element()
    }

    fn fix_panel(
        &self,
        tab: &HistoryTab,
        pick: history::Pick,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let say = tab.say;
        let wrong = tab.picked(pick).unwrap_or_default();
        let replacement = Self::value(&self.replacement, cx);
        let on_fix = self.on_click(cx, |view, _, cx| view.fix(cx));
        let on_cancel = self.on_click(cx, |view, _, cx| {
            view.pick = None;
            view.history_message = None;
            cx.notify();
        });
        let correct = !self.correct_next_time;
        let add = !self.add_to_vocabulary;
        div()
            .flex()
            .flex_col()
            .gap(px(9.0))
            .pl(px(9.0))
            .pr(px(10.0))
            .pt(px(9.0))
            .pb(px(11.0))
            .border_t_1()
            .border_color(p.line)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(div().flex_none().child(history::replace_label(&wrong, say)))
                    .child(
                        field(&self.replacement, p, window, cx)
                            .flex_1()
                            .bg(p.surface),
                    )
                    .child(
                        button("fix", say.pick("Bytt", "Byt"), Kind::Primary, p)
                            .h(px(30.0))
                            .px(px(14.0))
                            .on_click(move |event, window, cx| on_fix(event, window, cx)),
                    )
                    .child(
                        button(
                            "cancel-fix",
                            say.pick("Avbryt", "Avbryt"),
                            Kind::Secondary,
                            p,
                        )
                        .h(px(30.0))
                        .bg(p.surface)
                        .on_click(move |event, window, cx| on_cancel(event, window, cx)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_x(px(22.0))
                    .gap_y(px(4.0))
                    .child(checkbox_row(
                        "correct-next-time",
                        history::correct_next_time(say),
                        self.correct_next_time,
                        p,
                        self.on_click(cx, move |view, _, cx| {
                            view.correct_next_time = correct;
                            cx.notify();
                        }),
                    ))
                    .child(checkbox_row(
                        "add-to-vocabulary",
                        history::add_word_label(&replacement),
                        self.add_to_vocabulary,
                        p,
                        self.on_click(cx, move |view, _, cx| {
                            view.add_to_vocabulary = add;
                            cx.notify();
                        }),
                    )),
            )
            .children(
                self.history_message
                    .as_deref()
                    .map(|text| message(text.to_owned(), p)),
            )
            .into_any_element()
    }
}
