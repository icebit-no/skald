//! A graphics card's memory on Windows, from the counters Task Manager reads: what every program takes of each
//! adapter, and what each process does. The Vulkan driver says only what it grants this process. The machine's
//! memory is asked of Windows itself.

use std::ptr::{null, null_mut};
use std::sync::{Mutex, PoisonError};

use windows_sys::Win32::System::Performance::{
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_LARGE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use super::{Memory, Place};

const ADAPTERS: &str = r"\GPU Adapter Memory(*)\Dedicated Usage";
const PROCESSES: &str = r"\GPU Process Memory(*)\Dedicated Usage";

/// The adapter the model was last seen on, which says which one to read once it is gone.
static ADAPTER: Mutex<Option<String>> = Mutex::new(None);

/// `total` is the card's memory as the Vulkan driver gives it; Windows' counters give what is in use.
pub(super) fn on_card(total: u64) -> Option<Memory> {
    let adapters = counters(ADAPTERS)?;
    let processes = counters(PROCESSES).unwrap_or_default();
    let mut known = ADAPTER.lock().unwrap_or_else(PoisonError::into_inner);
    let (skald, others) = read(&adapters, &processes, std::process::id(), &mut known)?;
    Memory::new(Place::Card, total, skald, others)
}

/// What this process and everything else take of the card, whose name is kept in `known`: the adapter this
/// process takes the most of, which is the model's while it is loaded, else the one known, else the busiest.
fn read(
    adapters: &[(String, u64)],
    processes: &[(String, u64)],
    process: u32,
    known: &mut Option<String>,
) -> Option<(u64, u64)> {
    let prefix = format!("pid_{process}_");
    let own: Vec<(&str, u64)> = processes
        .iter()
        .filter_map(|(name, bytes)| Some((name.strip_prefix(&prefix)?, *bytes)))
        .collect();
    let most = own.iter().copied().max_by_key(|(_, bytes)| *bytes);
    if let Some((adapter, _)) = most.filter(|(_, bytes)| *bytes >= A_MODEL) {
        *known = Some(adapter.to_owned());
    }
    let busiest = || {
        adapters
            .iter()
            .max_by_key(|(_, bytes)| *bytes)
            .map(|(name, _)| name.as_str())
    };
    let adapter = known
        .as_deref()
        .filter(|known| adapters.iter().any(|(name, _)| name == known))
        .or_else(busiest)?;
    let in_use = adapters.iter().find(|(name, _)| name == adapter)?.1;
    let skald = own
        .iter()
        .find(|(name, _)| *name == adapter)
        .map_or(0, |(_, bytes)| *bytes);
    Some((skald, in_use.saturating_sub(skald)))
}

/// More than Skald's windows take of a card, and less than any model does.
const A_MODEL: u64 = 512 << 20;

/// Skald's share is the memory it has in use, or what the model took of a GPU that shares the machine's memory
/// where that is more.
pub(super) fn in_machine(allocated: u64) -> Option<Memory> {
    let mut machine = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let mut process = PROCESS_MEMORY_COUNTERS::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: structures of the sizes given, and this process' own handle, which needs no closing.
    let read = unsafe {
        GlobalMemoryStatusEx(&mut machine) != 0
            && K32GetProcessMemoryInfo(GetCurrentProcess(), &mut process, size) != 0
    };
    if !read {
        return None;
    }
    let resident = process.WorkingSetSize as u64;
    let used = machine.ullTotalPhys.saturating_sub(machine.ullAvailPhys);
    Memory::new(
        Place::Machine,
        machine.ullTotalPhys,
        resident.max(allocated),
        used.saturating_sub(resident),
    )
}

struct Query(PDH_HQUERY);

impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: an open query, closed once with its counters.
        unsafe { PdhCloseQuery(self.0) };
    }
}

