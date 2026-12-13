//! How much of the memory the model computes in Skald takes, how much everything else does, and how much there
//! is (docs/design.md, Settings; D-111): the graphics card's own memory on a PC with a card, and the machine's
//! where the GPU shares it, as on a Mac, or the processor computes.
//!
//! Each system is asked for what its own monitor shows: Task Manager's «Dedicated GPU memory» on Windows,
//! Activity Monitor's «Memory Used» on a Mac. Where the system does not say what each program takes, as on
//! Linux, Skald's share is what the driver had less of once the model was loaded.

use std::sync::atomic::{AtomicU64, Ordering};

use skald_core::memory::{Memory, Place};
use transcribe_cpp::{Device, DeviceType};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "macos")]
use macos as system;
#[cfg(windows)]
use windows as system;

/// The memory the model computes in, or would: `None` where the system does not say. It asks the system and
/// the graphics driver, which may take some milliseconds, so it is not for the thread that draws.
pub fn memory() -> Option<Memory> {
    let device = gpu();
    match &device {
        Some(device) if device.device_type == DeviceType::Gpu && !cfg!(target_os = "macos") => {
            system::on_card(device.memory_total).or_else(|| by_the_driver(device))
        }
        _ => system::in_machine(allocated(device.as_ref())),
    }
}

/// The GPU the model is loaded on: a card before one that shares the machine's memory, as transcribe.cpp picks.
fn gpu() -> Option<Device> {
    crate::backends::load().ok()?;
    let mut devices = transcribe_cpp::devices();
    let at = devices
        .iter()
        .position(|device| device.device_type == DeviceType::Gpu)
        .or_else(|| {
            devices
                .iter()
                .position(|device| device.device_type == DeviceType::Igpu)
        })?;
    Some(devices.swap_remove(at))
}

/// What this process has allocated on a GPU that shares the machine's memory. A Mac says it as what is left of
/// the most the process may allocate; elsewhere it is what the model took.
fn allocated(device: Option<&Device>) -> u64 {
    match device {
        Some(device) if cfg!(target_os = "macos") => {
            device.memory_total.saturating_sub(device.memory_free)
        }
        Some(_) => HELD.load(Ordering::Relaxed),
        None => 0,
    }
}

/// The card's memory from the driver alone, with what the model took as Skald's share.
fn by_the_driver(device: &Device) -> Option<Memory> {
    let used = device.memory_total.saturating_sub(device.memory_free);
    let skald = HELD.load(Ordering::Relaxed);
    Memory::new(
        Place::Card,
        device.memory_total,
        skald,
        used.saturating_sub(skald),
    )
}

/// What the models loaded in this process took of the GPU's free memory as they loaded.
static HELD: AtomicU64 = AtomicU64::new(0);

/// A loaded model's part of [`HELD`], given back as it is dropped.
#[derive(Debug)]
pub(crate) struct Held(u64);

impl Held {
    /// Loads with `load`, and keeps what the GPU had less of after it.
    pub(crate) fn while_loading<T, E>(load: impl FnOnce() -> Result<T, E>) -> Result<(T, Self), E> {
        let before = gpu().map_or(0, |device| device.memory_free);
        let loaded = load()?;
        let after = gpu().map_or(before, |device| device.memory_free);
        let took = before.saturating_sub(after);
        HELD.fetch_add(took, Ordering::Relaxed);
        Ok((loaded, Self(took)))
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        HELD.fetch_sub(self.0, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GB: u64 = 1 << 30;

    #[test]
    fn this_machine_says_what_it_has() {
        let memory = memory().expect("every system Skald runs on tells its memory");
        assert!(memory.total > GB, "{memory:?}");
        assert!(memory.others > 0, "other programs run: {memory:?}");
        if cfg!(target_os = "macos") {
            assert_eq!(memory.place, Place::Machine);
            assert!(memory.skald > 0, "{memory:?}");
        }
    }

    #[test]
    fn what_a_model_took_is_given_back_when_it_goes() {
        let before = HELD.load(Ordering::Relaxed);
        let held = Held(5);
        HELD.fetch_add(5, Ordering::Relaxed);
        drop(held);
        assert_eq!(HELD.load(Ordering::Relaxed), before);
        let failed: Result<((), Held), &str> = Held::while_loading(|| Err("no such file"));
        assert_eq!(failed.map(|_| ()), Err("no such file"));
        assert_eq!(HELD.load(Ordering::Relaxed), before);
    }
}
