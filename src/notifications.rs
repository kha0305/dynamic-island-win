use std::ffi::{CStr, CString};
use std::fs;
use std::mem::size_of;
use std::os::raw::{c_char, c_int, c_void};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, FreeLibrary, HANDLE, HMODULE, HWND, LPARAM, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetMonitorInfoW, GetObjectW, HBITMAP, HDC, HGDIOBJ,
    MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeMedianCut,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ACTION_ADDED, FILE_ACTION_MODIFIED, FILE_ACTION_RENAMED_NEW_NAME,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED, FILE_LIST_DIRECTORY,
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE,
    FILE_NOTIFY_INFORMATION, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    ReadDirectoryChangesW,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::Threading::{
    CreateEventW, INFINITE, OpenProcess, PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW, ResetEvent, SetEvent, WaitForMultipleObjects,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Accessibility::{
    CUIAutomation, HWINEVENTHOOK, IUIAutomation, IUIAutomationElement, IUIAutomationTreeWalker,
    SetWinEventHook, TreeScope_Descendants, UIA_ButtonControlTypeId, UIA_ControlTypePropertyId,
    UIA_TextControlTypeId, UnhookWinEvent,
};
use windows::Win32::UI::Shell::{
    AO_NONE, ApplicationActivationManager, BHID_EnumItems, IApplicationActivationManager,
    IEnumShellItems, IShellItem, IShellItemImageFactory, SHCreateItemFromParsingName, SIGDN,
    SIGDN_DESKTOPABSOLUTEPARSING, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING,
    SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_SHOW, GWL_EXSTYLE, GWL_STYLE, GetClassNameW, GetWindowLongW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW, SW_SHOWNORMAL,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_APP, WS_CAPTION, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_THICKFRAME,
};
use windows::core::{Interface, PCSTR, PCWSTR, PWSTR};

use crate::config::app_data_dir;
use crate::media::{DecodedArtwork, compute_scaled_dimensions, friendly_source_name};
use crate::tray::to_wide_null;

pub const WM_APP_NOTIFICATION: u32 = WM_APP + 11;
const MAX_APP_ICON_CACHE: usize = 64;
const MAX_KNOWN_APPS_SCAN: usize = 160;
const TARGET_APP_ICON_PX: u32 = 48;
const SQLITE_OPEN_READWRITE: c_int = 0x0000_0002;
const SQLITE_ROW: c_int = 100;
const SQLITE_OK: c_int = 0;
static SNAPSHOT_SEQ: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct AppNotificationPayload {
    pub db_id: i64,
    pub aumid: String,
    pub app_name: String,
    pub title: String,
    pub body: String,
    pub accent_rgb: [u8; 3],
    pub arrival_ticks: i64,
    pub icon: Option<DecodedArtwork>,
}

#[derive(Debug, Clone)]
pub struct KnownNotifyApp {
    pub aumid: String,
    pub display_name: String,
    pub icon: Option<DecodedArtwork>,
}

#[derive(Debug, Clone)]
pub enum NotificationWorkerEvent {
    KnownApps(Vec<KnownNotifyApp>),
    NewBatch(Vec<AppNotificationPayload>),
}

#[derive(Debug, Clone)]
struct BannerCandidate {
    hwnd_raw: isize,
    exe_path: String,
    is_core_window: bool,
}

struct BannerHookSink {
    wake_event_raw: isize,
    tx: Sender<BannerCandidate>,
}

static BANNER_HOOK_SINK: OnceLock<Mutex<Option<BannerHookSink>>> = OnceLock::new();

pub struct NotificationWorker {
    stop_event: HANDLE,
    wake_event: HANDLE,
    scan_requested: Arc<AtomicBool>,
    icons_requested: Arc<AtomicBool>,
    hook: Option<HWINEVENTHOOK>,
    event_rx: Receiver<NotificationWorkerEvent>,
    handle: Option<JoinHandle<()>>,
}

impl NotificationWorker {
    pub fn start(hwnd: HWND) -> Option<Self> {
        let stop_event = unsafe { CreateEventW(None, true, false, None) }.ok()?;
        let wake_event = match unsafe { CreateEventW(None, false, false, None) } {
            Ok(ev) => ev,
            Err(_) => {
                unsafe {
                    let _ = CloseHandle(stop_event);
                }
                return None;
            }
        };
        let stop_raw = stop_event.0 as isize;
        let wake_raw = wake_event.0 as isize;
        let hwnd_raw = hwnd.0 as isize;
        let scan_requested = Arc::new(AtomicBool::new(false));
        let scan_flag = Arc::clone(&scan_requested);
        let icons_requested = Arc::new(AtomicBool::new(false));
        let icons_flag = Arc::clone(&icons_requested);
        let (event_tx, event_rx) = mpsc::channel::<NotificationWorkerEvent>();
        let (banner_tx, banner_rx) = mpsc::channel::<BannerCandidate>();

        let sink_lock = BANNER_HOOK_SINK.get_or_init(|| Mutex::new(None));
        if let Ok(mut guard) = sink_lock.lock() {
            *guard = Some(BannerHookSink {
                wake_event_raw: wake_raw,
                tx: banner_tx,
            });
        }
        let hook_raw = unsafe {
            SetWinEventHook(
                EVENT_OBJECT_SHOW,
                EVENT_OBJECT_SHOW,
                None,
                Some(banner_show_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        };
        let hook = (!hook_raw.is_invalid()).then_some(hook_raw);

        let handle = thread::Builder::new()
            .name(String::from("wpn-notification-worker"))
            .spawn(move || {
                notification_worker_loop(
                    hwnd_raw,
                    stop_raw,
                    wake_raw,
                    scan_flag,
                    icons_flag,
                    event_tx,
                    banner_rx,
                );
            })
            .ok();

        Some(Self {
            stop_event,
            wake_event,
            scan_requested,
            icons_requested,
            hook,
            event_rx,
            handle,
        })
    }

    pub fn request_app_scan(&self) {
        self.scan_requested.store(true, Ordering::Release);
        if !self.wake_event.is_invalid() {
            unsafe {
                let _ = SetEvent(self.wake_event);
            }
        }
    }

    pub fn request_known_apps_icons(&self) {
        self.icons_requested.store(true, Ordering::Release);
        if !self.wake_event.is_invalid() {
            unsafe {
                let _ = SetEvent(self.wake_event);
            }
        }
    }

    pub fn drain_events(&self) -> Vec<NotificationWorkerEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.event_rx.try_recv() {
            out.push(ev);
        }
        out
    }
}

impl Drop for NotificationWorker {
    fn drop(&mut self) {
        if let Some(hook) = self.hook.take() {
            unsafe {
                let _ = UnhookWinEvent(hook);
            }
        }
        if let Some(lock) = BANNER_HOOK_SINK.get()
            && let Ok(mut guard) = lock.lock()
        {
            *guard = None;
        }
        if !self.stop_event.is_invalid() {
            unsafe {
                let _ = SetEvent(self.stop_event);
            }
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        if !self.wake_event.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.wake_event);
            }
        }
        if !self.stop_event.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.stop_event);
            }
        }
    }
}

struct HandleGuard(HANDLE);
impl Drop for HandleGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}

struct ComStaGuard(bool);
impl ComStaGuard {
    fn init() -> Self {
        let ok = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        Self(ok)
    }
}
impl Drop for ComStaGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

struct HBitmapGuard(HBITMAP);
impl Drop for HBitmapGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(self.0.0));
            }
        }
    }
}

struct DcGuard(HDC);
impl Drop for DcGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            unsafe {
                let _ = DeleteDC(self.0);
            }
        }
    }
}

type Sqlite3OpenV2 = unsafe extern "C" fn(*const c_char, *mut *mut c_void, c_int, *const c_char) -> c_int;
type Sqlite3Close = unsafe extern "C" fn(*mut c_void) -> c_int;
type Sqlite3PrepareV2 = unsafe extern "C" fn(*mut c_void, *const c_char, c_int, *mut *mut c_void, *mut *const c_char) -> c_int;
type Sqlite3BindInt64 = unsafe extern "C" fn(*mut c_void, c_int, i64) -> c_int;
type Sqlite3Step = unsafe extern "C" fn(*mut c_void) -> c_int;
type Sqlite3ColumnInt64 = unsafe extern "C" fn(*mut c_void, c_int) -> i64;
type Sqlite3ColumnText = unsafe extern "C" fn(*mut c_void, c_int) -> *const u8;
type Sqlite3ColumnBlob = unsafe extern "C" fn(*mut c_void, c_int) -> *const c_void;
type Sqlite3ColumnBytes = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type Sqlite3Finalize = unsafe extern "C" fn(*mut c_void) -> c_int;

struct WinSqlite3Api {
    module: HMODULE,
    open_v2: Sqlite3OpenV2,
    close: Sqlite3Close,
    prepare_v2: Sqlite3PrepareV2,
    bind_int64: Sqlite3BindInt64,
    step: Sqlite3Step,
    column_int64: Sqlite3ColumnInt64,
    column_text: Sqlite3ColumnText,
    column_blob: Sqlite3ColumnBlob,
    column_bytes: Sqlite3ColumnBytes,
    finalize: Sqlite3Finalize,
}