/// Every instance of a counter by its name, with its value now. The path is the counter's English one, which
/// Windows takes in every language.
fn counters(path: &str) -> Option<Vec<(String, u64)>> {
    let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
    let mut query: PDH_HQUERY = null_mut();
    // SAFETY: a query on the machine's counters as they are now, into a valid out pointer.
    if unsafe { PdhOpenQueryW(null(), 0, &mut query) } != 0 {
        return None;
    }
    let query = Query(query);
    let mut counter: PDH_HCOUNTER = null_mut();
    let (mut size, mut count) = (0u32, 0u32);
    // SAFETY: an open query, a NUL-terminated path and valid out pointers; with no buffer the last call only
    // says how large one must be.
    let wanted = unsafe {
        if PdhAddEnglishCounterW(query.0, path.as_ptr(), 0, &mut counter) != 0
            || PdhCollectQueryData(query.0) != 0
        {
            return None;
        }
        PdhGetFormattedCounterArrayW(counter, PDH_FMT_LARGE, &mut size, &mut count, null_mut())
    };
    if wanted != PDH_MORE_DATA {
        return None;
    }
    // Of whole items, so the buffer is aligned for them; the names follow the items in it.
    let item = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
    let mut buffer = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); (size as usize).div_ceil(item)];
    // SAFETY: a buffer of at least the size asked for.
    let filled = unsafe {
        PdhGetFormattedCounterArrayW(
            counter,
            PDH_FMT_LARGE,
            &mut size,
            &mut count,
            buffer.as_mut_ptr(),
        )
    };
    if filled != 0 {
        return None;
    }
    Some(
        buffer
            .iter()
            .take(count as usize)
            // A status of 0 or 1 says the value holds; an instance may go while it is read.
            .filter(|item| item.FmtValue.CStatus <= 1)
            .map(|item| {
                // SAFETY: the name is a NUL-terminated string inside the buffer, and the value was asked for
                // as a large one.
                let (name, value) =
                    unsafe { (name(item.szName), item.FmtValue.Anonymous.largeValue) };
                (name, u64::try_from(value).unwrap_or(0))
            })
            .collect(),
    )
}

/// # Safety
///
/// `text` is a NUL-terminated string.
unsafe fn name(text: *const u16) -> String {
    // SAFETY: the caller's word; nothing past the NUL is read.
    let units = unsafe {
        let length = (0..).take_while(|&at| *text.add(at) != 0).count();
        std::slice::from_raw_parts(text, length)
    };
    String::from_utf16_lossy(units)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1 << 20;

    fn named(values: &[(&str, u64)]) -> Vec<(String, u64)> {
        values
            .iter()
            .map(|(name, megabytes)| ((*name).to_owned(), megabytes * MB))
            .collect()
    }

    #[test]
    fn skald_s_share_is_its_own_on_the_card_the_model_is_on() {
        let adapters = named(&[("luid_0x0_0xA_phys_0", 4600), ("luid_0x0_0xB_phys_0", 60)]);
        let processes = named(&[
            ("pid_7_luid_0x0_0xA_phys_0", 3200),
            ("pid_7_luid_0x0_0xB_phys_0", 8),
            ("pid_70_luid_0x0_0xA_phys_0", 900),
        ]);
        let mut known = None;
        let read_now = read(&adapters, &processes, 7, &mut known);
        assert_eq!(read_now, Some((3200 * MB, 1400 * MB)));
        assert_eq!(known.as_deref(), Some("luid_0x0_0xA_phys_0"));
    }

    #[test]
    fn once_the_model_is_gone_the_card_it_was_on_is_still_the_one_read() {
        let adapters = named(&[("luid_0x0_0xA_phys_0", 500), ("luid_0x0_0xB_phys_0", 900)]);
        let processes = named(&[
            ("pid_7_luid_0x0_0xA_phys_0", 40),
            ("pid_7_luid_0x0_0xB_phys_0", 90),
        ]);
        let mut known = Some("luid_0x0_0xA_phys_0".to_owned());
        let read_now = read(&adapters, &processes, 7, &mut known);
        assert_eq!(read_now, Some((40 * MB, 460 * MB)));
        assert_eq!(
            read(&adapters, &[], 7, &mut None),
            Some((0, 900 * MB)),
            "none known yet, so the busiest"
        );
        assert_eq!(read(&[], &processes, 7, &mut None), None);
    }

    #[test]
    fn windows_gives_the_counters_or_says_it_has_none() {
        // A machine without a graphics driver has no such counters.
        if let Some(adapters) = counters(ADAPTERS) {
            assert!(adapters.iter().all(|(name, _)| name.starts_with("luid_")));
        }
    }
}
