//! A Mac's memory, which its GPU shares, as Activity Monitor counts it: «Memory Used» is the programs' own
//! memory, what the kernel holds and what is compressed, without the files kept in memory meanwhile.

use std::ffi::c_int;
use std::mem::{size_of, zeroed};
use std::sync::OnceLock;

use super::{Memory, Place};

/// A Mac's GPU has no memory of its own.
pub(super) fn on_card(_total: u64) -> Option<Memory> {
    None
}

/// Skald's share is what it takes as Activity Monitor says it, or what it has `allocated` on the GPU where
/// that is more: a model read straight from its file counts only there.
pub(super) fn in_machine(allocated: u64) -> Option<Memory> {
    let footprint = footprint()?;
    Memory::new(
        Place::Machine,
        total()?,
        footprint.max(allocated),
        used()?.saturating_sub(footprint),
    )
}

fn total() -> Option<u64> {
    let mut bytes = 0u64;
    let mut size = size_of::<u64>();
    // SAFETY: a NUL-terminated name, and an out value of the size given.
    let failed = unsafe {
        libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&raw mut bytes).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (failed == 0).then_some(bytes)
}

fn used() -> Option<u64> {
    // Asked for once: each asking hands out another reference to the port.
    static HOST: OnceLock<libc::mach_port_t> = OnceLock::new();
    #[expect(
        deprecated,
        reason = "libc points to a crate of its own for the one call"
    )]
    // SAFETY: takes nothing and gives a port that lives as long as the process.
    let host = *HOST.get_or_init(|| unsafe { libc::mach_host_self() });
    // SAFETY: a plain C structure, for which all zeros is a valid value.
    let mut pages: libc::vm_statistics64 = unsafe { zeroed() };
    let mut count = libc::HOST_VM_INFO64_COUNT;
    // SAFETY: the structure is as long as `count` says, and the kernel writes no more than that.
    let failed = unsafe {
        libc::host_statistics64(
            host,
            libc::HOST_VM_INFO64,
            (&raw mut pages).cast(),
            &mut count,
        )
    };
    if failed != 0 {
        return None;
    }
    let programs =
        u64::from(pages.internal_page_count).saturating_sub(u64::from(pages.purgeable_count));
    let kept = u64::from(pages.wire_count) + u64::from(pages.compressor_page_count);
    // SAFETY: reads one of the system's constants.
    let page = u64::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) }).ok()?;
    Some((programs + kept) * page)
}

/// What Activity Monitor gives as this process' memory.
fn footprint() -> Option<u64> {
    // SAFETY: a plain C structure, for which all zeros is a valid value.
    let mut usage: libc::rusage_info_v2 = unsafe { zeroed() };
    // SAFETY: this process, and the structure the flavour names.
    let failed = unsafe {
        libc::proc_pid_rusage(
            std::process::id() as c_int,
            libc::RUSAGE_INFO_V2,
            (&raw mut usage).cast(),
        )
    };
    (failed == 0).then_some(usage.ri_phys_footprint)
}
