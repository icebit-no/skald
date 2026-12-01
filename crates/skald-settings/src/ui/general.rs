//! Generelt, drawn: two columns, then «Overleggets utseende» across the window as one tile per theme with
//! the pill drawn in it, three to a row, so the whole tab shows without scrolling (D-69, D-77, D-87).

use std::rc::Rc;

use gpui_kit::base::{Button, RadioGroup};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, ElementId, FontWeight, SharedString, Window, div, px};
use skald_core::config::{Language, OverlayTheme};
use skald_core::omarchy;
use skald_overlay::ThemePreview;

use super::controls::{
    self, Kind, OnChoose, SMALL_SIZE, button, disabled, list, radio_option, radio_row, row,
    section, segmented, switch_row, tag,
};
use super::view::SettingsView;
use crate::action::Change;
use crate::general::{
    Choices, Choosing, ComputeLine, General, HoldKeyField, MicrophoneRow, ModelRow, keys_taken,
    press_a_key,
};
use skald_ui::Palette;
use skald_ui::look::{self, focus_ring};

fn microphone_help(say: Language) -> &'static str {
    say.pick(
        "Skald bruker den første som er koblet til. Bluetooth-hodesett får telefonlyd mens mikrofonen er \
         åpen, så sett dem sist.",
        "Skald brukar den første som er kopla til. Bluetooth-hovudsett får telefonlyd medan mikrofonen er \
         open, så set dei sist.",
    )
}

/// The sounds' switch, which also names the radio group of their sets under it.
fn sounds_label(say: Language) -> &'static str {
    say.pick(
        "Spill av lyd når opptaket starter og slutter",
        "Spel av lyd når opptaket startar og sluttar",
    )
}

/// «Overleggets utseende», the section's title and the radio group's name.
fn themes_title(say: Language) -> &'static str {
    say.pick("Overleggets utseende", "Utsjånaden på overlegget")
}

/// How wide the pill is drawn in a theme's tile: wide enough to read its runes, three tiles to a row
/// (D-87).
const PREVIEW_WIDTH: f32 = 200.0;

