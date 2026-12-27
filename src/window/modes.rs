use super::*;

impl WindowController {
    pub(super) fn active_monitor(&self) -> DisplayMonitor {
        select_monitor_or_default(&self.monitors, self.config.monitor_index)
    }

    pub(super) fn visible_anti_slots(&self) -> Vec<&AntiProgressSnapshot> {
        if !self.config.anti_monitor_enabled {
            return Vec::new();
        }
        let now = now_unix_ms();
        let active_expanded_key = (self.requested_mode == IslandMode::AntiExpanded)
            .then_some(self.anti_expanded_key.as_deref())
            .flatten();
        self.anti_slots
            .iter()
            .filter(|snap| {
                if snap.is_stale(now) {
                    return false;
                }
                let key = snap.slot_key();
                if self
                    .dismissed_anti_keys
                    .iter()
                    .any(|(k, ts)| k == &key && snap.updated_unix_ms <= *ts)
                {
                    return false;
                }
                if !snap.state.is_running() && active_expanded_key != Some(key.as_str()) {
                    let limit = if snap.state == AntiAgentState::Error {
                        ANTI_ERROR_DISPLAY_MS as u64
                    } else {
                        ANTI_TERMINAL_DISPLAY_MS as u64
                    };
                    if now.saturating_sub(snap.updated_unix_ms) > limit {
                        return false;
                    }
                }
                true
            })
            .collect()
    }

    pub(super) fn anti_display_snapshot(&self) -> Option<&AntiProgressSnapshot> {
        let slots = self.visible_anti_slots();
        if slots.is_empty() {
            return None;
        }
        if self.requested_mode == IslandMode::AntiExpanded
            && let Some(target_key) = self.anti_expanded_key.as_deref()
            && let Some(found) = slots.iter().find(|s| s.slot_key() == target_key)
        {
            return Some(*found);
        }
        Some(slots[0])
    }

    pub(super) fn anti_secondary_snapshot(&self) -> Option<&AntiProgressSnapshot> {
        let slots = self.visible_anti_slots();
        if slots.len() < 2 {
            return None;
        }
        let primary_key = self.anti_display_snapshot().map(|s| s.slot_key());
        slots
            .into_iter()
            .find(|s| primary_key.as_deref() != Some(s.slot_key().as_str()))
    }

    pub(super) fn active_left_anti_rect(&self, pill: PillRectDip) -> Option<PillRectDip> {
        if !self.config.visible || self.fullscreen_active || self.anti_secondary_snapshot().is_none()
        {
            return None;
        }
        secondary_anti_pill_rect(pill, self.current_effective_mode(), self.config.shelf_position)
    }

    pub(super) fn is_anti_spinner_active(&self) -> bool {
        let primary_spin = self.active_hud.is_none()
            && self.anti_display_snapshot().is_some_and(|s| s.state.is_running())
            && matches!(
                self.current_effective_mode(),
                IslandMode::Compact | IslandMode::Slim | IslandMode::AntiExpanded
            );
        let secondary_spin = self
            .anti_secondary_snapshot()
            .is_some_and(|s| s.state.is_running())
            && self
                .active_left_anti_rect(self.animator.current_pill())
                .is_some();
        primary_spin || secondary_spin
    }

    pub(super) fn current_effective_mode(&self) -> IslandMode {
        effective_mode(
            self.requested_mode,
            &self.config,
            self.fullscreen_active,
            self.media_state.has_session,
            self.active_hud.is_some() || self.anti_display_snapshot().is_some(),
        )
    }

    pub(super) fn refresh_monitors(&mut self) {
        self.monitors = enumerate_monitors();
        if !self.monitors.is_empty() {
            self.config.monitor_index %= self.monitors.len();
        }
        self.reposition_for_selected_monitor();
    }