impl WinSqlite3Api {
    fn load() -> Option<Self> {
        let sys_root = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
        let dll_path = sys_root.join("System32").join("winsqlite3.dll");
        let wide = to_wide_null(&dll_path.to_string_lossy());
        let module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }.ok()?;
        if module.is_invalid() {
            return None;
        }
        unsafe {
            let resolve = |name: &[u8]| -> Option<*const c_void> {
                let proc = GetProcAddress(module, PCSTR(name.as_ptr()))?;
                Some(proc as *const c_void)
            };
            let Some(p_open) = resolve(b"sqlite3_open_v2\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(p_close) = resolve(b"sqlite3_close\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(p_prep) = resolve(b"sqlite3_prepare_v2\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(p_bind) = resolve(b"sqlite3_bind_int64\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(p_step) = resolve(b"sqlite3_step\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(p_cint) = resolve(b"sqlite3_column_int64\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(p_ctxt) = resolve(b"sqlite3_column_text\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(p_cblb) = resolve(b"sqlite3_column_blob\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(p_cbyt) = resolve(b"sqlite3_column_bytes\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            let Some(p_fin) = resolve(b"sqlite3_finalize\0") else {
                let _ = FreeLibrary(module);
                return None;
            };
            Some(Self {
                module,
                open_v2: std::mem::transmute::<*const c_void, Sqlite3OpenV2>(p_open),
                close: std::mem::transmute::<*const c_void, Sqlite3Close>(p_close),
                prepare_v2: std::mem::transmute::<*const c_void, Sqlite3PrepareV2>(p_prep),
                bind_int64: std::mem::transmute::<*const c_void, Sqlite3BindInt64>(p_bind),
                step: std::mem::transmute::<*const c_void, Sqlite3Step>(p_step),
                column_int64: std::mem::transmute::<*const c_void, Sqlite3ColumnInt64>(p_cint),
                column_text: std::mem::transmute::<*const c_void, Sqlite3ColumnText>(p_ctxt),
                column_blob: std::mem::transmute::<*const c_void, Sqlite3ColumnBlob>(p_cblb),
                column_bytes: std::mem::transmute::<*const c_void, Sqlite3ColumnBytes>(p_cbyt),
                finalize: std::mem::transmute::<*const c_void, Sqlite3Finalize>(p_fin),
            })
        }
    }
}

impl Drop for WinSqlite3Api {
    fn drop(&mut self) {
        if !self.module.is_invalid() {
            unsafe {
                let _ = FreeLibrary(self.module);
            }
        }
    }
}

struct DbGuard<'a>(&'a WinSqlite3Api, *mut c_void);
impl Drop for DbGuard<'_> {
    fn drop(&mut self) {
        if !self.1.is_null() {
            unsafe {
                (self.0.close)(self.1);
            }
        }
    }
}

struct StmtGuard<'a>(&'a WinSqlite3Api, *mut c_void);
impl Drop for StmtGuard<'_> {
    fn drop(&mut self) {
        if !self.1.is_null() {
            unsafe {
                (self.0.finalize)(self.1);
            }
        }
    }
}

struct TempWpnCopy {
    base: PathBuf,
}

impl TempWpnCopy {
    fn create_from(src_db: &Path) -> Option<Self> {
        let dir = app_data_dir().unwrap_or_else(std::env::temp_dir);
        let _ = fs::create_dir_all(&dir);
        let seq = SNAPSHOT_SEQ.fetch_add(1, Ordering::Relaxed);
        let base = dir.join(format!("wpn_snapshot_{}_{seq}.db", std::process::id()));
        fs::copy(src_db, &base).ok()?;
        let src_str = src_db.to_string_lossy();
        let dst_str = base.to_string_lossy();
        let src_wal = PathBuf::from(format!("{src_str}-wal"));
        let dst_wal = PathBuf::from(format!("{dst_str}-wal"));
        if src_wal.is_file() {
            let _ = fs::copy(&src_wal, &dst_wal);
        } else {
            let _ = fs::remove_file(&dst_wal);
        }
        // Do not copy `-shm` from the live DB so winsqlite3 cleanly recovers WAL from `-wal`.
        let _ = fs::remove_file(format!("{dst_str}-shm"));
        Some(Self { base })
    }
}

impl Drop for TempWpnCopy {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.base);
        let base_str = self.base.to_string_lossy();
        for ext in ["-wal", "-shm"] {
            let _ = fs::remove_file(format!("{base_str}{ext}"));
        }
    }
}

struct DirWatchIo {
    buf: [u8; 8192],
    overlapped: OVERLAPPED,
}

struct DirWatch {
    _dir_guard: HandleGuard,
    _io_guard: HandleGuard,
    dir_handle: HANDLE,
    io_event: HANDLE,
    io: Box<DirWatchIo>,
    pending: bool,
}

impl DirWatch {
    fn open(path: &Path) -> Option<Self> {
        let wide_dir = to_wide_null(&path.to_string_lossy());
        let dir_raw = unsafe {
            CreateFileW(
                PCWSTR(wide_dir.as_ptr()),
                FILE_LIST_DIRECTORY.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
                None,
            )
        }
        .ok()?;
        let dir_guard = HandleGuard(dir_raw);
        let io_event = unsafe { CreateEventW(None, true, false, None) }.ok()?;
        let io_guard = HandleGuard(io_event);
        Some(Self {
            _dir_guard: dir_guard,
            _io_guard: io_guard,
            dir_handle: dir_raw,
            io_event,
            io: Box::new(DirWatchIo {
                buf: [0_u8; 8192],
                overlapped: OVERLAPPED {
                    hEvent: io_event,
                    ..Default::default()
                },
            }),
            pending: false,
        })
    }

    fn arm(&mut self) -> bool {
        if self.pending {
            return true;
        }
        unsafe {
            let _ = ResetEvent(self.io_event);
        }
        self.io.overlapped = OVERLAPPED {
            hEvent: self.io_event,
            ..Default::default()
        };
        let mut bytes_returned = 0_u32;
        let issued = unsafe {
            ReadDirectoryChangesW(
                self.dir_handle,
                self.io.buf.as_mut_ptr().cast(),
                self.io.buf.len() as u32,
                false,
                FILE_NOTIFY_CHANGE_FILE_NAME
                    | FILE_NOTIFY_CHANGE_LAST_WRITE
                    | FILE_NOTIFY_CHANGE_SIZE,
                Some(&mut bytes_returned),
                Some(&mut self.io.overlapped),
                None,
            )
        };
        if issued.is_ok() {
            self.pending = true;
            true
        } else {
            false
        }
    }

    fn collect_wpn_changed(&mut self) -> bool {
        if !self.pending {
            return false;
        }
        self.pending = false;
        let mut got = 0_u32;
        let ok = unsafe { GetOverlappedResult(self.dir_handle, &self.io.overlapped, &mut got, false) };
        if ok.is_err() || got == 0 {
            return false;
        }
        let buf = &self.io.buf[..got as usize];
        let mut offset = 0_usize;
        while offset + size_of::<FILE_NOTIFY_INFORMATION>() <= buf.len() {
            let info = unsafe { &*(buf.as_ptr().add(offset) as *const FILE_NOTIFY_INFORMATION) };
            if matches!(
                info.Action,
                FILE_ACTION_ADDED | FILE_ACTION_MODIFIED | FILE_ACTION_RENAMED_NEW_NAME
            ) {
                let name_offset = std::mem::offset_of!(FILE_NOTIFY_INFORMATION, FileName);
                let max_name_bytes = buf.len().saturating_sub(offset + name_offset);
                let name_u16_len = (info.FileNameLength as usize).min(max_name_bytes) / 2;
                let slice = unsafe { std::slice::from_raw_parts(info.FileName.as_ptr(), name_u16_len) };
                let lower = String::from_utf16_lossy(slice).to_ascii_lowercase();
                if lower.starts_with("wpndatabase.db") {
                    return true;
                }
            }
            if info.NextEntryOffset == 0 {
                break;
            }
            offset = offset.saturating_add(info.NextEntryOffset as usize);
        }
        false
    }
}

impl Drop for DirWatch {
    fn drop(&mut self) {
        if self.pending {
            self.pending = false;
            unsafe {
                let _ = CancelIoEx(self.dir_handle, None);
                let mut got = 0_u32;
                let _ = GetOverlappedResult(self.dir_handle, &self.io.overlapped, &mut got, true);
            }
        }
    }
}

struct CachedAppSkin {
    aumid: String,
    accent_rgb: [u8; 3],
    icon: Option<DecodedArtwork>,
}

fn is_chat_popup_exe(exe_lower: &str) -> bool {
    matches!(
        exe_lower,
        "zalo.exe"
            | "telegram.exe"
            | "unigram.exe"
            | "messenger.exe"
            | "whatsapp.exe"
            | "viber.exe"
            | "discord.exe"
            | "slack.exe"
            | "teams.exe"
            | "ms-teams.exe"
    )
}

fn is_browser_or_mail_popup_exe(exe_lower: &str) -> bool {
    matches!(
        exe_lower,
        "chrome.exe" | "msedge.exe" | "firefox.exe" | "outlook.exe" | "olk.exe"
    )
}

