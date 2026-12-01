//! Kenningar, drawn.

use gpui_kit::base::Button;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Focusable, FontWeight, Window, div, px};

use super::controls::{Kind, SMALL_SIZE, button, field, list, message, row, section};
use super::general::tab_column;
use super::view::{Editing, SettingsView};
use crate::vocabulary::{VocabularyTab, try_corrections};
use skald_core::config::Language;
use skald_ui::look::{self, focus_ring};
use skald_ui::{Palette, with_alpha};

fn sentence_help(say: Language) -> &'static str {
    say.pick(
        "Én setning med ordene dine bøyd slik du sier dem. Modellen får den før ordene.",
        "Éi setning med orda dine bøygde slik du seier dei. Modellen får ho før orda.",
    )
}

fn words_help(say: Language) -> &'static str {
    say.pick(
        "Ord og navn modellen skal kjenne. Det viktigste står sist: modellen beholder slutten når det \
         blir for mye.",
        "Ord og namn modellen skal kjenne. Det viktigaste står sist: modellen beheld slutten når det blir \
         for mykje.",
    )
}

fn corrections_help(say: Language) -> &'static str {
    say.pick(
        "Bytter ord modellen hører riktig, men skriver feil. Hele ord, uansett store og små bokstaver.",
        "Byter ord modellen høyrer rett, men skriv feil. Heile ord, same om bokstavane er store eller små.",
    )
}

/// The line the tab opens with: what Kenningar is for, in plain words.
fn intro(say: Language) -> &'static str {
    say.pick(
        "Her former du talemodellen etter deg: setningen og ordene lærer den navn og uttrykk du bruker, og \
         rettingene bytter ord den hører riktig, men skriver feil.",
        "Her formar du talemodellen etter deg: setninga og orda lærer modellen namn og uttrykk du brukar, \
         og rettingane byter ord modellen høyrer rett, men skriv feil.",
    )
}

/// Under the tab: the same can be asked of an AI agent, which the Agenter tab sets up.
fn agent_note(say: Language) -> &'static str {
    say.pick(
        "Du kan også be en AI-agent om dette: «dette ordet ble feil, legg det til» eller «lag en retting \
         fra X til Y». Se Agenter.",
        "Du kan òg be ein AI-agent om dette: «dette ordet vart feil, legg det til» eller «lag ei retting \
         frå X til Y». Sjå Agenter.",
    )
}

