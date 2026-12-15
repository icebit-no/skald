//! Talemodell, drawn: «Modell», the models to choose between with the badge that says whether the graphics
//! card does the work, then the memory the model takes (D-111), then Kenningar and the corrections that fit the model to the user (D-91).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, FontWeight, Window, div, px};

use super::controls::{Kind, SMALL_SIZE, button, list, row, tag};
use super::general::tab_column;
use super::view::SettingsView;
use crate::action::Action;
use crate::speech_model::{ComputeBadge, ModelButton, ModelRow, SpeechModels, delete_label};
use skald_core::config::Language;
use skald_ui::look::{self, focus_ring};
use skald_ui::{Palette, with_alpha};

/// The line the tab opens with: what it is for, and that an AI agent can do it too, which Agenter sets up.
fn intro(say: Language) -> &'static str {
    say.pick(
        "Velg talemodellen, og form den etter deg. Du kan også be en AI-agent om å gjøre tilpasninger. Se \
         Agenter.",
        "Vel talemodellen, og form han etter deg. Du kan òg be ein AI-agent om å gjere tilpassingar. Sjå \
         Agentar.",
    )
}

impl SettingsView {
    pub(super) fn render_speech_model(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let say = self.model.config.language;
        let models = SpeechModels::of(&self.model);
        let rows: Vec<AnyElement> = models
            .rows
            .iter()
            .enumerate()
            .map(|(index, row)| self.model_row(index, row, p, cx))
            .collect();
        // The badge ends the heading's line, so whether the card does the work shows at a glance.
        let model = div()
            .flex()
            .flex_col()
            .gap(px(7.0))
            .child(
                look::heading(say.pick("Modell", "Modell"), p)
                    .child(compute_badge(&models.compute, p)),
            )
            .child(list(p, rows))
            .child(look::help(models.measurement, p))
            .children(models.compute.hint.clone().map(|hint| look::help(hint, p)));
        tab_column()
            .child(look::help(intro(say), p))
            .child(model)
            .child(self.memory(p, cx))
            .child(self.vocabulary(p, window, cx))
            .into_any_element()
    }

    fn model_row(
        &self,
        index: usize,
        model: &ModelRow,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colour = if model.greyed { p.faint } else { p.text };
        let marker = look::radio(model.selected, model.selectable && !model.greyed, p);
        let asking = model.deletable && self.asking_to_delete.as_deref() == Some(model.id.as_str());
        let action = model.button.filter(|_| !asking).map(|kind| {
            let id = model.id.clone();
            let on_click = self.on_click(cx, move |view, _, cx| {
                view.send(kind.action(&id), cx);
            });
            let style = if kind == ModelButton::Stop {
                Kind::Secondary
            } else {
                Kind::Primary
            };
            button(
                ("model-action", index),
                kind.label(self.model.config.language),
                style,
                p,
            )
            .on_click(move |event, window, cx| on_click(event, window, cx))
        });
        let delete = model
            .deletable
            .then(|| self.delete_buttons(index, &model.id, asking, p, cx));
        let choose = self.on_click(cx, move |view, _, cx| {
            if let Some(action) = SpeechModels::of(&view.model).choose(index) {
                view.send(action, cx);
            }
        });
        let progress = model
            .progress
            .map(|fill| look::meter(fill, p.gold_edge, p).mt(px(4.0)));
        row()
            .child(
                div()
                    .id(("model", index))
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .rounded(px(3.0))
                    .when(model.selectable && !model.selected, |chooser| {
                        let pp = *p;
                        chooser
                            .cursor_pointer()
                            .focus_visible(move |style| style.shadow(focus_ring(&pp)))
                            .on_click(move |event, window, cx| choose(event, window, cx))
                    })
                    .child(marker)
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.0))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(div().text_color(colour).child(model.name.clone()))
                                    .when(model.beta, |name| name.child(tag("beta", p))),
                            )
                            .when(!model.description.is_empty(), |text| {
                                text.child(
                                    div()
                                        .text_size(px(SMALL_SIZE))
                                        .text_color(colour)
                                        .child(model.description.clone()),
                                )
                            })
                            .child(
                                div()
                                    .text_size(px(SMALL_SIZE))
                                    .text_color(p.quiet)
                                    .child(model.status.clone()),
                            )
                            .children(progress),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .children(action)
                    .children(delete),
            )
            .into_any_element()
    }

    /// «Slett», which turns into «Slett nå?» with «Avbryt» beside it and deletes only on that second click,
    /// in place of the row's other button (D-117).
    fn delete_buttons(
        &self,
        index: usize,
        id: &str,
        asking: bool,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let say = self.model.config.language;
        if !asking {
            let id = id.to_owned();
            let on_ask = self.on_click(cx, move |view, _, cx| {
                view.asking_to_delete = Some(id.clone());
                cx.notify();
            });
            return button(
                ("delete-model", index),
                delete_label(false, say),
                Kind::Secondary,
                p,
            )
            .on_click(move |event, window, cx| on_ask(event, window, cx))
            .into_any_element();
        }
        let id = id.to_owned();
        let on_delete = self.on_click(cx, move |view, _, cx| {
            view.asking_to_delete = None;
            view.send(Action::DeleteModel(id.clone()), cx);
        });
        let on_cancel = self.on_click(cx, |view, _, cx| {
            view.asking_to_delete = None;
            cx.notify();
        });
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            // The same id, so the focus stays on the button that asks.
            .child(
                button(
                    ("delete-model", index),
                    delete_label(true, say),
                    Kind::Primary,
                    p,
                )
                .on_click(move |event, window, cx| on_delete(event, window, cx)),
            )
            .child(
                button(
                    ("keep-model", index),
                    say.pick("Avbryt", "Avbryt"),
                    Kind::Secondary,
                    p,
                )
                .on_click(move |event, window, cx| on_cancel(event, window, cx)),
            )
            .into_any_element()
    }
}

/// What the loaded model computes on, as a badge at the end of «Modell»'s heading: with a tick, in the colour
/// of what is done, while the graphics card does the work; quiet for the processor and before a model has
/// loaded (D-91).
fn compute_badge(badge: &ComputeBadge, p: &Palette) -> Div {
    let done = p.done;
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(5.0))
        .h(px(22.0))
        .px(px(9.0))
        .rounded(px(11.0))
        .border_1()
        .text_size(px(SMALL_SIZE))
        .map(|chip| {
            if badge.on_gpu {
                chip.border_color(done)
                    .bg(with_alpha(done, 0.12))
                    .text_color(done)
                    .child(div().font_weight(FontWeight::BOLD).child("✓"))
            } else {
                chip.border_color(p.line).text_color(p.quiet)
            }
        })
        .child(badge.text.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_intro_has_its_nynorsk_form() {
        skald_core::nynorsk_check::assert_nynorsk(intro(Language::Nynorsk));
        assert_ne!(intro(Language::Bokmal), intro(Language::Nynorsk));
    }
}
