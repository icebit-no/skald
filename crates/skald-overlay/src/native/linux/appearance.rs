//! The desktop's wish for reduced motion, from the Settings portal, which GNOME, KDE Plasma and the other
//! portals' desktops answer for. A thread of its own reads it once and then follows its changes, so the
//! overlay reads the last answer without waiting; only the first read waits a moment for the portal's
//! first answer. A desktop without the portal, or without the setting, leaves full motion.

use std::sync::mpsc;
use std::sync::{Mutex, Once, PoisonError};
use std::thread;
use std::time::Duration;

use ashpd::desktop::settings::{ReducedMotion, Settings};
use futures_lite::StreamExt;

/// The longest the first read waits for the portal's first answer.
const FIRST_ANSWER_WITHIN: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Appearance {
    pub(crate) reduced_motion: bool,
}

static LAST: Mutex<Appearance> = Mutex::new(Appearance {
    reduced_motion: false,
});

static WATCHING: Once = Once::new();

/// The appearance as the portal last told it.
pub(crate) fn current() -> Appearance {
    WATCHING.call_once(|| {
        let (answered, first_answer) = mpsc::channel();
        let started = thread::Builder::new()
            .name("skald-appearance".into())
            .spawn(move || {
                // A desktop without the portal has nothing to tell.
                let _ = futures_lite::future::block_on(watch(answered));
            });
        if started.is_ok() {
            let _ = first_answer.recv_timeout(FIRST_ANSWER_WITHIN);
        }
    });
    *LAST.lock().unwrap_or_else(PoisonError::into_inner)
}

fn update(change: impl FnOnce(&mut Appearance)) {
    change(&mut LAST.lock().unwrap_or_else(PoisonError::into_inner));
}

async fn watch(answered: mpsc::Sender<()>) -> ashpd::Result<()> {
    let settings = Settings::new().await?;
    // Listened for before the first read, so a change in between is not lost.
    let mut motions = settings.receive_reduced_motion_changed().await?;
    if let Ok(motion) = settings.reduced_motion().await {
        update(|appearance| appearance.reduced_motion = reduced(motion));
    }
    let _ = answered.send(());
    while let Some(motion) = motions.next().await {
        update(|appearance| appearance.reduced_motion = reduced(motion));
    }
    Ok(())
}

fn reduced(motion: ReducedMotion) -> bool {
    motion == ReducedMotion::ReducedMotion
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_wish_for_reduced_motion_reduces_it() {
        assert!(reduced(ReducedMotion::ReducedMotion));
        assert!(!reduced(ReducedMotion::NoPreference));
    }
}
