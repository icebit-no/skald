//! Listens for the hold key and the hands-free chord on a thread of its own and reports what each means
//! for the take. The chord is kept from the app in front, so it reaches Skald alone.
//!
//! A press from outside the keyboard ([`remote`]) goes to the same hold machine, from the thread that
//! makes it: the listener's thread waits on the keyboard, which nothing else can wake, so a press handed
//! to it could wait half a second.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use handy_keys::{KeyEvent, KeyboardListener, Modifiers};

use crate::hold::{HoldEvent, HoldMachine, Remote, Taking};
use crate::hotkey::{Capture, Captured, HANDS_FREE, HoldKey, KeyChange, classify};
use crate::listening::{ListenerEvent, PressRefused, RemoteAnswer, Seen, Unavailable};
#[cfg(target_os = "macos")]
use crate::macos::access::{AccessWatch, accessibility_granted, seen_taps};
#[cfg(target_os = "macos")]
use crate::macos::keyboard::sample;
#[cfg(windows)]
use crate::windows::access::{AccessWatch, accessibility_granted, seen_taps};
#[cfg(windows)]
use crate::windows::keyboard::sample;

/// How often the thread wakes when no key arrives: the longest a revoked permission keeps the event tap in
/// place, and the longest the thread outlives its listener.
const WAKE_EVERY: Duration = Duration::from_millis(500);

/// A permission change is checked again this much later, in case the window server had not taken it in at
/// the first check.
const RECHECK_AFTER: Duration = Duration::from_millis(500);

/// How often starting is tried again while the listener cannot run.
const RETRY_EVERY: Duration = Duration::from_secs(5);

/// How long after it starts listening the listener reports the system's record of its taps, so the
/// record shows whether the tap stayed enabled and how long events waited on it.
const TAPS_AFTER: Duration = Duration::from_secs(2);

/// The running listener's hold, which [`remote`] reaches. One Skald takes dictation at a time, so there is
/// at most one listener to reach.
static LISTENING: Mutex<Option<Listening>> = Mutex::new(None);

static NEXT_LISTENER: AtomicU64 = AtomicU64::new(1);

struct Listening {
    listener: u64,
    hold: Hold,
}

/// The hold machine and where its events go, shared by the listener's thread and [`remote`]. An event is
/// sent while the machine is locked, so the events arrive in the order the machine made them.
#[derive(Debug, Clone)]
struct Hold {
    machine: Arc<Mutex<HoldMachine>>,
    events: Sender<ListenerEvent>,
}

impl Hold {
    fn new(events: Sender<ListenerEvent>) -> Self {
        Self {
            machine: Arc::new(Mutex::new(HoldMachine::new())),
            events,
        }
    }

    /// Applies `change` to the machine and reports the event it makes.
    fn change(
        &self,
        change: impl FnOnce(&mut HoldMachine) -> Option<HoldEvent>,
    ) -> Option<HoldEvent> {
        self.change_tagged(None, change)
    }

    fn change_tagged(
        &self,
        tag: Option<u64>,
        change: impl FnOnce(&mut HoldMachine) -> Option<HoldEvent>,
    ) -> Option<HoldEvent> {
        let mut machine = self.machine.lock().unwrap_or_else(PoisonError::into_inner);
        let event = change(&mut machine);
        if let Some(event) = event {
            // A send fails only once the listener is dropped, and then no one listens for the take.
            let _ = self.events.send(match tag {
                Some(tag) => ListenerEvent::Remote { event, tag },
                None => ListenerEvent::Hold(event),
            });
        }
        event
    }

    fn next_tick(&self) -> Option<Instant> {
        self.machine
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .next_tick()
    }

    fn remote(&self, now: Instant, remote: Remote, tag: Option<u64>) -> RemoteAnswer {
        let mut taking = Taking::Idle;
        let event = self.change_tagged(tag, |machine| {
            let event = machine.remote(now, remote);
            taking = machine.taking();
            event
        });
        RemoteAnswer {
            changed: event.is_some(),
            taking,
        }
    }
}