    pub(super) fn reposition_for_selected_monitor(&mut self) {
        let mon = self.active_monitor();
        if (mon.dpi_scale - self.dpi_scale).abs() >= 0.001 {
            self.dpi_scale = mon.dpi_scale;
            let _ = self.renderer.resize_for_dpi(mon.dpi_scale);
            self.last_region = None;
        }

        let (w, h) = compute_surface_size_px(self.dpi_scale);
        let (x, y) = compute_window_origin_px(mon.monitor_rect.0, mon.monitor_rect.2, mon.work_top, w);
        let next_rect = (x, y, w, h);
        if self.last_window_rect != Some(next_rect) {
            self.last_window_rect = Some(next_rect);
            unsafe {
                let _ = SetWindowPos(
                    self.hwnd,
                    None,
                    x,
                    y,
                    w,
                    h,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    }

    pub(super) fn sync_fullscreen_timer(&self) {
        if self.config.visible && self.config.auto_hide_fullscreen {
            unsafe {
                let _ = SetTimer(
                    Some(self.hwnd),
                    TIMER_FULLSCREEN_CHECK_ID,
                    FULLSCREEN_CHECK_INTERVAL_MS,
                    None,
                );
            }
        } else {
            let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_FULLSCREEN_CHECK_ID) };
        }
    }

    pub(super) fn refresh_fullscreen_state(&mut self) -> bool {
        let next = if self.config.auto_hide_fullscreen {
            let mon_rect = self.active_monitor().monitor_rect;
            is_foreground_fullscreen_on_monitor(self.hwnd, mon_rect)
        } else {
            false
        };
        if next != self.fullscreen_active {
            self.fullscreen_active = next;
            if next {
                // Hide immediately on Fullscreen entry so the pill never overlays games or fullscreen video.
                let need_release = self.reset_pointer_and_drag_state();
                self.clear_hud_state_quiet();
                self.clear_app_notifications_quiet();
                if self.requested_mode == IslandMode::AppNotification {
                    self.requested_mode = self.collapsed_rest_mode();
                }
                self.animator = IslandAnimator::new(IslandMode::Hidden);
                unsafe {
                    let _ = ShowWindow(self.hwnd, SW_HIDE);
                }
                self.apply_empty_region();
                self.update_vsync_activity();
                self.update_tray_tooltip();
                return need_release;
            } else {
                self.apply_target_and_render();
                self.update_tray_tooltip();
            }
        }
        false
    }

    pub(super) fn toggle_visibility_from_tray(&mut self) {
        if self.current_effective_mode() == IslandMode::Hidden {
            self.config.visible = true;
            self.requested_mode = IslandMode::Compact;
            if !self.mouse_tracked && self.should_collapse_to_slim() {
                self.schedule_compact_to_notch();
            }
        } else {
            self.cancel_compact_to_notch();
            let _ = self.reset_pointer_and_drag_state();
            self.config.visible = false;
        }
        self.sync_fullscreen_timer();
        self.apply_target_and_render();
        self.update_tray_tooltip();
        save_config(&self.config);
    }

    pub(super) fn wake_from_duplicate_launch(&mut self) {
        self.config.visible = true;
        self.requested_mode = if self.media_state.has_session {
            self.cancel_compact_to_notch();
            IslandMode::Expanded
        } else {
            if !self.mouse_tracked && self.should_collapse_to_slim() {
                self.schedule_compact_to_notch();
            }
            IslandMode::Compact
        };
        if self.requested_mode == IslandMode::Expanded && !self.mouse_tracked {
            self.schedule_auto_collapse(AUTO_COLLAPSE_DELAY_MS);
        }
        self.sync_fullscreen_timer();
        self.apply_target_and_render();
        self.update_tray_tooltip();
    }

    pub(super) fn apply_target_and_render(&mut self) {
        let was_animating = self.animator.is_animating();
        let mode = self.current_effective_mode();
        self.animator.set_target_mode_with_counts(
            mode,
            self.audio_devices.len(),
            self.media_state.sessions.len(),
        );

        if mode != IslandMode::Hidden {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }

        if !was_animating && self.animator.is_animating() {
            // Render the first animation frame immediately instead of waiting for the next background ticker beat.
            let _ = self.animator.step(Instant::now());
            self.render_current_frame();
        } else if !self.animator.is_animating() || self.vsync.is_none() || mode == IslandMode::Hidden {
            self.render_current_frame();
        }
        if self.animator.should_hide_window() {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            self.apply_empty_region();
        }
        self.update_vsync_activity();
        self.sync_timeline_timer();
        self.render_settings_window_if_open();
    }

    pub(super) fn request_smooth_render(&mut self) {
        if self.animator.is_animating() && self.vsync.is_some() {
            return;
        }
        if (self.dragging_timeline || self.dragging_volume) && self.vsync.is_some() {
            self.drag_render_dirty = true;
            self.update_vsync_activity();
            return;
        }
        self.render_current_frame();
    }

    pub(super) fn sync_timeline_timer(&self) {
        let mode = self.current_effective_mode();
        let need_timeline = self.media_state.has_session
            && self.media_state.is_playing
            && self.media_state.timeline.available
            && (mode == IslandMode::Expanded
                || (matches!(mode, IslandMode::Slim | IslandMode::Compact)
                    && !self.config.visualizer_enabled
                    && self.active_hud.is_none()));
        if need_timeline {
            unsafe {
                let _ = SetTimer(
                    Some(self.hwnd),
                    TIMER_TIMELINE_TICK_ID,
                    TIMELINE_TICK_INTERVAL_MS,
                    None,
                );
            }
        } else {
            let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_TIMELINE_TICK_ID) };
        }
    }

    pub(super) fn handle_vsync_tick(&mut self) {
        if let Some(vsync) = &self.vsync {
            vsync.clear_pending();
        }
        let was_animating = self.animator.is_animating();
        let still_animating = self.animator.step(Instant::now());
        if self.config.visualizer_enabled && self.media_state.is_playing {
            self.visualizer_phase = (self.visualizer_phase + 0.32) % std::f32::consts::TAU;
        }
        let anti_spinning = self.is_anti_spinner_active();
        if anti_spinning {
            self.anti_spinner_phase = (self.anti_spinner_phase + 0.34) % std::f32::consts::TAU;
        }

        let is_dragging = self.dragging_timeline || self.dragging_volume;
        let should_render = still_animating
            || was_animating
            || (is_dragging && self.drag_render_dirty)
            || (!is_dragging && self.config.visualizer_enabled && self.media_state.is_playing)
            || (!is_dragging && anti_spinning);
        if should_render {
            self.drag_render_dirty = false;
            self.render_current_frame();
        }

        if self.animator.should_hide_window() {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            self.apply_empty_region();
        }

        if was_animating && !still_animating {
            self.sync_pointer_presence();
        }
        if !still_animating {
            self.update_vsync_activity();
        }
    }

    pub(super) fn update_vsync_activity(&self) {
        let vis_active = self.config.visualizer_enabled
            && self.media_state.has_session
            && self.media_state.is_playing
            && matches!(
                self.current_effective_mode(),
                IslandMode::Compact | IslandMode::Slim
            );
        let ticker_mode = if self.animator.is_animating()
            || self.dragging_timeline
            || self.dragging_volume
        {
                TickerMode::VSync
            } else if vis_active || self.is_anti_spinner_active() {
                TickerMode::VisualizerSlow
            } else {
                TickerMode::Off
            };
        if let Some(vsync) = &self.vsync {
            vsync.set_mode(ticker_mode);
        }
    }

    pub(super) fn is_shelf_drag_active(&self) -> bool {
        self.shelf.drag_hover || self.shelf_auto_opened_by_drag
    }

    pub(super) fn should_show_shelf(&self) -> bool {
        self.config.visible
            && !self.fullscreen_active
            && self.config.shelf_enabled
            && (!self.config.shelf_auto_hide_empty
                || self.shelf.open
                || self.shelf.drag_hover
                || !self.shelf.items.is_empty())
    }

    pub(super) fn active_drag_bridge_rect(&self, pill: PillRectDip) -> Option<PillRectDip> {
        if !self.is_shelf_drag_active() {
            return None;
        }
        let sr = self.active_shelf_rect(pill)?;
        let (bridge_left, bridge_right) = if sr.left >= pill.left + pill.width {
            (
                (pill.left + pill.width - 2.0).max(0.0),
                (sr.left + 2.0).min(MAX_SURFACE_WIDTH_DIP),
            )
        } else {
            (
                (sr.left + sr.width - 2.0).max(0.0),
                (pill.left + 2.0).min(MAX_SURFACE_WIDTH_DIP),
            )
        };
        if bridge_right <= bridge_left {
            return None;
        }
        let top = pill.top.min(sr.top);
        let bottom = (pill.top + pill.height).max(sr.top + sr.height);
        Some(PillRectDip {
            left: bridge_left,
            top,
            width: bridge_right - bridge_left,
            height: (bottom - top).max(8.0),
            corner_radius: 1.0,
        })
    }

    pub(super) fn active_shelf_rect(&self, pill: PillRectDip) -> Option<PillRectDip> {
        if !self.should_show_shelf() {
            return None;
        }
        shelf_pill_rect_with_position(
            pill,
            self.current_effective_mode(),
            self.shelf.open,
            self.shelf.items.len(),
            self.config.shelf_position,
        )
    }

    pub(super) fn render_current_frame(&mut self) {
        let mode = self.current_effective_mode();
        if mode == IslandMode::Hidden && self.animator.should_hide_window() {
            self.renderer.hide_backdrop();
            return;
        }

        let pill = self.animator.current_pill();
        let display_mode = if mode == IslandMode::Hidden {
            self.animator.target_mode
        } else {
            mode
        };
        let notice_view = self.active_notice.as_ref().map(ActiveNotice::as_view);
        let anti_snap = if matches!(
            display_mode,
            IslandMode::Compact | IslandMode::Slim | IslandMode::AntiExpanded
        ) {
            self.anti_display_snapshot().cloned()
        } else {
            None
        };
        let anti_secondary = if self.active_left_anti_rect(pill).is_some() {
            self.anti_secondary_snapshot().cloned()
        } else {
            None
        };
        let shelf_visible = self.should_show_shelf()
            && matches!(
                display_mode,
                IslandMode::Slim | IslandMode::Compact | IslandMode::Expanded
            );
        let shelf_view = ShelfRenderInput {
            visible: shelf_visible,
            open: self.shelf.open,
            drag_hover: self.shelf.drag_hover,
            items: &self.shelf.items,
            scroll: self.shelf.scroll,
        };

        let active_notif = if display_mode == IslandMode::AppNotification {
            self.app_notif_queue.get(self.app_notif_index)
        } else {
            None
        };
        let frame = RenderFrameInput {
            pill,
            mode: display_mode,
            pill_opacity: self.animator.opacity.value,
            content_alpha: self.animator.content_alpha.value,
            config: &self.config,
            media: &self.media_state,
            active_hud: if display_mode == IslandMode::Compact {
                self.active_hud
            } else {
                None
            },
            volume_scrub_ratio: if self.dragging_volume {
                self.volume_drag_ratio
            } else {
                None
            },
            hovered_action: self.hovered_action,
            timeline_scrub_ratio: if self.dragging_timeline {
                self.timeline_drag_ratio
            } else {
                None
            },
            visualizer_phase: self.visualizer_phase,
            audio_devices: &self.audio_devices,
            audio_device_scroll: self.audio_device_scroll,
            volume_snapshot: self.volume_snapshot,
            current_audio_device_name: self.current_audio_device_name.as_deref(),
            current_audio_device_kind: self.current_audio_device_kind,
            hud_device_name: self.hud_device_name.as_deref(),
            notice: if display_mode == IslandMode::Notice {
                notice_view
            } else {
                None
            },
            anti: anti_snap.as_ref(),
            anti_secondary: anti_secondary.as_ref(),
            anti_spinner_phase: self.anti_spinner_phase,
            app_notification: active_notif,
            app_notif_index: self.app_notif_index,
            app_notif_total: self.app_notif_queue.len(),
            shelf: shelf_view,
        };
        let _ = self.renderer.render(&frame);

        if self.animator.opacity.value > 0.02 {
            self.update_window_region(pill);
        }
    }

    pub(super) fn update_window_region(&mut self, pill: PillRectDip) {
        let shelf_rgn = self
            .active_shelf_rect(pill)
            .map(|sr| compute_pill_region_px(sr, self.dpi_scale));
        let left_anti_rgn = self
            .active_left_anti_rect(pill)
            .map(|lr| compute_pill_region_px(lr, self.dpi_scale));
        let bridge_rgn = self
            .active_drag_bridge_rect(pill)
            .map(|br| compute_pill_region_px(br, self.dpi_scale).0);

        if self.animator.is_animating() {
            if self.animator.target_mode == IslandMode::Hidden {
                return;
            }
            let cur_rgn = compute_pill_region_px(pill, self.dpi_scale);
            let extras_unchanged = self.last_shelf_region == shelf_rgn
                && self.last_left_anti_region == left_anti_rgn
                && self.last_bridge_region == bridge_rgn;
            let already_covers_rect = self.last_region.is_some_and(|(prev, diam)| {
                diam == 0
                    && prev.left <= cur_rgn.0.left
                    && prev.top <= cur_rgn.0.top
                    && prev.right >= cur_rgn.0.right
                    && prev.bottom >= cur_rgn.0.bottom
            });
            if already_covers_rect && extras_unchanged {
                return;
            }
            let (tw, th, _, _) = target_dimensions_for_view(
                self.animator.target_mode,
                self.audio_devices.len(),
                self.media_state.sessions.len(),
            );
            let t_top = target_top_for_mode(self.animator.target_mode);
            let t_left = (MAX_SURFACE_WIDTH_DIP - tw) * 0.5;
            let left = (pill.left.min(t_left) - 14.0).max(0.0);
            let top = (pill.top.min(t_top) - 6.0).max(0.0);
            let right = ((pill.left + pill.width).max(t_left + tw) + 14.0).min(MAX_SURFACE_WIDTH_DIP);
            let bottom = ((pill.top + pill.height).max(t_top + th) + 10.0).min(MAX_SURFACE_HEIGHT_DIP);
            let union_pill = PillRectDip {
                left,
                top,
                width: (right - left).max(24.0),
                height: (bottom - top).max(8.0),
                corner_radius: 1.0,
            };
            let (rect, _) = compute_pill_region_px(union_pill, self.dpi_scale);
            self.apply_combined_regions((rect, 0), shelf_rgn, left_anti_rgn, bridge_rgn);
        } else {
            let exact = compute_pill_region_px(pill, self.dpi_scale);
            if self.last_region != Some(exact)
                || self.last_shelf_region != shelf_rgn
                || self.last_left_anti_region != left_anti_rgn
                || self.last_bridge_region != bridge_rgn
            {
                self.apply_combined_regions(exact, shelf_rgn, left_anti_rgn, bridge_rgn);
            }
        }
    }

    pub(super) fn apply_combined_regions(
        &mut self,
        primary: (PixelRect, i32),
        secondary: Option<(PixelRect, i32)>,
        left_anti: Option<(PixelRect, i32)>,
        bridge: Option<PixelRect>,
    ) {
        let make_hrgn = |(rect, diameter): (PixelRect, i32)| -> HRGN {
            if diameter == 0 {
                unsafe { CreateRectRgn(rect.left, rect.top, rect.right, rect.bottom) }
            } else {
                unsafe {
                    CreateRoundRectRgn(
                        rect.left,
                        rect.top,
                        rect.right,
                        rect.bottom,
                        diameter,
                        diameter,
                    )
                }
            }
        };

        let rgn_main = make_hrgn(primary);
        if rgn_main.is_invalid() {
            return;
        }
        for extra in [secondary, left_anti, bridge.map(|r| (r, 0))]
            .into_iter()
            .flatten()
        {
            let rgn_extra = make_hrgn(extra);
            if !rgn_extra.is_invalid() {
                unsafe {
                    let _ = CombineRgn(Some(rgn_main), Some(rgn_main), Some(rgn_extra), RGN_OR);
                    let _ = DeleteObject(HGDIOBJ(rgn_extra.0));
                }
            }
        }
        if unsafe { SetWindowRgn(self.hwnd, Some(rgn_main), false) } == 0 {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(rgn_main.0));
            }
        } else {
            self.last_region = Some(primary);
            self.last_shelf_region = secondary;
            self.last_left_anti_region = left_anti;
            self.last_bridge_region = bridge;
        }
    }

    pub(super) fn apply_empty_region(&mut self) {
        self.last_region = None;
        self.last_shelf_region = None;
        self.last_left_anti_region = None;
        self.last_bridge_region = None;
        let rgn = unsafe { CreateRectRgn(0, 0, 0, 0) };
        if !rgn.is_invalid() && unsafe { SetWindowRgn(self.hwnd, Some(rgn), false) } == 0 {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(rgn.0));
            }
        }
    }

    pub(super) fn update_tray_tooltip(&self) {
        if let Some(tray) = &self.tray {
            let msg = self.build_tray_tooltip();
            tray.update_tooltip(&msg);
        }
    }

    pub(super) fn should_collapse_to_slim(&self) -> bool {
        self.config.notch_collapse_after_4s
            || (self.config.auto_hide_when_idle && !self.media_state.has_session)
    }

    pub(super) fn collapsed_rest_mode(&self) -> IslandMode {
        if self.media_state.has_session || !self.should_collapse_to_slim() {
            IslandMode::Compact
        } else {
            IslandMode::Slim
        }
    }

    pub(super) fn schedule_auto_collapse(&self, delay_ms: u32) {
        unsafe {
            let _ = SetTimer(Some(self.hwnd), TIMER_AUTO_COLLAPSE_ID, delay_ms, None);
        }
    }

    pub(super) fn cancel_auto_collapse(&self) {
        let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_AUTO_COLLAPSE_ID) };
    }

    pub(super) fn schedule_compact_to_notch(&self) {
        unsafe {
            let _ = SetTimer(
                Some(self.hwnd),
                TIMER_COMPACT_TO_NOTCH_ID,
                COMPACT_TO_NOTCH_DELAY_MS,
                None,
            );
        }
    }

    pub(super) fn cancel_compact_to_notch(&self) {
        let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_COMPACT_TO_NOTCH_ID) };
    }

    pub(super) fn handle_compact_to_notch_timer(&mut self) {
        self.cancel_compact_to_notch();
        if !self.mouse_tracked
            && !self.dragging_timeline
            && !self.is_shelf_drag_active()
            && self.requested_mode == IslandMode::Compact
            && self.should_collapse_to_slim()
        {
            self.requested_mode = IslandMode::Slim;
            self.hovered_action = None;
            self.apply_target_and_render();
        }
    }

    pub(super) fn handle_auto_collapse_timer(&mut self) {
        self.cancel_auto_collapse();
        if !self.mouse_tracked
            && !self.dragging_timeline
            && !self.is_shelf_drag_active()
            && matches!(
                self.requested_mode,
                IslandMode::Expanded | IslandMode::AntiExpanded
            )
        {
            self.requested_mode = if self.should_collapse_to_slim() {
                IslandMode::Slim
            } else {
                self.collapsed_rest_mode()
            };
            self.hovered_action = None;
            self.apply_target_and_render();
        }
    }

    pub(super) fn sync_mode_after_collapse_policy_change(&mut self) {
        if self.should_collapse_to_slim() {
            if self.requested_mode == IslandMode::Compact && !self.mouse_tracked {
                self.schedule_compact_to_notch();
            }
        } else {
            self.cancel_compact_to_notch();
            if self.requested_mode == IslandMode::Slim {
                self.requested_mode = IslandMode::Compact;
            }
            if self.audio_devices_return_mode == IslandMode::Slim {
                self.audio_devices_return_mode = IslandMode::Compact;
            }
        }
    }

    pub(super) fn normalized_subview_return_mode(&self, saved: IslandMode) -> IslandMode {
        match saved {
            IslandMode::Expanded => IslandMode::Expanded,
            IslandMode::AntiExpanded => {
                if self.anti_display_snapshot().is_some() {
                    IslandMode::AntiExpanded
                } else {
                    self.collapsed_rest_mode()
                }
            }
            _ => self.collapsed_rest_mode(),
        }
    }

    pub(super) fn apply_return_mode(&mut self, next: IslandMode) {
        self.requested_mode = next;
        if matches!(next, IslandMode::Expanded | IslandMode::AntiExpanded) && !self.mouse_tracked {
            self.schedule_auto_collapse(AUTO_COLLAPSE_DELAY_MS);
        } else if next == IslandMode::Compact
            && !self.mouse_tracked
            && self.config.notch_collapse_after_4s
        {
            self.schedule_compact_to_notch();
        }
    }

    pub(super) fn clear_app_notifications_quiet(&mut self) {
        self.cancel_app_notif_expire();
        self.app_notif_queue.clear();
        self.app_notif_index = 0;
    }
}