impl SettingsView {
    pub(super) fn render_vocabulary(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let tab = VocabularyTab::of(&self.model);
        let say = tab.say;
        // A sentence changed elsewhere, by `skald vocab sentence`, shows unless it is being typed.
        let sentence_focused = self.sentence.read(cx).focus_handle(cx).is_focused(window);
        if !sentence_focused && Self::value(&self.sentence, cx) != tab.sentence {
            Self::set_value(&self.sentence, tab.sentence.clone(), window, cx);
        }

        let sentence = section(
            say.pick("Setningen", "Setninga"),
            Some(sentence_help(say)),
            p,
            [field(&self.sentence, p, window, cx).into_any_element()]
                .into_iter()
                .chain(tab.sentence_dropped.then(|| {
                    message(
                        say.pick(
                            "Får ikke plass, så modellen ser den ikke.",
                            "Får ikkje plass, så modellen ser ho ikkje.",
                        ),
                        p,
                    )
                    .into_any_element()
                }))
                .chain(tab.sentence_unsent.then(|| {
                    message(
                        say.pick(
                            "Denne talemodellen får bare ordene og navnene, ikke setningen.",
                            "Denne talemodellen får berre orda og namna, ikkje setninga.",
                        ),
                        p,
                    )
                    .into_any_element()
                })),
        );

        let words = tab.words.iter().enumerate().map(|(index, word)| {
            let on_remove = self.on_click(cx, move |view, _, cx| {
                let change = VocabularyTab::of(&view.model).remove_word(index);
                view.change(change, cx);
            });
            let pp = *p;
            div()
                .flex()
                .items_center()
                .pl(px(9.0))
                .h(px(26.0))
                .rounded(px(4.0))
                .bg(p.surface)
                .border_1()
                .border_color(p.line)
                .child(
                    div()
                        .text_color(if word.dropped { p.faint } else { p.text })
                        .when(word.dropped, |text| text.line_through())
                        .child(word.word.clone()),
                )
                .child(
                    Button::new(("remove-word", index))
                        // The same in nynorsk.
                        .accessibility_label(format!("Fjern «{}»", word.word))
                        .w(px(22.0))
                        .h(px(24.0))
                        .rounded(px(3.0))
                        .text_color(p.quiet)
                        .cursor_pointer()
                        .hover(move |style| style.text_color(pp.text))
                        .focus_visible(move |style| style.shadow(focus_ring(&pp)))
                        .child("×")
                        .on_click(move |event, window, cx| on_remove(event, window, cx)),
                )
                .into_any_element()
        });
        let add_word = self.on_click(cx, |view, window, cx| view.add_word(window, cx));
        let meter_colour = if tab.meter.is_over() {
            p.ochre
        } else {
            p.gold_edge
        };
        let meter = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .pt(px(4.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(SMALL_SIZE))
                            .text_color(p.quiet)
                            .child(tab.meter.text(say)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .child(look::meter(tab.meter.fill(), meter_colour, p)),
                    ),
            )
            .children(tab.meter.warning(say).map(|warning| message(warning, p)));
        let words_section = section(
            say.pick("Ord og navn", "Ord og namn"),
            Some(words_help(say)),
            p,
            [
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(6.0))
                    .pb(px(2.0))
                    .children(words)
                    .when(tab.words.is_empty(), |words| {
                        words.child(
                            div()
                                .text_color(p.quiet)
                                .child(say.pick("Ingen ord ennå.", "Ingen ord enno.")),
                        )
                    })
                    .into_any_element(),
                div()
                    .flex()
                    .gap(px(8.0))
                    .child(field(&self.new_word, p, window, cx).flex_1())
                    .child(
                        button(
                            "add-word",
                            say.pick("Legg til", "Legg til"),
                            Kind::Primary,
                            p,
                        )
                        .h(px(30.0))
                        .on_click(move |event, window, cx| add_word(event, window, cx)),
                    )
                    .into_any_element(),
                meter.into_any_element(),
            ]
            .into_iter()
            .chain(
                self.vocabulary_message
                    .as_deref()
                    .filter(|_| self.editing.is_none())
                    .map(|text| message(text, p).into_any_element()),
            ),
        );

        let corrections_section = section(
            say.pick("Rettinger", "Rettingar"),
            Some(corrections_help(say)),
            p,
            [self.corrections(&tab, p, window, cx)],
        );

        let tried = try_corrections(&self.model.config, &Self::value(&self.try_text, cx));
        let typed = !Self::value(&self.try_text, cx).trim().is_empty();
        let try_section = section(
            say.pick("Prøv på en tekst", "Prøv på ein tekst"),
            Some(say.pick(
                "Slik blir teksten med rettingene du har nå.",
                "Slik blir teksten med rettingane du har no.",
            )),
            p,
            [field(&self.try_text, p, window, cx).into_any_element()]
                .into_iter()
                .chain(typed.then(|| {
                    look::aside(p)
                        .child(div().child(tried.text.clone()))
                        .child(div().text_size(px(SMALL_SIZE)).text_color(p.quiet).child(
                            if tried.applied.is_empty() {
                                say.pick("Ingen retting passer.", "Ingen retting passar.")
                                    .to_owned()
                            } else {
                                // The same in nynorsk.
                                format!("Brukt: {}", tried.applied.join(", "))
                            },
                        ))
                        .into_any_element()
                })),
        );

