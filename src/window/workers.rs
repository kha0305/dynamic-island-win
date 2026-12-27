use super::*;

impl WindowController {
    pub(super) fn handle_media_update(&mut self) {
        let Some(worker) = &self.media_worker else {
            return;
        };
        let Some(update) = worker.drain_latest_update() else {
            return;
        };

        let was_has_session = self.media_state.has_session;
        let same_track = update.display.has_session
            && was_has_session
            && update.display.active_session_id == self.media_state.active_session_id
            && update.display.title == self.media_state.title
            && update.display.artist == self.media_state.artist;
        let track_changed = update.display.has_session && !same_track;
        let preserve_local_timeline = same_track
            && update.display.timeline.available
            && (self.dragging_timeline
                || self
                    .seek_hold_until
                    .is_some_and(|until| Instant::now() < until));
        let prev_timeline = self.media_state.timeline;
        self.media_state = update.display;
        if preserve_local_timeline {
            self.media_state.timeline = prev_timeline;
        } else if !same_track {
            self.seek_hold_until = None;
            self.dragging_timeline = false;
            self.timeline_drag_ratio = None;
        }
        self.renderer
            .update_artwork(update.artwork, self.config.theme_accent_enabled);

        if self.media_state.has_session {
            if track_changed
                && matches!(self.requested_mode, IslandMode::Slim | IslandMode::Compact)
            {
                // Expand to Compact for 4s on new track/change to show title before collapsing back to Notch.
                self.requested_mode = IslandMode::Compact;
                if self.config.notch_collapse_after_4s && !self.mouse_tracked {
                    self.schedule_compact_to_notch();
                } else {
                    self.cancel_compact_to_notch();
                }
            } else if self.requested_mode == IslandMode::Slim && !self.should_collapse_to_slim() {
                self.requested_mode = IslandMode::Compact;
                self.cancel_compact_to_notch();
            }
        } else {
            self.cancel_compact_to_notch();
            if self.requested_mode == IslandMode::Compact
                && !self.mouse_tracked
                && !self.is_shelf_drag_active()
                && self.should_collapse_to_slim()
            {
                self.requested_mode = IslandMode::Slim;
            } else if self.requested_mode == IslandMode::Slim && !self.should_collapse_to_slim() {
                self.requested_mode = IslandMode::Compact;
            }
        }

        self.apply_target_and_render();
        self.update_tray_tooltip();
    }

    pub(super) fn schedule_startup_update_check(&self) {
        unsafe {
            let _ = SetTimer(
                Some(self.hwnd),
                TIMER_STARTUP_UPDATE_ID,
                STARTUP_UPDATE_DELAY_MS,
                None,
            );
        }
    }

    pub(super) fn trigger_update_check(&mut self, silent: bool) {
        if self.update_in_progress {
            return;
        }
        self.update_in_progress = true;
        self.update_rx = Some(check_for_updates_async(self.hwnd, silent));
        if !silent {
            self.update_tray_tooltip();
        }
    }

    pub(super) fn schedule_notice_expire(&self) {
        unsafe {
            let _ = SetTimer(
                Some(self.hwnd),
                TIMER_NOTICE_EXPIRE_ID,
                NOTICE_AUTO_DISMISS_MS,
                None,
            );
        }
    }