fn read_hwnd_exe_path(hwnd: HWND) -> String {
    let mut pid = 0_u32;
    let _ = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 || pid == std::process::id() {
        return String::new();
    }
    let Ok(proc_h) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }) else {
        return String::new();
    };
    let _guard = HandleGuard(proc_h);
    let mut buf = [0_u16; 520];
    let mut len = buf.len() as u32;
    let ok = unsafe {
        QueryFullProcessImageNameW(
            proc_h,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
    };
    if ok.is_ok() && len > 0 {
        String::from_utf16_lossy(&buf[..len as usize])
    } else {
        String::new()
    }
}

fn exe_basename_lower(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default()
}

unsafe extern "system" fn banner_show_event_proc(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    if hwnd.is_invalid() || id_object != 0 || id_child != 0 {
        return;
    }
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() || unsafe { IsIconic(hwnd) }.as_bool() {
        return;
    }
    let mut rc = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut rc) }.is_err() {
        return;
    }
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    if !(180..=720).contains(&w) || !(48..=360).contains(&h) {
        return;
    }

    let mut cls_buf = [0_u16; 96];
    let cls_len = unsafe { GetClassNameW(hwnd, &mut cls_buf) }.max(0) as usize;
    let class_name = String::from_utf16_lossy(&cls_buf[..cls_len]);
    let is_core = class_name == "Windows.UI.Core.CoreWindow";

    let exe_path = read_hwnd_exe_path(hwnd);
    let exe_lower = exe_basename_lower(&exe_path);
    if exe_lower.is_empty() {
        return;
    }

    let candidate = if is_core {
        if exe_lower != "shellexperiencehost.exe" {
            return;
        }
        Some(BannerCandidate {
            hwnd_raw: hwnd.0 as isize,
            exe_path,
            is_core_window: true,
        })
    } else {
        if !is_chat_popup_exe(&exe_lower) && !is_browser_or_mail_popup_exe(&exe_lower) {
            return;
        }
        let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32;
        let ex_style = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32;
        if (style & WS_THICKFRAME.0) != 0 {
            return;
        }
        let floating = (ex_style & (WS_EX_TOPMOST.0 | WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0))
            != 0
            || ((style & WS_POPUP.0) != 0 && (style & WS_CAPTION.0) == 0);
        if !floating {
            return;
        }
        let mon_h = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        let mut mi = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !unsafe { GetMonitorInfoW(mon_h, &mut mi) }.as_bool() {
            return;
        }
        let m = mi.rcMonitor;
        let in_toast_corner = (rc.bottom >= m.bottom - 500 && rc.right >= m.right - 800)
            || (rc.top <= m.top + 380 && rc.right >= m.right - 800);
        if !in_toast_corner {
            return;
        }
        Some(BannerCandidate {
            hwnd_raw: hwnd.0 as isize,
            exe_path,
            is_core_window: false,
        })
    };

    if let Some(cand) = candidate
        && let Some(lock) = BANNER_HOOK_SINK.get()
        && let Ok(guard) = lock.lock()
        && let Some(sink) = guard.as_ref()
        && sink.tx.send(cand).is_ok()
    {
        unsafe {
            let _ = SetEvent(HANDLE(sink.wake_event_raw as *mut c_void));
        }
    }
}

fn notification_worker_loop(
    hwnd_raw: isize,
    stop_raw: isize,
    wake_raw: isize,
    scan_flag: Arc<AtomicBool>,
    icons_flag: Arc<AtomicBool>,
    event_tx: Sender<NotificationWorkerEvent>,
    banner_rx: Receiver<BannerCandidate>,
) {
    let _com = ComStaGuard::init();
    let wic: Option<IWICImagingFactory> =
        unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok();
    let uia: Option<IUIAutomation> =
        unsafe { CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER) }.ok();
    let Some(sqlite) = WinSqlite3Api::load() else {
        return;
    };
    let Some(wpn_dir) = wpn_notifications_dir() else {
        return;
    };
    let db_path = wpn_dir.join("wpndatabase.db");
    let stop_event = HANDLE(stop_raw as *mut c_void);
    let wake_event = HANDLE(wake_raw as *mut c_void);

    let mut last_id = 0_i64;
    let mut known_apps_cache = Vec::new();
    if db_path.is_file() {
        let (max_id, apps) = read_initial_wpn_state(&sqlite, &db_path);
        last_id = max_id;
        if !apps.is_empty() {
            known_apps_cache = apps.clone();
            let _ = event_tx.send(NotificationWorkerEvent::KnownApps(apps));
            notify_ui(hwnd_raw);
        }
    }

    let Some(mut watcher) = DirWatch::open(&wpn_dir) else {
        return;
    };
    let mut skin_cache: Vec<CachedAppSkin> = Vec::with_capacity(MAX_APP_ICON_CACHE);
    let mut recent_dedup: Vec<(String, Instant)> = Vec::with_capacity(24);
    let mut fallback_seq: i64 = -1;

    loop {
        if !watcher.arm() {
            break;
        }
        let handles = [stop_event, watcher.io_event, wake_event];
        let wait = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
        if wait.0 == 0 || (wait.0 != 1 && wait.0 != 2) {
            break;
        }
        let woke_by_dir = wait.0 == 1;
        if woke_by_dir {
            if !watcher.collect_wpn_changed() {
                continue;
            }
            let _ = watcher.arm();
        }
        if scan_flag.swap(false, Ordering::AcqRel) {
            let apps = scan_all_installed_apps(&sqlite, &db_path);
            if !apps.is_empty() {
                known_apps_cache = apps.clone();
            }
            let _ = event_tx.send(NotificationWorkerEvent::KnownApps(apps));
            notify_ui(hwnd_raw);
        } else if icons_flag.swap(false, Ordering::AcqRel)
            && db_path.is_file()
            && let Some((_copy, db)) = open_snapshot_db(&sqlite, &db_path)
        {
            let apps = query_known_apps(&sqlite, db.1, true);
            if !apps.is_empty() {
                known_apps_cache = apps.clone();
            }
            let _ = event_tx.send(NotificationWorkerEvent::KnownApps(apps));
            notify_ui(hwnd_raw);
        }

        let mut candidates = Vec::new();
        while let Ok(c) = banner_rx.try_recv() {
            candidates.push(c);
        }

        // Brief wait (50 ms) for Windows to flush WAL frames or popup animation before reading wpndatabase.db.
        thread::sleep(Duration::from_millis(50));
        while let Ok(c) = banner_rx.try_recv() {
            candidates.push(c);
        }

        let mut batch = Vec::new();
        if db_path.is_file() {
            let (mut next_id, mut rows, mut apps) = read_new_wpn_toasts(&sqlite, &db_path, last_id);
            if rows.is_empty() && woke_by_dir && candidates.is_empty() {
                thread::sleep(Duration::from_millis(110));
                let retry = read_new_wpn_toasts(&sqlite, &db_path, last_id);
                next_id = retry.0;
                rows = retry.1;
                if apps.is_empty() {
                    apps = retry.2;
                }
            }
            if next_id > last_id {
                last_id = next_id;
            }
            if !apps.is_empty() {
                known_apps_cache = apps.clone();
                let _ = event_tx.send(NotificationWorkerEvent::KnownApps(apps));
            }
            for row in rows {
                let Some((title, body)) = parse_toast_xml(&row.payload_xml) else {
                    continue;
                };
                remember_dedup(&mut recent_dedup, &title, &body);
                let app_name = resolve_app_display_name(&row.aumid, &row.asset_name);
                remember_dedup(&mut recent_dedup, &app_name, &title);
                let (accent_rgb, icon) = resolve_or_cache_skin(
                    &mut skin_cache,
                    &row.aumid,
                    &row.asset_icon,
                    wic.as_ref(),
                );
                batch.push(AppNotificationPayload {
                    db_id: row.db_id,
                    aumid: row.aumid,
                    app_name,
                    title,
                    body,
                    accent_rgb,
                    arrival_ticks: row.arrival_ticks,
                    icon,
                });
            }
        }

        for cand in candidates {
            if let Some(payload) = process_banner_candidate(
                &cand,
                uia.as_ref(),
                &known_apps_cache,
                &mut recent_dedup,
                &mut skin_cache,
                wic.as_ref(),
                &mut fallback_seq,
            ) {
                batch.push(payload);
            }
        }

        if !batch.is_empty() {
            let _ = event_tx.send(NotificationWorkerEvent::NewBatch(batch));
            notify_ui(hwnd_raw);
        }
    }
}

fn remember_dedup(cache: &mut Vec<(String, Instant)>, a: &str, b: &str) {
    let now = Instant::now();
    cache.retain(|(_, t)| now.saturating_duration_since(*t) < Duration::from_secs(6));
    let key = format!(
        "{}|{}",
        a.trim().to_ascii_lowercase(),
        b.trim().to_ascii_lowercase()
    );
    if !cache.iter().any(|(k, _)| k == &key) {
        if cache.len() >= 24 {
            cache.remove(0);
        }
        cache.push((key, now));
    }
}