/// A press from outside the keyboard, carried out at once by the running listener's hold machine. The
/// event it makes comes as [`ListenerEvent::Remote`] with `tag` when one is given.
pub fn remote(remote: Remote, tag: Option<u64>) -> Result<RemoteAnswer, PressRefused> {
    let hold = listening()
        .as_ref()
        .map(|running| running.hold.clone())
        .ok_or(PressRefused::NotListening)?;
    Ok(hold.remote(Instant::now(), remote, tag))
}

fn register(hold: Hold) -> u64 {
    let listener = NEXT_LISTENER.fetch_add(1, Ordering::Relaxed);
    *listening() = Some(Listening { listener, hold });
    listener
}

/// Leaves a listener started in this one's place alone.
fn unregister(listener: u64) {
    let mut listening = listening();
    if listening
        .as_ref()
        .is_some_and(|running| running.listener == listener)
    {
        *listening = None;
    }
}

fn listening() -> MutexGuard<'static, Option<Listening>> {
    LISTENING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the app tells the listener's thread.
#[derive(Debug)]
enum Command {
    HandsFreeEnded,
    /// Report the next key pressed to choose the hold key, and start no take with it; `false` gives up.
    Capture(bool),
}

/// Listens for the hold key and the hands-free chord until dropped.
#[derive(Debug)]
pub struct HoldListener {
    events: Receiver<ListenerEvent>,
    /// Dropping it tells the thread to stop.
    commands: Sender<Command>,
    id: u64,
}

impl HoldListener {
    pub fn start(hold_key: HoldKey) -> std::io::Result<Self> {
        let (events_tx, events) = mpsc::channel();
        let (commands, commands_rx) = mpsc::channel();
        let hold = Hold::new(events_tx.clone());
        let driven = hold.clone();
        thread::Builder::new()
            .name("skald-hold-key".into())
            .spawn(move || Driver::new(hold_key, driven, events_tx, commands_rx).run())?;
        Ok(Self {
            events,
            commands,
            id: register(hold),
        })
    }

    pub fn events(&self) -> &Receiver<ListenerEvent> {
        &self.events
    }

    /// The hands-free take ended without the chord: at the cap, when its microphone went away, or because
    /// it could not start. The next press of the chord then starts a new one.
    pub fn hands_free_ended(&self) {
        // Fails only once the thread has stopped, and then there is no take to end.
        let _ = self.commands.send(Command::HandsFreeEnded);
    }

    /// Reports the next key the user presses that can be the hold key, as [`ListenerEvent::Captured`], and
    /// starts no take meanwhile; `false` stops looking.
    pub fn capture(&self, on: bool) {
        // Fails only once the thread has stopped, and then nothing is captured.
        let _ = self.commands.send(Command::Capture(on));
    }
}

impl Drop for HoldListener {
    fn drop(&mut self) {
        unregister(self.id);
    }
}

struct Driver {
    hold_key: HoldKey,
    events: Sender<ListenerEvent>,
    commands: Receiver<Command>,
    hold: Hold,
    keyboard: Option<KeyboardListener>,
    access: AccessWatch,
    /// Pending permission checks, earliest first.
    access_checks: Vec<Instant>,
    retry_at: Instant,
    /// The unavailability last reported, so each is reported once.
    reported: Option<Unavailable>,
    /// A key event has arrived since the listener started listening.
    heard_a_key: bool,
    /// The modifiers by side as the latest key event had them.
    held: Modifiers,
    /// The function key the hold key is, down by its latest event.
    key_down: bool,
    /// Looking for the key the user presses to choose the hold key.
    capture: Option<Capture>,
    taps_due: Option<Instant>,
}

impl Driver {
    fn new(
        hold_key: HoldKey,
        hold: Hold,
        events: Sender<ListenerEvent>,
        commands: Receiver<Command>,
    ) -> Self {
        Self {
            hold_key,
            events,
            commands,
            hold,
            keyboard: None,
            access: AccessWatch::new(),
            access_checks: Vec::new(),
            retry_at: Instant::now(),
            reported: None,
            heard_a_key: false,
            held: Modifiers::empty(),
            key_down: false,
            capture: None,
            taps_due: None,
        }
    }