    pub(super) fn cancel_notice_expire(&self) {
        let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_NOTICE_EXPIRE_ID) };
    }

    pub(super) fn dismiss_notice_state_quiet(&mut self) {
        self.cancel_notice_expire();
        self.active_notice = None;
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn show_notice(
        &mut self,
        kind: NoticeKind,
        title: impl Into<String>,
        message: impl Into<String>,
        primary_label: &'static str,
        primary_role: NoticePrimaryRole,
        secondary_label: Option<&'static str>,
        secondary_role: NoticeSecondaryRole,
        auto_expire: bool,
    ) {
        let return_mode = if let Some(prev) = &self.active_notice {
            prev.return_mode
        } else if matches!(
            self.requested_mode,
            IslandMode::Notice | IslandMode::Hidden
        ) {
            self.collapsed_rest_mode()
        } else {
            self.requested_mode
        };

        self.clear_hud_state_quiet();
        self.cancel_compact_to_notch();
        self.cancel_auto_collapse();
        self.cancel_notice_expire();
        self.hovered_action = None;
        self.active_notice = Some(ActiveNotice {
            kind,
            title: title.into(),
            message: message.into(),
            primary_label,
            primary_role,
            secondary_label,
            secondary_role,
            return_mode,
            auto_expire,
        });
        self.requested_mode = IslandMode::Notice;
        if auto_expire && !self.mouse_tracked {
            self.schedule_notice_expire();
        }
        self.apply_target_and_render();
    }

    pub(super) fn dismiss_notice(&mut self) {
        let Some(notice) = self.active_notice.take() else {
            return;
        };
        self.cancel_notice_expire();
        self.hovered_action = None;
        let next = match notice.return_mode {
            IslandMode::Notice | IslandMode::Hidden => self.collapsed_rest_mode(),
            IslandMode::Compact => self.collapsed_rest_mode(),
            other => other,
        };
        self.requested_mode = next;
        if next == IslandMode::Expanded && !self.mouse_tracked {
            self.schedule_auto_collapse(AUTO_COLLAPSE_DELAY_MS);
        } else if next == IslandMode::Compact && !self.mouse_tracked && self.config.notch_collapse_after_4s {
            self.schedule_compact_to_notch();
        }
        self.apply_target_and_render();
    }

    pub(super) fn show_update_available_notice(&mut self, release: UpdateReleaseInfo) {
        let msg = format!(
            "Đã có phiên bản {} (hiện tại v{APP_VERSION}).\nBạn có muốn tải về và cập nhật ngay không?",
            release.version_tag
        );
        self.show_notice(
            NoticeKind::UpdateAvailable,
            "Có bản cập nhật mới",
            msg,
            "Cập nhật ngay",
            NoticePrimaryRole::InstallUpdate(release),
            Some("Để sau"),
            NoticeSecondaryRole::Dismiss,
            false,
        );
    }

    pub(super) fn start_update_download(&mut self, release: UpdateReleaseInfo) {
        if self.update_in_progress {
            return;
        }
        self.update_in_progress = true;
        self.downloading_release = Some(release.clone());
        let tag = release.version_tag.clone();
        self.update_status_text = Some(format!("Đang tải và xác thực tệp cài đặt cho {tag}..."));
        self.update_rx = Some(download_and_stage_update_async(self.hwnd, release));
        self.update_tray_tooltip();
        self.show_notice(
            NoticeKind::Downloading,
            "Đang tải bản cập nhật",
            format!("Đang tải và xác thực tệp cài đặt cho {tag}..."),
            "Thu gọn",
            NoticePrimaryRole::Dismiss,
            None,
            NoticeSecondaryRole::Dismiss,
            false,
        );
        self.render_settings_window_if_open();
    }

    pub(super) fn handle_check_update_command(&mut self) {
        self.config.visible = true;
        self.sync_fullscreen_timer();
        if self.update_in_progress {
            if self.active_notice.is_some() {
                self.requested_mode = IslandMode::Notice;
                self.apply_target_and_render();
            } else {
                self.show_notice(
                    NoticeKind::Checking,
                    "Kiểm tra cập nhật",
                    "Đang kiểm tra hoặc tải bản cập nhật ở nền...",
                    "Thu gọn",
                    NoticePrimaryRole::Dismiss,
                    None,
                    NoticeSecondaryRole::Dismiss,
                    false,
                );
            }
            self.render_settings_window_if_open();
            return;
        }
        if let Some(release) = self.available_update.clone() {
            self.update_status_text = Some(format!(
                "Đã có phiên bản {} (hiện tại v{APP_VERSION}).",
                release.version_tag
            ));
            self.show_update_available_notice(release);
            self.render_settings_window_if_open();
            return;
        }
        self.update_status_text = Some(format!(
            "Đang kết nối GitHub Releases (hiện tại v{APP_VERSION})..."
        ));
        self.show_notice(
            NoticeKind::Checking,
            "Kiểm tra cập nhật",
            format!("Đang kết nối GitHub Releases (hiện tại v{APP_VERSION})..."),
            "Thu gọn",
            NoticePrimaryRole::Dismiss,
            None,
            NoticeSecondaryRole::Dismiss,
            false,
        );
        self.trigger_update_check(false);
        self.render_settings_window_if_open();
    }

    pub(super) fn handle_update_event(&mut self) {
        let Some(rx) = self.update_rx.take() else {
            return;
        };
        let Ok(event) = rx.try_recv() else {
            self.update_rx = Some(rx);
            return;
        };
        self.update_in_progress = false;
        let failed_release = self.downloading_release.take();
        self.update_tray_tooltip();

        match event {
            UpdaterEvent::CheckUpToDate { silent } => {
                self.available_update = None;
                self.settings_state.has_available_update = false;
                self.update_status_text = Some(format!(
                    "Bạn đang sử dụng phiên bản mới nhất (v{APP_VERSION})."
                ));
                if !silent {
                    self.show_notice(
                        NoticeKind::UpToDate,
                        "Đã là bản mới nhất",
                        format!("Bạn đang sử dụng phiên bản mới nhất (v{APP_VERSION})."),
                        "Đã hiểu",
                        NoticePrimaryRole::Dismiss,
                        None,
                        NoticeSecondaryRole::Dismiss,
                        true,
                    );
                }
            }
            UpdaterEvent::CheckAvailable { release, silent } => {
                self.available_update = Some(release.clone());
                self.settings_state.has_available_update = true;
                self.update_status_text = Some(format!(
                    "Đã có phiên bản {} (hiện tại v{APP_VERSION}).",
                    release.version_tag
                ));
                self.update_tray_tooltip();
                let allow_startup_popup = self.config.visible
                    && !self.fullscreen_active
                    && !matches!(
                        self.requested_mode,
                        IslandMode::AudioDevices | IslandMode::Notice
                    );
                if !silent || allow_startup_popup {
                    self.show_update_available_notice(release);
                }
            }
            UpdaterEvent::CheckError { message, silent } => {
                self.update_status_text = Some(format!("Không thể kiểm tra cập nhật: {message}"));
                if !silent {
                    self.show_notice(
                        NoticeKind::Error,
                        "Không thể kiểm tra cập nhật",
                        message,
                        "Đóng",
                        NoticePrimaryRole::Dismiss,
                        Some("Thử lại"),
                        NoticeSecondaryRole::RetryCheck,
                        false,
                    );
                }
            }
            UpdaterEvent::DownloadReadyToRestart => {
                if let Err(err) = spawn_updated_process() {
                    self.update_status_text = Some(format!("Không thể khởi chạy bản mới: {err}"));
                    self.render_settings_window_if_open();
                    let retry_role = failed_release.map_or(
                        NoticeSecondaryRole::RetryCheck,
                        NoticeSecondaryRole::RetryDownload,
                    );
                    self.show_notice(
                        NoticeKind::Error,
                        "Không thể khởi chạy bản mới",
                        err,
                        "Đóng",
                        NoticePrimaryRole::Dismiss,
                        Some("Thử lại"),
                        retry_role,
                        false,
                    );
                    return;
                }
                self.shutdown_and_destroy();
                return;
            }
            UpdaterEvent::DownloadError { message } => {
                self.update_status_text = Some(format!("Tải bản cập nhật thất bại: {message}"));
                let retry_role = failed_release.map_or(
                    NoticeSecondaryRole::RetryCheck,
                    NoticeSecondaryRole::RetryDownload,
                );
                self.show_notice(
                    NoticeKind::Error,
                    "Tải bản cập nhật thất bại",
                    message,
                    "Đóng",
                    NoticePrimaryRole::Dismiss,
                    Some("Thử lại"),
                    retry_role,
                    false,
                );
            }
        }
        self.render_settings_window_if_open();
    }

    pub(super) fn schedule_hud_expire(&self) {
        self.schedule_hud_expire_ms(HUD_EXPIRE_DELAY_MS);
    }

    pub(super) fn schedule_hud_expire_ms(&self, delay_ms: u32) {
        unsafe {
            let _ = SetTimer(Some(self.hwnd), TIMER_HUD_EXPIRE_ID, delay_ms, None);
        }
    }

    pub(super) fn cancel_hud_expire(&self) {
        let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_HUD_EXPIRE_ID) };
    }

    pub(super) fn clear_hud_state_quiet(&mut self) {
        self.cancel_hud_expire();
        self.active_hud = None;
        self.hud_device_name = None;
        self.hud_device_container_key = None;
        self.dragging_volume = false;
        self.volume_drag_ratio = None;
    }

    pub(super) fn clear_hud(&mut self) {
        let had_hud = self.active_hud.is_some();
        self.clear_hud_state_quiet();
        if had_hud {
            self.sync_pointer_presence();
            self.hovered_action = None;
            if self.mouse_tracked {
                // Cursor is over the pill when HUD expires: hold Compact so it does not drop out under the cursor.
                if self.requested_mode == IslandMode::Slim {
                    self.requested_mode = IslandMode::Compact;
                }
            } else if self.requested_mode == IslandMode::Compact && self.should_collapse_to_slim() {
                self.requested_mode = IslandMode::Slim;
            } else if self.requested_mode == IslandMode::Slim && !self.should_collapse_to_slim() {
                self.requested_mode = IslandMode::Compact;
            }
            self.apply_target_and_render();
        }
    }

    pub(super) fn show_hud(&mut self, hud: HudContent) {
        let delay_ms = match hud {
            HudContent::Device { .. } => DEVICE_HUD_EXPIRE_DELAY_MS,
            _ => HUD_EXPIRE_DELAY_MS,
        };
        self.show_hud_with_duration(hud, delay_ms);
    }

    pub(super) fn show_hud_with_duration(&mut self, hud: HudContent, delay_ms: u32) {
        if !self.config.visible || (self.config.auto_hide_fullscreen && self.fullscreen_active) {
            return;
        }
        if matches!(
            self.requested_mode,
            IslandMode::Expanded
                | IslandMode::AntiExpanded
                | IslandMode::AudioDevices
                | IslandMode::Notice
        ) {
            return;
        }
        if !matches!(hud, HudContent::Device { .. }) {
            self.hud_device_name = None;
            self.hud_device_container_key = None;
        }
        self.cancel_compact_to_notch();
        self.active_hud = Some(hud);
        if self.dragging_volume {
            self.cancel_hud_expire();
        } else {
            // Always arm expiration so HUD returns to media once user stops interacting even if cursor stays on pill.
            self.schedule_hud_expire_ms(delay_ms);
        }
        self.apply_target_and_render();
    }

    pub(super) fn handle_hud_expire_timer(&mut self) {
        self.cancel_hud_expire();
        if self.dragging_volume {
            return;
        }
        self.clear_hud();
    }

    pub(super) fn handle_hud_worker_event(&mut self) {
        let Some(mon) = self.audio_monitor.as_ref() else {
            return;
        };
        let mut latest_sync = None;
        let mut latest_devices: Option<Vec<AudioOutputDevice>> = None;
        let mut latest_device_event: Option<DeviceHudEvent> = None;
        let mut latest_power: Option<(crate::hud::PowerSnapshot, bool)> = None;
        let mut unavailable = false;
        while let Some(ev) = mon.try_recv() {
            match ev {
                HudWorkerEvent::VolumeSync {
                    level,
                    muted,
                    device_name,
                    device_kind,
                    switched_device,
                    show_hud,
                } => {
                    latest_sync =
                        Some((level, muted, device_name, device_kind, switched_device, show_hud));
                    unavailable = false;
                }
                HudWorkerEvent::DevicesChanged { devices } => {
                    latest_devices = Some(devices);
                }
                HudWorkerEvent::DeviceChanged(dev_ev) => {
                    latest_device_event = Some(dev_ev);
                }
                HudWorkerEvent::PowerSync { snap, initial } => {
                    latest_power = Some((snap, initial));
                }
                HudWorkerEvent::AudioUnavailable => {
                    unavailable = true;
                }
            }
        }
        if let Some(devices) = latest_devices {
            if let Some(def) = devices.iter().find(|d| d.is_default) {
                self.current_audio_device_name = Some(def.name.clone());
                self.current_audio_device_kind = def.kind;
            } else if devices.is_empty() {
                self.current_audio_device_name = None;
                self.current_audio_device_kind = AudioOutputKind::Speaker;
            }
            let max_scroll = devices.len().saturating_sub(MAX_AUDIO_DEVICES_VISIBLE);
            self.audio_device_scroll = self.audio_device_scroll.min(max_scroll);
            self.audio_devices = devices;
            if latest_sync.is_none() {
                let mode = self.current_effective_mode();
                if mode == IslandMode::AudioDevices {
                    self.apply_target_and_render();
                } else if matches!(mode, IslandMode::Expanded | IslandMode::Compact)
                    && !self.animator.is_animating()
                {
                    self.render_current_frame();
                }
            }
        }
        if let Some(dev_ev) = latest_device_event
            && self.config.hud_device_enabled
        {
            if dev_ev.is_battery_refresh {
                if let Some(HudContent::Device {
                    category: DeviceHudCategory::Bluetooth,
                    connected: true,
                    ..
                }) = self.active_hud
                    && self.hud_device_container_key.as_deref() == Some(&dev_ev.container_key)
                {
                    self.hud_device_name = Some(dev_ev.name);
                    self.active_hud = Some(HudContent::Device {
                        category: dev_ev.category,
                        connected: true,
                        battery_percent: dev_ev.battery_percent,
                    });
                    self.request_smooth_render();
                }
            } else {
                self.hud_device_name = Some(dev_ev.name);
                self.hud_device_container_key = Some(dev_ev.container_key);
                self.show_hud_with_duration(
                    HudContent::Device {
                        category: dev_ev.category,
                        connected: dev_ev.connected,
                        battery_percent: dev_ev.battery_percent,
                    },
                    DEVICE_HUD_EXPIRE_DELAY_MS,
                );
            }
        }
        if let Some((snap, initial)) = latest_power {
            if initial {
                if self.power_tracker.last_snapshot().is_none() {
                    let _ = self.power_tracker.evaluate_update(snap);
                }
            } else if let Some((next, low_battery)) = self.power_tracker.evaluate_update(snap)
                && self.config.hud_power_enabled
            {
                self.show_hud(HudContent::Power {
                    on_ac: next.on_ac,
                    percent: next.percent,
                    low_battery,
                });
            } else if let Some(HudContent::Power {
                on_ac,
                percent,
                low_battery,
            }) = self.active_hud
                && on_ac == snap.on_ac
                && percent != snap.percent
            {
                self.active_hud = Some(HudContent::Power {
                    on_ac: snap.on_ac,
                    percent: snap.percent,
                    low_battery,
                });
                self.request_smooth_render();
            }
        }
        if unavailable && latest_sync.is_none() {
            self.volume_snapshot.available = false;
            return;
        }
        if let Some((level, muted, device_name, device_kind, switched_device, show_hud)) =
            latest_sync
        {
            if let Some(name) = device_name {
                self.current_audio_device_name = Some(name);
            }
            self.current_audio_device_kind = device_kind;
            let holding = self.dragging_volume
                || self
                    .volume_hold_until
                    .is_some_and(|until| Instant::now() < until);
            if !holding {
                self.volume_snapshot = VolumeSnapshot {
                    level,
                    muted,
                    available: true,
                };
                if show_hud && self.config.hud_volume_enabled {
                    self.show_hud(HudContent::Volume {
                        level,
                        muted,
                        show_device_name: switched_device,
                    });
                } else if matches!(self.active_hud, Some(HudContent::Volume { .. })) {
                    self.active_hud = Some(HudContent::Volume {
                        level,
                        muted,
                        show_device_name: switched_device,
                    });
                    self.request_smooth_render();
                } else if matches!(
                    self.current_effective_mode(),
                    IslandMode::Expanded | IslandMode::AudioDevices | IslandMode::Compact
                ) && !self.animator.is_animating()
                {
                    self.render_current_frame();
                }
            } else {
                self.volume_snapshot.available = true;
            }
        }
    }

    pub(super) fn select_audio_device_at(&mut self, index: usize) {
        let Some(target) = self.audio_devices.get(index).cloned() else {
            return;
        };
        if target.is_default {
            return;
        }
        for (idx, dev) in self.audio_devices.iter_mut().enumerate() {
            dev.is_default = idx == index;
        }
        self.current_audio_device_name = Some(target.name);
        self.current_audio_device_kind = target.kind;
        if let Some(mon) = &self.audio_monitor {
            mon.send_command(AudioCommand::SetDefaultDevice(target.id));
        }
        if matches!(
            self.current_effective_mode(),
            IslandMode::AudioDevices | IslandMode::Expanded
        ) && !self.animator.is_animating()
        {
            self.render_current_frame();
        }
    }

    pub(super) fn handle_power_ac_hint(&mut self, on_ac: bool) {
        if let Some((next, low_battery)) = self.power_tracker.evaluate_ac_hint(on_ac)
            && self.config.hud_power_enabled
        {
            self.show_hud(HudContent::Power {
                on_ac: next.on_ac,
                percent: next.percent,
                low_battery,
            });
        }
    }

    pub(super) fn request_power_refresh(&self) {
        if let Some(mon) = &self.audio_monitor {
            mon.send_command(AudioCommand::RefreshPower);
        }
    }

    pub(super) fn apply_local_volume(&mut self, ratio: f32, unmute_if_positive: bool) {
        let clamped = ratio.clamp(0.0, 1.0);
        if unmute_if_positive && clamped > 0.004 && self.volume_snapshot.muted {
            self.volume_snapshot.muted = false;
        }
        self.volume_snapshot.level = clamped;
        self.volume_hold_until = Some(Instant::now() + Duration::from_millis(VOLUME_ECHO_HOLD_MS));
        self.active_hud = Some(HudContent::Volume {
            level: self.volume_snapshot.level,
            muted: self.volume_snapshot.muted,
            show_device_name: false,
        });
        if let Some(mon) = &self.audio_monitor {
            mon.send_command(AudioCommand::SetVolume(clamped));
        }
    }

    pub(super) fn schedule_anti_expire_ms(&self, delay_ms: u32) {
        unsafe {
            let _ = SetTimer(Some(self.hwnd), TIMER_ANTI_EXPIRE_ID, delay_ms, None);
        }
    }

    pub(super) fn cancel_anti_expire(&self) {
        let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_ANTI_EXPIRE_ID) };
    }

    pub(super) fn next_anti_expire_delay_ms(&self, now: u64) -> Option<u32> {
        self.visible_anti_slots()
            .into_iter()
            .map(|s| {
                let limit = if !s.state.is_running() {
                    if s.state == AntiAgentState::Error {
                        ANTI_ERROR_DISPLAY_MS as u64
                    } else {
                        ANTI_TERMINAL_DISPLAY_MS as u64
                    }
                } else {
                    s.stale_limit_ms()
                };
                let elapsed = now.saturating_sub(s.updated_unix_ms);
                limit.saturating_sub(elapsed).clamp(80, u32::MAX as u64) as u32
            })
            .min()
    }

    pub(super) fn reschedule_next_anti_expire(&self) {
        if let Some(delay) = self.next_anti_expire_delay_ms(now_unix_ms()) {
            self.schedule_anti_expire_ms(delay);
        } else {
            self.cancel_anti_expire();
        }
    }

    pub(super) fn handle_anti_expire_timer(&mut self) {
        self.cancel_anti_expire();
        if self.is_shelf_drag_active() || self.requested_mode == IslandMode::AntiExpanded {
            self.schedule_anti_expire_ms(ANTI_TERMINAL_DISPLAY_MS);
            return;
        }
        let now = now_unix_ms();
        self.anti_slots.retain(|s| {
            if s.state.is_running() {
                return !s.is_stale(now);
            }
            let limit = if s.state == AntiAgentState::Error {
                ANTI_ERROR_DISPLAY_MS as u64
            } else {
                ANTI_TERMINAL_DISPLAY_MS as u64
            };
            now.saturating_sub(s.updated_unix_ms) <= limit
        });
        self.reschedule_next_anti_expire();
        self.apply_target_and_render();
    }

    pub(super) fn handle_anti_update(&mut self) {
        let Some(latest) = self.anti_watcher.as_ref().and_then(AntiWatcher::drain_latest) else {
            return;
        };
        for snap in &latest {
            let key = snap.slot_key();
            self.dismissed_anti_keys
                .retain(|(k, ts)| k != &key || snap.updated_unix_ms <= *ts);
        }
        self.anti_slots = latest;
        if self.anti_display_snapshot().is_none() && self.requested_mode == IslandMode::AntiExpanded {
            self.anti_expanded_key = None;
            self.requested_mode = self.collapsed_rest_mode();
        }
        self.reschedule_next_anti_expire();
        self.apply_target_and_render();
    }

    pub(super) fn handle_toggle_anti_hooks(&mut self) {
        let installed = are_anti_hooks_installed();
        let res = if installed {
            uninstall_anti_hooks().map(|()| false)
        } else {
            install_anti_hooks().map(|()| true)
        };
        match res {
            Ok(now_installed) => {
                self.anti_hooks_installed = now_installed;
                let (title, msg) = if now_installed {
                    (
                        String::from("Đã cài Hook Anti"),
                        String::from(
                            "Đã gắn an toàn vào ~/.gemini/config/hooks.json cho agy CLI, Anti IDE và Anti App.",
                        ),
                    )
                } else {
                    (
                        String::from("Đã gỡ Hook Anti"),
                        String::from("Đã gỡ cấu hình Hook Anti khỏi ~/.gemini/config/hooks.json."),
                    )
                };
                self.show_notice(
                    NoticeKind::UpToDate,
                    title,
                    msg,
                    "Đã hiểu",
                    NoticePrimaryRole::Dismiss,
                    None,
                    NoticeSecondaryRole::Dismiss,
                    true,
                );
            }
            Err(err) => {
                self.anti_hooks_installed = are_anti_hooks_installed();
                self.show_notice(
                    NoticeKind::Error,
                    String::from("Không cấu hình được Hook Anti"),
                    err,
                    "Đóng",
                    NoticePrimaryRole::Dismiss,
                    None,
                    NoticeSecondaryRole::Dismiss,
                    false,
                );
            }
        }
    }

    pub(super) fn schedule_shelf_drag_leave(&self) {
        unsafe {
            let _ = SetTimer(
                Some(self.hwnd),
                TIMER_SHELF_DRAG_LEAVE_ID,
                SHELF_DRAG_LEAVE_DELAY_MS,
                None,
            );
        }
    }

    pub(super) fn cancel_shelf_drag_leave(&self) {
        let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_SHELF_DRAG_LEAVE_ID) };
    }

    pub(super) fn handle_shelf_drag_hover(&mut self, active: bool) {
        if active {
            self.cancel_shelf_drag_leave();
            if !self.config.visible || self.fullscreen_active || !self.config.shelf_enabled {
                return;
            }
            let mut mode_changed = false;
            if matches!(
                self.current_effective_mode(),
                IslandMode::AudioDevices | IslandMode::Notice
            ) {
                self.dismiss_notice_state_quiet();
                self.cancel_auto_collapse();
                self.cancel_compact_to_notch();
                self.requested_mode = IslandMode::Compact;
                mode_changed = true;
            }
            let mut changed = mode_changed || !self.shelf.drag_hover;
            self.shelf.drag_hover = true;
            if !self.shelf.open {
                self.shelf.open = true;
                self.shelf_auto_opened_by_drag = true;
                changed = true;
            }
            if changed {
                self.apply_target_and_render();
            }
        } else if self.shelf.drag_hover || self.shelf_auto_opened_by_drag {
            self.schedule_shelf_drag_leave();
        }
    }

    pub(super) fn handle_shelf_drag_leave_timer(&mut self) {
        self.cancel_shelf_drag_leave();
        let mut changed = self.shelf.drag_hover;
        self.shelf.drag_hover = false;
        if self.shelf_auto_opened_by_drag {
            self.shelf_auto_opened_by_drag = false;
            if self.shelf.open {
                self.shelf.open = false;
                changed = true;
            }
        }
        if !self.mouse_tracked && !self.dragging_timeline {
            if self.requested_mode == IslandMode::Expanded {
                self.schedule_auto_collapse(AUTO_COLLAPSE_DELAY_MS);
            } else if self.requested_mode == IslandMode::Compact
                && self.should_collapse_to_slim()
                && !self.shelf.open
            {
                self.schedule_compact_to_notch();
            }
        }
        if changed {
            self.apply_target_and_render();
        }
    }

    pub(super) fn handle_shelf_drop(&mut self) {
        let mut all_paths = Vec::new();
        while let Ok(mut paths) = self.shelf_drop_rx.try_recv() {
            all_paths.append(&mut paths);
        }
        self.handle_shelf_drop_paths(all_paths);
    }

    pub(super) fn handle_shelf_drop_paths(&mut self, paths: Vec<PathBuf>) {
        self.cancel_shelf_drag_leave();
        if !self.config.visible || self.fullscreen_active || !self.config.shelf_enabled {
            self.shelf.drag_hover = false;
            self.shelf_auto_opened_by_drag = false;
            return;
        }
        if matches!(
            self.current_effective_mode(),
            IslandMode::AudioDevices | IslandMode::Notice
        ) {
            self.dismiss_notice_state_quiet();
            self.cancel_auto_collapse();
            self.cancel_compact_to_notch();
            self.requested_mode = IslandMode::Compact;
        }
        let added_total = self.shelf.add_paths(&paths);
        let keep_open_for_drop = added_total > 0 || (!paths.is_empty() && !self.shelf.items.is_empty());
        self.shelf.drag_hover = false;
        self.shelf_auto_opened_by_drag = false;
        if keep_open_for_drop {
            self.shelf.open = true;
            if added_total > 0 {
                if let Some(worker) = &self.shelf_count_worker {
                    worker.enqueue_pending_dirs(&self.shelf);
                }
                save_shelf_state(&self.shelf);
            }
            self.hovered_action = None;
        }
        self.apply_target_and_render();
    }

    pub(super) fn handle_shelf_count_results(&mut self) {
        let Some(worker) = &self.shelf_count_worker else {
            return;
        };
        let results = worker.drain_results();
        let mut updated = false;
        for res in results {
            if self.shelf.update_dir_count(&res.path, &res.size_label) {
                updated = true;
            }
        }
        if updated && self.should_show_shelf() && self.shelf.open {
            self.render_current_frame();
        }
    }

    pub(super) fn select_media_session_at(&mut self, index: usize) {
        let Some(target_id) = self.media_state.sessions.get(index).map(|s| s.id) else {
            return;
        };
        for sess in &mut self.media_state.sessions {
            sess.is_active = sess.id == target_id;
        }
        self.media_state.active_session_id = target_id;
        if let Some(worker) = &self.media_worker {
            worker.send_command(MediaCommand::SelectSession(target_id));
        }
        if !self.animator.is_animating() {
            self.render_current_frame();
        }
    }

    pub(super) fn apply_picked_theme_path(&mut self, picked: Option<PathBuf>) {
        let Some(src_path) = picked else {
            return;
        };
        if let Some(assets) = install_custom_theme_from_path(&src_path) {
            self.config.custom_theme_file = Some(assets.file_name.clone());
            self.config.theme_focus_x = 50;
            self.config.theme_focus_y = 50;
            self.config.theme_zoom_pct = 100;
            self.renderer.set_custom_theme(
                Some(&assets),
                self.config.theme_blur_px,
                self.config.theme_accent_enabled,
            );
            save_config(&self.config);
            if !self.animator.is_animating() {
                self.render_current_frame();
            }
            self.render_settings_window_if_open();
        }
    }

    pub(super) fn schedule_app_notif_expire(&self) {
        unsafe {
            let _ = SetTimer(
                Some(self.hwnd),
                TIMER_APP_NOTIF_EXPIRE_ID,
                APP_NOTIF_DISPLAY_MS,
                None,
            );
        }
    }

    pub(super) fn cancel_app_notif_expire(&self) {
        let _ = unsafe { KillTimer(Some(self.hwnd), TIMER_APP_NOTIF_EXPIRE_ID) };
    }

    pub(super) fn handle_notification_worker_event(&mut self) {
        let Some(worker) = &self.notification_worker else {
            return;
        };
        let events = worker.drain_events();
        let mut incoming = Vec::new();
        for ev in events {
            match ev {
                NotificationWorkerEvent::KnownApps(apps) => {
                    self.scanning_apps = false;
                    let is_full_scan = apps.len() > 28;
                    for app in apps {
                        self.renderer
                            .cache_notification_icon(&app.aumid, app.icon.as_ref());
                        self.register_known_notify_app(app);
                    }
                    if is_full_scan {
                        self.known_notify_apps
                            .sort_by_key(|a| a.display_name.to_ascii_lowercase());
                    }
                }
                NotificationWorkerEvent::NewBatch(batch) => {
                    for item in batch {
                        self.renderer
                            .cache_notification_icon(&item.aumid, item.icon.as_ref());
                        self.register_known_notify_app(KnownNotifyApp {
                            aumid: item.aumid.clone(),
                            display_name: item.app_name.clone(),
                            icon: item.icon.clone(),
                        });
                        if self.config.notifications_enabled
                            && is_app_notification_allowed(
                                &item.aumid,
                                &self.config.disabled_notify_apps,
                            )
                        {
                            incoming.push(AppNotificationItem {
                                db_id: item.db_id,
                                aumid: item.aumid,
                                app_name: item.app_name,
                                title: item.title,
                                body: item.body,
                                accent_rgb: item.accent_rgb,
                                arrival_ticks: item.arrival_ticks,
                            });
                        }
                    }
                }
            }
        }
        if !incoming.is_empty() {
            self.push_app_notifications(incoming);
        }
        self.render_settings_window_if_open();
    }

    pub(super) fn request_known_apps_icons_if_needed(&self) {
        if self.known_notify_apps.is_empty()
            || self.known_notify_apps.iter().any(|a| a.icon.is_some())
        {
            return;
        }
        if let Some(worker) = &self.notification_worker {
            worker.request_known_apps_icons();
        }
    }

    fn register_known_notify_app(&mut self, app: KnownNotifyApp) {
        if let Some(existing) = self
            .known_notify_apps
            .iter_mut()
            .find(|a| a.aumid.eq_ignore_ascii_case(&app.aumid))
        {
            if !app.display_name.is_empty() {
                existing.display_name = app.display_name;
            }
            if existing.icon.is_none() && app.icon.is_some() {
                existing.icon = app.icon;
            }
            return;
        }
        if self.known_notify_apps.len() < 160 {
            self.known_notify_apps.push(app);
        }
    }

    pub(super) fn push_app_notifications(&mut self, items: Vec<AppNotificationItem>) {
        if items.is_empty() || !self.config.notifications_enabled {
            return;
        }
        for item in items {
            if !is_app_notification_allowed(&item.aumid, &self.config.disabled_notify_apps) {
                continue;
            }
            self.app_notif_queue.push_front(item);
        }
        while self.app_notif_queue.len() > MAX_APP_NOTIF_QUEUE {
            let _ = self.app_notif_queue.pop_back();
        }
        if self.app_notif_queue.is_empty() || !self.config.visible || self.fullscreen_active {
            return;
        }
        if matches!(
            self.requested_mode,
            IslandMode::AudioDevices
                | IslandMode::AntiExpanded
                | IslandMode::Notice
        ) {
            return;
        }

        if self.requested_mode != IslandMode::AppNotification {
            self.app_notif_return_mode = self.requested_mode;
        }
        self.clear_hud_state_quiet();
        self.cancel_compact_to_notch();
        self.cancel_auto_collapse();
        self.app_notif_index = 0;
        self.hovered_action = None;
        self.requested_mode = IslandMode::AppNotification;
        if !self.mouse_tracked {
            self.schedule_app_notif_expire();
        }
        self.apply_target_and_render();
    }

    pub(super) fn handle_app_notif_expire_timer(&mut self) {
        self.cancel_app_notif_expire();
        if self.mouse_tracked || self.requested_mode != IslandMode::AppNotification {
            return;
        }
        self.exit_app_notification_mode(true);
    }

    pub(super) fn open_current_app_notification(&mut self) {
        let Some(item) = self.app_notif_queue.get(self.app_notif_index).cloned() else {
            self.exit_app_notification_mode(true);
            return;
        };
        activate_notification_app(&item.aumid);
        self.dismiss_current_app_notification();
    }

    pub(super) fn advance_app_notification(&mut self) {
        if self.app_notif_queue.len() <= 1 {
            return;
        }
        self.app_notif_index = (self.app_notif_index + 1) % self.app_notif_queue.len();
        if !self.mouse_tracked {
            self.schedule_app_notif_expire();
        }
        self.render_current_frame();
    }

    pub(super) fn dismiss_current_app_notification(&mut self) {
        if !self.app_notif_queue.is_empty() {
            let idx = self.app_notif_index.min(self.app_notif_queue.len() - 1);
            let _ = self.app_notif_queue.remove(idx);
        }
        if self.app_notif_queue.is_empty() {
            self.exit_app_notification_mode(true);
            return;
        }
        if self.app_notif_index >= self.app_notif_queue.len() {
            self.app_notif_index = 0;
        }
        self.hovered_action = None;
        if !self.mouse_tracked {
            self.schedule_app_notif_expire();
        }
        self.render_current_frame();
    }

    fn exit_app_notification_mode(&mut self, clear_queue: bool) {
        self.cancel_app_notif_expire();
        if clear_queue {
            self.app_notif_queue.clear();
            self.app_notif_index = 0;
        }
        self.hovered_action = None;
        let next = self.normalized_subview_return_mode(self.app_notif_return_mode);
        self.apply_return_mode(next);
        self.apply_target_and_render();
    }

    pub(super) fn toggle_notifications_global(&mut self) {
        self.config.notifications_enabled = !self.config.notifications_enabled;
        if !self.config.notifications_enabled {
            self.clear_app_notifications_quiet();
            if self.requested_mode == IslandMode::AppNotification {
                let next = self.normalized_subview_return_mode(self.app_notif_return_mode);
                self.apply_return_mode(next);
            }
        }
        save_config(&self.config);
        self.apply_target_and_render();
    }

    pub(super) fn toggle_notify_app_at(&mut self, index: usize) {
        let Some(app) = self.known_notify_apps.get(index).cloned() else {
            return;
        };
        if let Some(pos) = self
            .config
            .disabled_notify_apps
            .iter()
            .position(|d| d.eq_ignore_ascii_case(&app.aumid))
        {
            self.config.disabled_notify_apps.remove(pos);
        } else {
            self.config.disabled_notify_apps.push(app.aumid.clone());
            self.app_notif_queue
                .retain(|item| !item.aumid.eq_ignore_ascii_case(&app.aumid));
            if self.requested_mode == IslandMode::AppNotification && self.app_notif_queue.is_empty()
            {
                let next = self.normalized_subview_return_mode(self.app_notif_return_mode);
                self.apply_return_mode(next);
            } else if !self.app_notif_queue.is_empty()
                && self.app_notif_index >= self.app_notif_queue.len()
            {
                self.app_notif_index = 0;
            }
        }
        save_config(&self.config);
        self.apply_target_and_render();
    }
}
