//! The window's one view: the band with the tabs, and the tab it shows drawn from the model.

use std::time::{SystemTime, UNIX_EPOCH};

use gpui_kit::base::input::{InputEvent, InputState};
use gpui_kit::base::{Scrollbar, ScrollbarMode};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Entity, FocusHandle, Focusable, Render, ScrollHandle,
    SharedString, Subscription, Window, div, point, px,
};

use super::controls::OnClick;
use super::{CloseWindow, OnAction, Tab};
use crate::about::{self, AboutTab};
use crate::action::{Action, Change};
use crate::agents::{self, Command, Setup};
use crate::history::{HistoryTab, Pick};
use crate::model::SettingsModel;
use crate::vocabulary::VocabularyTab;
use skald_core::config::Language;
use skald_ui::Palette;
use skald_ui::look;

pub(super) const KEY_CONTEXT: &str = "SkaldSettings";

/// Which correction the two fields under the list are editing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Editing {
    New,
    Rule(usize),
}

pub(crate) struct SettingsView {
    pub(super) model: SettingsModel,
    pub(super) tab: Tab,
    on_action: OnAction,
    focus: FocusHandle,
    /// The colours the fields were last given.
    styled: Option<Palette>,
    /// The written standard the window's title, the fields' placeholders and the messages are in, so they
    /// change at once with Skriftspråk (D-66).
    worded_in: Option<Language>,
    /// How far the tab is scrolled, for the scroll bar that shows when it is taller than the window (D-94).
    scroll: ScrollHandle,

    /// The lines that bind the hold key are unfolded under its field, where the desktop holds the key
    /// (D-94).
    pub(super) showing_binding: bool,
    /// «Kopier» beside those lines has put them on the clipboard, so it says so.
    pub(super) copied_binding: bool,

    pub(super) sentence: Entity<InputState>,
    pub(super) new_word: Entity<InputState>,
    pub(super) correction_from: Entity<InputState>,
    pub(super) correction_to: Entity<InputState>,
    pub(super) editing: Option<Editing>,
    pub(super) try_text: Entity<InputState>,
    pub(super) vocabulary_message: Option<String>,

    pub(super) pick: Option<Pick>,
    pub(super) replacement: Entity<InputState>,
    pub(super) correct_next_time: bool,
    pub(super) add_to_vocabulary: bool,
    pub(super) history_message: Option<String>,
    /// The entry last copied, by when it ended, so its button says so.
    pub(super) copied: Option<i64>,
    /// «Tøm historikken» has been clicked once, so it asks «Tøm nå?».
    pub(super) asking_to_clear: bool,
    /// The model whose «Slett» has been clicked once, by its id, so its row asks «Slett nå?».
    pub(super) asking_to_delete: Option<String>,

    /// What Agenter shows: looked for again each time the tab is chosen and the window comes to the front
    /// on it, so a command run in a terminal meanwhile shows.
    pub(super) setup: Setup,
    /// Agenter's command last copied, so its button says so.
    pub(super) copied_command: Option<Command>,
    /// Why «Installer skillen» failed.
    pub(super) skill_message: Option<String>,

    _subscriptions: Vec<Subscription>,
}

impl SettingsView {
    pub(super) fn new(
        model: SettingsModel,
        tab: Tab,
        on_action: OnAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // The placeholders are set in the window's language as it is drawn (`word_in`).
        let input =
            |window: &mut Window, cx: &mut Context<Self>| cx.new(|cx| InputState::new(window, cx));
        let sentence = cx.new(|cx| {
            InputState::new(window, cx).default_value(model.config.vocabulary.sentence.clone())
        });
        let new_word = input(window, cx);
        let correction_from = input(window, cx);
        let correction_to = input(window, cx);
        let try_text = input(window, cx);
        let replacement = input(window, cx);

        let subscriptions = vec![
            cx.subscribe_in(&sentence, window, Self::on_sentence),
            cx.subscribe_in(&new_word, window, Self::on_new_word),
            cx.subscribe_in(&correction_to, window, Self::on_correction_to),
            cx.subscribe_in(&try_text, window, |_, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            }),
            cx.subscribe_in(&replacement, window, Self::on_replacement),
            cx.observe_window_appearance(window, |_, _, cx| cx.notify()),
            cx.observe_window_activation(window, |view: &mut Self, window, cx| {
                if window.is_window_active() && view.tab == Tab::Agents {
                    view.look_again(cx);
                }
            }),
        ];

