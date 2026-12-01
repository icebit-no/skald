//! The desktop's theme, where the windows take its colours: Omarchy's current theme, on Linux (D-86). It
//! is read as the first window is set up and looked at again each second, and a change redraws every
//! window. Elsewhere, and on Linux without Omarchy or without a palette Skald can read, there is none: the
//! windows keep Skald's own colours and follow the system's light or dark mode. The overlay's System
//! theme follows the same theme through [`omarchy_theme`] and [`observe_omarchy_theme`] (D-87), so one
//! watch serves both.

use std::time::Duration;

use gpui_kit::{App, Global, Subscription, Window};
use skald_core::omarchy::{self, Theme};
use skald_core::paths::Env;

use crate::Palette;

/// How often Omarchy's theme is looked at: as often as the loop looks at Skald's configuration.
const LOOK_EVERY: Duration = Duration::from_secs(1);

/// Omarchy's current theme and the windows' colours in it, while there is one.
#[derive(Default)]
struct DesktopTheme {
    theme: Option<Theme>,
    palette: Option<Palette>,
}

impl Global for DesktopTheme {}

/// Reads Omarchy's theme and keeps looking at it while the app runs, on Linux; elsewhere does nothing.
pub(crate) fn watch(cx: &mut App) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let Some(dir) = omarchy::current_dir(&Env::from_process()) else {
        return;
    };
    let mut watch = omarchy::Watch::new(dir);
    set(watch.theme().copied(), cx);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(LOOK_EVERY).await;
            if let Some(theme) = watch.changed() {
                cx.update(|cx| set(theme, cx));
            }
        }
    })
    .detach();
}

fn set(theme: Option<Theme>, cx: &mut App) {
    cx.set_global(DesktopTheme {
        theme,
        palette: theme.as_ref().map(Palette::omarchy),
    });
    cx.refresh_windows();
}

/// Omarchy's current theme, while Skald takes its colours; `None` off Omarchy and without a palette.
pub fn omarchy_theme(cx: &App) -> Option<Theme> {
    cx.try_global::<DesktopTheme>()?.theme
}

/// Calls `changed` with the theme each time Omarchy's theme changes, for as long as the subscription is
/// kept.
pub fn observe_omarchy_theme(
    cx: &mut App,
    mut changed: impl FnMut(Option<Theme>, &mut App) + 'static,
) -> Subscription {
    cx.observe_global::<DesktopTheme>(move |cx| changed(omarchy_theme(cx), cx))
}

impl Palette {
    /// The colours a window is drawn in now: the desktop theme's where there is one, else Skald's own in
    /// the window's light or dark mode.
    pub fn for_window(window: &Window, cx: &App) -> Self {
        cx.try_global::<DesktopTheme>()
            .and_then(|desktop| desktop.palette)
            .unwrap_or_else(|| Self::of(window.appearance()))
    }
}