    fn run(mut self) {
        loop {
            if !self.take_commands() {
                return;
            }
            let now = Instant::now();
            if self.access.changed() {
                self.access_checks = vec![now, now + RECHECK_AFTER];
            }
            let check_due = self.take_due_checks(now);
            if self.keyboard.is_some() {
                if check_due && !accessibility_granted() {
                    self.lose(Unavailable::NoAccessibility);
                }
            } else if check_due || now >= self.retry_at {
                self.try_start();
            }
            if self.taps_due.is_some_and(|due| due <= now) {
                self.taps_due = None;
                if let Some(seen) = seen_taps() {
                    self.send(ListenerEvent::Seen(seen));
                }
            }

            let timeout = self.next_wake(now).saturating_duration_since(now);
            match self
                .keyboard
                .as_ref()
                .map(|keyboard| keyboard.recv_timeout(timeout))
            {
                Some(Ok(event)) => {
                    // A take the app ended is known before a press that may start the next one.
                    if !self.take_commands() {
                        return;
                    }
                    self.on_key_event(&event);
                }
                Some(Err(handy_keys::Error::Timeout)) => {}
                Some(Err(error)) => {
                    let reason = if accessibility_granted() {
                        Unavailable::ListenerFailed(error.to_string())
                    } else {
                        Unavailable::NoAccessibility
                    };
                    self.lose(reason);
                }
                None => match self.commands.recv_timeout(timeout) {
                    Ok(command) => self.on_command(command),
                    Err(RecvTimeoutError::Disconnected) => return,
                    Err(RecvTimeoutError::Timeout) => {}
                },
            }
            self.tick_if_due();
        }
    }

    /// Carries out what the app has said; false once the listener is dropped.
    fn take_commands(&mut self) -> bool {
        loop {
            match self.commands.try_recv() {
                Ok(command) => self.on_command(command),
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => return false,
            }
        }
    }

    fn on_command(&mut self, command: Command) {
        match command {
            Command::HandsFreeEnded => {
                self.hold.change(|machine| {
                    machine.hands_free_ended();
                    None
                });
            }
            Command::Capture(on) => self.capture = on.then(Capture::default),
        }
    }

    fn take_due_checks(&mut self, now: Instant) -> bool {
        let due = self.access_checks.iter().filter(|at| **at <= now).count();
        self.access_checks.drain(..due);
        due > 0
    }

    fn next_wake(&self, now: Instant) -> Instant {
        let mut wake = now + WAKE_EVERY;
        if let Some(tick) = self.hold.next_tick() {
            wake = wake.min(tick);
        }
        if let Some(check) = self.access_checks.first() {
            wake = wake.min(*check);
        }
        if let Some(taps) = self.taps_due {
            wake = wake.min(taps);
        }
        if self.keyboard.is_none() {
            wake = wake.min(self.retry_at);
        }
        wake
    }

    fn try_start(&mut self) {
        self.retry_at = Instant::now() + RETRY_EVERY;
        if !accessibility_granted() {
            self.report(Unavailable::NoAccessibility);
            return;
        }
        let kept: HashSet<_> = HANDS_FREE
            .iter()
            .map(|chord| chord.hotkey())
            .chain(self.hold_key.kept_from_apps())
            .collect();
        match KeyboardListener::new_with_blocking(Arc::new(Mutex::new(kept))) {
            Ok(keyboard) => {
                self.keyboard = Some(keyboard);
                self.reported = None;
                self.heard_a_key = false;
                // A new tap knows no key held yet, as handy-keys' new listener does not.
                self.held = Modifiers::empty();
                self.key_down = false;
                self.taps_due = Some(Instant::now() + TAPS_AFTER);
                self.send(ListenerEvent::Ready);
            }
            Err(handy_keys::Error::AccessibilityNotGranted) => {
                self.report(Unavailable::NoAccessibility);
            }
            Err(error) => self.report(Unavailable::ListenerFailed(error.to_string())),
        }
    }

    /// Takes the event tap down, which puts it out of the input path, and cancels a running take.
    fn lose(&mut self, reason: Unavailable) {
        self.keyboard = None;
        self.retry_at = Instant::now() + RETRY_EVERY;
        self.hold.change(HoldMachine::reset);
        self.report(reason);
    }

    fn report(&mut self, reason: Unavailable) {
        if self.reported.as_ref() != Some(&reason) {
            self.reported = Some(reason.clone());
            self.send(ListenerEvent::Unavailable(reason));
        }
    }