        // The window's keys, ⌘W among them, reach the view only once something in it has the focus.
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        Self {
            model,
            tab,
            on_action,
            focus,
            styled: None,
            worded_in: None,
            scroll: ScrollHandle::new(),
            showing_binding: false,
            copied_binding: false,
            sentence,
            new_word,
            correction_from,
            correction_to,
            editing: None,
            try_text,
            vocabulary_message: None,
            pick: None,
            replacement,
            correct_next_time: true,
            add_to_vocabulary: false,
            history_message: None,
            copied: None,
            asking_to_clear: false,
            asking_to_delete: None,
            setup: Setup::find(),
            copied_command: None,
            skill_message: None,
            _subscriptions: subscriptions,
        }
    }

    pub(super) fn show(&mut self, model: SettingsModel, tab: Option<Tab>, cx: &mut Context<Self>) {
        if let Some(tab) = tab {
            self.choose(tab, cx);
        }
        self.set_model(model, cx);
    }

    fn choose(&mut self, tab: Tab, cx: &mut Context<Self>) {
        // Each tab opens at its top, not where the one before was scrolled to.
        if tab != self.tab {
            self.scroll.set_offset(point(px(0.0), px(0.0)));
        }
        self.tab = tab;
        self.asking_to_clear = false;
        self.asking_to_delete = None;
        if tab == Tab::Agents {
            self.skill_message = None;
            self.look_again(cx);
        }
        cx.notify();
    }

    /// Looks again for `skald` on the PATH and the skill's folder.
    pub(super) fn look_again(&mut self, cx: &mut Context<Self>) {
        let setup = Setup::find();
        if setup != self.setup {
            self.setup = setup;
            cx.notify();
        }
    }

    /// «Installer skillen», as `skald skill install` does it.
    pub(super) fn install_skill(&mut self, cx: &mut Context<Self>) {
        self.skill_message = agents::install_skill(&self.setup).err();
        self.look_again(cx);
        cx.notify();
    }

    pub(super) fn set_model(&mut self, model: SettingsModel, cx: &mut Context<Self>) {
        // A pick names an entry by its place; a new take moves every entry down.
        if self.model.state.history != model.state.history {
            self.pick = None;
        }
        self.model = model;
        cx.notify();
    }

    /// Sends the action to the app once this update is done. A change shows at once; the model the app
    /// hands back is the truth from then on.
    pub(super) fn send(&mut self, action: Action, cx: &mut Context<Self>) {
        if let Action::Change(change) = &action {
            change.apply(&mut self.model.config);
        }
        let on_action = self.on_action.clone();
        cx.defer(move |cx| on_action(action, cx));
        cx.notify();
    }

    pub(super) fn change(&mut self, change: Option<Change>, cx: &mut Context<Self>) {
        if let Some(change) = change {
            self.send(Action::Change(change), cx);
        }
    }

    /// A click handler that runs `act` on the view.
    pub(super) fn on_click(
        &self,
        cx: &Context<Self>,
        act: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> OnClick {
        Box::new(cx.listener(move |view, _: &ClickEvent, window, cx| act(view, window, cx)))
    }

    pub(super) fn value(input: &Entity<InputState>, cx: &App) -> String {
        input.read(cx).value().to_string()
    }

    pub(super) fn set_value(
        input: &Entity<InputState>,
        value: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let value = value.into();
        input.update(cx, |input, cx| input.set_value(value, window, cx));
    }

    pub(super) fn now_ms() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_millis().try_into().unwrap_or(i64::MAX))
    }

    fn on_sentence(
        &mut self,
        input: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
            let typed = Self::value(input, cx);
            let change = VocabularyTab::of(&self.model).set_sentence(&typed);
            self.change(change, cx);
        }
    }

    fn on_new_word(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(event, InputEvent::PressEnter { .. }) {
            self.add_word(window, cx);
        }
    }

    pub(super) fn add_word(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = Self::value(&self.new_word, cx);
        match VocabularyTab::of(&self.model).add_word(&typed) {
            Ok(change) => {
                self.vocabulary_message = None;
                Self::set_value(&self.new_word, "", window, cx);
                self.change(change, cx);
            }
            Err(message) => {
                self.vocabulary_message = Some(message);
                cx.notify();
            }
        }
    }

    fn on_correction_to(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(event, InputEvent::PressEnter { .. }) {
            self.save_correction(window, cx);
        }
    }

    pub(super) fn edit_correction(
        &mut self,
        editing: Editing,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (from, to) = match editing {
            Editing::New => (String::new(), String::new()),
            Editing::Rule(index) => VocabularyTab::of(&self.model)
                .corrections
                .get(index)
                .map(|row| (row.from.clone(), row.to.clone()))
                .unwrap_or_default(),
        };
        Self::set_value(&self.correction_from, from, window, cx);
        Self::set_value(&self.correction_to, to, window, cx);
        self.editing = Some(editing);
        self.vocabulary_message = None;
        self.correction_from
            .update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    pub(super) fn save_correction(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editing) = self.editing else {
            return;
        };
        let from = Self::value(&self.correction_from, cx);
        let to = Self::value(&self.correction_to, cx);
        let tab = VocabularyTab::of(&self.model);
        let result = match editing {
            Editing::New => tab.add_correction(&from, &to).map(Some),
            Editing::Rule(index) => tab.edit_correction(index, &from, &to),
        };
        match result {
            Ok(change) => {
                self.editing = None;
                self.vocabulary_message = None;
                Self::set_value(&self.correction_from, "", window, cx);
                Self::set_value(&self.correction_to, "", window, cx);
                self.change(change, cx);
            }
            Err(message) => {
                self.vocabulary_message = Some(message);
            }
        }
        cx.notify();
    }

    fn on_replacement(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { .. } => self.fix(cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        }
    }

    pub(super) fn pick_word(
        &mut self,
        entry: usize,
        piece: usize,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tab = HistoryTab::of(&self.model, Self::now_ms());
        let extend = if extend { self.pick } else { None };
        let Some(pick) = tab.pick(entry, piece, extend) else {
            return;
        };
        let picked = tab.picked(pick).unwrap_or_default();
        self.pick = Some(pick);
        self.history_message = None;
        Self::set_value(&self.replacement, picked, window, cx);
        self.replacement.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        cx.notify();
    }

    pub(super) fn fix(&mut self, cx: &mut Context<Self>) {
        let Some(pick) = self.pick else {
            return;
        };
        let replacement = Self::value(&self.replacement, cx);
        let tab = HistoryTab::of(&self.model, Self::now_ms());
        match tab.fix(
            pick,
            &replacement,
            self.correct_next_time,
            self.add_to_vocabulary,
        ) {
            Ok(actions) => {
                self.pick = None;
                self.history_message = None;
                for action in actions {
                    self.send(action, cx);
                }
            }
            Err(message) => self.history_message = Some(message),
        }
        cx.notify();
    }

    /// Gives every field the window's colours, once each time they change: with the system's appearance,
    /// or with Omarchy's theme.
    fn style_inputs(&mut self, palette: &Palette, cx: &mut Context<Self>) {
        if self.styled == Some(*palette) {
            return;
        }
        self.styled = Some(*palette);
        let style = skald_ui::input_style(palette);
        for input in [
            &self.sentence,
            &self.new_word,
            &self.correction_from,
            &self.correction_to,
            &self.try_text,
            &self.replacement,
        ] {
            input.update(cx, |input, _| input.set_editor_style(style.clone()));
        }
    }

    /// Words the window keeps outside the tab it draws, in the configuration's language, once each time
    /// it changes: the title and the fields' placeholders. A message written in the other language, as a
    /// refused word, is cleared.
    fn word_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let say = self.model.config.language;
        if self.worded_in == Some(say) {
            return;
        }
        if self.worded_in.is_some() {
            self.vocabulary_message = None;
            self.history_message = None;
            self.skill_message = None;
        }
        self.worded_in = Some(say);
        window.set_window_title(super::window_title(say));
        for (input, placeholder) in [
            (&self.sentence, placeholders::sentence(say)),
            (&self.new_word, placeholders::new_word(say)),
            (&self.correction_from, placeholders::correction_from(say)),
            (&self.correction_to, placeholders::correction_to(say)),
            (&self.try_text, placeholders::try_text(say)),
            (&self.replacement, placeholders::replacement(say)),
        ] {
            input.update(cx, |input, cx| {
                input.set_placeholder(placeholder, window, cx)
            });
        }
    }

    /// The band along the top: the wordmark, and the five tabs with their runes.
    fn tab_bar(&self, palette: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *palette;
        look::band(&p).child(
            div()
                .flex()
                .gap(px(2.0))
                .children(Tab::ALL.into_iter().map(|tab| {
                    let selected = tab == self.tab;
                    let on_click = self.on_click(cx, move |view, _, cx| view.choose(tab, cx));
                    let say = self.model.config.language;
                    // Om carries a gold dot after its name while a newer release is known (D-98).
                    let marked = tab == Tab::About && AboutTab::is_marked(&self.model);
                    look::tab(
                        ("tab", tab as usize),
                        look::tab_marker(tab.rune(), selected, &p),
                        tab.label(say),
                        selected,
                        &p,
                    )
                    .when(marked, |tab| {
                        tab.accessibility_label(about::marked_tab_label(say))
                            .child(super::about::new_version_dot(&p))
                    })
                    .on_click(move |event, window, cx| on_click(event, window, cx))
                })),
        )
    }
}