fn is_recently_seen(cache: &mut Vec<(String, Instant)>, a: &str, b: &str) -> bool {
    let now = Instant::now();
    cache.retain(|(_, t)| now.saturating_duration_since(*t) < Duration::from_secs(6));
    let key = format!(
        "{}|{}",
        a.trim().to_ascii_lowercase(),
        b.trim().to_ascii_lowercase()
    );
    cache.iter().any(|(k, _)| k == &key)
}

fn is_pua_or_symbol_only(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| {
            ('\u{E000}'..='\u{F8FF}').contains(&c)
                || ('\u{F0000}'..='\u{10FFFF}').contains(&c)
                || matches!(c, '×' | '✕' | '✖' | '•' | '·' | '—')
        })
}

fn is_single_ascii_glyph(s: &str) -> bool {
    let mut chars = s.chars();
    matches!((chars.next(), chars.next()), (Some(c), None) if c.is_ascii_alphabetic() || c.is_ascii_punctuation())
}

fn has_icon_attribute(el: &IUIAutomationElement) -> bool {
    let has_kw = |raw: windows::core::Result<windows::core::BSTR>| {
        raw.ok().is_some_and(|b| {
            let l = b.to_string().to_ascii_lowercase();
            l.contains("icon") || l.contains("close") || l.contains("btn") || l.contains("button")
        })
    };
    unsafe { has_kw(el.CurrentClassName()) || has_kw(el.CurrentAutomationId()) }
}

fn has_compact_button_ancestor(
    walker: Option<&IUIAutomationTreeWalker>,
    el: &IUIAutomationElement,
    char_len: usize,
) -> bool {
    let Some(w) = walker else { return false };
    let mut cur = el.clone();
    for _ in 0..3 {
        let Ok(parent) = (unsafe { w.GetParentElement(&cur) }) else { break };
        if unsafe { parent.CurrentControlType() }.ok() == Some(UIA_ButtonControlTypeId) {
            let small_btn = unsafe { parent.CurrentBoundingRectangle() }
                .is_ok_and(|r| (r.right - r.left) <= 96 && (r.bottom - r.top) <= 64);
            if char_len <= 4 || small_btn {
                return true;
            }
        }
        cur = parent;
    }
    false
}

fn is_uia_icon_or_hidden_text(
    walker: Option<&IUIAutomationTreeWalker>,
    el: &IUIAutomationElement,
    win_rect: RECT,
    clean: &str,
) -> bool {
    if clean.is_empty() || is_pua_or_symbol_only(clean) {
        return true;
    }
    if unsafe { el.CurrentIsOffscreen() }.is_ok_and(|b| b.as_bool()) {
        return true;
    }
    let Ok(rc) = (unsafe { el.CurrentBoundingRectangle() }) else {
        return has_compact_button_ancestor(walker, el, clean.chars().count());
    };
    if rc.right <= rc.left || rc.bottom <= rc.top {
        return true;
    }
    let char_len = clean.chars().count();
    if has_compact_button_ancestor(walker, el, char_len) {
        return true;
    }
    char_len == 1
        && ((rc.right - rc.left <= 30
            && rc.bottom - rc.top <= 30
            && rc.left >= (win_rect.left + win_rect.right) / 2
            && rc.bottom <= win_rect.top + 60)
            || has_icon_attribute(el))
}

fn read_uia_banner_texts(
    uia: Option<&IUIAutomation>,
    hwnd: HWND,
) -> (String, Vec<String>) {
    let Some(auto) = uia else {
        return (String::new(), Vec::new());
    };
    let Ok(root) = (unsafe { auto.ElementFromHandle(hwnd) }) else {
        return (String::new(), Vec::new());
    };
    let win_name = unsafe { root.CurrentName() }
        .map(|b| b.to_string().trim().to_string())
        .unwrap_or_default();
    let prop_val = VARIANT::from(UIA_TextControlTypeId.0);
    let Ok(cond) = (unsafe { auto.CreatePropertyCondition(UIA_ControlTypePropertyId, &prop_val) })
    else {
        return (win_name, Vec::new());
    };
    let Ok(arr) = (unsafe { root.FindAll(TreeScope_Descendants, &cond) }) else {
        return (win_name, Vec::new());
    };
    let mut win_rect = RECT::default();
    let _ = unsafe { GetWindowRect(hwnd, &mut win_rect) };
    let walker = unsafe { auto.ControlViewWalker() }.ok();
    let count = unsafe { arr.Length() }.unwrap_or(0).min(24);
    let mut lines = Vec::new();
    for i in 0..count {
        let Ok(el) = (unsafe { arr.GetElement(i) }) else { continue };
        let Ok(bstr) = (unsafe { el.CurrentName() }) else { continue };
        let clean = bstr.to_string().split_whitespace().collect::<Vec<_>>().join(" ");
        if !is_uia_icon_or_hidden_text(walker.as_ref(), &el, win_rect, &clean)
            && !lines.iter().any(|prev: &String| prev == &clean)
        {
            lines.push(clean);
        }
    }
    (win_name, lines)
}

fn is_uia_noise_line(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    line.is_empty()
        || is_pua_or_symbol_only(line)
        || matches!(
            lower.as_str(),
            "new notification"
                | "thông báo mới"
                | "thong bao moi"
                | "close"
                | "dismiss"
                | "settings"
                | "đóng"
                | "bỏ qua"
                | "cài đặt"
                | "now"
                | "vừa xong"
                | "clear notification"
                | "send"
                | "gửi"
        )
}

pub fn parse_uia_toast_lines(
    app_hint: &str,
    win_name: &str,
    text_lines: &[String],
    allow_chat_generic_fallback: bool,
) -> Option<(String, String, String)> {
    let win_lower = win_name.trim().to_ascii_lowercase();
    if matches!(
        win_lower.as_str(),
        "start" | "search" | "quick settings" | "notification center" | "action center"
    ) {
        return None;
    }

    let filtered: Vec<String> = text_lines
        .iter()
        .map(|l| l.trim().to_string())
        .filter(|t| !is_uia_noise_line(t))
        .collect();

    let hint_trimmed = app_hint.trim();
    if !hint_trimmed.is_empty() {
        let mut idx = 0_usize;
        let mut app_name = hint_trimmed.to_string();
        if !filtered.is_empty()
            && (filtered[0].eq_ignore_ascii_case("shellexperiencehost")
                || filtered[0].eq_ignore_ascii_case(hint_trimmed))
        {
            idx = 1;
        }
        if filtered.len() > idx {
            let title = filtered[idx].clone();
            let mut end = filtered.len();
            if allow_chat_generic_fallback {
                while end > idx + 2 && is_single_ascii_glyph(&filtered[end - 1]) {
                    end -= 1;
                }
            }
            let body = if end > idx + 1 {
                filtered[idx + 1..end].join("\n")
            } else {
                String::new()
            };
            return Some((app_name, title, body));
        }
        if allow_chat_generic_fallback {
            if app_name.eq_ignore_ascii_case("Thông báo") && !win_name.trim().is_empty() {
                app_name = win_name.trim().to_string();
            }
            return Some((
                app_name,
                String::from("Có tin nhắn / thông báo mới"),
                String::from("Bấm để mở ứng dụng"),
            ));
        }
        return None;
    }

    // Windows 11 CoreWindow toast: [AppName, Title, Body...] or derive app from win_name.
    let from_win = win_name
        .strip_prefix("Notification from ")
        .or_else(|| win_name.strip_prefix("Thông báo mới từ "))
        .or_else(|| win_name.strip_prefix("Thông báo từ "))
        .map(str::trim)
        .filter(|s| !s.is_empty());

    if filtered.len() >= 2 {
        if let Some(win_app) = from_win {
            let title = if filtered[0].eq_ignore_ascii_case(win_app) {
                filtered.get(1)?.clone()
            } else {
                filtered[0].clone()
            };
            let start = usize::from(filtered[0].eq_ignore_ascii_case(win_app)) + 1;
            let body = filtered.get(start..).unwrap_or(&[]).join("\n");
            return Some((win_app.to_string(), title, body));
        }
        let app_name = filtered[0].clone();
        let title = filtered[1].clone();
        let body = if filtered.len() >= 3 {
            filtered[2..].join("\n")
        } else {
            String::new()
        };
        return Some((app_name, title, body));
    }
    None
}

fn match_known_aumid_by_name<'a>(app_name: &str, known_apps: &'a [KnownNotifyApp]) -> Option<&'a str> {
    let needle = app_name.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return None;
    }
    known_apps
        .iter()
        .find(|a| {
            let dn = a.display_name.to_ascii_lowercase();
            let id = a.aumid.to_ascii_lowercase();
            dn == needle || dn.contains(&needle) || id.contains(&needle)
        })
        .map(|a| a.aumid.as_str())
}

