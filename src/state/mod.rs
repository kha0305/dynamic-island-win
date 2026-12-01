mod animator;
mod hitboxes;
#[cfg(test)]
mod tests;

pub use animator::{
    IslandAnimator, compute_pill_region_px, compute_surface_size_px, compute_window_origin_px,
    effective_mode, expanded_height_for_sessions, target_dimensions_for_mode,
    target_dimensions_for_view, target_top_for_mode,
};
pub use hitboxes::{
    MAX_SHELF_VISIBLE_ROWS, SettingsWindowMetrics, fill_anti_expanded_hitboxes,
    fill_app_notification_hitboxes, fill_audio_devices_hitboxes, fill_compact_media_hitboxes,
    fill_detached_settings_hitboxes, fill_expanded_media_hitboxes, fill_interactive_hitboxes,
    fill_notice_hitboxes, fill_shelf_hitboxes, fill_volume_hud_hitboxes, pill_contains_dip,
    secondary_anti_pill_rect, settings_slider_hit_bounds, settings_slider_track_rect,
    settings_theme_preview_grid_rects, settings_titlebar_drag_allowed, settings_window_metrics,
    shelf_contains_dip, shelf_pill_rect_with_position, should_close_subview_on_header_click,
    should_collapse_expanded_on_blank_click, should_collapse_shelf_on_header_click,
    timeline_ratio_for_x, timeline_seek_hit_bounds, volume_seek_hit_bounds,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AudioOutputKind {
    #[default]
    Speaker,
    Headphones,
    Bluetooth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceHudCategory {
    Bluetooth,
    Headphones,
    Usb,
    Peripheral,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MediaSwitchMode {
    #[default]
    AutoFollow,
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShelfPosition {
    #[default]
    Right,
    Left,
}

impl ShelfPosition {
    pub fn label(self) -> &'static str {
        match self {
            Self::Right => "Bên phải",
            Self::Left => "Bên trái",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaSessionSummary {
    pub id: u64,
    pub aumid: String,
    pub source_app: String,
    pub title: String,
    pub is_playing: bool,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppNotificationItem {
    pub db_id: i64,
    pub aumid: String,
    pub app_name: String,
    pub title: String,
    pub body: String,
    pub accent_rgb: [u8; 3],
    pub arrival_ticks: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandMode {
    Hidden,
    Slim,
    Compact,
    Expanded,
    AntiExpanded,
    AppNotification,
    AudioDevices,
    Notice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Display,
    HudAudio,
    Notifications,
    Shelf,
    Theme,
    AntiSystem,
    Update,
}

impl SettingsTab {
    pub const ALL: [Self; 7] = [
        Self::Display,
        Self::HudAudio,
        Self::Notifications,
        Self::Shelf,
        Self::Theme,
        Self::AntiSystem,
        Self::Update,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Display => "Hiển thị",
            Self::HudAudio => "HUD & Âm thanh",
            Self::Notifications => "Thông báo",
            Self::Shelf => "Khay tệp",
            Self::Theme => "Theme ảnh",
            Self::AntiSystem => "Anti & Hệ thống",
            Self::Update => "Cập nhật",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemePreviewMode {
    #[default]
    All,
    Compact,
    Expanded,
    Notification,
    Anti,
    Hud,
    AudioDevices,
}

impl ThemePreviewMode {
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::Compact,
        Self::Expanded,
        Self::Notification,
        Self::Anti,
        Self::Hud,
        Self::AudioDevices,
    ];

    pub const SINGLE_MODES: [Self; 6] = [
        Self::Compact,
        Self::Expanded,
        Self::Notification,
        Self::Anti,
        Self::Hud,
        Self::AudioDevices,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Tất cả",
            Self::Compact => "Thu gọn",
            Self::Expanded => "Mở rộng",
            Self::Notification => "Thông báo",
            Self::Anti => "Anti",
            Self::Hud => "HUD",
            Self::AudioDevices => "Thiết bị",
        }
    }

    pub const fn crop_target_size(self) -> (f32, f32) {
        match self {
            Self::All | Self::Expanded => (424.0, 160.0),
            Self::Compact => (304.0, 38.0),
            Self::Notification => (392.0, 108.0),
            Self::Anti => (380.0, 108.0),
            Self::Hud => (312.0, 40.0),
            Self::AudioDevices => (424.0, 196.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DetachedSettingsState {
    pub open: bool,
    pub tab: SettingsTab,
    pub theme_preview: ThemePreviewMode,
    pub anti_preview_source: crate::anti::AntiSource,
    pub anti_preview_state: crate::anti::AntiAgentState,
    pub has_available_update: bool,
    pub width_dip: f32,
    pub height_dip: f32,
    pub maximized: bool,
    pub scroll_dip: f32,
    pub max_scroll_dip: f32,
    pub hovered_action: Option<UiAction>,
    pub pressed_action: Option<UiAction>,
    pub dragging_slider: Option<UiAction>,
}

impl Default for DetachedSettingsState {
    fn default() -> Self {
        Self {
            open: false,
            tab: SettingsTab::Display,
            theme_preview: ThemePreviewMode::All,
            anti_preview_source: crate::anti::AntiSource::AgyCli,
            anti_preview_state: crate::anti::AntiAgentState::Coding,
            has_available_update: false,
            width_dip: SETTINGS_RESTORE_W_DIP,
            height_dip: SETTINGS_RESTORE_H_DIP,
            maximized: false,
            scroll_dip: 0.0,
            max_scroll_dip: 0.0,
            hovered_action: None,
            pressed_action: None,
            dragging_slider: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Checking,
    UpToDate,
    UpdateAvailable,
    Downloading,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IslandNoticeView<'a> {
    pub kind: NoticeKind,
    pub title: &'a str,
    pub message: &'a str,
    pub primary_label: &'a str,
    pub secondary_label: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    OpenSettings,
    SelectSettingsTab(SettingsTab),
    SelectThemePreview(ThemePreviewMode),
    SelectAntiPreviewSource(crate::anti::AntiSource),
    SelectAntiPreviewState(crate::anti::AntiAgentState),
    ToggleSettingsMaximize,
    CloseSettingsWindow,
    OpenAudioDevices,
    SelectAudioDevice(usize),
    SelectMonitor(usize),
    ToggleAppNotification(usize),
    NoticePrimary,
    NoticeSecondary,
    BackToMedia,
    MediaPrev,
    MediaPlayPause,
    MediaNext,
    SelectMediaSession(usize),
    ToggleMediaSwitchMode,
    SeekTimeline,
    SeekVolume,
    ToggleVolumeMute,
    ToggleNotchCollapse,
    ToggleHudVolume,
    ToggleHudWheel,
    ToggleHudPower,
    ToggleHudDevice,
    AppNotifOpen,
    AppNotifNext,
    AppNotifDismiss,
    ChooseThemeImage,
    ClearThemeImage,
    ToggleThemeBg,
    ToggleThemeAccent,
    SeekThemeBlur,
    SeekThemeDarkOverlay,
    DragThemeCropBox,
    SeekThemeFocusX,
    SeekThemeFocusY,
    SeekThemeZoom,
    ResetThemeCrop,
    FocusAntiWindow,
    DismissAnti,
    SelectSecondaryAnti,
    ToggleAutoHideIdle,
    ToggleAutoHideFullscreen,
    ToggleVisualizer,
    ToggleNotifications,
    ScanInstalledApps,
    ToggleAutostart,
    ToggleAntiMonitor,
    ToggleAntiHooks,
    CheckUpdate,
    InstallAvailableUpdate,
    OpenReleasesPage,
    HideIsland,
    ExitApp,
    ToggleShelf,
    ShelfToggleSelect(usize),
    ShelfToggleSelectAll,
    ShelfDeleteAll,
    ShelfDragItem(usize),
    ShelfClose,
    ToggleShelfEnabled,
    ToggleShelfAutoHideEmpty,
    ToggleShelfPosition,
    ToggleShelfThemeBg,
    ToggleShelfAutoCloseAfterDrag,
    ToggleShelfAutoClearAfterDrag,
    ToggleShelfClearOnExit,
    ToggleShelfDoubleClickOpen,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HudContent {
    Volume {
        level: f32,
        muted: bool,
        show_device_name: bool,
    },
    Power {
        on_ac: bool,
        percent: Option<u8>,
        low_battery: bool,
    },
    Device {
        category: DeviceHudCategory,
        connected: bool,
        battery_percent: Option<u8>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiRectDip {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl UiRectDip {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }

    pub fn width(&self) -> f32 {
        (self.right - self.left).max(0.0)
    }

    pub fn height(&self) -> f32 {
        (self.bottom - self.top).max(0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiHitbox {
    pub rect: UiRectDip,
    pub action: UiAction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimelineState {
    pub available: bool,
    pub start_ticks: i64,
    pub end_ticks: i64,
    pub base_position_ticks: i64,
    pub last_updated_filetime_ticks: i64,
}

impl TimelineState {
    pub fn duration_ticks(&self) -> i64 {
        (self.end_ticks - self.start_ticks).max(0)
    }

    pub fn current_position_ticks(&self, now_filetime_ticks: i64, is_playing: bool) -> i64 {
        if !self.available || self.duration_ticks() <= 0 {
            return 0;
        }
        let elapsed = if is_playing && self.last_updated_filetime_ticks > 0 {
            (now_filetime_ticks - self.last_updated_filetime_ticks).max(0)
        } else {
            0
        };
        (self.base_position_ticks + elapsed).clamp(self.start_ticks, self.end_ticks)
    }

    pub fn progress_ratio(&self, now_filetime_ticks: i64, is_playing: bool) -> f32 {
        let dur = self.duration_ticks();
        if !self.available || dur <= 0 {
            return 0.0;
        }
        let pos = self.current_position_ticks(now_filetime_ticks, is_playing);
        let rel = (pos - self.start_ticks).max(0) as f64 / dur as f64;
        (rel as f32).clamp(0.0, 1.0)
    }

    pub fn seek_ticks_for_ratio(&self, ratio: f32) -> Option<i64> {
        let dur = self.duration_ticks();
        if !self.available || dur <= 0 {
            return None;
        }
        let clamped = ratio.clamp(0.0, 1.0) as f64;
        Some(self.start_ticks + (dur as f64 * clamped).round() as i64)
    }
}

pub fn current_windows_filetime_ticks() -> i64 {
    const UNIX_TO_FILETIME_TICKS: i64 = 116_444_736_000_000_000;
    let Ok(dur) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) else {
        return UNIX_TO_FILETIME_TICKS;
    };
    let unix_ticks = (dur.as_secs() as i64)
        .saturating_mul(10_000_000)
        .saturating_add((dur.subsec_nanos() / 100) as i64);
    UNIX_TO_FILETIME_TICKS.saturating_add(unix_ticks)
}

pub fn format_duration_ticks(ticks: i64) -> String {
    let total_secs = (ticks / 10_000_000).max(0);
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    if hours > 0 {
        format!("{hours}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaDisplayState {
    pub has_session: bool,
    pub is_playing: bool,
    pub title: String,
    pub artist: String,
    pub source_app: String,
    pub active_session_id: u64,
    pub timeline: TimelineState,
    pub sessions: Vec<MediaSessionSummary>,
}

impl Default for MediaDisplayState {
    fn default() -> Self {
        Self {
            has_session: false,
            is_playing: false,
            title: String::from("Chưa có phương tiện đang phát"),
            artist: String::from("Mở nhạc trên trình duyệt hoặc ứng dụng phát"),
            source_app: String::new(),
            active_session_id: 0,
            timeline: TimelineState::default(),
            sessions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub visible: bool,
    pub notch_collapse_after_4s: bool,
    pub hud_volume_enabled: bool,
    pub hud_wheel_enabled: bool,
    pub hud_power_enabled: bool,
    pub hud_device_enabled: bool,
    pub auto_hide_when_idle: bool,
    pub auto_hide_fullscreen: bool,
    pub visualizer_enabled: bool,
    pub anti_monitor_enabled: bool,
    pub media_switch_mode: MediaSwitchMode,
    pub notifications_enabled: bool,
    pub disabled_notify_apps: Vec<String>,
    pub custom_theme_file: Option<String>,
    pub theme_bg_enabled: bool,
    pub theme_accent_enabled: bool,
    pub theme_blur_px: u8,
    pub theme_dark_overlay_pct: u8,
    pub theme_focus_x: u8,
    pub theme_focus_y: u8,
    pub theme_zoom_pct: u8,
    pub shelf_enabled: bool,
    pub shelf_auto_hide_empty: bool,
    pub shelf_position: ShelfPosition,
    pub shelf_theme_bg_enabled: bool,
    pub shelf_auto_close_after_drag: bool,
    pub shelf_auto_clear_after_drag: bool,
    pub shelf_clear_on_exit: bool,
    pub shelf_double_click_open: bool,
    pub autostart: bool,
    pub monitor_index: usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            visible: true,
            notch_collapse_after_4s: true,
            hud_volume_enabled: true,
            hud_wheel_enabled: true,
            hud_power_enabled: true,
            hud_device_enabled: true,
            auto_hide_when_idle: false,
            auto_hide_fullscreen: true,
            visualizer_enabled: true,
            anti_monitor_enabled: true,
            media_switch_mode: MediaSwitchMode::AutoFollow,
            notifications_enabled: true,
            disabled_notify_apps: Vec::new(),
            custom_theme_file: None,
            theme_bg_enabled: true,
            theme_accent_enabled: true,
            theme_blur_px: 0,
            theme_dark_overlay_pct: 45,
            theme_focus_x: 50,
            theme_focus_y: 50,
            theme_zoom_pct: 100,
            shelf_enabled: true,
            shelf_auto_hide_empty: false,
            shelf_position: ShelfPosition::Right,
            shelf_theme_bg_enabled: false,
            shelf_auto_close_after_drag: false,
            shelf_auto_clear_after_drag: false,
            shelf_clear_on_exit: false,
            shelf_double_click_open: true,
            autostart: false,
            monitor_index: 0,
        }
    }
}

/// Kích thước cố định tối đa của bề mặt SwapChain (DIP) đủ chứa Dynamic Island căn giữa và File Shelf cạnh phải trên màn FHD.
pub const MAX_SURFACE_WIDTH_DIP: f32 = 1160.0;
pub const MAX_SURFACE_HEIGHT_DIP: f32 = 340.0;
pub const SETTINGS_RESTORE_W_DIP: f32 = 1040.0;
pub const SETTINGS_RESTORE_H_DIP: f32 = 680.0;
pub const TOP_MARGIN_DIP: f32 = 6.0;
pub const MAX_AUDIO_DEVICES_VISIBLE: usize = 5;

pub fn audio_devices_height_for_count(total_devices: usize) -> f32 {
    let visible = total_devices.clamp(1, MAX_AUDIO_DEVICES_VISIBLE);
    let list_bottom = 56.0 + visible as f32 * 37.0 + visible.saturating_sub(1) as f32 * 6.0;
    let bottom_pad = if total_devices > MAX_AUDIO_DEVICES_VISIBLE {
        28.0
    } else {
        14.0
    };
    list_bottom + bottom_pad
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PillRectDip {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    pub corner_radius: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
