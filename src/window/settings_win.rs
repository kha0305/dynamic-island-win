use super::*;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, HTCAPTION, IsZoomed, MINMAXINFO, SIZE_MINIMIZED, SW_RESTORE, SW_SHOWMAXIMIZED,
    SW_SHOWNORMAL, WM_CLOSE, WM_GETMINMAXINFO, WM_KEYDOWN, WM_NCCALCSIZE, WM_NCLBUTTONDBLCLK,
    WM_SIZE, WS_CLIPCHILDREN, WS_EX_APPWINDOW, WS_MAXIMIZEBOX, WS_THICKFRAME,
};

pub const SETTINGS_WINDOW_CLASS_NAME: &str = "WinDynamicIslandSettingsClass";

fn read_dpi_scale_for_hwnd(hwnd: HWND) -> f32 {
    let dpi = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) };
    if dpi > 0 {
        (dpi as f32 / 96.0).clamp(0.5, 4.0)
    } else {
        1.0
    }
}

impl WindowController {
    pub(super) fn render_settings_window_if_open(&mut self) {
        let Some(s_hwnd) = self.settings_hwnd else {
            return;
        };
        if !unsafe { IsWindow(Some(s_hwnd)) }.as_bool() || !self.settings_state.open {
            return;
        }
        let dpi = self.settings_dpi_scale.clamp(0.5, 4.0);
        self.settings_state.has_available_update = self.available_update.is_some();
        let anti_snap = self.anti_display_snapshot().cloned();
        let input = crate::renderer::SettingsRenderInput {
            state: &self.settings_state,
            dpi_scale: dpi,
            config: &self.config,
            monitors: &self.monitors,
            audio_devices: &self.audio_devices,
            known_apps: &self.known_notify_apps,
            scanning_apps: self.scanning_apps,
            available_update_tag: self.available_update.as_ref().map(|r| r.version_tag.as_str()),
            update_in_progress: self.update_in_progress,
            update_status_text: self.update_status_text.as_deref(),
            anti_hooks_installed: self.anti_hooks_installed,
            media: &self.media_state,
            anti: anti_snap.as_ref(),
            volume_snapshot: self.volume_snapshot,
            current_audio_device_kind: self.current_audio_device_kind,
        };
        let _ = self.renderer.render_settings_window(&input);
    }

    pub(super) fn toggle_settings_window(&mut self) {
        if self.is_settings_window_open() {
            self.close_settings_window();
        } else {
            self.open_settings_window();
        }
    }

    pub(super) fn is_settings_window_open(&self) -> bool {
        self.settings_state.open
            && self
                .settings_hwnd
                .is_some_and(|h| unsafe { IsWindow(Some(h)) }.as_bool())
    }

    pub(super) fn open_settings_window(&mut self) {
        self.anti_hooks_installed = are_anti_hooks_installed();
        self.request_known_apps_icons_if_needed();
        if let Some(s_hwnd) = self.settings_hwnd
            && unsafe { IsWindow(Some(s_hwnd)) }.as_bool()
        {
            self.settings_state.open = true;
            unsafe {
                let cmd = if self.settings_state.maximized {
                    SW_SHOWMAXIMIZED
                } else {
                    SW_SHOWNORMAL
                };
                let _ = ShowWindow(s_hwnd, cmd);
                let _ = windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow(s_hwnd);
            }
            self.render_settings_window_if_open();
            return;
        }

        let Ok(hinstance) = (unsafe { GetModuleHandleW(None) }) else {
            return;
        };
        let mon = select_monitor_or_default(&self.monitors, self.config.monitor_index);
        let dpi = mon.dpi_scale.clamp(0.5, 4.0);
        let class_w = to_wide_null(SETTINGS_WINDOW_CLASS_NAME);
        let icon_lg =
            load_app_icon_for_window(HINSTANCE::from(hinstance), true).unwrap_or_default();
        let icon_sm =
            load_app_icon_for_window(HINSTANCE::from(hinstance), false).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style: CS_HREDRAW | CS_VREDRAW | windows::Win32::UI::WindowsAndMessaging::CS_DBLCLKS,
            lpfnWndProc: Some(settings_window_proc),
            hInstance: hinstance.into(),
            hIcon: icon_lg,
            hIconSm: icon_sm,
            hCursor: self.cursor_arrow,
            lpszClassName: PCWSTR(class_w.as_ptr()),
            ..Default::default()
        };
        let _ = unsafe { RegisterClassExW(&wc) };