fn process_banner_candidate(
    cand: &BannerCandidate,
    uia: Option<&IUIAutomation>,
    known_apps: &[KnownNotifyApp],
    recent_dedup: &mut Vec<(String, Instant)>,
    skin_cache: &mut Vec<CachedAppSkin>,
    wic: Option<&IWICImagingFactory>,
    fallback_seq: &mut i64,
) -> Option<AppNotificationPayload> {
    let hwnd = HWND(cand.hwnd_raw as *mut c_void);
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
        return None;
    }
    let hwnd_key = format!("hwnd:{}", cand.hwnd_raw);
    if is_recently_seen(recent_dedup, &hwnd_key, "") {
        return None;
    }

    let (mut win_name, mut lines) = read_uia_banner_texts(uia, hwnd);
    if !cand.is_core_window && lines.len() <= 1 {
        thread::sleep(Duration::from_millis(90));
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return None;
        }
        let retry = read_uia_banner_texts(uia, hwnd);
        win_name = retry.0;
        lines = retry.1;
    }

    let exe_lower = exe_basename_lower(&cand.exe_path);
    let app_hint = if cand.is_core_window {
        String::new()
    } else {
        resolve_app_display_name(&cand.exe_path, "")
    };
    let allow_chat_fallback = !cand.is_core_window && is_chat_popup_exe(&exe_lower);
    let (app_name, title, body) =
        parse_uia_toast_lines(&app_hint, &win_name, &lines, allow_chat_fallback)?;

    if is_recently_seen(recent_dedup, &title, &body)
        || is_recently_seen(recent_dedup, &app_name, &title)
    {
        return None;
    }
    remember_dedup(recent_dedup, &hwnd_key, "");
    remember_dedup(recent_dedup, &title, &body);
    remember_dedup(recent_dedup, &app_name, &title);

    let aumid = if cand.is_core_window {
        match_known_aumid_by_name(&app_name, known_apps)
            .map(str::to_string)
            .unwrap_or_else(|| app_name.clone())
    } else {
        cand.exe_path.clone()
    };
    let (accent_rgb, icon) = resolve_or_cache_skin(skin_cache, &aumid, "", wic);
    let db_id = *fallback_seq;
    *fallback_seq -= 1;

    Some(AppNotificationPayload {
        db_id,
        aumid,
        app_name,
        title,
        body,
        accent_rgb,
        arrival_ticks: crate::state::current_windows_filetime_ticks(),
        icon,
    })
}

fn wpn_notifications_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let p = PathBuf::from(base)
        .join("Microsoft")
        .join("Windows")
        .join("Notifications");
    p.is_dir().then_some(p)
}

struct RawToastRow {
    db_id: i64,
    aumid: String,
    payload_xml: String,
    arrival_ticks: i64,
    asset_name: String,
    asset_icon: String,
}

fn open_snapshot_db<'a>(sqlite: &'a WinSqlite3Api, src_db: &Path) -> Option<(TempWpnCopy, DbGuard<'a>)> {
    let copy = TempWpnCopy::create_from(src_db)?;
    let path_c = CString::new(copy.base.to_string_lossy().as_ref()).ok()?;
    let mut db_ptr: *mut c_void = std::ptr::null_mut();
    let rc = unsafe {
        (sqlite.open_v2)(
            path_c.as_ptr(),
            &mut db_ptr,
            SQLITE_OPEN_READWRITE,
            std::ptr::null(),
        )
    };
    if rc != SQLITE_OK || db_ptr.is_null() {
        return None;
    }
    Some((copy, DbGuard(sqlite, db_ptr)))
}

fn read_col_string(sqlite: &WinSqlite3Api, stmt: *mut c_void, col: c_int) -> String {
    let ptr = unsafe { (sqlite.column_text)(stmt, col) };
    if ptr.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(ptr as *const c_char) }
        .to_string_lossy()
        .into_owned()
}

fn read_col_blob_utf8(sqlite: &WinSqlite3Api, stmt: *mut c_void, col: c_int) -> String {
    let ptr = unsafe { (sqlite.column_blob)(stmt, col) };
    let len = unsafe { (sqlite.column_bytes)(stmt, col) };
    if ptr.is_null() || len <= 0 {
        return String::new();
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    String::from_utf8_lossy(slice).into_owned()
}

fn read_initial_wpn_state(sqlite: &WinSqlite3Api, src_db: &Path) -> (i64, Vec<KnownNotifyApp>) {
    let Some((_copy, db)) = open_snapshot_db(sqlite, src_db) else {
        return (0, Vec::new());
    };
    let mut max_id = 0_i64;
    if let Ok(sql) = CString::new("SELECT COALESCE(MAX(Id), 0) FROM Notification WHERE LOWER(Type) = 'toast';") {
        let mut stmt: *mut c_void = std::ptr::null_mut();
        if unsafe { (sqlite.prepare_v2)(db.1, sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut()) }
            == SQLITE_OK
        {
            let _guard = StmtGuard(sqlite, stmt);
            if unsafe { (sqlite.step)(stmt) } == SQLITE_ROW {
                max_id = unsafe { (sqlite.column_int64)(stmt, 0) };
            }
        }
    }
    let apps = query_known_apps(sqlite, db.1, false);
    (max_id, apps)
}

fn read_new_wpn_toasts(
    sqlite: &WinSqlite3Api,
    src_db: &Path,
    after_id: i64,
) -> (i64, Vec<RawToastRow>, Vec<KnownNotifyApp>) {
    let Some((_copy, db)) = open_snapshot_db(sqlite, src_db) else {
        return (after_id, Vec::new(), Vec::new());
    };
    let mut max_id = after_id;
    let mut rows = Vec::new();
    let query = "SELECT n.Id, nh.PrimaryId, n.Payload, n.ArrivalTime, \
                 COALESCE(ha_name.AssetValue, ''), COALESCE(ha_icon.AssetValue, '') \
                 FROM Notification n \
                 INNER JOIN NotificationHandler nh ON nh.RecordId = n.HandlerId \
                 LEFT JOIN HandlerAssets ha_name ON ha_name.HandlerId = nh.RecordId AND ha_name.AssetKey = 'DisplayName' \
                 LEFT JOIN HandlerAssets ha_icon ON ha_icon.HandlerId = nh.RecordId AND ha_icon.AssetKey = 'IconUri' \
                 WHERE n.Id > ?1 AND LOWER(n.Type) = 'toast' \
                 ORDER BY n.Id ASC LIMIT 15;";
    if let Ok(sql) = CString::new(query) {
        let mut stmt: *mut c_void = std::ptr::null_mut();
        if unsafe { (sqlite.prepare_v2)(db.1, sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut()) }
            == SQLITE_OK
        {
            let _guard = StmtGuard(sqlite, stmt);
            unsafe {
                let _ = (sqlite.bind_int64)(stmt, 1, after_id);
            }
            while unsafe { (sqlite.step)(stmt) } == SQLITE_ROW {
                let db_id = unsafe { (sqlite.column_int64)(stmt, 0) };
                if db_id > max_id {
                    max_id = db_id;
                }
                let aumid = read_col_string(sqlite, stmt, 1);
                let payload_xml = read_col_blob_utf8(sqlite, stmt, 2);
                let arrival_ticks = unsafe { (sqlite.column_int64)(stmt, 3) };
                let asset_name = read_col_string(sqlite, stmt, 4);
                let asset_icon = read_col_string(sqlite, stmt, 5);
                if !aumid.trim().is_empty() {
                    rows.push(RawToastRow {
                        db_id,
                        aumid,
                        payload_xml,
                        arrival_ticks,
                        asset_name,
                        asset_icon,
                    });
                }
            }
        }
    }
    let apps = if rows.is_empty() {
        Vec::new()
    } else {
        query_known_apps(sqlite, db.1, false)
    };
    (max_id, rows, apps)
}

fn query_known_apps(
    sqlite: &WinSqlite3Api,
    db: *mut c_void,
    load_icons: bool,
) -> Vec<KnownNotifyApp> {
    let mut apps = Vec::new();
    let sql_str = "SELECT nh.PrimaryId, COALESCE(ha.AssetValue, ''), COALESCE(hi.AssetValue, '') \
                   FROM NotificationHandler nh \
                   LEFT JOIN HandlerAssets ha ON ha.HandlerId = nh.RecordId AND ha.AssetKey = 'DisplayName' \
                   LEFT JOIN HandlerAssets hi ON hi.HandlerId = nh.RecordId AND hi.AssetKey = 'IconUri' \
                   WHERE EXISTS (SELECT 1 FROM Notification n WHERE n.HandlerId = nh.RecordId AND LOWER(n.Type) = 'toast') \
                   OR ( \
                       EXISTS (SELECT 1 FROM HandlerSettings hs WHERE hs.HandlerId = nh.RecordId AND hs.SettingKey = 's:toast' AND hs.Value = 1) \
                       AND ( \
                           nh.HandlerType = 'app:desktop' \
                           OR ( \
                               nh.HandlerType = 'app:immersive' \
                               AND nh.PrimaryId NOT LIKE 'MicrosoftWindows.%' \
                               AND nh.PrimaryId NOT LIKE 'Windows.%' \
                               AND nh.PrimaryId NOT LIKE 'Microsoft.LockApp%' \
                               AND nh.PrimaryId NOT LIKE 'Microsoft.ECApp%' \
                               AND nh.PrimaryId NOT LIKE 'Microsoft.Win32WebViewHost%' \
                               AND nh.PrimaryId NOT LIKE 'Microsoft.Windows.%' \
                               AND nh.PrimaryId NOT LIKE 'Microsoft.UI.%' \
                               AND nh.PrimaryId NOT LIKE 'Microsoft.AccountsControl%' \
                               AND nh.PrimaryId NOT LIKE 'Microsoft.BioEnrollment%' \
                               AND nh.PrimaryId NOT LIKE 'Microsoft.CredDialogHost%' \
                               AND nh.PrimaryId NOT LIKE 'c:%' \
                           ) \
                       ) \
                       AND nh.PrimaryId NOT LIKE 'NotifyIconGeneratedAumid_%' \
                       AND nh.PrimaryId NOT LIKE 'Microsoft.ConnectedDevicePlatform.%' \
                       AND LOWER(nh.PrimaryId) != 'consentcoordinator' \
                   ) \
                   ORDER BY nh.ModifiedTime DESC LIMIT 120;";
    let Ok(sql) = CString::new(sql_str) else {
        return apps;
    };
    let mut stmt: *mut c_void = std::ptr::null_mut();
    if unsafe { (sqlite.prepare_v2)(db, sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut()) }
        != SQLITE_OK
    {
        return apps;
    }
    let _guard = StmtGuard(sqlite, stmt);
    let wic: Option<IWICImagingFactory> = if load_icons {
        unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok()
    } else {
        None
    };
    while unsafe { (sqlite.step)(stmt) } == SQLITE_ROW {
        let aumid = read_col_string(sqlite, stmt, 0);
        let asset_name = read_col_string(sqlite, stmt, 1);
        let asset_icon = read_col_string(sqlite, stmt, 2);
        let trimmed = aumid.trim();
        if trimmed.is_empty() || apps.iter().any(|a: &KnownNotifyApp| a.aumid.eq_ignore_ascii_case(trimmed)) {
            continue;
        }
        let mut display_name = resolve_app_display_name(trimmed, &asset_name);
        if load_icons
            && (display_name.eq_ignore_ascii_case("App")
                || display_name == "Thông báo"
                || display_name.contains('.'))
        {
            let apps_folder = format!("shell:AppsFolder\\{trimmed}");
            if let Some(shell_name) = load_shell_item_display_name(&apps_folder) {
                display_name = shell_name;
            }
        }
        let icon = if load_icons {
            extract_app_icon(trimmed, &asset_icon, wic.as_ref())
        } else {
            None
        };
        apps.push(KnownNotifyApp {
            aumid: trimmed.to_string(),
            display_name,
            icon,
        });
    }
    apps
}

pub fn resolve_app_display_name(aumid: &str, asset_name: &str) -> String {
    let clean_asset = asset_name.trim();
    if !clean_asset.is_empty() && !clean_asset.starts_with("ms-resource:") {
        return clean_asset.to_string();
    }
    let lower = aumid.to_ascii_lowercase();
    if lower.contains("zalo") {
        return String::from("Zalo");
    }
    if lower.contains("discord") {
        return String::from("Discord");
    }
    if lower.contains("telegram") || lower.contains("unigram") {
        return String::from("Telegram");
    }
    if lower.contains("viber") {
        return String::from("Viber");
    }
    if lower.contains("messenger") {
        return String::from("Messenger");
    }
    if lower.contains("whatsapp") {
        return String::from("WhatsApp");
    }
    if lower.contains("teams") {
        return String::from("Microsoft Teams");
    }
    if lower.contains("outlook") {
        return String::from("Outlook");
    }
    if lower.contains("slack") {
        return String::from("Slack");
    }
    if lower.contains("windowsstore") {
        return String::from("Microsoft Store");
    }
    let mapped = friendly_source_name(aumid);
    if !mapped.is_empty() {
        return mapped;
    }
    String::from("Thông báo")
}

pub fn parse_toast_xml(xml: &str) -> Option<(String, String)> {
    let trimmed = xml.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(toast_open) = find_tag_header(trimmed, "toast")
        && toast_open.to_ascii_lowercase().contains("suppresspopup=\"true\"")
    {
        return None;
    }

    let mut lines: Vec<String> = Vec::new();
    let mut cursor = trimmed;
    while let Some(start) = cursor.find("<text") {
        let rest = &cursor[start + 5..];
        let Some(tag_end) = rest.find('>') else {
            break;
        };
        if rest[..tag_end].ends_with('/') {
            cursor = &rest[tag_end + 1..];
            continue;
        }
        let body_start = &rest[tag_end + 1..];
        let Some(close_idx) = body_start.find("</text>") else {
            break;
        };
        let raw_inner = &body_start[..close_idx];
        let decoded = decode_xml_text(raw_inner);
        let clean = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
        if !clean.is_empty() {
            lines.push(clean);
        }
        cursor = &body_start[close_idx + 7..];
        if lines.len() >= 3 {
            break;
        }
    }

    if lines.is_empty() {
        return None;
    }
    let title = lines[0].clone();
    let body = if lines.len() >= 2 {
        lines[1..].join("\n")
    } else {
        String::new()
    };
    Some((title, body))
}

fn find_tag_header<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let pattern = format!("<{tag}");
    let idx = xml.find(&pattern)?;
    let after = &xml[idx..];
    let end = after.find('>')?;
    Some(&after[..end])
}

