//! The window on GPUI: one view that draws the tab chosen from the model it was last given.

mod about;
mod agents;
mod controls;
mod general;
mod history;
mod speech_model;
mod view;
mod vocabulary;

use std::rc::Rc;

use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Global, KeyBinding, TitlebarOptions, WeakEntity,
    WindowBounds, WindowOptions, px, size,
};

use crate::action::Action;
use crate::model::SettingsModel;
use skald_core::config::Language;
use skald_ui::TabRune;
use view::SettingsView;

gpui_kit::actions!(skald_settings, [CloseWindow]);

type OnAction = Rc<dyn Fn(Action, &mut App)>;

/// The five tabs, in the order they stand (D-91).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    General,
    /// Talemodell: the model chosen, then Kenningar and the corrections that fit it to the user (D-91).
    SpeechModel,
    /// What `skald`, the skill and the MCP server let the user and an agent do, and how to set them up
    /// (D-70).
    Agents,
    History,
    About,
}

impl Tab {
    pub const ALL: [Tab; 5] = [
        Tab::General,
        Tab::SpeechModel,
        Tab::Agents,
        Tab::History,
        Tab::About,
    ];

    /// The tab's name in `say` (D-66).
    pub fn label(self, say: Language) -> &'static str {
        match self {
            Tab::General => say.pick("Generelt", "Generelt"),
            Tab::SpeechModel => say.pick("Talemodell", "Talemodell"),
            Tab::Agents => say.pick("Agenter", "Agentar"),
            Tab::History => say.pick("Historikk", "Historikk"),
            Tab::About => say.pick("Om", "Om"),
        }
    }

    /// The rune that marks the tab (docs/design.md, Settings).
    pub fn rune(self) -> TabRune {
        match self {
            Tab::General => TabRune::Kaun,
            Tab::SpeechModel => TabRune::Sol,
            Tab::Agents => TabRune::Ar,
            Tab::History => TabRune::Hagall,
            Tab::About => TabRune::Ansuz,
        }
    }
}

/// The window's title in `say`.
fn window_title(say: Language) -> &'static str {
    say.pick("Innstillinger", "Innstillingar")
}

/// The settings window, opened on demand and closed by the user. The app keeps one, shows it from the
/// menu's «Innstillinger …», hands it the model whenever the model changes, and receives
/// an [`Action`] for each change the user makes.
pub struct SettingsWindow {
    on_action: OnAction,
    open: Option<(AnyWindowHandle, WeakEntity<SettingsView>)>,
}

struct KeysBound;

impl Global for KeysBound {}

/// The window as it opens: Generelt shows whole, in two columns with its theme tiles under them, with
/// five microphones listed and the sounds on, which needs 789 pt (D-77). With the title bar that is
/// 824 pt, inside what a 13-inch MacBook Air leaves under the menu bar and the Dock.
const WINDOW_SIZE: (f32, f32) = (720.0, 792.0);
/// Narrower than this, the band's wordmark and tabs would not fit; shorter, Generelt would not. A screen
/// shorter than that lowers it to what the window opens at there, so the window still fits.
const MIN_SIZE: (f32, f32) = (680.0, WINDOW_SIZE.1);

impl SettingsWindow {
    /// `on_action` runs once the window's own update is done, so it may hand the window a new model
    /// at once. Sets up gpui-kit's controls and their keys the first time.
    pub fn new(on_action: impl Fn(Action, &mut App) + 'static, cx: &mut App) -> Self {
        skald_ui::init(cx);
        if !cx.has_global::<KeysBound>() {
            cx.bind_keys([KeyBinding::new(
                "cmd-w",
                CloseWindow,
                Some(view::KEY_CONTEXT),
            )]);
            cx.set_global(KeysBound);
        }
        Self {
            on_action: Rc::new(on_action),
            open: None,
        }
    }

    /// Opens the window on `tab`, or brings it to the front, on `tab` when one is given.
    pub fn show(&mut self, model: &SettingsModel, tab: Option<Tab>, cx: &mut App) {
        if let Some((handle, view)) = &self.open {
            let raised = handle
                .update(cx, |_, window, cx| skald_ui::bring_to_front(window, cx))
                .is_ok();
            if raised && let Some(view) = view.upgrade() {
                view.update(cx, |view, cx| view.show(model.clone(), tab, cx));
                return;
            }
        }
        // Centred on the screen and no larger than what it leaves visible.
        let bounds = Bounds::centered(None, size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)), cx);
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some(window_title(model.config.language).into()),
                ..TitlebarOptions::default()
            }),
            // The name a Wayland compositor knows Skald's windows by, as in a Hyprland window rule.
            app_id: Some(skald_ui::APP_ID.into()),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(
                px(MIN_SIZE.0).min(bounds.size.width),
                px(MIN_SIZE.1).min(bounds.size.height),
            )),
            ..WindowOptions::default()
        };
        let on_action = self.on_action.clone();
        let model = model.clone();
        let opened = gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| SettingsView::new(model, tab.unwrap_or_default(), on_action, window, cx))
        });
        match opened {
            Ok((handle, view)) => {
                // Skald runs without a Dock icon, so its window comes forward only when asked.
                let _ = handle.update(cx, |_, window, cx| skald_ui::bring_to_front(window, cx));
                self.open = Some((handle, view.downgrade()));
            }
            Err(error) => eprintln!("skald-settings: the window did not open: {error}"),
        }
    }

    /// Shows `model` if the window is open; a closed window is drawn from the model given to
    /// [`show`](Self::show).
    pub fn update(&mut self, model: &SettingsModel, cx: &mut App) {
        if let Some((_, view)) = &self.open
            && let Some(view) = view.upgrade()
        {
            view.update(cx, |view, cx| view.set_model(model.clone(), cx));
        }
    }

    /// Whether the window is open, which keeps Skald from restarting by itself into an update (D-99).
    pub fn is_open(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|(_, view)| view.upgrade().is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tabs_and_the_title_follow_the_language() {
        let names = |say| Tab::ALL.map(|tab| tab.label(say));
        assert_eq!(
            names(Language::Bokmal),
            ["Generelt", "Talemodell", "Agenter", "Historikk", "Om"]
        );
        assert_eq!(
            names(Language::Nynorsk),
            ["Generelt", "Talemodell", "Agentar", "Historikk", "Om"]
        );
        assert_eq!(window_title(Language::Bokmal), "Innstillinger");
        assert_eq!(window_title(Language::Nynorsk), "Innstillingar");
    }
}
