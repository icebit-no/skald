//! The machine's memory on Linux, from `/proc`. What each program takes of a card no driver says the same way,
//! so a card's memory is the Vulkan driver's word (the parent module).

use super::{Memory, Place};

pub(super) fn on_card(_total: u64) -> Option<Memory> {
    None
}

/// Skald's share is the memory it has in use, or what the model took of a GPU that shares the machine's memory
/// where that is more.
pub(super) fn in_machine(allocated: u64) -> Option<Memory> {
    let machine = std::fs::read_to_string("/proc/meminfo").ok()?;
    let process = std::fs::read_to_string("/proc/self/status").ok()?;
    read(&machine, &process, allocated)
}

fn read(machine: &str, process: &str, allocated: u64) -> Option<Memory> {
    let total = bytes(machine, "MemTotal:")?;
    let used = total.saturating_sub(bytes(machine, "MemAvailable:")?);
    let resident = bytes(process, "VmRSS:")?;
    Memory::new(
        Place::Machine,
        total,
        resident.max(allocated),
        used.saturating_sub(resident),
    )
}

/// The value on the line that starts with `key`, which the kernel gives in kilobytes of 1024.
fn bytes(text: &str, key: &str) -> Option<u64> {
    let line = text.lines().find_map(|line| line.strip_prefix(key))?;
    let kilobytes: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kilobytes * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_machine_s_memory_is_read_from_proc() {
        let machine = "MemTotal:       32000000 kB\nMemFree:         1000000 kB\n\
                       MemAvailable:   20000000 kB\n";
        let process = "Name:\tskald\nVmPeak:\t 9000000 kB\nVmRSS:\t 2000000 kB\n";
        let memory = read(machine, process, 0).unwrap();
        assert_eq!(memory.total, 32_000_000 * 1024);
        assert_eq!(memory.skald, 2_000_000 * 1024);
        assert_eq!(memory.others, 10_000_000 * 1024);
        let shared = read(machine, process, 3_000_000 * 1024).unwrap();
        assert_eq!(
            shared.skald,
            3_000_000 * 1024,
            "the model on a GPU that shares it"
        );
        assert_eq!(read("MemTotal: much\n", process, 0), None);
    }
}