        let avail_w = (mon.monitor_rect.2 - mon.monitor_rect.0 - (24.0 * dpi).round() as i32)
            .max((640.0 * dpi).round() as i32);
        let top_safe = mon.work_top + (34.0 * dpi).round() as i32;
        let avail_h = (mon.monitor_rect.3 - top_safe - (16.0 * dpi).round() as i32)
            .max((460.0 * dpi).round() as i32);
        let rw = ((crate::state::SETTINGS_RESTORE_W_DIP * dpi).round() as i32).min(avail_w);
        let rh = ((crate::state::SETTINGS_RESTORE_H_DIP * dpi).round() as i32).min(avail_h);
        let work_w = (mon.monitor_rect.2 - mon.monitor_rect.0).max(rw);
        let work_h = (mon.monitor_rect.3 - top_safe).max(rh);
        let rx = mon.monitor_rect.0 + (work_w - rw) / 2;
        let ry = top_safe + (work_h - rh) / 2;
        let title_w = to_wide_null("Cài đặt Win Dynamic Island");
        let self_ptr = self as *mut WindowController as *const core::ffi::c_void;

        let Ok(s_hwnd) = (unsafe {
            CreateWindowExW(
                WS_EX_APPWINDOW | WS_EX_NOREDIRECTIONBITMAP,
                PCWSTR(class_w.as_ptr()),
                PCWSTR(title_w.as_ptr()),
                WS_POPUP | WS_CLIPCHILDREN | WS_MAXIMIZEBOX | WS_THICKFRAME,
                rx,
                ry,
                rw,
                rh,
                None,
                None,
                Some(HINSTANCE::from(hinstance)),
                Some(self_ptr),
            )
        }) else {
            return;
        };

        self.settings_hwnd = Some(s_hwnd);
        self.settings_dpi_scale = dpi;
        self.settings_state.open = true;
        self.settings_state.maximized = false;
        self.settings_state.scroll_dip = 0.0;
        self.settings_state.hovered_action = None;
        self.settings_state.pressed_action = None;
        self.settings_state.dragging_slider = None;

        unsafe {
            let _ = ShowWindow(s_hwnd, SW_SHOWNORMAL);
        }
        let mut rc = RECT::default();
        let _ = unsafe { GetClientRect(s_hwnd, &mut rc) };
        let cw = (rc.right - rc.left).max(1);
        let ch = (rc.bottom - rc.top).max(1);
        let real_dpi = read_dpi_scale_for_hwnd(s_hwnd);
        self.settings_dpi_scale = real_dpi;
        self.settings_state.maximized = unsafe { IsZoomed(s_hwnd) }.as_bool();
        self.settings_state.width_dip = cw as f32 / real_dpi;
        self.settings_state.height_dip = ch as f32 / real_dpi;