impl SettingsView {
    pub(super) fn render_general(
        &mut self,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let general = General::of(&self.model);
        let say = self.model.config.language;
        let hold_key = self.hold_key_field(&general.hold_key, p, cx);
        let language = segmented("language", &general.language, p, |index| {
            self.on_click(cx, move |view, _, cx| {
                let change = General::of(&view.model)
                    .language
                    .choose(index, Change::Language);
                view.change(change, cx);
            })
        });
        let choose_sound_set = self.on_choose(cx, |view, index, cx| {
            for action in General::of(&view.model).choose_sound_set(index) {
                view.send(action, cx);
            }
        });
        let sound_sets = general.sounds.then(|| {
            radio_row(
                "sound-set",
                sounds_label(say),
                &general.sound_set,
                p,
                window,
                cx,
                choose_sound_set,
            )
            .pb(px(9.0))
        });
        let unknown_sound_set = general.sound_set.unknown.clone().filter(|_| general.sounds);
        let themes = self.theme_tiles(&general.overlay_theme, p, window, cx);
        let unknown_theme = general.overlay_theme.unknown.clone();

        let microphones: Vec<AnyElement> = general
            .microphones
            .iter()
            .enumerate()
            .map(|(index, row)| self.microphone_row(index, row, p, cx))
            .collect();
        let unpin = {
            let button = button(
                "unpin",
                say.pick(
                    "Bruk den første som er koblet til",
                    "Bruk den første som er kopla til",
                ),
                Kind::Secondary,
                p,
            );
            if general.pinned {
                let on_click = self.on_click(cx, |view, _, cx| {
                    let change = General::of(&view.model).unpin_microphone();
                    view.change(change, cx);
                });
                button.on_click(move |event, window, cx| on_click(event, window, cx))
            } else {
                disabled(button)
            }
        };
        let models: Vec<AnyElement> = general
            .models
            .iter()
            .enumerate()
            .map(|(index, row)| self.model_row(index, row, p, cx))
            .collect();

        let copy = !general.copy_to_clipboard;
        let login = !general.start_at_login;
        // The sets stand under the sounds' switch, inside its rule, while the sounds are on.
        let sounds = div()
            .flex()
            .flex_col()
            .border_b_1()
            .border_color(p.line)
            .child(
                switch_row(
                    "sounds",
                    sounds_label(say),
                    general.sounds,
                    p,
                    self.on_click(cx, |view, _, cx| {
                        for action in General::of(&view.model).toggle_sounds(&view.model.config) {
                            view.send(action, cx);
                        }
                    }),
                )
                .border_b(px(0.0)),
            )
            .children(sound_sets)
            .children(unknown_sound_set.map(|set| {
                div()
                    .pb(px(8.0))
                    .child(unknown_note(&set, say, p))
                    .into_any_element()
            }));
        // The sounds switch sits under starting at login, so the two plain on/off rows come first (D-77).
        let switches = [
            switch_row(
                "copy-to-clipboard",
                say.pick(
                    "Kopier også teksten til utklippstavlen",
                    "Kopier også teksten til utklippstavla",
                ),
                general.copy_to_clipboard,
                p,
                self.on_click(cx, move |view, _, cx| {
                    view.change(Some(Change::CopyToClipboard(copy)), cx)
                }),
            )
            .into_any_element(),
            switch_row(
                "start-at-login",
                say.pick("Start Skald ved innlogging", "Start Skald ved innlogging"),
                general.start_at_login,
                p,
                self.on_click(cx, move |view, _, cx| {
                    view.change(Some(Change::StartAtLogin(login)), cx)
                }),
            )
            .into_any_element(),
            sounds.into_any_element(),
        ];

        let left = tab_column()
            .child(section(
                say.pick(
                    "Tasten du holder inne for å snakke",
                    "Tasten du held inne for å snakke",
                ),
                None,
                p,
                hold_key,
            ))
            .child(section(
                say.pick("Skriftspråk", "Skriftspråk"),
                None,
                p,
                [language.into_any_element()],
            ))
            .child(section(
                say.pick("Mikrofoner", "Mikrofonar"),
                Some(microphone_help(say)),
                p,
                [
                    if microphones.is_empty() {
                        list(
                            p,
                            [row()
                                .child(div().text_color(p.quiet).child(say.pick(
                                    "Ingen mikrofon er koblet til.",
                                    "Ingen mikrofon er kopla til.",
                                )))
                                .into_any_element()],
                        )
                    } else {
                        list(p, microphones)
                    }
                    .into_any_element(),
                    div().flex().pt(px(1.0)).child(unpin).into_any_element(),
                ],
            ));
        let right = tab_column()
            .child(section(
                say.pick("Talemodell", "Talemodell"),
                None,
                p,
                [
                    list(p, models).into_any_element(),
                    compute_line(&general.compute, p),
                ],
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .border_t_1()
                    .border_color(p.line)
                    .children(switches),
            );
        tab_column()
            .child(look::columns(left, right))
            .child(section(
                themes_title(say),
                None,
                p,
                [themes.into_any_element()]
                    .into_iter()
                    .chain(unknown_theme.map(|theme| unknown_note(&theme, say, p))),
            ))
            .into_any_element()
    }

    /// A handler for choosing an option of a radio group, by its place, that runs `act` on the view.
    fn on_choose(
        &self,
        cx: &Context<Self>,
        act: impl Fn(&mut Self, usize, &mut Context<Self>) + 'static,
    ) -> OnChoose {
        let listener = cx.listener(move |view, index: &usize, _, cx| act(view, *index, cx));
        Rc::new(move |index, window, cx| listener(&index, window, cx))
    }

    /// «Overleggets utseende»: a tile per theme with the pill drawn small and the theme's name under it,
    /// three to a row; the chosen tile has a gold edge, and every name the same weight, so choosing moves
    /// nothing. A radio group to the keyboard and to VoiceOver. System's tile shows Omarchy's look on
    /// Omarchy (D-87).
    fn theme_tiles(
        &self,
        themes: &Choices<OverlayTheme>,
        p: &Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> RadioGroup {
        const ID: &str = "overlay-theme";
        let focus = controls::focus_handles(ID, themes.options.len(), window, cx);
        let on_choose = self.on_choose(cx, |view, index, cx| {
            let change = General::of(&view.model)
                .overlay_theme
                .choose(index, Change::OverlayTheme);
            view.change(change, cx);
        });
        let pp = *p;
        let language = self.model.config.language;
        let desktop = skald_ui::omarchy_theme(cx);
        RadioGroup::new(ID)
            .aria_label(themes_title(language))
            .grid()
            .grid_cols(3)
            .gap(px(10.0))
            .children(themes.options.iter().enumerate().map(|(index, choice)| {
                let selected = choice.selected;
                radio_option(ID, index, themes, choice.label.clone(), &focus, &on_choose)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(7.0))
                    // Room for the pill's shadow, which falls outside it.
                    .pt(px(PREVIEW_WIDTH / 20.0))
                    .pb(px(6.0))
                    .rounded(px(5.0))
                    .bg(p.surface)
                    // A 2 pt edge on every tile — gold on the chosen one — so choosing only recolours it and
                    // never changes the tile's size, and the grid does not jump (D-69).
                    .border_2()
                    .map(|tile| {
                        if selected {
                            tile.border_color(p.gold_edge)
                        } else {
                            tile.border_color(p.line)
                                .hover(move |style| style.border_color(pp.edge))
                        }
                    })
                    .cursor_pointer()
                    .focus_visible(move |style| style.shadow(focus_ring(&pp)))
                    .child(theme_preview(
                        &choice.value,
                        PREVIEW_WIDTH,
                        language,
                        desktop,
                        p,
                    ))
                    .child(
                        div()
                            .text_color(p.text)
                            .child(SharedString::from(choice.label.clone())),
                    )
            }))
    }

    /// The key set in a box, with «Velg tast …» to press another in its place, or on Linux the lines that
    /// bind it; then what to know about it.
    fn hold_key_field(
        &self,
        field: &HoldKeyField,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let say = self.model.config.language;
        let waiting = field.choosing == Choosing::Pressed { waiting: true };
        // The key set as a keycap; while a key is awaited, the field says so with a gold edge.
        let shown = div()
            .flex()
            .items_center()
            .h(px(30.0))
            .px(px(12.0))
            .rounded(px(5.0))
            .bg(p.raised)
            .border_1()
            .map(|cap| {
                if waiting {
                    cap.border_color(p.gold_edge)
                        .text_color(p.quiet)
                        .text_size(px(SMALL_SIZE + 1.0))
                } else {
                    cap.border_color(p.edge)
                        .border_b(px(3.0))
                        .font_weight(FontWeight::MEDIUM)
                }
            })
            .child(if waiting {
                press_a_key(say).to_owned()
            } else {
                field.label.clone()
            });
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(10.0))
            .child(shown);
        if let Some(action) = field.button() {
            let label = if waiting {
                say.pick("Avbryt", "Avbryt")
            } else {
                say.pick("Velg tast …", "Vel tast …")
            };
            let on_click = self.on_click(cx, move |view, _, cx| view.send(action.clone(), cx));
            row = row.child(
                button("choose-hold-key", label, Kind::Secondary, p)
                    .on_click(move |event, window, cx| on_click(event, window, cx)),
            );
        }
        let mut elements = vec![row.into_any_element()];
        if waiting {
            elements.push(note(keys_taken(say), p));
        }
        if let Choosing::Bound(binding) = &field.choosing {
            let name = &field.name;
            match binding {
                Some(lines) => {
                    elements.push(note(
                        &say.pick(
                            format!(
                                "Skrivebordet holder tasten. Med disse linjene i Hyprland-oppsettet \
                                 holder du {name}:"
                            ),
                            format!(
                                "Skrivebordet held tasten. Med desse linjene i Hyprland-oppsettet held \
                                 du {name}:"
                            ),
                        ),
                        p,
                    ));
                    elements.push(
                        div()
                            .flex()
                            .flex_col()
                            .px(px(9.0))
                            .py(px(6.0))
                            .rounded(px(4.0))
                            .bg(p.raised)
                            .border_1()
                            .border_color(p.edge)
                            .text_size(px(SMALL_SIZE))
                            .text_color(p.text)
                            .children(lines.iter().cloned())
                            .into_any_element(),
                    );
                }
                None => elements.push(note(
                    &say.pick(
                        format!("Hyprland kan ikke binde {name} slik. Velg en annen tast."),
                        format!("Hyprland kan ikkje binde {name} slik. Vel ein annan tast."),
                    ),
                    p,
                )),
            }
            elements.push(note(
                say.pick(
                    "Tasten Skald viser, velger du med skald config set hold_key, med samme tast som i \
                     linjene.",
                    "Tasten Skald viser, vel du med skald config set hold_key, med same tast som i \
                     linjene.",
                ),
                p,
            ));
        }
        if let Some(warning) = &field.warning {
            elements.push(controls::message(warning.clone(), p).into_any_element());
        }
        if let Some(key) = &field.unknown {
            let name = &field.name;
            elements.push(note(
                &say.pick(
                    format!(
                        "Satt til «{key}», som denne versjonen ikke kjenner, så Skald lytter etter \
                         {name} i stedet."
                    ),
                    format!(
                        "Sett til «{key}», som denne versjonen ikkje kjenner, så Skald lyttar etter \
                         {name} i staden."
                    ),
                ),
                p,
            ));
        }
        elements
    }

