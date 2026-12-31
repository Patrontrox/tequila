//! Where the PC's memory goes ("Where the memory goes" in docs/PC_SYSTEM.md): a line in the log at each step of the start and with the other figures in play.
//! What is free belongs to the whole PC, the rest to this process, so a step after which much less is free than this process took on was somebody else's:
//! the driver's, or another program's.
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::ProcessStatus::{
    K32GetProcessMemoryInfo, K32QueryWorkingSetEx, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX, PROCESS_MEMORY_COUNTERS_EX2, PSAPI_WORKING_SET_EX_INFORMATION,
};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::GetCurrentProcess;

const MIB: u64 = 1 << 20;

/// In bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Now {
    /// Of the PC's memory, for anybody.
    free: u64,
    /// What Windows can still promise: memory and page file.
    promise: u64,
    /// What this process has in memory, its own and files.
    has: u64,
    /// Of that its own alone. (None: Windows is older than 11 22H2 and does not say.)
    own: Option<u64>,
    /// What it was promised, in memory or not.
    promised: u64,
}

fn now() -> Option<Now> {
    let mut all = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let mut newer = PROCESS_MEMORY_COUNTERS_EX2 { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32, ..Default::default() };
    let mut older = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    // SAFETY: questions about the PC and this process, each with a structure that says how large it is.
    unsafe {
        if GlobalMemoryStatusEx(&mut all) == 0 {
            return None;
        }
        let this = HANDLE(GetCurrentProcess());
        let (has, own, promised) = if K32GetProcessMemoryInfo(this, (&raw mut newer).cast::<PROCESS_MEMORY_COUNTERS>(), newer.cb).as_bool() {
            // (Nothing, or more than there is, is no answer: Wine gives this figure another meaning.)
            (newer.WorkingSetSize, Some(newer.PrivateWorkingSetSize as u64).filter(|own| (1..=newer.WorkingSetSize as u64).contains(own)), newer.PrivateUsage)
        } else if K32GetProcessMemoryInfo(this, (&raw mut older).cast::<PROCESS_MEMORY_COUNTERS>(), older.cb).as_bool() {
            (older.WorkingSetSize, None, older.PrivateUsage)
        } else {
            return None;
        };
        Some(Now { free: all.ullAvailPhys, promise: all.ullAvailPageFile, has: has as u64, own, promised: promised as u64 })
    }
}

impl Now {
    fn line(&self) -> String {
        let own = self.own.map_or_else(|| "?".into(), |own| (own / MIB).to_string());
        format!("{} MiB free on the PC, {} can still be promised; the game has {} MiB in memory ({own} its own), {} promised", self.free / MIB, self.promise / MIB, self.has / MIB, self.promised / MIB)
    }

    /// What changed since `before`, in MiB: free, and in this process' memory.
    fn since(&self, before: &Now) -> [i64; 2] {
        let by = |now: u64, then: u64| (now / MIB) as i64 - (then / MIB) as i64;
        [by(self.free, before.free), by(self.has, before.has)]
    }
}

/// A step of the start is over: how memory is, and what it changed.
pub(crate) fn mark(step: &str) {
    static LAST: Mutex<Option<Now>> = Mutex::new(None);
    let Some(now) = now() else { return };
    let last = LAST.lock().unwrap_or_else(std::sync::PoisonError::into_inner).replace(now);
    let [free, has] = last.map_or([0; 2], |last| now.since(&last));
    tracing::info!("memory after {step}: {}; since the step before: free {free:+} MiB, the game {has:+} MiB", now.line());
}

/// The heaps only the processor uses ([`super::pieces::late`]): where they lie, how large they are.
static LATE: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
/// Looks at them so far.
static LOOKS: AtomicU64 = AtomicU64::new(0);
/// Bytes of them in memory the last time.
static LATE_THERE: AtomicU64 = AtomicU64::new(0);

pub(super) fn late(at: usize, bytes: usize) {
    LATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push((at, bytes));
}

/// About how many of these bytes are in memory, by one page of each 64 KiB. (Looking touches none.)
pub(crate) fn there(at: usize, bytes: usize) -> u64 {
    let step = super::memory::PAGE;
    let mut asks: Vec<_> = (at..at + bytes).step_by(step).map(|at| PSAPI_WORKING_SET_EX_INFORMATION { VirtualAddress: at as *mut _, ..Default::default() }).collect();
    let mut found = 0;
    for asks in asks.chunks_mut(1024) {
        // SAFETY: a question about this process, with room for the answers.
        if unsafe { K32QueryWorkingSetEx(HANDLE(GetCurrentProcess()), asks.as_mut_ptr().cast(), size_of_val(asks) as u32) }.as_bool() {
            // SAFETY: a number throughout; its first bit says whether the page is there.
            found += asks.iter().filter(|page| unsafe { page.VirtualAttributes.Flags } & 1 == 1).count();
        }
    }
    (found * step) as u64
}

/// For the log, with the other figures.
pub(super) fn line() -> String {
    let now = now().map_or_else(|| "nothing is known of memory".into(), |now| now.line());
    let late = LATE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    if late.is_empty() {
        return now;
    }
    // (One look in ten: how full they are changes slowly.)
    if LOOKS.fetch_add(1, Relaxed).is_multiple_of(10) {
        LATE_THERE.store(late.iter().map(|&(at, bytes)| there(at, bytes)).sum(), Relaxed);
    }
    let all: usize = late.iter().map(|&(_, bytes)| bytes).sum();
    format!("{now}; the processor's own heaps have about {} of {} MiB in memory", LATE_THERE.load(Relaxed) / MIB, all as u64 / MIB)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_step_changed() {
        let before = Now { free: 20 << 30, has: 1 << 30, ..Now::default() };
        let after = Now { free: 12 << 30, has: 3 << 30, own: Some(2 << 30), promise: 40 << 30, promised: 5 << 30 };
        assert_eq!(after.since(&before), [-8192, 2048]);
        assert_eq!(after.line(), "12288 MiB free on the PC, 40960 can still be promised; the game has 3072 MiB in memory (2048 its own), 5120 promised");
        assert!(Now { own: None, ..after }.line().contains("(? its own)"));
    }

    #[test]
    fn this_process_has_memory() {
        let now = now().unwrap();
        // (Wine does not say what was promised.)
        assert!(now.free > 0 && now.has > MIB, "{now:?}");
        assert!(now.own.is_none_or(|own| own <= now.has), "{now:?}");
    }
}