    fn on_key_event(&mut self, event: &KeyEvent) {
        let now = Instant::now();
        self.held = event.modifiers;
        if !std::mem::replace(&mut self.heard_a_key, true) {
            self.send(ListenerEvent::Seen(Seen::FirstKey {
                key: key_name(event),
                down: event.is_key_down,
            }));
        }
        if let Some(capture) = &mut self.capture {
            if let Some(captured) = capture.on_key_event(event) {
                self.capture = None;
                self.send(ListenerEvent::Captured(match captured {
                    Captured::Key(key) => Some(key),
                    Captured::GaveUp => None,
                }));
            }
            return;
        }
        match classify(event, self.hold_key, HANDS_FREE) {
            KeyChange::HoldKey => {
                if self.hold_key.key().is_some() {
                    self.key_down = event.is_key_down;
                }
                let sample = sample(self.hold_key, self.held, self.key_down);
                self.send(ListenerEvent::Seen(Seen::HoldKey {
                    down: event.is_key_down,
                    sample,
                }));
                self.hold
                    .change(|machine| machine.hold_key_changed(now, sample));
            }
            KeyChange::HandsFreePressed => {
                self.hold.change(|machine| machine.hands_free_pressed(now));
            }
            KeyChange::HandsFreeReleased => {
                self.hold.change(|machine| {
                    machine.hands_free_released();
                    None
                });
            }
            KeyChange::OtherKeyPressed => {
                self.hold.change(|machine| machine.other_key_pressed(now));
            }
            KeyChange::Ignored => {}
        }
    }

    fn tick_if_due(&mut self) {
        let now = Instant::now();
        let sample = sample(self.hold_key, self.held, self.key_down);
        self.hold.change(|machine| {
            if machine.next_tick().is_some_and(|due| due <= now) {
                machine.tick(now, sample)
            } else {
                None
            }
        });
    }

    /// A send fails only once the listener is dropped, which the command channel reports too.
    fn send(&self, event: ListenerEvent) {
        let _ = self.events.send(event);
    }
}

/// The key or modifier an event is about, as handy-keys names it; a modifier's name says its side.
fn key_name(event: &KeyEvent) -> String {
    match (event.changed_modifier, event.key) {
        (Some(modifier), _) => format!("{modifier:?}"),
        (None, Some(key)) => key.to_string(),
        (None, None) => "?".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // One test, since every listener in the process shares the one [`remote`] reaches. It registers holds
    // without starting a listener's thread, which would put an event tap on the keyboard.
    #[test]
    fn a_remote_press_reaches_the_running_listener_s_hold_at_once() {
        assert_eq!(remote(Remote::Start, None), Err(PressRefused::NotListening));

        let (events_tx, events) = mpsc::channel();
        let first = register(Hold::new(events_tx));
        assert_eq!(
            remote(Remote::Start, None),
            Ok(RemoteAnswer {
                changed: true,
                taking: Taking::HandsFree
            })
        );
        assert!(matches!(
            events.try_recv(),
            Ok(ListenerEvent::Hold(HoldEvent::HandsFreeStarted { .. }))
        ));
        assert_eq!(
            remote(Remote::Start, Some(7)),
            Ok(RemoteAnswer {
                changed: false,
                taking: Taking::HandsFree
            })
        );
        assert_eq!(events.try_recv(), Err(TryRecvError::Empty));
        assert_eq!(
            remote(Remote::Stop, Some(8)),
            Ok(RemoteAnswer {
                changed: true,
                taking: Taking::Idle
            })
        );
        assert_eq!(
            events.try_recv(),
            Ok(ListenerEvent::Remote {
                event: HoldEvent::HandsFreeStopped,
                tag: 8
            })
        );

        // A listener started in its place takes the presses; the old one going leaves the new one.
        let (events_tx, replacement_events) = mpsc::channel();
        let replacement = register(Hold::new(events_tx));
        unregister(first);
        remote(Remote::Toggle, None).unwrap();
        assert!(matches!(
            replacement_events.try_recv(),
            Ok(ListenerEvent::Hold(HoldEvent::HandsFreeStarted { .. }))
        ));
        assert_eq!(events.try_recv(), Err(TryRecvError::Disconnected));

        unregister(replacement);
        assert_eq!(remote(Remote::Stop, None), Err(PressRefused::NotListening));
    }
}