impl Focusable for SettingsView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::for_window(window, cx);
        self.style_inputs(&palette, cx);
        self.word_in(window, cx);
        let content: AnyElement = match self.tab {
            Tab::General => self.render_general(&palette, window, cx),
            Tab::SpeechModel => self.render_speech_model(&palette, window, cx),
            Tab::Agents => self.render_agents(&palette, cx),
            Tab::History => self.render_history(&palette, window, cx),
            Tab::About => self.render_about(&palette, cx),
        };
        let broken = self
            .model
            .broken_config
            .as_ref()
            .map(|broken| broken.notice(self.model.config.language));
        look::window(&palette)
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            .child(self.tab_bar(&palette, cx))
            .when_some(broken, |window, notice| {
                window.child(
                    div()
                        .px(px(look::GUTTER))
                        .pt(px(10.0))
                        .child(look::warning(notice, &palette)),
                )
            })
            .child(
                // A tab taller than the window scrolls, with a scroll bar at its right edge that shows
                // only then; a tab that fits shows none and looks as it did (D-94). The bar lies over the
                // scroll area rather than in it, where it would lengthen what scrolls.
                div()
                    .relative()
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .child(
                        div()
                            .id("tab-content")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(
                                div()
                                    .px(px(look::GUTTER))
                                    .pt(px(14.0))
                                    .pb(px(look::GUTTER))
                                    .child(content),
                            ),
                    )
                    .child(
                        div().absolute().inset_0().child(
                            Scrollbar::vertical(&self.scroll)
                                .mode(ScrollbarMode::Always)
                                .viewport_from_layout()
                                .styles(|styles| {
                                    styles
                                        .thumb(|thumb| thumb.bg(palette.edge).radius(px(3.0)))
                                        .thumb_hover(|thumb| {
                                            thumb.bg(palette.quiet).radius(px(4.0))
                                        })
                                        .thumb_active(|thumb| {
                                            thumb.bg(palette.quiet).radius(px(4.0))
                                        })
                                }),
                        ),
                    ),
            )
    }
}

