//! How long the seat has had no keyboard or mouse input on Wayland, through ext-idle-notify (D-99). The
//! compositor only tells when the seat has had no input for a set while, and when input comes again. So Skald
//! asks to hear after a short while, and counts on from there. Once the seat is idle the answer is exact;
//! before that it is zero, which never counts as away.

use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use wayland_client::protocol::wl_registry::{self, WlRegistry};
use wayland_client::protocol::wl_seat::{self, WlSeat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::ext::idle_notify::v1::client::ext_idle_notification_v1::{
    self, ExtIdleNotificationV1,
};
use wayland_protocols::ext::idle_notify::v1::client::ext_idle_notifier_v1::{
    self, ExtIdleNotifierV1,
};

/// How long the seat has had no input when the compositor says it is idle.
const IDLE_AFTER: Duration = Duration::from_secs(30);

/// What the compositor has said, shared with the thread that listens to it.
#[derive(Debug, Default)]
struct Seen {
    /// The last input, while the seat is idle.
    last_input: Option<Instant>,
    /// The connection ended, so nothing more will be heard.
    lost: bool,
}

/// Connected on the first question, once for the process; `None` where Skald runs on no Wayland or the
/// compositor offers no ext-idle-notify.
static WATCHING: OnceLock<Option<Arc<Mutex<Seen>>>> = OnceLock::new();

pub(crate) fn since_input() -> Option<Duration> {
    let seen = WATCHING.get_or_init(watch).as_ref()?.lock().ok()?;
    if seen.lost {
        return None;
    }
    Some(
        seen.last_input
            .map_or(Duration::ZERO, |last| last.elapsed()),
    )
}

fn watch() -> Option<Arc<Mutex<Seen>>> {
    let connection = Connection::connect_to_env().ok()?;
    let mut queue = connection.new_event_queue();
    let handle = queue.handle();
    connection.display().get_registry(&handle, ());
    let mut state = State::default();
    queue.roundtrip(&mut state).ok()?;
    let notifier = state.notifier.clone()?;
    let seat = state.seat.clone()?;
    let after = u32::try_from(IDLE_AFTER.as_millis()).unwrap_or(u32::MAX);
    // The second version counts input alone, so a video that keeps the screen on does not hide that no one
    // is there.
    let notification = if notifier.version() >= 2 {
        notifier.get_input_idle_notification(after, &seat, &handle, ())
    } else {
        notifier.get_idle_notification(after, &seat, &handle, ())
    };
    let seen = Arc::clone(&state.seen);
    thread::Builder::new()
        .name("skald-idle".into())
        .spawn(move || {
            let _held = (notification, notifier, seat);
            while queue.blocking_dispatch(&mut state).is_ok() {}
            if let Ok(mut seen) = state.seen.lock() {
                seen.lost = true;
            }
        })
        .ok()?;
    Some(seen)
}

#[derive(Default)]
struct State {
    seat: Option<WlSeat>,
    notifier: Option<ExtIdleNotifierV1>,
    seen: Arc<Mutex<Seen>>,
}

impl Dispatch<WlRegistry, ()> for State {
    fn event(
        state: &mut Self,
        registry: &WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            if interface == WlSeat::interface().name && state.seat.is_none() {
                state.seat = Some(registry.bind(name, 1, handle, ()));
            } else if interface == ExtIdleNotifierV1::interface().name {
                state.notifier = Some(registry.bind(name, version.min(2), handle, ()));
            }
        }
    }
}

impl Dispatch<WlSeat, ()> for State {
    fn event(
        _: &mut Self,
        _: &WlSeat,
        _: wl_seat::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtIdleNotifierV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ExtIdleNotifierV1,
        _: ext_idle_notifier_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtIdleNotificationV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtIdleNotificationV1,
        event: ext_idle_notification_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Ok(mut seen) = state.seen.lock() else {
            return;
        };
        match event {
            ext_idle_notification_v1::Event::Idled => {
                let now = Instant::now();
                seen.last_input = Some(now.checked_sub(IDLE_AFTER).unwrap_or(now));
            }
            ext_idle_notification_v1::Event::Resumed => seen.last_input = None,
            _ => {}
        }
    }
}