        if self
            .renderer
            .attach_settings_host(s_hwnd, real_dpi, cw, ch)
            .is_err()
        {
            self.close_settings_window();
            return;
        }
        self.render_settings_window_if_open();
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow(s_hwnd);
        }
    }

    pub(super) fn close_settings_window(&mut self) {
        self.settings_state.open = false;
        self.settings_state.hovered_action = None;
        self.settings_state.pressed_action = None;
        self.settings_state.dragging_slider = None;
        self.renderer.detach_settings_host();
        if let Some(s_hwnd) = self.settings_hwnd.take()
            && unsafe { IsWindow(Some(s_hwnd)) }.as_bool()
        {
            unsafe {
                SetWindowLongPtrW(s_hwnd, GWLP_USERDATA, 0);
                let _ = DestroyWindow(s_hwnd);
            }
        }
    }

    pub(super) fn toggle_settings_maximize(&mut self) {
        let Some(s_hwnd) = self.settings_hwnd else {
            return;
        };
        if !unsafe { IsWindow(Some(s_hwnd)) }.as_bool() {
            return;
        }
        let cmd = if unsafe { IsZoomed(s_hwnd) }.as_bool() {
            SW_RESTORE
        } else {
            SW_SHOWMAXIMIZED
        };
        unsafe {
            let _ = ShowWindow(s_hwnd, cmd);
        }
    }

    fn settings_hit_test(&mut self, x_dip: f32, y_dip: f32) -> Option<UiAction> {
        let max_scroll = crate::state::fill_detached_settings_hitboxes(
            &self.settings_state,
            self.monitors.len(),
            self.audio_devices.len(),
            self.known_notify_apps.len(),
            &mut self.hitbox_scratch,
        );
        self.settings_state.max_scroll_dip = max_scroll;
        self.hitbox_scratch
            .iter()
            .find(|hb| hb.rect.contains(x_dip, y_dip))
            .map(|hb| hb.action)
    }

    fn settings_slider_card_and_track(
        &mut self,
        slider: ThemeSliderDrag,
    ) -> Option<(UiRectDip, UiRectDip)> {
        if self.settings_state.tab != crate::state::SettingsTab::Theme {
            return None;
        }
        let _ = crate::state::fill_detached_settings_hitboxes(
            &self.settings_state,
            self.monitors.len(),
            self.audio_devices.len(),
            self.known_notify_apps.len(),
            &mut self.hitbox_scratch,
        );
        self.hitbox_scratch
            .iter()
            .find(|hb| hb.action == slider.action())
            .map(|hb| (hb.rect, settings_slider_track_rect(hb.rect)))
    }

    pub(super) fn settings_slider_track_rect(&mut self, slider: ThemeSliderDrag) -> Option<UiRectDip> {
        self.settings_slider_card_and_track(slider)
            .map(|(_, track)| track)
    }

    fn nudge_theme_slider_by_wheel(&mut self, slider: ThemeSliderDrag, delta: f32) -> bool {
        let dir: i16 = if delta > 0.0 { 1 } else { -1 };
        match slider {
            ThemeSliderDrag::Blur => {
                let next = (self.config.theme_blur_px as i16 + dir).clamp(0, 28) as u8;
                if self.config.theme_blur_px == next {
                    return false;
                }
                self.config.theme_blur_px = next;
                self.renderer.update_theme_blur(next);
                true
            }
            ThemeSliderDrag::DarkOverlay => {
                let next = (self.config.theme_dark_overlay_pct as i16 + dir * 5).clamp(0, 100) as u8;
                if self.config.theme_dark_overlay_pct == next {
                    return false;
                }
                self.config.theme_dark_overlay_pct = next;
                true
            }
            ThemeSliderDrag::FocusX => {
                let next = (self.config.theme_focus_x as i16 + dir * 5).clamp(0, 100) as u8;
                if self.config.theme_focus_x == next {
                    return false;
                }
                self.config.theme_focus_x = next;
                true
            }
            ThemeSliderDrag::FocusY => {
                let next = (self.config.theme_focus_y as i16 + dir * 5).clamp(0, 100) as u8;
                if self.config.theme_focus_y == next {
                    return false;
                }
                self.config.theme_focus_y = next;
                true
            }
            ThemeSliderDrag::Zoom => {
                let next = (self.config.theme_zoom_pct as i16 + dir * 5).clamp(25, 250) as u8;
                if self.config.theme_zoom_pct == next {
                    return false;
                }
                self.config.theme_zoom_pct = next;
                true
            }
        }
    }

    fn handle_settings_resize(&mut self, hwnd: HWND, width_px: i32, height_px: i32) {
        let dpi = read_dpi_scale_for_hwnd(hwnd);
        self.settings_dpi_scale = dpi;
        self.settings_state.maximized = unsafe { IsZoomed(hwnd) }.as_bool();
        self.settings_state.width_dip = width_px.max(1) as f32 / dpi;
        self.settings_state.height_dip = height_px.max(1) as f32 / dpi;
        let _ = self.renderer.resize_settings_host(dpi, width_px, height_px);
        self.render_settings_window_if_open();
    }

    fn apply_theme_crop_box_pointer(&mut self, x_dip: f32, y_dip: f32) -> bool {
        let Some(img_size) = self.renderer.custom_theme_preview_size_px() else {
            return false;
        };
        let _ = crate::state::fill_detached_settings_hitboxes(
            &self.settings_state,
            self.monitors.len(),
            self.audio_devices.len(),
            self.known_notify_apps.len(),
            &mut self.hitbox_scratch,
        );
        let Some(box_rect) = self
            .hitbox_scratch
            .iter()
            .find(|hb| hb.action == UiAction::DragThemeCropBox)
            .map(|hb| hb.rect)
        else {
            return false;
        };
        let inner_top = box_rect.top + 8.0;
        let inner_bottom = (box_rect.bottom - 22.0).max(inner_top + 40.0);
        let target_box = windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F {
            left: box_rect.left + 8.0,
            top: inner_top,
            right: box_rect.right - 8.0,
            bottom: inner_bottom,
        };
        let (dst_w, dst_h) = self.settings_state.theme_preview.crop_target_size();
        let (next_x, next_y) = crate::renderer::focus_from_crop_box_pointer(
            img_size,
            (dst_w, dst_h),
            target_box,
            (
                self.config.theme_focus_x,
                self.config.theme_focus_y,
                self.config.theme_zoom_pct,
            ),
            x_dip,
            y_dip,
        );
        let mut changed = false;
        if let Some(nx) = next_x
            && self.config.theme_focus_x != nx
        {
            self.config.theme_focus_x = nx;
            changed = true;
        }
        if let Some(ny) = next_y
            && self.config.theme_focus_y != ny
        {
            self.config.theme_focus_y = ny;
            changed = true;
        }
        changed
    }

    fn handle_settings_wheel(&mut self, hwnd: HWND, wparam: WPARAM, lparam: LPARAM) {
        let delta = ((wparam.0 >> 16) as u16) as i16 as f32;
        if delta.abs() < 1.0 {
            return;
        }
        let max_scroll = crate::state::fill_detached_settings_hitboxes(
            &self.settings_state,
            self.monitors.len(),
            self.audio_devices.len(),
            self.known_notify_apps.len(),
            &mut self.hitbox_scratch,
        );
        if self.settings_state.tab == crate::state::SettingsTab::Theme {
            let mut pt = POINT {
                x: (lparam.0 & 0xFFFF) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
            };
            if unsafe { ScreenToClient(hwnd, &mut pt) }.as_bool() {
                let scale = self.settings_dpi_scale.clamp(0.5, 4.0);
                let x_dip = pt.x as f32 / scale;
                let y_dip = pt.y as f32 / scale;
                let has_theme = self.renderer.custom_theme_preview_size_px().is_some();
                if has_theme
                    && self
                        .hitbox_scratch
                        .iter()
                        .any(|hb| hb.action == UiAction::DragThemeCropBox && hb.rect.contains(x_dip, y_dip))
                {
                    let step = if delta > 0.0 { 10i16 } else { -10i16 };
                    let next = (self.config.theme_zoom_pct as i16 + step).clamp(25, 250) as u8;
                    if self.config.theme_zoom_pct != next {
                        self.config.theme_zoom_pct = next;
                        save_config(&self.config);
                        if self.config.theme_bg_enabled {
                            self.render_current_frame();
                        }
                        self.render_settings_window_if_open();
                    }
                    return;
                }
                if max_scroll <= 0.5
                    && let Some(hovered) = self
                        .hitbox_scratch
                        .iter()
                        .find(|hb| hb.rect.contains(x_dip, y_dip))
                        .and_then(|hb| ThemeSliderDrag::from_action(hb.action))
                {
                    let allow = has_theme
                        || matches!(
                            hovered,
                            ThemeSliderDrag::Blur | ThemeSliderDrag::DarkOverlay
                        );
                    if allow && self.nudge_theme_slider_by_wheel(hovered, delta) {
                        save_config(&self.config);
                        if self.config.theme_bg_enabled {
                            self.render_current_frame();
                        }
                        self.render_settings_window_if_open();
                    }
                    return;
                }
            }
        }
        self.settings_state.max_scroll_dip = max_scroll;
        if max_scroll <= 0.5 {
            self.settings_state.scroll_dip = 0.0;
            return;
        }
        let step = -(delta / 120.0) * 44.0;
        let next = (self.settings_state.scroll_dip + step).clamp(0.0, max_scroll);
        if (next - self.settings_state.scroll_dip).abs() >= 0.2 {
            self.settings_state.scroll_dip = next;
            self.render_settings_window_if_open();
        }
    }

    pub(super) fn handle_settings_lbutton_down(&mut self, lparam: LPARAM) -> CaptureChange {
        let x_dip = ((lparam.0 & 0xFFFF) as i16 as f32) / self.settings_dpi_scale;
        let y_dip = (((lparam.0 >> 16) & 0xFFFF) as i16 as f32) / self.settings_dpi_scale;
        let hit = self.settings_hit_test(x_dip, y_dip);
        if self.settings_state.tab == crate::state::SettingsTab::Theme {
            let has_theme = self.renderer.custom_theme_preview_size_px().is_some();
            if has_theme && hit == Some(UiAction::DragThemeCropBox) {
                self.settings_state.dragging_slider = Some(UiAction::DragThemeCropBox);
                self.settings_state.hovered_action = Some(UiAction::DragThemeCropBox);
                if self.apply_theme_crop_box_pointer(x_dip, y_dip) {
                    if self.config.theme_bg_enabled {
                        self.render_current_frame();
                    }
                    self.render_settings_window_if_open();
                }
                unsafe { SetCursor(Some(self.cursor_hand)) };
                return CaptureChange::Acquire;
            }
            for slider in ThemeSliderDrag::ALL {
                if !has_theme
                    && matches!(
                        slider,
                        ThemeSliderDrag::FocusX | ThemeSliderDrag::FocusY | ThemeSliderDrag::Zoom
                    )
                {
                    continue;
                }
                if let Some(card) = self
                    .hitbox_scratch
                    .iter()
                    .find(|hb| hb.action == slider.action())
                    .map(|hb| hb.rect)
                    && settings_slider_hit_bounds(card).contains(x_dip, y_dip)
                {
                    let track = settings_slider_track_rect(card);
                    let ratio = timeline_ratio_for_x(track, x_dip);
                    self.settings_state.dragging_slider = Some(slider.action());
                    self.settings_state.hovered_action = Some(slider.action());
                    if self.apply_theme_slider_ratio(slider, ratio) {
                        if self.config.theme_bg_enabled {
                            self.render_current_frame();
                        }
                        self.render_settings_window_if_open();
                    }
                    unsafe { SetCursor(Some(self.cursor_hand)) };
                    return CaptureChange::Acquire;
                }
            }
        }
        self.settings_state.pressed_action = hit;
        CaptureChange::None
    }

    pub(super) fn handle_settings_mouse_move(&mut self, hwnd: HWND, lparam: LPARAM) {
        let x_dip = ((lparam.0 & 0xFFFF) as i16 as f32) / self.settings_dpi_scale;
        let y_dip = (((lparam.0 >> 16) & 0xFFFF) as i16 as f32) / self.settings_dpi_scale;
        if let Some(action) = self.settings_state.dragging_slider {
            if action == UiAction::DragThemeCropBox {
                if self.apply_theme_crop_box_pointer(x_dip, y_dip) {
                    if self.config.theme_bg_enabled {
                        self.render_current_frame();
                    }
                    self.render_settings_window_if_open();
                }
            } else if let Some(slider) = ThemeSliderDrag::from_action(action)
                && let Some(track) = self.settings_slider_track_rect(slider)
            {
                let ratio = timeline_ratio_for_x(track, x_dip);
                if self.apply_theme_slider_ratio(slider, ratio) {
                    if self.config.theme_bg_enabled {
                        self.render_current_frame();
                    }
                    self.render_settings_window_if_open();
                }
            }
            return;
        }
        let mut tme = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: hwnd,
            dwHoverTime: 0,
        };
        let _ = unsafe { TrackMouseEvent(&mut tme) };

        let next_hover = self.settings_hit_test(x_dip, y_dip);
        if next_hover != self.settings_state.hovered_action {
            self.settings_state.hovered_action = next_hover;
            self.render_settings_window_if_open();
        }
    }

    pub(super) fn handle_settings_lbutton_up(&mut self, lparam: LPARAM) -> LeftUpOutcome {
        let x_dip = ((lparam.0 & 0xFFFF) as i16 as f32) / self.settings_dpi_scale;
        let y_dip = (((lparam.0 >> 16) & 0xFFFF) as i16 as f32) / self.settings_dpi_scale;
        if let Some(action) = self.settings_state.dragging_slider.take() {
            if action == UiAction::DragThemeCropBox {
                let _ = self.apply_theme_crop_box_pointer(x_dip, y_dip);
            } else if let Some(slider) = ThemeSliderDrag::from_action(action)
                && let Some(track) = self.settings_slider_track_rect(slider)
            {
                let ratio = timeline_ratio_for_x(track, x_dip);
                let _ = self.apply_theme_slider_ratio(slider, ratio);
            }
            save_config(&self.config);
            if self.config.theme_bg_enabled {
                self.render_current_frame();
            }
            self.render_settings_window_if_open();
            return LeftUpOutcome {
                capture: CaptureChange::Release,
                rearm_track: false,
                open_theme_picker: false,
            };
        }

        let pressed = self.settings_state.pressed_action.take();
        let hit = self.settings_hit_test(x_dip, y_dip);
        if let Some(action) = hit
            && (pressed.is_none() || pressed == Some(action))
        {
            if action == UiAction::ChooseThemeImage {
                return LeftUpOutcome {
                    capture: CaptureChange::None,
                    rearm_track: false,
                    open_theme_picker: true,
                };
            }
            self.execute_settings_action(action);
        }
        LeftUpOutcome::none()
    }

    pub(super) fn execute_settings_action(&mut self, action: UiAction) {
        match action {
            UiAction::SelectSettingsTab(tab) => {
                if self.settings_state.tab != tab {
                    self.settings_state.tab = tab;
                    self.settings_state.scroll_dip = 0.0;
                    self.settings_state.hovered_action = None;
                }
            }
            UiAction::SelectThemePreview(mode) => {
                self.settings_state.theme_preview = mode;
            }
            UiAction::SelectAntiPreviewSource(src) => {
                self.settings_state.anti_preview_source = src;
            }
            UiAction::SelectAntiPreviewState(st) => {
                self.settings_state.anti_preview_state = st;
            }
            UiAction::ToggleSettingsMaximize => {
                self.toggle_settings_maximize();
                return;
            }
            UiAction::CloseSettingsWindow => {
                self.close_settings_window();
                return;
            }
            UiAction::ExitApp => {
                self.shutdown_and_destroy();
                return;
            }
            UiAction::SelectMonitor(idx) => {
                if idx < self.monitors.len() {
                    self.config.monitor_index = idx;
                    self.reposition_for_selected_monitor();
                    self.refresh_fullscreen_state();
                    self.apply_target_and_render();
                    save_config(&self.config);
                }
            }
            UiAction::ToggleAppNotification(idx) => {
                self.toggle_notify_app_at(idx);
            }
            UiAction::SelectAudioDevice(idx) => {
                self.select_audio_device_at(idx);
            }
            UiAction::HideIsland => {
                if self.config.visible {
                    self.execute_ui_action(UiAction::HideIsland);
                } else {
                    self.config.visible = true;
                    self.sync_fullscreen_timer();
                    self.apply_target_and_render();
                    self.update_tray_tooltip();
                    save_config(&self.config);
                }
            }
            other => {
                self.execute_ui_action(other);
            }
        }
        self.render_settings_window_if_open();
    }
}