/// What the empty fields say.
mod placeholders {
    use skald_core::config::Language;

    /// A sentence with words in it inflected, as Kenningar's sentence should be.
    pub(super) fn sentence(say: Language) -> &'static str {
        say.pick(
            "Ingrid hentet ungene på Lade før kampen til Rosenborg.",
            "Ingrid henta ungane på Lade før kampen til Rosenborg.",
        )
    }

    pub(super) fn new_word(say: Language) -> &'static str {
        say.pick("Et ord eller navn", "Eit ord eller namn")
    }

    pub(super) fn correction_from(say: Language) -> &'static str {
        say.pick("Slik modellen skriver det", "Slik modellen skriv det")
    }

    pub(super) fn correction_to(say: Language) -> &'static str {
        say.pick("Slik det skal stå", "Slik det skal stå")
    }

    pub(super) fn try_text(say: Language) -> &'static str {
        say.pick(
            "Skriv eller lim inn en tekst",
            "Skriv eller lim inn ein tekst",
        )
    }

    pub(super) fn replacement(say: Language) -> &'static str {
        say.pick("Riktig ord", "Riktig ord")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn every_placeholder_has_its_nynorsk_form() {
            let all = |say| {
                [
                    sentence(say),
                    new_word(say),
                    correction_from(say),
                    correction_to(say),
                    try_text(say),
                    replacement(say),
                ]
            };
            for text in all(Language::Nynorsk) {
                skald_core::nynorsk_check::assert_nynorsk(text);
            }
            assert_eq!(new_word(Language::Nynorsk), "Eit ord eller namn");
            assert_ne!(all(Language::Bokmal), all(Language::Nynorsk));
        }
    }
}
