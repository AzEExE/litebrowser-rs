use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Memory::{
    SetProcessWorkingSetSizeEx, SETPROCESSWORKINGSETSIZEEX_FLAGS,
};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_SET_QUOTA,
};

#[repr(C)]
struct ProcessPowerThrottlingState {
    version: u32,
    control_mask: u32,
    state_mask: u32,
}

#[link(name = "kernel32")]
extern "system" {
    fn SetProcessInformation(
        h_process: HANDLE,
        process_information_class: u32,
        process_information: *const c_void,
        process_information_size: u32,
    ) -> i32;
}

const PROCESS_POWER_THROTTLING: u32 = 4;
const PROCESS_POWER_THROTTLING_CURRENT_VERSION: u32 = 1;
const PROCESS_POWER_THROTTLING_EXECUTION_SPEED: u32 = 0x1;

/// Opts the browser process out of Windows 11 Efficiency Mode (EcoQoS) so active rendering
/// and UI stay on full-speed P-cores instead of throttled E-cores.
pub fn disable_eco_qos() {
    unsafe {
        let state = ProcessPowerThrottlingState {
            version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            control_mask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            state_mask: 0, // 0 = HighQoS (disable EcoQoS throttling)
        };
        let _ = SetProcessInformation(
            GetCurrentProcess(),
            PROCESS_POWER_THROTTLING,
            &state as *const _ as *const c_void,
            std::mem::size_of::<ProcessPowerThrottlingState>() as u32,
        );
    }
}

/// Native Windows `VM_COUNTERS_EX2` layout (ProcessVmCounters = 3).
/// `private_working_set_size` matches Windows Task Manager's "Memory" column exactly
/// without double-counting shared OS/WebView2 DLLs across child processes.
#[repr(C)]
#[derive(Default)]
struct VmCountersEx2 {
    peak_virtual_size: usize,
    virtual_size: usize,
    page_fault_count: u32,
    _pad: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_usage: usize,
    private_working_set_size: usize,
    shared_commit_usage: u64,
}

#[link(name = "ntdll")]
extern "system" {
    fn NtQueryInformationProcess(
        process_handle: HANDLE,
        process_information_class: u32,
        process_information: *mut c_void,
        process_information_length: u32,
        return_length: *mut u32,
    ) -> i32;
}

const PROCESS_VM_COUNTERS: u32 = 3;

#[derive(Debug, Clone, Copy, Default)]
pub struct MemoryStats {
    pub shell_mb: f64,
    pub webview_mb: f64,
}

impl MemoryStats {
    pub fn total_mb(&self) -> f64 {
        self.shell_mb + self.webview_mb
    }

    pub fn format_compact(&self) -> String {
        format!(
            "{:.0} MB ({:.0} + {:.0})",
            self.total_mb(),
            self.shell_mb,
            self.webview_mb
        )
    }
}

/// Samples Private Working Set RAM (matching Windows Task Manager) for the Rust shell
/// and all WebView2 processes backing this browser instance (including when a second
/// `litebrowser-rs.exe` process attaches to an existing shared `msedgewebview2.exe` root).
pub fn sample_memory_stats(webview_browser_pid: u32) -> MemoryStats {
    unsafe {
        let my_pid = GetCurrentProcessId();
        let shell_bytes = get_process_private_working_set(my_pid);

        let mut children_map: HashMap<u32, Vec<u32>> = HashMap::new();
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    children_map
                        .entry(entry.th32ParentProcessID)
                        .or_default()
                        .push(entry.th32ProcessID);
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }

        let mut visited: HashSet<u32> = HashSet::new();
        let mut queue: Vec<u32> = Vec::new();
        visited.insert(my_pid);
        if let Some(kids) = children_map.get(&my_pid) {
            queue.extend(kids.iter().copied());
        }
        // Include the shared WebView2 root browser process (handles 2nd+ windows
        // that attach to an existing msedgewebview2.exe spawned by another window).
        if webview_browser_pid != 0 && webview_browser_pid != my_pid {
            queue.push(webview_browser_pid);
        }

        let mut webview_bytes: u64 = 0;

        while let Some(pid) = queue.pop() {
            if !visited.insert(pid) {
                continue;
            }
            webview_bytes += get_process_private_working_set(pid);
            if let Some(kids) = children_map.get(&pid) {
                queue.extend(kids.iter().copied());
            }
        }

        MemoryStats {
            shell_mb: shell_bytes as f64 / (1024.0 * 1024.0),
            webview_mb: webview_bytes as f64 / (1024.0 * 1024.0),
        }
    }
}

/// Gently asks Windows to release cold/unused working-set pages for our Rust shell
/// (e.g. right after adblock filter loading or closing tabs).
pub fn trim_current_process_working_set() {
    unsafe {
        let _ = SetProcessWorkingSetSizeEx(
            GetCurrentProcess(),
            usize::MAX,
            usize::MAX,
            SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
        );
    }
}

/// Releases cold working-set pages for our Rust shell and (optionally) WebView2 child
/// processes. When `shell_only` is true (e.g. while a video or PiP session is active),
/// WebView2 renderers/GPU are left completely untouched so playback never stutters.
pub fn trim_idle_working_sets(webview_browser_pid: u32, shell_only: bool) {
    trim_current_process_working_set();
    if shell_only || webview_browser_pid == 0 {
        return;
    }
    unsafe {
        let my_pid = GetCurrentProcessId();
        let mut children_map: HashMap<u32, Vec<u32>> = HashMap::new();
        if let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut entry = PROCESSENTRY32W {
                dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            if Process32FirstW(snap, &mut entry).is_ok() {
                loop {
                    children_map
                        .entry(entry.th32ParentProcessID)
                        .or_default()
                        .push(entry.th32ProcessID);
                    if Process32NextW(snap, &mut entry).is_err() {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }

        let mut visited: HashSet<u32> = HashSet::new();
        let mut queue: Vec<u32> = vec![webview_browser_pid];
        visited.insert(my_pid);
        while let Some(pid) = queue.pop() {
            if !visited.insert(pid) {
                continue;
            }
            if let Ok(h) = OpenProcess(
                PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION,
                false,
                pid,
            ) {
                let _ = SetProcessWorkingSetSizeEx(
                    h,
                    usize::MAX,
                    usize::MAX,
                    SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
                );
                let _ = CloseHandle(h);
            }
            if let Some(kids) = children_map.get(&pid) {
                queue.extend(kids.iter().copied());
            }
        }
    }
}

unsafe fn get_process_private_working_set(pid: u32) -> u64 {
    let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
        return 0;
    };

    let mut vm2 = VmCountersEx2::default();
    let mut ret_len: u32 = 0;
    let status = NtQueryInformationProcess(
        handle,
        PROCESS_VM_COUNTERS,
        &mut vm2 as *mut _ as *mut c_void,
        std::mem::size_of::<VmCountersEx2>() as u32,
        &mut ret_len,
    );

    if status == 0 && vm2.private_working_set_size > 0 {
        let _ = CloseHandle(handle);
        return vm2.private_working_set_size as u64;
    }

    // Fallback to WorkingSetSize if NtQueryInformationProcess is unavailable
    let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
    let cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    let ok = K32GetProcessMemoryInfo(handle, &mut counters as *mut _ as *mut _, cb).as_bool();
    let _ = CloseHandle(handle);
    if ok {
        counters.WorkingSetSize as u64
    } else {
        0
    }
}