fn decode_xml_text(raw: &str) -> String {
    let inner = raw
        .trim()
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
        .unwrap_or(raw);
    let mut out = String::with_capacity(inner.len());
    let mut rest = inner;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        let after = &rest[amp + 1..];
        if let Some(semi) = after.find(';')
            && semi <= 10
        {
            let entity = &after[..semi];
            let ch = match entity {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                    u32::from_str_radix(&entity[2..], 16).ok().and_then(char::from_u32)
                }
                _ if entity.starts_with('#') => entity[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            };
            if let Some(c) = ch {
                out.push(c);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = after;
    }
    out.push_str(rest);
    out
}

pub fn app_signature_rgb(aumid: &str) -> [u8; 3] {
    let lower = aumid.to_ascii_lowercase();
    if lower.contains("zalo") {
        return [0, 145, 255];
    }
    if lower.contains("discord") {
        return [88, 101, 242];
    }
    if lower.contains("messenger") || lower.contains("facebook") {
        return [0, 132, 255];
    }
    if lower.contains("telegram") || lower.contains("unigram") {
        return [42, 171, 238];
    }
    if lower.contains("viber") {
        return [115, 96, 242];
    }
    if lower.contains("whatsapp") {
        return [37, 211, 102];
    }
    if lower.contains("spotify") {
        return [30, 215, 96];
    }
    if lower.contains("teams") {
        return [98, 100, 167];
    }
    if lower.contains("outlook") {
        return [15, 108, 189];
    }
    if lower.contains("slack") {
        return [224, 30, 90];
    }
    if lower.contains("chrome") {
        return [66, 133, 244];
    }
    if lower.contains("msedge") || lower.contains("edge") {
        return [0, 120, 212];
    }
    [102, 198, 255]
}

fn resolve_or_cache_skin(
    cache: &mut Vec<CachedAppSkin>,
    aumid: &str,
    asset_icon: &str,
    wic: Option<&IWICImagingFactory>,
) -> ([u8; 3], Option<DecodedArtwork>) {
    if let Some(pos) = cache.iter().position(|e| e.aumid.eq_ignore_ascii_case(aumid)) {
        let entry = cache.remove(pos);
        let res = (entry.accent_rgb, entry.icon.clone());
        cache.push(entry);
        return res;
    }

    let icon = extract_app_icon(aumid, asset_icon, wic);
    let accent_rgb = icon
        .as_ref()
        .and_then(extract_dominant_rgb_u8)
        .unwrap_or_else(|| app_signature_rgb(aumid));

    if cache.len() >= MAX_APP_ICON_CACHE {
        cache.remove(0);
    }
    cache.push(CachedAppSkin {
        aumid: aumid.to_string(),
        accent_rgb,
        icon: icon.clone(),
    });
    (accent_rgb, icon)
}

fn extract_dominant_rgb_u8(art: &DecodedArtwork) -> Option<[u8; 3]> {
    let mut best_score = 0.0_f32;
    let mut best_rgb = [0_u8; 3];
    for px in art.bgra.as_chunks::<4>().0 {
        let a = px[3] as f32 / 255.0;
        if a < 0.35 {
            continue;
        }
        let b = (px[0] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let g = (px[1] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let r = (px[2] as f32 / 255.0 / a).clamp(0.0, 1.0);
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let sat = if max_c > 0.02 { (max_c - min_c) / max_c } else { 0.0 };
        let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        if luma < 0.14 || sat < 0.20 {
            continue;
        }
        let score = sat * (0.45 + max_c) * a;
        if score > best_score {
            best_score = score;
            best_rgb = [
                (r * 255.0).round() as u8,
                (g * 255.0).round() as u8,
                (b * 255.0).round() as u8,
            ];
        }
    }
    (best_score > 0.10).then_some(best_rgb)
}

fn normalize_asset_icon_path(raw: &str) -> Option<PathBuf> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix("file:///") {
        let win_path = rest.replace('/', "\\");
        return (!win_path.is_empty()).then(|| PathBuf::from(win_path));
    }
    if let Some(rest) = trimmed.strip_prefix("file://") {
        let win_path = rest.replace('/', "\\");
        return (!win_path.is_empty()).then(|| PathBuf::from(win_path));
    }
    Some(PathBuf::from(trimmed))
}

fn load_shell_item_display_name(parsing_name: &str) -> Option<String> {
    let wide = to_wide_null(parsing_name);
    let item: IShellItem =
        unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) }.ok()?;
    shell_item_display_name(&item, SIGDN_NORMALDISPLAY)
}

