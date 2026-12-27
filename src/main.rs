#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod anti;
mod config;
mod hud;
mod install;
mod json_mini;
mod media;
mod notifications;
mod renderer;
mod shelf;
mod state;
mod theme_image;
mod tray;
mod updater;
mod vsync;
mod watcher;
mod window;

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, LPARAM, WPARAM};
use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, FindWindowW, GetMessageW, MSG, PostMessageW, TranslateMessage,
};
use windows::core::PCWSTR;

use crate::tray::to_wide_null;
use crate::window::{IslandWindow, WINDOW_CLASS_NAME, WM_APP_WAKE_INSTANCE};

const INSTANCE_MUTEX_NAME: &str = "Local\\WinDynamicIslandSingleInstanceMutex";

struct SingleInstanceGuard(HANDLE);

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

fn acquire_single_instance_named(name: &str) -> windows::core::Result<Option<SingleInstanceGuard>> {
    let wide = to_wide_null(name);
    let handle = unsafe { CreateMutexW(None, false, PCWSTR(wide.as_ptr())) }?;
    let last_err = unsafe { GetLastError() };
    if last_err == ERROR_ALREADY_EXISTS {
        unsafe {
            let _ = CloseHandle(handle);
        }
        return Ok(None);
    }
    Ok(Some(SingleInstanceGuard(handle)))
}

fn wake_existing_instance() -> bool {
    let class_w = to_wide_null(WINDOW_CLASS_NAME);
    if let Ok(existing) = unsafe { FindWindowW(PCWSTR(class_w.as_ptr()), PCWSTR::null()) }
        && !existing.is_invalid()
    {
        return unsafe {
            PostMessageW(Some(existing), WM_APP_WAKE_INSTANCE, WPARAM(0), LPARAM(0))
        }
        .is_ok();
    }
    false
}

fn acquire_or_recover_instance(post_update: bool) -> windows::core::Result<Option<SingleInstanceGuard>> {
    if post_update {
        for _ in 0..40 {
            if let Some(guard) = acquire_single_instance_named(INSTANCE_MUTEX_NAME)? {
                return Ok(Some(guard));
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = wake_existing_instance();
        return Ok(None);
    }

    if let Some(guard) = acquire_single_instance_named(INSTANCE_MUTEX_NAME)? {
        return Ok(Some(guard));
    }
    if wake_existing_instance() {
        return Ok(None);
    }
    // Brief wait in case a freshly launched instance is still creating its window.
    for _ in 0..6 {
        std::thread::sleep(Duration::from_millis(150));
        if let Some(guard) = acquire_single_instance_named(INSTANCE_MUTEX_NAME)? {
            return Ok(Some(guard));
        }
        if wake_existing_instance() {
            return Ok(None);
        }
    }

    append_startup_log("Phát hiện tiến trình cũ giữ Mutex nhưng không có cửa sổ trên Desktop hiện tại; tiến hành thu hồi.");
    install::stop_running_instance_and_wait();
    acquire_single_instance_named(INSTANCE_MUTEX_NAME)
}

struct ComApartmentGuard(bool);

impl ComApartmentGuard {
    fn init() -> Self {
        let initialized = unsafe { OleInitialize(None) }.is_ok();
        Self(initialized)
    }
}

impl Drop for ComApartmentGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { OleUninitialize() };
        }
    }
}

fn enable_per_monitor_dpi_v2() {
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2).is_err() {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE);
        }
    }
}

fn startup_log_path() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    let base = std::env::var_os("LOCALAPPDATA")?;
    if base.is_empty() {
        return None;
    }
    Some(
        PathBuf::from(base)
            .join("WinDynamicIsland")
            .join("startup.log"),
    )
}

fn append_startup_log(message: &str) {
    let Some(path) = startup_log_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let truncate = fs::metadata(&path).is_ok_and(|m| m.len() > 32 * 1024);
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(!truncate)
        .truncate(truncate)
        .open(&path);
    if let Ok(mut f) = file {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let _ = writeln!(f, "[{ts}] {message}");
    }
}

fn create_window_with_startup_retry() -> windows::core::Result<IslandWindow> {
    const RETRY_DELAYS_MS: [u64; 7] = [400, 600, 800, 1000, 1200, 1500, 1500];
    let mut attempt = 0usize;
    loop {
        match IslandWindow::create() {
            Ok(win) => {
                if attempt > 0 {
                    append_startup_log(&format!(
                        "Khởi tạo thành công sau {} lần thử lại lúc khởi động.",
                        attempt
                    ));
                }
                return Ok(win);
            }
            Err(err) => {
                let Some(&delay_ms) = RETRY_DELAYS_MS.get(attempt) else {
                    append_startup_log(&format!(
                        "Thất bại sau {} lần thử khởi tạo: {err}",
                        attempt + 1
                    ));
                    return Err(err);
                };
                append_startup_log(&format!(
                    "Lần thử {} chưa tạo được cửa sổ ({err}); đợi {delay_ms} ms...",
                    attempt + 1
                ));
                attempt += 1;
                std::thread::sleep(Duration::from_millis(delay_ms));
            }
        }
    }
}

fn run() -> windows::core::Result<()> {
    let post_update = std::env::args().any(|arg| arg == updater::POST_UPDATE_ARG);
    let Some(_instance_guard) = acquire_or_recover_instance(post_update)? else {
        return Ok(());
    };

    updater::spawn_cleanup_old_binary();
    enable_per_monitor_dpi_v2();
    let _com = ComApartmentGuard::init();
    let _window = create_window_with_startup_retry()?;

    let mut msg = MSG::default();
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

fn parse_anti_hook_arg() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == anti::ANTI_HOOK_FLAG {
            return Some(args.next().unwrap_or_else(|| String::from("PostInvocation")));
        }
    }
    None
}

fn main() {
    if std::env::args().any(|arg| arg == install::UNINSTALL_FLAG) {
        let quiet = std::env::args().any(|arg| arg == install::QUIET_FLAG);
        let code = install::run_uninstall_flow(quiet);
        std::process::exit(code);
    }
    if let Some(event_name) = parse_anti_hook_arg() {
        let code = anti::run_anti_hook_cli(&event_name);
        std::process::exit(code);
    }
    if let Err(err) = run() {
        append_startup_log(&format!("Lỗi khởi tạo Win Dynamic Island: {err}"));
        eprintln!("Loi khoi tao Win Dynamic Island: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_instance_mutex_blocks_duplicate_process() {
        let test_name = "Local\\WinDynamicIslandUnitTestMutex_97f0bbbf";
        let first = acquire_single_instance_named(test_name)
            .expect("Lan dau tao mutex phai thanh cong")
            .expect("Phai giu duoc lock");
        let second = acquire_single_instance_named(test_name)
            .expect("Kiem tra mutex trung khong duoc loi");
        assert!(second.is_none(), "Lan thu hai phai bi chan mo trung");
        drop(first);

        let third = acquire_single_instance_named(test_name)
            .expect("Sau khi giai phong mutex phai tao lai duoc");
        assert!(third.is_some());
    }
}