        tab_column()
            .child(look::help(intro(say), p))
            .child(look::columns(
                tab_column().child(sentence).child(words_section),
                tab_column().child(corrections_section).child(try_section),
            ))
            .child(look::help(agent_note(say), p))
            .into_any_element()
    }

    fn corrections(
        &self,
        tab: &VocabularyTab,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let say = tab.say;
        let rows = tab.corrections.iter().enumerate().map(|(index, rule)| {
            if self.editing == Some(Editing::Rule(index)) {
                return self.correction_editor(p, window, cx);
            }
            let on_edit = self.on_click(cx, move |view, window, cx| {
                view.edit_correction(Editing::Rule(index), window, cx)
            });
            let on_remove = self.on_click(cx, move |view, _, cx| {
                let change = VocabularyTab::of(&view.model).remove_correction(index);
                view.change(change, cx);
            });
            row()
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_x(px(5.0))
                                .child(div().child(format!("«{}»", rule.from)))
                                .child(div().text_color(p.quiet).child("→"))
                                .child(
                                    div()
                                        .font_weight(FontWeight::BOLD)
                                        .child(format!("«{}»", rule.to)),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(SMALL_SIZE))
                                .text_color(p.quiet)
                                .child(rule.applied.clone()),
                        ),
                )
                .child(
                    button(
                        ("edit-correction", index),
                        say.pick("Endre", "Endre"),
                        Kind::Quiet,
                        p,
                    )
                    .on_click(move |event, window, cx| on_edit(event, window, cx)),
                )
                .child(
                    button(
                        ("remove-correction", index),
                        say.pick("Fjern", "Fjern"),
                        Kind::Quiet,
                        p,
                    )
                    .on_click(move |event, window, cx| on_remove(event, window, cx)),
                )
                .into_any_element()
        });
        let rows: Vec<AnyElement> = rows.collect();
        let empty = rows.is_empty() && self.editing != Some(Editing::New);
        let new = if self.editing == Some(Editing::New) {
            Some(self.correction_editor(p, window, cx))
        } else {
            None
        };
        let on_new = self.on_click(cx, |view, window, cx| {
            view.edit_correction(Editing::New, window, cx)
        });
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .when(!rows.is_empty() || new.is_some(), |column| {
                column.child(list(p, rows.into_iter().chain(new)))
            })
            .when(empty, |column| {
                column.child(
                    div()
                        .text_color(p.quiet)
                        .child(say.pick("Ingen rettinger ennå.", "Ingen rettingar enno.")),
                )
            })
            .when(self.editing.is_none(), |column| {
                column.child(
                    div().flex().child(
                        button(
                            "new-correction",
                            say.pick("+ Ny retting", "+ Ny retting"),
                            Kind::Secondary,
                            p,
                        )
                        .on_click(move |event, window, cx| on_new(event, window, cx)),
                    ),
                )
            })
            .into_any_element()
    }

    fn correction_editor(
        &self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let say = self.model.config.language;
        let on_save = self.on_click(cx, |view, window, cx| view.save_correction(window, cx));
        let on_cancel = self.on_click(cx, |view, _, cx| {
            view.editing = None;
            view.vocabulary_message = None;
            cx.notify();
        });
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(10.0))
            .bg(with_alpha(p.gold, 0.06))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(field(&self.correction_from, p, window, cx).flex_1())
                    .child(div().text_color(p.quiet).child("→"))
                    .child(field(&self.correction_to, p, window, cx).flex_1()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        button(
                            "save-correction",
                            say.pick("Lagre", "Lagre"),
                            Kind::Primary,
                            p,
                        )
                        .on_click(move |event, window, cx| on_save(event, window, cx)),
                    )
                    .child(
                        button(
                            "cancel-correction",
                            say.pick("Avbryt", "Avbryt"),
                            Kind::Quiet,
                            p,
                        )
                        .on_click(move |event, window, cx| on_cancel(event, window, cx)),
                    )
                    .children(
                        self.vocabulary_message
                            .as_deref()
                            .map(|text| message(text, p)),
                    ),
            )
            .into_any_element()
    }
}