fn shell_item_display_name(item: &IShellItem, flags: SIGDN) -> Option<String> {
    let pwstr = unsafe { item.GetDisplayName(flags) }.ok()?;
    let name = unsafe { pwstr.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(pwstr.0.cast())) };
    name.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

fn is_noise_installed_app(aumid: &str, display_name: &str) -> bool {
    let id = aumid.to_ascii_lowercase();
    let name = display_name.to_ascii_lowercase();
    name.starts_with("ms-resource:")
        || name.starts_with("uninstall")
        || name.starts_with("gỡ cài đặt")
        || name.ends_with(".url")
        || id.starts_with("microsoftwindows.")
        || id.starts_with("windows.")
        || id.starts_with("microsoft.lockapp")
        || id.starts_with("microsoft.ecapp")
        || id.starts_with("microsoft.win32webviewhost")
        || id.starts_with("microsoft.windows.")
        || id.starts_with("microsoft.ui.")
        || id.starts_with("microsoft.accountscontrol")
        || id.starts_with("microsoft.bioenrollment")
        || id.starts_with("microsoft.creddialoghost")
        || id.starts_with("notifyicongeneratedaumid_")
        || id.starts_with("microsoft.connecteddeviceplatform.")
}

fn scan_all_installed_apps(sqlite: &WinSqlite3Api, db_path: &Path) -> Vec<KnownNotifyApp> {
    let mut apps = if db_path.is_file()
        && let Some((_copy, db)) = open_snapshot_db(sqlite, db_path)
    {
        query_known_apps(sqlite, db.1, true)
    } else {
        Vec::new()
    };
    scan_apps_folder_into(&mut apps, MAX_KNOWN_APPS_SCAN);
    apps.sort_by_key(|a| a.display_name.to_ascii_lowercase());
    apps
}

fn scan_apps_folder_into(out: &mut Vec<KnownNotifyApp>, limit: usize) {
    let wide = to_wide_null("shell:AppsFolder");
    let Ok(folder): windows::core::Result<IShellItem> =
        (unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) })
    else {
        return;
    };
    let Ok(enum_items): windows::core::Result<IEnumShellItems> =
        (unsafe { folder.BindToHandler(None, &BHID_EnumItems) })
    else {
        return;
    };
    let mut item_buf: [Option<IShellItem>; 1] = [None];
    while out.len() < limit {
        let mut fetched = 0_u32;
        if unsafe { enum_items.Next(&mut item_buf, Some(&mut fetched)) }.is_err() || fetched == 0 {
            break;
        }
        let Some(item) = item_buf[0].take() else {
            break;
        };
        let Some(raw_id) = shell_item_display_name(&item, SIGDN_PARENTRELATIVEPARSING)
            .or_else(|| shell_item_display_name(&item, SIGDN_DESKTOPABSOLUTEPARSING))
        else {
            continue;
        };
        let Some(display_name) = shell_item_display_name(&item, SIGDN_NORMALDISPLAY) else {
            continue;
        };
        if is_noise_installed_app(&raw_id, &display_name) {
            continue;
        }
        if out.iter().any(|e| {
            e.aumid.eq_ignore_ascii_case(&raw_id)
                || e.display_name.eq_ignore_ascii_case(&display_name)
        }) {
            continue;
        }
        let icon = item
            .cast::<IShellItemImageFactory>()
            .ok()
            .and_then(|factory| {
                let size = SIZE {
                    cx: TARGET_APP_ICON_PX as i32,
                    cy: TARGET_APP_ICON_PX as i32,
                };
                let hbmp = unsafe {
                    factory.GetImage(size, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
                }
                .ok()?;
                let _guard = HBitmapGuard(hbmp);
                hbitmap_to_pbgra(hbmp)
            });
        out.push(KnownNotifyApp {
            aumid: raw_id,
            display_name,
            icon,
        });
    }
}

fn extract_app_icon(
    aumid: &str,
    asset_icon: &str,
    wic: Option<&IWICImagingFactory>,
) -> Option<DecodedArtwork> {
    if Path::new(aumid).is_file()
        && let Some(art) = load_shell_item_icon(aumid)
    {
        return Some(art);
    }
    let apps_folder = format!("shell:AppsFolder\\{aumid}");
    if let Some(art) = load_shell_item_icon(&apps_folder) {
        return Some(art);
    }
    if let Some(p) = normalize_asset_icon_path(asset_icon)
        && let Some(factory) = wic
        && p.is_file()
        && let Ok(bytes) = fs::read(&p)
        && bytes.len() <= 2 * 1024 * 1024
        && let Some(art) = decode_icon_bytes_wic(factory, &bytes)
    {
        return Some(art);
    }
    if Path::new(aumid).is_file() {
        return load_shell_item_icon(aumid);
    }
    None
}

fn load_shell_item_icon(parsing_name: &str) -> Option<DecodedArtwork> {
    let wide = to_wide_null(parsing_name);
    let factory: IShellItemImageFactory =
        unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) }.ok()?;
    let size = SIZE {
        cx: TARGET_APP_ICON_PX as i32,
        cy: TARGET_APP_ICON_PX as i32,
    };
    let hbmp = unsafe { factory.GetImage(size, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK) }.ok()?;
    let _bmp_guard = HBitmapGuard(hbmp);
    hbitmap_to_pbgra(hbmp)
}