fn fill_minmax_for_monitor(hwnd: HWND, lparam: LPARAM) {
    let mon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if !unsafe { GetMonitorInfoW(mon, &mut mi) }.as_bool() {
        return;
    }
    let dpi = read_dpi_scale_for_hwnd(hwnd);
    let mmi = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
    mmi.ptMaxPosition.x = mi.rcWork.left - mi.rcMonitor.left;
    mmi.ptMaxPosition.y = mi.rcWork.top - mi.rcMonitor.top;
    mmi.ptMaxSize.x = (mi.rcWork.right - mi.rcWork.left).max(400);
    mmi.ptMaxSize.y = (mi.rcWork.bottom - mi.rcWork.top).max(320);
    mmi.ptMinTrackSize.x = (640.0 * dpi).round() as i32;
    mmi.ptMinTrackSize.y = (460.0 * dpi).round() as i32;
}

unsafe extern "system" fn settings_window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_NCCREATE {
        let cs = unsafe {
            &*(lparam.0 as *const windows::Win32::UI::WindowsAndMessaging::CREATESTRUCTW)
        };
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize) };
        return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
    }
    match msg {
        WM_NCCALCSIZE if wparam.0 != 0 => LRESULT(0),
        WM_GETMINMAXINFO => {
            fill_minmax_for_monitor(hwnd, lparam);
            LRESULT(0)
        }
        WM_SIZE if wparam.0 as u32 != SIZE_MINIMIZED => {
            let w = (lparam.0 & 0xFFFF) as i16 as i32;
            let h = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            if let Some(ctrl) = get_controller_mut(hwnd) {
                ctrl.handle_settings_resize(hwnd, w, h);
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let suggested = unsafe { &*(lparam.0 as *const RECT) };
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
            if let Some(ctrl) = get_controller_mut(hwnd) {
                ctrl.handle_settings_resize(
                    hwnd,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                );
            }
            LRESULT(0)
        }
        WM_NCHITTEST => {
            let mut pt = POINT {
                x: (lparam.0 & 0xFFFF) as i16 as i32,
                y: ((lparam.0 >> 16) & 0xFFFF) as i16 as i32,
            };
            let _ = unsafe { ScreenToClient(hwnd, &mut pt) };
            if let Some(ctrl) = get_controller_mut(hwnd) {
                let dpi = ctrl.settings_dpi_scale.clamp(0.5, 4.0);
                let x_dip = pt.x as f32 / dpi;
                let y_dip = pt.y as f32 / dpi;
                if crate::state::settings_titlebar_drag_allowed(
                    ctrl.settings_state.width_dip,
                    ctrl.settings_state.height_dip,
                    x_dip,
                    y_dip,
                ) {
                    return LRESULT(HTCAPTION as isize);
                }
            }
            LRESULT(HTCLIENT as isize)
        }
        WM_NCLBUTTONDBLCLK => {
            if wparam.0 as isize == HTCAPTION as isize
                && let Some(ctrl) = get_controller_mut(hwnd)
            {
                ctrl.toggle_settings_maximize();
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_SETCURSOR => {
            if (lparam.0 & 0xFFFF) as u32 == HTCLIENT
                && let Some(ctrl) = get_controller_mut(hwnd)
            {
                let cursor = if ctrl.settings_state.hovered_action.is_some()
                    || ctrl.settings_state.dragging_slider.is_some()
                {
                    ctrl.cursor_hand
                } else {
                    ctrl.cursor_arrow
                };
                unsafe { SetCursor(Some(cursor)) };
                return LRESULT(1);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_KEYDOWN => {
            if wparam.0 as u16 == VK_ESCAPE.0
                && let Some(ctrl) = get_controller_mut(hwnd)
            {
                ctrl.close_settings_window();
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_MOUSEWHEEL => {
            if let Some(ctrl) = get_controller_mut(hwnd) {
                ctrl.handle_settings_wheel(hwnd, wparam, lparam);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            if let Some(ctrl) = get_controller_mut(hwnd) {
                ctrl.handle_settings_mouse_move(hwnd, lparam);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            if let Some(ctrl) = get_controller_mut(hwnd)
                && ctrl.settings_state.hovered_action.take().is_some()
            {
                ctrl.render_settings_window_if_open();
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let cap = get_controller_mut(hwnd)
                .map_or(CaptureChange::None, |c| c.handle_settings_lbutton_down(lparam));
            if cap == CaptureChange::Acquire {
                unsafe { let _ = SetCapture(hwnd); };
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let outcome = get_controller_mut(hwnd)
                .map_or(LeftUpOutcome::none(), |c| c.handle_settings_lbutton_up(lparam));
            if outcome.capture == CaptureChange::Release {
                unsafe { let _ = ReleaseCapture(); };
            }
            if outcome.open_theme_picker {
                let picked = pick_theme_image_dialog(hwnd);
                if let Some(ctrl) = get_controller_mut(hwnd) {
                    ctrl.apply_picked_theme_path(picked);
                    ctrl.render_settings_window_if_open();
                }
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            if let Some(ctrl) = get_controller_mut(hwnd) {
                ctrl.settings_state.dragging_slider = None;
                ctrl.settings_state.pressed_action = None;
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            if let Some(ctrl) = get_controller_mut(hwnd) {
                ctrl.close_settings_window();
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            let ptr = unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) } as *mut WindowController;
            if !ptr.is_null() {
                let ctrl = unsafe { &mut *ptr };
                ctrl.settings_hwnd = None;
                ctrl.settings_state.open = false;
                ctrl.renderer.detach_settings_host();
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}