    fn microphone_row(
        &self,
        index: usize,
        microphone: &MicrophoneRow,
        p: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let say = self.model.config.language;
        let arrow = |id: &'static str, label: &'static str, enabled: bool, up: bool| {
            let button = arrow_button((id, index), label, p).accessibility_label(if up {
                say.pick("Flytt opp", "Flytt opp")
            } else {
                say.pick("Flytt ned", "Flytt ned")
            });
            if enabled {
                let on_click = self.on_click(cx, move |view, _, cx| {
                    let change = General::of(&view.model).move_microphone(index, up);
                    view.change(change, cx);
                });
                button.on_click(move |event, window, cx| on_click(event, window, cx))
            } else {
                disabled(button)
            }
        };
        let up = arrow("microphone-up", "↑", microphone.can_move_up, true);
        let down = arrow("microphone-down", "↓", microphone.can_move_down, false);
        // The pin: filled when this microphone is the one used ahead of the order, an outline when not.
        // Clicking it sets the pin, or lifts it where it is already set.
        let pinned = microphone.pinned;
        let pin = {
            let pp = *p;
            let on_click = self.on_click(cx, move |view, _, cx| {
                let general = General::of(&view.model);
                let change = if pinned {
                    general.unpin_microphone()
                } else {
                    general.pin_microphone(index)
                };
                view.change(change, cx);
            });
            Button::new(("microphone-pin", index))
                .w(px(24.0))
                .h(px(26.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.0))
                .cursor_pointer()
                .accessibility_label(if pinned {
                    say.pick("Løsne festet", "Løys festet")
                } else {
                    say.pick("Fest denne mikrofonen", "Fest denne mikrofonen")
                })
                .focus_visible(move |style| style.shadow(focus_ring(&pp)))
                .child(skald_ui::pin(
                    pinned,
                    if pinned { p.gold_edge } else { p.quiet },
                ))
                .on_click(move |event, window, cx| on_click(event, window, cx))
        };
        let remove = microphone.can_remove.then(|| {
            let on_click = self.on_click(cx, move |view, _, cx| {
                let change = General::of(&view.model).remove_microphone(index);
                view.change(change, cx);
            });
            button(
                ("microphone-remove", index),
                say.pick("Fjern", "Fjern"),
                Kind::Quiet,
                p,
            )
            .on_click(move |event, window, cx| on_click(event, window, cx))
        });
        row()
            .child(
                div()
                    .flex_none()
                    .w(px(16.0))
                    .text_size(px(SMALL_SIZE))
                    .text_color(p.quiet)
                    .child(format!("{}.", index + 1)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .min_w(px(0.0))
                            .truncate()
                            .text_color(if microphone.connected {
                                p.text
                            } else {
                                p.faint
                            })
                            .when(microphone.in_use, |name| name.font_weight(FontWeight::BOLD))
                            .child(microphone.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(SMALL_SIZE))
                            .text_color(p.quiet)
                            .child(microphone.details(say)),
                    ),
            )
            .child(pin)
            .children(remove)
            .child(up)
            .child(down)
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
        let action = model.button.map(|kind| {
            let id = model.id.clone();
            let on_click = self.on_click(cx, move |view, _, cx| {
                view.send(kind.action(&id), cx);
            });
            let style = if kind == crate::general::ModelButton::Stop {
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
        let choose = self.on_click(cx, move |view, _, cx| {
            if let Some(action) = General::of(&view.model).choose_model(index) {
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
                            .child(
                                div()
                                    .text_size(px(SMALL_SIZE))
                                    .text_color(p.quiet)
                                    .child(model.status.clone()),
                            )
                            .children(progress),
                    ),
            )
            .children(action)
            .into_any_element()
    }
}

/// A column's sections, one under the other.
pub(super) fn tab_column() -> Div {
    look::stack(16.0)
}

/// ↑ or ↓, beside a microphone.
fn arrow_button(id: impl Into<ElementId>, label: &'static str, p: &Palette) -> Button {
    let pp = *p;
    Button::new(id)
        .w(px(24.0))
        .h(px(26.0))
        .rounded(px(3.0))
        .text_color(p.quiet)
        .cursor_pointer()
        .hover(move |style| style.text_color(pp.text))
        .focus_visible(move |style| style.shadow(focus_ring(&pp)))
        .child(label)
}

fn note(text: &str, p: &Palette) -> AnyElement {
    look::help(text.to_owned(), p).into_any_element()
}

/// The line under «Talemodell» that says what the model computes on (D-83): a small dot, gold while the
/// graphics card is used and quiet otherwise, and the text beside it. Always shown, so the user can see at
/// a glance whether the card or the processor does the work.
fn compute_line(compute: &ComputeLine, p: &Palette) -> AnyElement {
    let dot = div()
        .flex_none()
        .w(px(7.0))
        .h(px(7.0))
        .rounded(px(3.5))
        .bg(if compute.on_gpu { p.gold } else { p.quiet });
    div()
        .flex()
        .items_center()
        .gap(px(7.0))
        .child(dot)
        .child(
            div()
                .text_size(px(SMALL_SIZE))
                .text_color(p.text)
                .child(compute.text.clone()),
        )
        .into_any_element()
}

/// Under a setting whose value a newer Skald wrote, or one this version no longer has, as the sound set
/// `lur` (D-69).
fn unknown_note(value: &str, say: Language, p: &Palette) -> AnyElement {
    note(
        &say.pick(
            format!("Satt til «{value}», som denne versjonen ikke kjenner."),
            format!("Sett til «{value}», som denne versjonen ikkje kjenner."),
        ),
        p,
    )
}

/// The pill as `theme` draws it, `width` wide, by the overlay's own code, carving the tagline in the
/// interface's language (D-66); System in Omarchy's theme where there is one (D-87). Usynlig draws
/// nothing, so its tile shows an empty frame of the pill's size.
fn theme_preview(
    theme: &OverlayTheme,
    width: f32,
    language: Language,
    desktop: Option<omarchy::Theme>,
    p: &Palette,
) -> AnyElement {
    if *theme == OverlayTheme::Usynlig {
        let height = ThemePreview::height_for(px(width));
        return div()
            .flex_none()
            .w(px(width))
            .h(height)
            .rounded(height / 2.0)
            .border_1()
            .border_dashed()
            .border_color(p.edge)
            .into_any_element();
    }
    ThemePreview::new(theme)
        .width(px(width))
        .dark(p.dark)
        .language(language)
        .desktop(desktop)
        .into_any_element()
}