fn hbitmap_to_pbgra(hbmp: HBITMAP) -> Option<DecodedArtwork> {
    let mut bmp = BITMAP::default();
    let got = unsafe { GetObjectW(HGDIOBJ(hbmp.0), size_of::<BITMAP>() as i32, Some(&mut bmp as *mut _ as *mut c_void)) };
    if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
        return None;
    }
    let w = bmp.bmWidth as u32;
    let h = bmp.bmHeight as u32;
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bgra = vec![0_u8; (w as usize) * (h as usize) * 4];
    let hdc = unsafe { CreateCompatibleDC(None) };
    if hdc.is_invalid() {
        return None;
    }
    let _dc_guard = DcGuard(hdc);
    let lines = unsafe {
        GetDIBits(
            hdc,
            hbmp,
            0,
            h,
            Some(bgra.as_mut_ptr().cast()),
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    if lines == 0 {
        return None;
    }
    // Convert to premultiplied alpha for Direct2D.
    for px in bgra.as_chunks_mut::<4>().0 {
        let a = px[3] as u16;
        if a < 255 {
            px[0] = ((px[0] as u16 * a + 127) / 255) as u8;
            px[1] = ((px[1] as u16 * a + 127) / 255) as u8;
            px[2] = ((px[2] as u16 * a + 127) / 255) as u8;
        }
    }
    Some(DecodedArtwork {
        width: w,
        height: h,
        bgra,
    })
}

fn decode_icon_bytes_wic(wic: &IWICImagingFactory, bytes: &[u8]) -> Option<DecodedArtwork> {
    let mem_stream = unsafe { wic.CreateStream() }.ok()?;
    unsafe { mem_stream.InitializeFromMemory(bytes) }.ok()?;
    let decoder = unsafe {
        wic.CreateDecoderFromStream(&mem_stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
    }
    .ok()?;
    let frame = unsafe { decoder.GetFrame(0) }.ok()?;
    let (mut src_w, mut src_h) = (0_u32, 0_u32);
    unsafe { frame.GetSize(&mut src_w, &mut src_h) }.ok()?;
    if src_w == 0 || src_h == 0 {
        return None;
    }
    let (dst_w, dst_h) = compute_scaled_dimensions(src_w, src_h, TARGET_APP_ICON_PX);
    let source: IWICBitmapSource = if dst_w != src_w || dst_h != src_h {
        let scaler = unsafe { wic.CreateBitmapScaler() }.ok()?;
        unsafe { scaler.Initialize(&frame, dst_w, dst_h, WICBitmapInterpolationModeFant) }.ok()?;
        scaler.cast().ok()?
    } else {
        frame.cast().ok()?
    };
    let converter = unsafe { wic.CreateFormatConverter() }.ok()?;
    unsafe {
        converter.Initialize(
            &source,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeMedianCut,
        )
    }
    .ok()?;
    let stride = dst_w.checked_mul(4)?;
    let mut bgra = vec![0_u8; (stride as usize).checked_mul(dst_h as usize)?];
    unsafe { converter.CopyPixels(std::ptr::null(), stride, &mut bgra) }.ok()?;
    Some(DecodedArtwork {
        width: dst_w,
        height: dst_h,
        bgra,
    })
}

pub fn activate_notification_app(aumid: &str) {
    let trimmed = aumid.trim();
    if trimmed.is_empty() {
        return;
    }
    if Path::new(trimmed).is_file() {
        let exe_lower = exe_basename_lower(trimmed);
        if crate::watcher::focus_running_app_window_by_exe(&exe_lower) {
            return;
        }
        let path_w = to_wide_null(trimmed);
        unsafe {
            let _ = ShellExecuteW(
                None,
                PCWSTR::null(),
                PCWSTR(path_w.as_ptr()),
                PCWSTR::null(),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
        }
        return;
    }
    if let Ok(mgr) =
        unsafe { CoCreateInstance::<_, IApplicationActivationManager>(&ApplicationActivationManager, None, CLSCTX_INPROC_SERVER) }
    {
        let aumid_w = to_wide_null(trimmed);
        if unsafe { mgr.ActivateApplication(PCWSTR(aumid_w.as_ptr()), PCWSTR::null(), AO_NONE) }.is_ok() {
            return;
        }
    }
    let shell_target = format!("shell:AppsFolder\\{trimmed}");
    let target_w = to_wide_null(&shell_target);
    let open_w = to_wide_null("open");
    unsafe {
        let _ = ShellExecuteW(
            None,
            PCWSTR(open_w.as_ptr()),
            PCWSTR(target_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn is_app_notification_allowed(aumid: &str, disabled_apps: &[String]) -> bool {
    !disabled_apps
        .iter()
        .any(|d| d.eq_ignore_ascii_case(aumid.trim()))
}

fn notify_ui(hwnd_raw: isize) {
    let hwnd = HWND(hwnd_raw as *mut c_void);
    unsafe {
        let _ = PostMessageW(Some(hwnd), WM_APP_NOTIFICATION, WPARAM(0), LPARAM(0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_toast_xml_extracts_title_body_and_entities() {
        let xml = r#"<toast><visual><binding template="ToastGeneric"><text>Tin nhắn mới &amp; gấp</text><text>Chào bạn &lt;Khả&gt;</text><text>Kiểm tra bản dựng v0.3.6</text></binding></visual></toast>"#;
        let parsed = parse_toast_xml(xml).expect("must parse toast");
        assert_eq!(parsed.0, "Tin nhắn mới & gấp");
        assert_eq!(parsed.1, "Chào bạn <Khả>\nKiểm tra bản dựng v0.3.6");

        let silent = r#"<toast suppressPopup="true"><visual><binding><text>Silent</text></binding></visual></toast>"#;
        assert_eq!(parse_toast_xml(silent), None);
        assert_eq!(parse_toast_xml("<toast><visual/></toast>"), None);
    }

    #[test]
    fn app_skin_and_filter_match_expected_defaults() {
        assert_eq!(app_signature_rgb("ZaloDesktop"), [0, 145, 255]);
        assert_eq!(app_signature_rgb("com.squirrel.Discord.Discord"), [88, 101, 242]);
        assert_eq!(resolve_app_display_name("ZaloDesktop", ""), "Zalo");
        assert_eq!(resolve_app_display_name("CustomId", "Ứng dụng mẫu"), "Ứng dụng mẫu");

        let disabled = vec![String::from("ZaloDesktop")];
        assert!(!is_app_notification_allowed("zalodesktop", &disabled));
        assert!(is_app_notification_allowed("Discord", &disabled));
    }

    fn exec_test_sql(sqlite: &WinSqlite3Api, db: *mut c_void, sql: &str) {
        let c_sql = CString::new(sql).expect("valid sql");
        let mut stmt: *mut c_void = std::ptr::null_mut();
        let rc = unsafe { (sqlite.prepare_v2)(db, c_sql.as_ptr(), -1, &mut stmt, std::ptr::null_mut()) };
        assert_eq!(rc, SQLITE_OK, "prepare failed for {sql}");
        let _guard = StmtGuard(sqlite, stmt);
        let step_rc = unsafe { (sqlite.step)(stmt) };
        assert!(step_rc == 101 || step_rc == SQLITE_ROW, "step rc={step_rc} for {sql}");
    }

    #[test]
    fn wal_snapshot_tracks_monotonic_id_when_order_shrinks() {
        let Some(sqlite) = WinSqlite3Api::load() else {
            return;
        };
        let test_dir = std::env::temp_dir().join(format!(
            "wdi_wpn_test_{}_{}",
            std::process::id(),
            SNAPSHOT_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::create_dir_all(&test_dir);
        let db_path = test_dir.join("wpndatabase.db");
        let path_c = CString::new(db_path.to_string_lossy().as_ref()).expect("db path cstr");
        let mut raw_db: *mut c_void = std::ptr::null_mut();
        // SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE = 0x06
        let open_rc = unsafe { (sqlite.open_v2)(path_c.as_ptr(), &mut raw_db, 0x06, std::ptr::null()) };
        assert_eq!(open_rc, SQLITE_OK);
        {
            let _guard = DbGuard(&sqlite, raw_db);
            exec_test_sql(&sqlite, raw_db, "PRAGMA journal_mode=WAL;");
            exec_test_sql(
                &sqlite,
                raw_db,
                "CREATE TABLE NotificationHandler (RecordId INTEGER PRIMARY KEY, PrimaryId TEXT, HandlerType TEXT, ModifiedTime INTEGER);",
            );
            exec_test_sql(
                &sqlite,
                raw_db,
                "CREATE TABLE HandlerAssets (HandlerId INTEGER, AssetKey TEXT, AssetValue TEXT);",
            );
            exec_test_sql(
                &sqlite,
                raw_db,
                "CREATE TABLE HandlerSettings (HandlerId INTEGER, SettingKey TEXT, Value INTEGER);",
            );
            exec_test_sql(
                &sqlite,
                raw_db,
                "CREATE TABLE Notification ([Order] INTEGER, Id INTEGER PRIMARY KEY, HandlerId INTEGER, Type TEXT, Payload BLOB, ArrivalTime INTEGER);",
            );
            exec_test_sql(
                &sqlite,
                raw_db,
                "INSERT INTO NotificationHandler VALUES (1, 'com.squirrel.Discord.Discord', 'app:desktop', 100);",
            );
            exec_test_sql(
                &sqlite,
                raw_db,
                "INSERT INTO HandlerSettings VALUES (1, 's:toast', 1);",
            );
            exec_test_sql(
                &sqlite,
                raw_db,
                "INSERT INTO Notification VALUES (50, 10, 1, 'toast', X'3C746F6173743E3C76697375616C3E3C62696E64696E673E3C746578743E4F6C643C2F746578743E3C2F62696E64696E673E3C2F76697375616C3E3C2F746F6173743E', 1);",
            );

            let (init_id, init_apps) = read_initial_wpn_state(&sqlite, &db_path);
            assert_eq!(init_id, 10);
            assert!(init_apps.iter().any(|a| a.aumid == "com.squirrel.Discord.Discord"));

            // Simulate Action Center deleting old rows and inserting a newer row with a lower Order (1 < 50) in an uncheckpointed WAL.
            exec_test_sql(&sqlite, raw_db, "DELETE FROM Notification;");
            exec_test_sql(
                &sqlite,
                raw_db,
                "INSERT INTO Notification VALUES (1, 11, 1, 'toast', X'3C746F6173743E3C76697375616C3E3C62696E64696E673E3C746578743E4E65773C2F746578743E3C2F62696E64696E673E3C2F76697375616C3E3C2F746F6173743E', 2);",
            );

            let (next_id, rows, _) = read_new_wpn_toasts(&sqlite, &db_path, init_id);
            assert_eq!(next_id, 11);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].db_id, 11);
            assert_eq!(parse_toast_xml(&rows[0].payload_xml), Some((String::from("New"), String::new())));
        }
        let _ = fs::remove_dir_all(&test_dir);
    }

    #[test]
    fn parse_uia_toast_lines_handles_corewindow_and_chat_popups() {
        let lines = vec![
            String::from("New notification"),
            String::from("Google Chrome"),
            String::from("YouTube"),
            String::from("Video mới vừa phát hành"),
            String::from("Close"),
        ];
        assert_eq!(
            parse_uia_toast_lines("", "Notification", &lines, false),
            Some((
                String::from("Google Chrome"),
                String::from("YouTube"),
                String::from("Video mới vừa phát hành")
            ))
        );

        let chat_only_name = vec![String::from("Zalo")];
        assert_eq!(
            parse_uia_toast_lines("Zalo", "Zalo", &chat_only_name, true),
            Some((
                String::from("Zalo"),
                String::from("Có tin nhắn / thông báo mới"),
                String::from("Bấm để mở ứng dụng")
            ))
        );
        let zalo_with_icon_glyph = vec![
            String::from("Zalo"),
            String::from("宝卡"),
            String::from("Ghh"),
            String::from("b"),
        ];
        assert_eq!(
            parse_uia_toast_lines("Zalo", "Zalo", &zalo_with_icon_glyph, true),
            Some((
                String::from("Zalo"),
                String::from("宝卡"),
                String::from("Ghh")
            ))
        );
        let zalo_single_char_msg = vec![String::from("Zalo"), String::from("宝卡"), String::from("b")];
        assert_eq!(
            parse_uia_toast_lines("Zalo", "Zalo", &zalo_single_char_msg, true),
            Some((
                String::from("Zalo"),
                String::from("宝卡"),
                String::from("b")
            ))
        );
        assert_eq!(parse_uia_toast_lines("", "Start", &lines, false), None);
    }
}
