use super::*;

impl IslandRenderer {
    pub(super) unsafe fn draw_detached_settings(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        has_backdrop: bool,
    ) {
        let m = settings_window_metrics(input.state.width_dip, input.state.height_dip);
        let radius = if input.state.maximized { 0.0 } else { 18.0 };
        let fill_shell = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: 0.0,
                top: 0.0,
                right: m.win_w,
                bottom: m.win_h,
            },
            radiusX: radius,
            radiusY: radius,
        };
        let shell = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: 0.5,
                top: 0.5,
                right: m.win_w - 0.5,
                bottom: m.win_h - 0.5,
            },
            radiusX: (radius - 0.5).max(0.0),
            radiusY: (radius - 0.5).max(0.0),
        };
        let start = Vector2 {
            X: m.win_w * 0.5,
            Y: 0.5,
        };
        let end = Vector2 {
            X: m.win_w * 0.5,
            Y: m.win_h - 0.5,
        };
        let custom_bg = if input.config.theme_bg_enabled
            && self.custom_theme_size_px.0 > 0
            && self.custom_theme_size_px.1 > 0
        {
            self.custom_theme_brush.clone()
        } else {
            None
        };
        unsafe {
            if !has_backdrop || custom_bg.is_some() {
                self.brushes.bg.SetOpacity(0.96);
                canvas.ctx.FillRoundedRectangle(&fill_shell, &self.brushes.bg);
                self.brushes.bg.SetOpacity(1.0);
            }
            if let Some(theme_brush) = &custom_bg {
                let crop = compute_cover_crop_rect_with_focus(
                    self.custom_theme_size_px,
                    m.win_w,
                    m.win_h,
                    input.config.theme_focus_x,
                    input.config.theme_focus_y,
                    input.config.theme_zoom_pct,
                );
                self.fill_rounded_custom_theme(
                    canvas,
                    &fill_shell,
                    theme_brush,
                    self.custom_theme_size_px,
                    crop,
                    0.96,
                );

                let dark_alpha = ((input.config.theme_dark_overlay_pct.min(100) as f32) / 100.0).max(0.32);
                self.brushes.bg.SetOpacity(dark_alpha);
                canvas.ctx.FillRoundedRectangle(&fill_shell, &self.brushes.bg);
                self.brushes.bg.SetOpacity(1.0);

                self.brushes.glass_sheen.SetStartPoint(start);
                self.brushes.glass_sheen.SetEndPoint(end);
                self.brushes.glass_sheen.SetOpacity(0.24);
                canvas
                    .ctx
                    .FillRoundedRectangle(&fill_shell, &self.brushes.glass_sheen);
                self.brushes.glass_sheen.SetOpacity(1.0);
            } else {
                self.brushes.glass_fill.SetStartPoint(start);
                self.brushes.glass_fill.SetEndPoint(end);
                self.brushes.glass_fill.SetOpacity(0.94);
                canvas
                    .ctx
                    .FillRoundedRectangle(&fill_shell, &self.brushes.glass_fill);
                self.brushes.glass_fill.SetOpacity(1.0);
                self.brushes.glass_sheen.SetStartPoint(start);
                self.brushes.glass_sheen.SetEndPoint(end);
                self.brushes.glass_sheen.SetOpacity(0.65);
                canvas
                    .ctx
                    .FillRoundedRectangle(&fill_shell, &self.brushes.glass_sheen);
                self.brushes.glass_sheen.SetOpacity(1.0);
            }
            if !input.state.maximized {
                self.brushes.glass_border.SetStartPoint(start);
                self.brushes.glass_border.SetEndPoint(end);
                canvas
                    .ctx
                    .DrawRoundedRectangle(&shell, &self.brushes.glass_border, 1.0, None);
            }
            canvas.ctx.DrawLine(
                Vector2 { X: 0.0, Y: m.title_h },
                Vector2 {
                    X: m.win_w,
                    Y: m.title_h,
                },
                &self.brushes.card_border,
                0.85,
                None,
            );
            canvas.ctx.DrawLine(
                Vector2 {
                    X: m.sidebar_right + 4.0,
                    Y: m.title_h,
                },
                Vector2 {
                    X: m.sidebar_right + 4.0,
                    Y: m.win_h,
                },
                &self.brushes.card_border,
                0.85,
                None,
            );
        }

        let max_scroll = fill_detached_settings_hitboxes(
            input.state,
            input.monitors.len(),
            input.audio_devices.len(),
            input.known_apps.len(),
            &mut self.hitbox_scratch,
        );
        let hbs = std::mem::take(&mut self.hitbox_scratch);
        unsafe {
            self.draw_settings_titlebar_and_sidebar(canvas, input, m, &hbs);
            self.draw_settings_content_panel(canvas, input, m, max_scroll, &hbs);
        }
        self.hitbox_scratch = hbs;
    }

    unsafe fn draw_settings_titlebar_and_sidebar(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        m: crate::state::SettingsWindowMetrics,
        hbs: &[UiHitbox],
    ) {
        let tp = self.brushes.text_primary.clone();
        let ts = self.brushes.text_secondary.clone();
        let sys_accent = self.brushes.sys_accent.clone();
        let power_ok = self.brushes.power_ok.clone();
        let badge = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: 14.0,
                top: 12.0,
                right: 36.0,
                bottom: 34.0,
            },
            radiusX: 5.5,
            radiusY: 5.5,
        };
        let title_r = UiRectDip {
            left: 42.0,
            top: 8.0,
            right: (m.btn_hide_island.left - 12.0).max(160.0),
            bottom: m.title_h - 6.0,
        };
        let ver_text = format!("v{APP_VERSION}");
        unsafe {
            if let Some(icon_brush) = &self.app_icon_brush
                && self.app_icon_size_px.0 > 0
                && self.app_icon_size_px.1 > 0
            {
                let mat = bitmap_rect_transform(
                    0.0,
                    0.0,
                    self.app_icon_size_px.0 as f32,
                    self.app_icon_size_px.1 as f32,
                    badge.rect,
                );
                icon_brush.SetTransform(&mat);
                icon_brush.SetOpacity(1.0);
                canvas.ctx.FillRoundedRectangle(&badge, icon_brush);
            } else {
                canvas.ctx.FillRoundedRectangle(&badge, &sys_accent);
            }
            self.draw_text(
                canvas,
                "Cài đặt Win Dynamic Island",
                TextFormatSlot::Title,
                &tp,
                title_r,
            );
            let title_w = self
                .measure_text_width("Cài đặt Win Dynamic Island", TextFormatSlot::Title, 320.0, 28.0)
                .unwrap_or(178.0);
            let ver_x = 42.0 + title_w + 10.0;
            if ver_x + 56.0 < m.btn_hide_island.left {
                let live_brush = if input.available_update_tag.is_some() {
                    &sys_accent
                } else {
                    &power_ok
                };
                self.draw_live_dot(canvas, ver_x + 4.0, 23.0, live_brush);
                self.draw_text(
                    canvas,
                    &ver_text,
                    TextFormatSlot::SmallLeft,
                    &ts,
                    UiRectDip {
                        left: ver_x + 12.0,
                        top: 12.0,
                        right: ver_x + 70.0,
                        bottom: 34.0,
                    },
                );
            }
        }

        for hb in hbs {
            let hovered = input.state.hovered_action == Some(hb.action);
            match hb.action {
                UiAction::HideIsland => unsafe {
                    self.draw_card_box(canvas, hb.rect, 11.0, hovered, false, false);
                    self.draw_text(canvas, "Ẩn tạm thời", TextFormatSlot::Small, &tp, hb.rect);
                },
                UiAction::ToggleSettingsMaximize => unsafe {
                    self.draw_card_box(canvas, hb.rect, 8.0, hovered, false, false);
                    self.draw_maximize_glyph(canvas, hb.rect, input.state.maximized, &tp);
                },
                UiAction::CloseSettingsWindow => unsafe {
                    self.draw_card_box(canvas, hb.rect, 8.0, hovered, false, hovered);
                    self.draw_close_x_glyph(canvas, hb.rect, &tp);
                },
                UiAction::SelectSettingsTab(tab) => {
                    let active = input.state.tab == tab;
                    unsafe {
                        self.draw_card_box(canvas, hb.rect, 10.0, hovered, active, false);
                        if active {
                            let bar = D2D1_ROUNDED_RECT {
                                rect: D2D_RECT_F {
                                    left: hb.rect.left + 4.0,
                                    top: hb.rect.top + 8.0,
                                    right: hb.rect.left + 7.2,
                                    bottom: hb.rect.bottom - 8.0,
                                },
                                radiusX: 1.6,
                                radiusY: 1.6,
                            };
                            canvas.ctx.FillRoundedRectangle(&bar, &sys_accent);
                        }
                        self.draw_text(
                            canvas,
                            tab.label(),
                            TextFormatSlot::Button,
                            if active { &tp } else { &ts },
                            UiRectDip {
                                left: hb.rect.left + 14.0,
                                top: hb.rect.top,
                                right: hb.rect.right - 8.0,
                                bottom: hb.rect.bottom,
                            },
                        );
                    }
                }
                UiAction::ExitApp => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, true);
                    self.draw_text(canvas, "Thoát ứng dụng", TextFormatSlot::ButtonCenter, &tp, hb.rect);
                },
                _ => {}
            }
        }
    }

    unsafe fn draw_settings_content_panel(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        m: crate::state::SettingsWindowMetrics,
        max_scroll: f32,
        hbs: &[UiHitbox],
    ) {
        let clip_rect = D2D_RECT_F {
            left: m.content_view.left - 2.0,
            top: m.content_view.top,
            right: m.content_view.right + 8.0,
            bottom: m.content_view.bottom,
        };
        unsafe {
            canvas
                .ctx
                .PushAxisAlignedClip(&clip_rect, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        }

        let scroll = input.state.scroll_dip.clamp(0.0, max_scroll.max(0.0));
        match input.state.tab {
            SettingsTab::Display => unsafe {
                self.draw_tab_display(canvas, input, m.content_view, scroll, hbs);
            },
            SettingsTab::HudAudio => unsafe {
                self.draw_tab_hud_audio(canvas, input, m.content_view, scroll, hbs);
            },
            SettingsTab::Notifications => unsafe {
                self.draw_tab_notifications(canvas, input, m.content_view, scroll, hbs);
            },
            SettingsTab::Shelf => unsafe {
                self.draw_tab_shelf(canvas, input, m.content_view, scroll, hbs);
            },
            SettingsTab::Theme => unsafe {
                self.draw_tab_theme(canvas, input, m.content_view, scroll, hbs);
            },
            SettingsTab::AntiSystem => unsafe {
                self.draw_tab_anti_system(canvas, input, m.content_view, scroll, hbs);
            },
            SettingsTab::Update => unsafe {
                self.draw_tab_update(canvas, input, m.content_view, scroll, hbs);
            },
        }

        unsafe {
            canvas.ctx.PopAxisAlignedClip();
        }

        if max_scroll > 1.0 {
            let track_h = m.content_view.height();
            let ratio_vis = (track_h / (track_h + max_scroll)).clamp(0.18, 0.9);
            let thumb_h = (track_h * ratio_vis).max(28.0);
            let thumb_y =
                m.content_view.top + (track_h - thumb_h) * (scroll / max_scroll).clamp(0.0, 1.0);
            let sb = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: m.content_view.right + 4.0,
                    top: thumb_y,
                    right: m.content_view.right + 8.0,
                    bottom: thumb_y + thumb_h,
                },
                radiusX: 2.0,
                radiusY: 2.0,
            };
            unsafe {
                canvas.ctx.FillRoundedRectangle(&sb, &self.brushes.card_border);
            }
        }
    }

    unsafe fn draw_tab_display(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        view: UiRectDip,
        scroll: f32,
        hbs: &[UiHitbox],
    ) {
        let tp = self.brushes.text_primary.clone();
        let ts = self.brushes.text_secondary.clone();
        let sys_accent = self.brushes.sys_accent.clone();
        let y0 = view.top - scroll;
        unsafe {
            self.draw_section_heading(canvas, "Hành vi & Hiển thị", view.left, y0 + 2.0, view.width());
            self.draw_section_heading(canvas, "Phiên phát nhạc", view.left, y0 + 106.0, view.width());
            self.draw_section_heading(canvas, "Màn hình hiển thị", view.left, y0 + 166.0, view.width());
        }
        for hb in hbs {
            let hovered = input.state.hovered_action == Some(hb.action);
            match hb.action {
                UiAction::ToggleAutoHideIdle => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Tự ẩn khi rảnh",
                        input.config.auto_hide_when_idle,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleAutoHideFullscreen => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Ẩn toàn màn hình",
                        input.config.auto_hide_fullscreen,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleNotchCollapse => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Thu gọn sau 4s",
                        input.config.notch_collapse_after_4s,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleVisualizer => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Sóng nhạc động",
                        input.config.visualizer_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleMediaSwitchMode => {
                    let is_manual = input.config.media_switch_mode == MediaSwitchMode::Manual;
                    let mode_txt = if is_manual {
                        "Thủ công (giữ bài đã chọn)"
                    } else {
                        "Tự động theo ứng dụng đang phát"
                    };
                    unsafe {
                        self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                        self.draw_kv_tile(
                            canvas,
                            hb.rect,
                            "Chuyển phiên nhạc",
                            mode_txt,
                            &tp,
                            &sys_accent,
                        );
                    }
                }
                UiAction::SelectMonitor(idx) => {
                    let selected = input.config.monitor_index == idx
                        || (input.config.monitor_index >= input.monitors.len() && idx == 0);
                    let label = input.monitors.get(idx).map_or_else(
                        || format!("Màn hình {}", idx + 1),
                        |mon| {
                            let tag = if mon.is_primary { "Chính" } else { "Phụ" };
                            let w = mon.monitor_rect.2 - mon.monitor_rect.0;
                            let h = mon.monitor_rect.3 - mon.monitor_rect.1;
                            let dpi_pct = (mon.dpi_scale * 100.0).round() as u32;
                            format!("Màn hình {} ({tag}) • {w}x{h} • {dpi_pct}%", idx + 1)
                        },
                    );
                    let status = if selected { "Đang chọn" } else { "Chọn" };
                    let status_brush = if selected { &sys_accent } else { &ts };
                    unsafe {
                        self.draw_card_box(canvas, hb.rect, 10.0, hovered, selected, false);
                        self.draw_kv_tile(canvas, hb.rect, &label, status, &tp, status_brush);
                    }
                }
                _ => {}
            }
        }
    }

    unsafe fn draw_tab_hud_audio(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        view: UiRectDip,
        scroll: f32,
        hbs: &[UiHitbox],
    ) {
        let tp = self.brushes.text_primary.clone();
        let ts = self.brushes.text_secondary.clone();
        let sys_accent = self.brushes.sys_accent.clone();
        let y0 = view.top - scroll;
        unsafe {
            self.draw_section_heading(
                canvas,
                "Thông báo nhanh phần cứng",
                view.left,
                y0 + 2.0,
                view.width(),
            );
            self.draw_section_heading(
                canvas,
                "Thiết bị phát âm thanh mặc định",
                view.left,
                y0 + 108.0,
                view.width(),
            );
        }
        if input.audio_devices.is_empty() {
            unsafe {
                self.draw_text(
                    canvas,
                    "Không tìm thấy thiết bị phát âm thanh đang hoạt động",
                    TextFormatSlot::SmallLeft,
                    &ts,
                    UiRectDip {
                        left: view.left + 8.0,
                        top: y0 + 132.0,
                        right: view.right,
                        bottom: y0 + 164.0,
                    },
                );
            }
        }
        for hb in hbs {
            let hovered = input.state.hovered_action == Some(hb.action);
            match hb.action {
                UiAction::ToggleHudVolume => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "HUD Âm lượng",
                        input.config.hud_volume_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleHudWheel => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Cuộn chỉnh loa",
                        input.config.hud_wheel_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleHudPower => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "HUD Pin / Sạc",
                        input.config.hud_power_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleHudDevice => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "HUD Thiết bị",
                        input.config.hud_device_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::SelectAudioDevice(idx) => {
                    let Some(dev) = input.audio_devices.get(idx) else {
                        continue;
                    };
                    let icon_brush = if dev.is_default { &sys_accent } else { &ts };
                    let status_brush = if dev.is_default { &sys_accent } else { &ts };
                    let status = if dev.is_default {
                        "Đang dùng"
                    } else {
                        "Chuyển sang"
                    };
                    unsafe {
                        self.draw_card_box(canvas, hb.rect, 10.0, hovered, dev.is_default, false);
                        self.draw_audio_output_icon(
                            canvas,
                            hb.rect.left + 22.0,
                            hb.rect.top + hb.rect.height() * 0.5,
                            dev.kind,
                            1.0,
                            false,
                            0.9,
                            icon_brush,
                        );
                        self.draw_text(
                            canvas,
                            &dev.name,
                            TextFormatSlot::Button,
                            &tp,
                            UiRectDip {
                                left: hb.rect.left + 40.0,
                                top: hb.rect.top,
                                right: hb.rect.right - 92.0,
                                bottom: hb.rect.bottom,
                            },
                        );
                        self.draw_text(
                            canvas,
                            status,
                            TextFormatSlot::SmallRight,
                            status_brush,
                            UiRectDip {
                                left: hb.rect.right - 90.0,
                                top: hb.rect.top,
                                right: hb.rect.right - 12.0,
                                bottom: hb.rect.bottom,
                            },
                        );
                    }
                }
                _ => {}
            }
        }
    }

    unsafe fn draw_tab_shelf(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        view: UiRectDip,
        scroll: f32,
        hbs: &[UiHitbox],
    ) {
        let tp = self.brushes.text_primary.clone();
        let sys_accent = self.brushes.sys_accent.clone();
        let y0 = view.top - scroll;
        unsafe {
            self.draw_section_heading(
                canvas,
                "Hiển thị & Giao diện",
                view.left,
                y0 + 2.0,
                view.width(),
            );
            self.draw_section_heading(
                canvas,
                "Thao tác & Dọn dẹp",
                view.left,
                y0 + 112.0,
                view.width(),
            );
        }

        for hb in hbs {
            let hovered = input.state.hovered_action == Some(hb.action);
            match hb.action {
                UiAction::ToggleShelfEnabled => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Bật Khay tệp",
                        input.config.shelf_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleShelfAutoHideEmpty => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Tự ẩn khi trống",
                        input.config.shelf_auto_hide_empty,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleShelfPosition => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_text(
                        canvas,
                        "Vị trí Khay tệp",
                        TextFormatSlot::Button,
                        &tp,
                        UiRectDip {
                            left: hb.rect.left + 12.0,
                            top: hb.rect.top,
                            right: hb.rect.right - 88.0,
                            bottom: hb.rect.bottom,
                        },
                    );
                    self.draw_text(
                        canvas,
                        input.config.shelf_position.label(),
                        TextFormatSlot::SmallRight,
                        &sys_accent,
                        UiRectDip {
                            left: hb.rect.right - 88.0,
                            top: hb.rect.top,
                            right: hb.rect.right - 12.0,
                            bottom: hb.rect.bottom,
                        },
                    );
                },
                UiAction::ToggleShelfThemeBg => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Đồng bộ nền Theme",
                        input.config.shelf_theme_bg_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleShelfDoubleClickOpen => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Nhấp đúp mở tệp",
                        input.config.shelf_double_click_open,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleShelfAutoCloseAfterDrag => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Tự đóng sau khi kéo ra",
                        input.config.shelf_auto_close_after_drag,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleShelfAutoClearAfterDrag => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Tự dọn mục đã kéo ra",
                        input.config.shelf_auto_clear_after_drag,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleShelfClearOnExit => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Dọn khay khi thoát app",
                        input.config.shelf_clear_on_exit,
                        &tp,
                        &sys_accent,
                    );
                },
                _ => {}
            }
        }
    }

    unsafe fn draw_tab_notifications(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        view: UiRectDip,
        scroll: f32,
        hbs: &[UiHitbox],
    ) {
        let tp = self.brushes.text_primary.clone();
        let ts = self.brushes.text_secondary.clone();
        let sys_accent = self.brushes.sys_accent.clone();
        let y0 = view.top - scroll;
        unsafe {
            self.draw_section_heading(
                canvas,
                "Thông báo ứng dụng trên Island",
                view.left,
                y0 + 2.0,
                view.width(),
            );
            self.draw_section_heading(
                canvas,
                "Lọc theo từng ứng dụng",
                view.left,
                y0 + 68.0,
                view.width(),
            );
        }
        if input.known_apps.is_empty() {
            unsafe {
                self.draw_text(
                    canvas,
                    "Chưa ghi nhận ứng dụng gửi thông báo Windows nào",
                    TextFormatSlot::SmallLeft,
                    &ts,
                    UiRectDip {
                        left: view.left + 8.0,
                        top: y0 + 92.0,
                        right: view.right,
                        bottom: y0 + 124.0,
                    },
                );
            }
        }
        for hb in hbs {
            let hovered = input.state.hovered_action == Some(hb.action);
            match hb.action {
                UiAction::ToggleNotifications => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Hiển thị thông báo",
                        input.config.notifications_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ScanInstalledApps => {
                    let count_txt = if input.scanning_apps {
                        String::from("Đang quét...")
                    } else {
                        format!("{} app", input.known_apps.len())
                    };
                    unsafe {
                        self.draw_card_box(
                            canvas,
                            hb.rect,
                            10.0,
                            hovered && !input.scanning_apps,
                            input.scanning_apps,
                            false,
                        );
                        self.draw_kv_tile(
                            canvas,
                            hb.rect,
                            "Quét app trên máy",
                            &count_txt,
                            &tp,
                            &sys_accent,
                        );
                    }
                }
                UiAction::ToggleAppNotification(idx) => {
                    let Some(app) = input.known_apps.get(idx) else {
                        continue;
                    };
                    let allowed = crate::notifications::is_app_notification_allowed(
                        &app.aumid,
                        &input.config.disabled_notify_apps,
                    );
                    let icon_rect = D2D_RECT_F {
                        left: hb.rect.left + 10.0,
                        top: hb.rect.top + 8.0,
                        right: hb.rect.left + 32.0,
                        bottom: hb.rect.bottom - 8.0,
                    };
                    let icon_round = D2D1_ROUNDED_RECT {
                        rect: icon_rect,
                        radiusX: 5.5,
                        radiusY: 5.5,
                    };
                    unsafe {
                        self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    }
                    if let Some(cached) = self
                        .notif_icons
                        .iter()
                        .find(|e| e.aumid.eq_ignore_ascii_case(&app.aumid))
                        && cached.size_px.0 > 0
                        && cached.size_px.1 > 0
                    {
                        let mat = bitmap_rect_transform(
                            0.0,
                            0.0,
                            cached.size_px.0 as f32,
                            cached.size_px.1 as f32,
                            icon_rect,
                        );
                        unsafe {
                            cached.brush.SetTransform(&mat);
                            cached.brush.SetOpacity(1.0);
                            canvas.ctx.FillRoundedRectangle(&icon_round, &cached.brush);
                        }
                    } else {
                        let initial = app
                            .display_name
                            .chars()
                            .find(|c| c.is_alphanumeric())
                            .map(|c| c.to_uppercase().to_string())
                            .unwrap_or_else(|| String::from("A"));
                        unsafe {
                            canvas
                                .ctx
                                .FillRoundedRectangle(&icon_round, &self.brushes.sys_accent_soft);
                            canvas.ctx.DrawRoundedRectangle(
                                &icon_round,
                                &sys_accent,
                                0.85,
                                None,
                            );
                            self.draw_text(
                                canvas,
                                &initial,
                                TextFormatSlot::Small,
                                &tp,
                                UiRectDip {
                                    left: icon_rect.left,
                                    top: icon_rect.top,
                                    right: icon_rect.right,
                                    bottom: icon_rect.bottom,
                                },
                            );
                        }
                    }
                    let label_rect = UiRectDip {
                        left: hb.rect.left + 40.0,
                        top: hb.rect.top,
                        right: hb.rect.right - 46.0,
                        bottom: hb.rect.bottom,
                    };
                    unsafe {
                        self.draw_text(
                            canvas,
                            &app.display_name,
                            TextFormatSlot::Button,
                            &tp,
                            label_rect,
                        );
                        self.draw_switch_pill(
                            canvas,
                            hb.rect.right - 40.0,
                            hb.rect.top + (hb.rect.height() - 16.0) * 0.5,
                            allowed,
                            &sys_accent,
                        );
                    }
                }
                _ => {}
            }
        }
    }

    unsafe fn draw_tab_theme(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        view: UiRectDip,
        scroll: f32,
        hbs: &[UiHitbox],
    ) {
        let tp = self.brushes.text_primary.clone();
        let ts = self.brushes.text_secondary.clone();
        let sys_accent = self.brushes.sys_accent.clone();
        let preview_h = (view.height() * 0.50).clamp(212.0, 440.0);
        let preview_box = UiRectDip {
            left: view.left,
            top: view.top + 4.0 - scroll,
            right: view.right,
            bottom: view.top + 4.0 - scroll + preview_h,
        };
        unsafe {
            self.draw_theme_preview_panel(canvas, input, preview_box);
        }

        let has_theme = self.custom_theme_preview_brush.is_some();
        for hb in hbs {
            let hovered = input.state.hovered_action == Some(hb.action);
            match hb.action {
                UiAction::ChooseThemeImage => {
                    unsafe { self.draw_card_box(canvas, hb.rect, 10.0, hovered, has_theme, false) };
                    let thumb = D2D_RECT_F {
                        left: hb.rect.left + 8.0,
                        top: hb.rect.top + 6.0,
                        right: hb.rect.left + 38.0,
                        bottom: hb.rect.bottom - 6.0,
                    };
                    let thumb_round = D2D1_ROUNDED_RECT {
                        rect: thumb,
                        radiusX: 6.0,
                        radiusY: 6.0,
                    };
                    if let Some(prev) = &self.custom_theme_preview_brush
                        && let Some(crop) = compute_center_crop_rect(self.custom_theme_preview_size_px)
                    {
                        let mat = bitmap_rect_transform(
                            crop.left,
                            crop.top,
                            crop.right,
                            crop.bottom,
                            thumb,
                        );
                        unsafe {
                            prev.SetTransform(&mat);
                            prev.SetOpacity(1.0);
                            canvas.ctx.FillRoundedRectangle(&thumb_round, prev);
                        }
                    } else {
                        unsafe {
                            canvas
                                .ctx
                                .FillRoundedRectangle(&thumb_round, &self.brushes.switch_off);
                        }
                    }
                    let txt = if has_theme {
                        "Đang dùng ảnh nền riêng (bấm để đổi)"
                    } else {
                        "Chưa chọn ảnh nền (.jpg / .png)"
                    };
                    unsafe {
                        self.draw_text(
                            canvas,
                            txt,
                            TextFormatSlot::Button,
                            &tp,
                            UiRectDip {
                                left: hb.rect.left + 46.0,
                                top: hb.rect.top,
                                right: hb.rect.right - 72.0,
                                bottom: hb.rect.bottom,
                            },
                        );
                        self.draw_text(
                            canvas,
                            if has_theme { "Đổi ảnh" } else { "Chọn ảnh" },
                            TextFormatSlot::SmallRight,
                            &sys_accent,
                            UiRectDip {
                                left: hb.rect.right - 72.0,
                                top: hb.rect.top,
                                right: hb.rect.right - 10.0,
                                bottom: hb.rect.bottom,
                            },
                        );
                    }
                }
                UiAction::ClearThemeImage => unsafe {
                    self.draw_card_box(
                        canvas,
                        hb.rect,
                        10.0,
                        hovered && has_theme,
                        false,
                        has_theme && hovered,
                    );
                    self.draw_text(
                        canvas,
                        "Xóa ảnh",
                        TextFormatSlot::ButtonCenter,
                        if has_theme { &tp } else { &ts },
                        hb.rect,
                    );
                },
                UiAction::ToggleThemeBg => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Dùng ảnh làm nền Island",
                        input.config.theme_bg_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleThemeAccent => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Lấy màu nhấn từ ảnh",
                        input.config.theme_accent_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::SeekThemeBlur => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    let blur = input.config.theme_blur_px.min(28);
                    let val = format!("{blur}px");
                    self.draw_settings_slider_row(
                        canvas,
                        hb.rect,
                        "Độ mờ nền",
                        &val,
                        blur as f32 / 28.0,
                        hovered,
                        &tp,
                        &ts,
                        &sys_accent,
                    );
                },
                UiAction::SeekThemeDarkOverlay => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    let pct = input.config.theme_dark_overlay_pct.min(100);
                    let val = format!("{pct}%");
                    self.draw_settings_slider_row(
                        canvas,
                        hb.rect,
                        "Lớp phủ tối",
                        &val,
                        pct as f32 / 100.0,
                        hovered,
                        &tp,
                        &ts,
                        &sys_accent,
                    );
                },
                UiAction::DragThemeCropBox => {
                    unsafe { self.draw_card_box(canvas, hb.rect, 10.0, hovered && has_theme, false, false) };
                    let inner_top = hb.rect.top + 8.0;
                    let inner_bottom = (hb.rect.bottom - 22.0).max(inner_top + 40.0);
                    if let Some(prev) = &self.custom_theme_preview_brush
                        && self.custom_theme_preview_size_px.0 > 0
                        && self.custom_theme_preview_size_px.1 > 0
                    {
                        let (bw, bh) = self.custom_theme_preview_size_px;
                        let box_rect = D2D_RECT_F {
                            left: hb.rect.left + 8.0,
                            top: inner_top,
                            right: hb.rect.right - 8.0,
                            bottom: inner_bottom,
                        };
                        let (dst_w, dst_h) = input.state.theme_preview.crop_target_size();
                        let layout = compute_crop_box_layout(
                            (bw, bh),
                            dst_w,
                            dst_h,
                            box_rect,
                            input.config.theme_focus_x,
                            input.config.theme_focus_y,
                            input.config.theme_zoom_pct,
                        );
                        let full_mat = bitmap_rect_transform(
                            0.0,
                            0.0,
                            bw as f32,
                            bh as f32,
                            layout.img_rect,
                        );
                        let bright_dst = D2D_RECT_F {
                            left: layout.img_rect.left.max(layout.frame_rect.left),
                            top: layout.img_rect.top.max(layout.frame_rect.top),
                            right: layout.img_rect.right.min(layout.frame_rect.right),
                            bottom: layout.img_rect.bottom.min(layout.frame_rect.bottom),
                        };
                        let bright_src = D2D_RECT_F {
                            left: layout.crop_src.left.max(0.0),
                            top: layout.crop_src.top.max(0.0),
                            right: layout.crop_src.right.min(bw as f32),
                            bottom: layout.crop_src.bottom.min(bh as f32),
                        };
                        unsafe {
                            self.brushes.bg.SetOpacity(0.55);
                            canvas.ctx.FillRectangle(&layout.frame_rect, &self.brushes.bg);
                            self.brushes.bg.SetOpacity(1.0);

                            prev.SetTransform(&full_mat);
                            prev.SetOpacity(0.32);
                            canvas.ctx.FillRectangle(&layout.img_rect, prev);

                            if bright_dst.right > bright_dst.left + 0.5
                                && bright_dst.bottom > bright_dst.top + 0.5
                            {
                                let bright_mat = bitmap_rect_transform(
                                    bright_src.left,
                                    bright_src.top,
                                    bright_src.right,
                                    bright_src.bottom,
                                    bright_dst,
                                );
                                prev.SetTransform(&bright_mat);
                                prev.SetOpacity(1.0);
                                canvas.ctx.FillRectangle(&bright_dst, prev);
                            }
                            canvas.ctx.DrawRectangle(&layout.frame_rect, &sys_accent, 1.5, None);

                            self.draw_text(
                                canvas,
                                "Kéo vùng sáng hoặc lăn chuột để thu/phóng",
                                TextFormatSlot::Small,
                                &ts,
                                UiRectDip {
                                    left: hb.rect.left + 6.0,
                                    top: inner_bottom + 2.0,
                                    right: hb.rect.right - 6.0,
                                    bottom: hb.rect.bottom - 2.0,
                                },
                            );
                        }
                    } else {
                        unsafe {
                            self.draw_text(
                                canvas,
                                "Chọn ảnh nền để cắt và căn vùng hiển thị",
                                TextFormatSlot::Small,
                                &ts,
                                hb.rect,
                            );
                        }
                    }
                }
                UiAction::SeekThemeFocusX => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered && has_theme, false, false);
                    let pct = input.config.theme_focus_x.min(100);
                    let val = format!("{pct}%");
                    self.draw_settings_slider_row(
                        canvas,
                        hb.rect,
                        "Căn ngang",
                        &val,
                        pct as f32 / 100.0,
                        hovered && has_theme,
                        if has_theme { &tp } else { &ts },
                        &ts,
                        &sys_accent,
                    );
                },
                UiAction::SeekThemeFocusY => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered && has_theme, false, false);
                    let pct = input.config.theme_focus_y.min(100);
                    let val = format!("{pct}%");
                    self.draw_settings_slider_row(
                        canvas,
                        hb.rect,
                        "Căn dọc",
                        &val,
                        pct as f32 / 100.0,
                        hovered && has_theme,
                        if has_theme { &tp } else { &ts },
                        &ts,
                        &sys_accent,
                    );
                },
                UiAction::SeekThemeZoom => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered && has_theme, false, false);
                    let zoom = input.config.theme_zoom_pct.clamp(25, 250);
                    let val = format!("{zoom}%");
                    self.draw_settings_slider_row(
                        canvas,
                        hb.rect,
                        "Thu phóng",
                        &val,
                        (zoom - 25) as f32 / 225.0,
                        hovered && has_theme,
                        if has_theme { &tp } else { &ts },
                        &ts,
                        &sys_accent,
                    );
                },
                UiAction::ResetThemeCrop => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered && has_theme, false, false);
                    self.draw_text(
                        canvas,
                        "Đặt lại vùng cắt",
                        TextFormatSlot::ButtonCenter,
                        if has_theme { &tp } else { &ts },
                        hb.rect,
                    );
                },
                _ => {}
            }
        }
    }

    unsafe fn draw_tab_anti_system(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        view: UiRectDip,
        scroll: f32,
        hbs: &[UiHitbox],
    ) {
        let tp = self.brushes.text_primary.clone();
        let ts = self.brushes.text_secondary.clone();
        let sys_accent = self.brushes.sys_accent.clone();
        let power_ok = self.brushes.power_ok.clone();
        let y0 = view.top - scroll;
        unsafe {
            self.draw_section_heading(
                canvas,
                "Trợ lý AI (Anti CLI / IDE / App)",
                view.left,
                y0 + 2.0,
                view.width(),
            );
            self.draw_section_heading(
                canvas,
                "Hệ thống",
                view.left,
                y0 + 66.0,
                view.width(),
            );
            self.draw_section_heading(
                canvas,
                "Xem trước các trạng thái Anti",
                view.left,
                y0 + 132.0,
                view.width(),
            );
        }
        let stage_rect = UiRectDip {
            left: view.left,
            top: y0 + 262.0,
            right: view.right,
            bottom: y0 + 548.0,
        };
        unsafe {
            self.draw_anti_state_preview_stage(canvas, input, stage_rect);
        }
        for hb in hbs {
            let hovered = input.state.hovered_action == Some(hb.action);
            match hb.action {
                UiAction::ToggleAntiMonitor => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Theo dõi Anti",
                        input.config.anti_monitor_enabled,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::ToggleAntiHooks => {
                    let installed = input.anti_hooks_installed;
                    unsafe {
                        self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                        self.draw_kv_tile(
                            canvas,
                            hb.rect,
                            "Hook Anti",
                            if installed { "Đã cài" } else { "Chưa cài" },
                            &tp,
                            if installed { &power_ok } else { &ts },
                        );
                    }
                }
                UiAction::ToggleAutostart => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_toggle_tile(
                        canvas,
                        hb.rect,
                        "Mở cùng Windows",
                        input.config.autostart,
                        &tp,
                        &sys_accent,
                    );
                },
                UiAction::SelectAntiPreviewSource(src) => {
                    let active = input.state.anti_preview_source == src;
                    unsafe {
                        self.draw_card_box(canvas, hb.rect, 9.0, hovered, active, false);
                        self.draw_text(
                            canvas,
                            src.display_name(),
                            TextFormatSlot::Small,
                            if active { &tp } else { &ts },
                            hb.rect,
                        );
                    }
                }
                UiAction::SelectAntiPreviewState(st) => {
                    let active = input.state.anti_preview_state == st;
                    let dot_brush = self.brushes.anti_accent.clone();
                    let col = super::anti_view::anti_state_color(st);
                    unsafe {
                        self.draw_card_box(canvas, hb.rect, 9.0, hovered, active, false);
                        dot_brush.SetColor(&col);
                        self.draw_live_dot(
                            canvas,
                            hb.rect.left + 12.0,
                            hb.rect.top + hb.rect.height() * 0.5,
                            &dot_brush,
                        );
                        self.draw_text(
                            canvas,
                            st.label_vi(),
                            TextFormatSlot::SmallLeft,
                            if active { &tp } else { &ts },
                            UiRectDip {
                                left: hb.rect.left + 21.0,
                                top: hb.rect.top,
                                right: hb.rect.right - 6.0,
                                bottom: hb.rect.bottom,
                            },
                        );
                    }
                }
                _ => {}
            }
        }
    }

    unsafe fn draw_anti_state_preview_stage(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        stage: UiRectDip,
    ) {
        let stage_round = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: stage.left,
                top: stage.top,
                right: stage.right,
                bottom: stage.bottom,
            },
            radiusX: 12.0,
            radiusY: 12.0,
        };
        let ts = self.brushes.text_secondary.clone();
        unsafe {
            canvas.ctx.FillRoundedRectangle(&stage_round, &self.brushes.surface_card);
            canvas
                .ctx
                .DrawRoundedRectangle(&stage_round, &self.brushes.card_border, 0.85, None);
        }

        let src = input.state.anti_preview_source;
        let st = input.state.anti_preview_state;
        let (detail, step1, step2) = match st {
            crate::anti::AntiAgentState::ReadingProject => (
                "Đang đọc src/renderer/mod.rs",
                "Đọc GEMINI.md & cấu trúc dự án",
                "Quét tệp giao diện liên quan",
            ),
            crate::anti::AntiAgentState::Analyzing => (
                "Đang phân tích luồng vẽ & cache",
                "Kiểm tra cache icon thông báo",
                "Đối chiếu vùng bấm Settings",
            ),
            crate::anti::AntiAgentState::Coding => (
                "Đang sửa settings_views.rs",
                "Bổ sung xem trước Anti",
                "Hiển thị icon thật ở danh sách app",
            ),
            crate::anti::AntiAgentState::Testing => (
                "Đang chạy cargo test --locked",
                "Chạy bộ kiểm thử đơn vị",
                "Xác minh 62/62 ca kiểm thử",
            ),
            crate::anti::AntiAgentState::Building => (
                "Đang đóng gói bản Release",
                "Biên dịch tối ưu --release",
                "Tạo trình cài đặt WinDynamicIsland-Setup",
            ),
            crate::anti::AntiAgentState::WaitingApproval => (
                "Chờ bạn xác nhận thực thi lệnh",
                "Đã soạn kế hoạch thay đổi",
                "Đang chờ nhấn duyệt tiếp tục",
            ),
            crate::anti::AntiAgentState::FixingError => (
                "Đang sửa cảnh báo biên dịch Clippy",
                "Đọc log lỗi chi tiết",
                "Chỉnh sửa gọn đoạn mã nguồn",
            ),
            crate::anti::AntiAgentState::Error => (
                "Gặp lỗi biên dịch (mã thoát 101)",
                "Kiểm tra chữ ký hàm thất bại",
                "Cần rà soát lại phần sửa đổi",
            ),
            crate::anti::AntiAgentState::Canceled => (
                "Tác vụ đã dừng theo yêu cầu",
                "Đã giải phóng tiến trình nền",
                "Chuyển về trạng thái nghỉ an toàn",
            ),
            crate::anti::AntiAgentState::Done => (
                "Hoàn tất cập nhật & đóng gói xong",
                "Tất cả kiểm thử đã đạt 100%",
                "Sẵn sàng chạy thử bản local",
            ),
        };
        let snap = crate::anti::AntiProgressSnapshot {
            source: src,
            conversation_id: String::new(),
            state: st,
            detail: String::from(detail),
            recent_steps: vec![String::from(step1), String::from(step2)],
            had_error: st == crate::anti::AntiAgentState::Error,
            updated_unix_ms: 0,
        };
        let media = MediaDisplayState::default();
        let emphasis = match st {
            crate::anti::AntiAgentState::WaitingApproval => Some(self.brushes.power_warn.clone()),
            crate::anti::AntiAgentState::Error => Some(self.brushes.danger_border.clone()),
            _ => None,
        };
        let show_theme = input.config.theme_bg_enabled && self.custom_theme_brush.is_some();
        let crop = (
            input.config.theme_focus_x,
            input.config.theme_focus_y,
            input.config.theme_zoom_pct,
        );
        let cx = stage.left + stage.width() * 0.5;

        unsafe {
            self.draw_text(
                canvas,
                "Dạng thu gọn (Compact)",
                TextFormatSlot::Small,
                &ts,
                UiRectDip {
                    left: stage.left + 12.0,
                    top: stage.top + 8.0,
                    right: stage.right - 12.0,
                    bottom: stage.top + 24.0,
                },
            );
        }
        let (cw, ch, cr, _) = target_dimensions_for_view(IslandMode::Compact, 0, 0);
        let compact_pill = PillRectDip {
            left: cx - cw * 0.5,
            top: stage.top + 28.0,
            width: cw,
            height: ch,
            corner_radius: cr,
        };
        let compact_input = RenderFrameInput {
            pill: compact_pill,
            mode: IslandMode::Compact,
            pill_opacity: 1.0,
            content_alpha: 1.0,
            config: input.config,
            media: &media,
            active_hud: None,
            volume_scrub_ratio: None,
            hovered_action: None,
            timeline_scrub_ratio: None,
            visualizer_phase: 0.75,
            audio_devices: &[],
            audio_device_scroll: 0,
            volume_snapshot: input.volume_snapshot,
            current_audio_device_name: None,
            current_audio_device_kind: input.current_audio_device_kind,
            hud_device_name: None,
            notice: None,
            anti: Some(&snap),
            anti_secondary: None,
            anti_spinner_phase: 0.85,
            app_notification: None,
            app_notif_index: 0,
            app_notif_total: 0,
            shelf: ShelfRenderInput::default(),
        };
        unsafe {
            self.draw_pill_shell(
                canvas,
                compact_pill,
                1.0,
                false,
                show_theme,
                input.config.theme_dark_overlay_pct,
                crop,
                false,
                emphasis.as_ref(),
            );
            self.draw_compact(canvas, &compact_input);
            self.draw_text(
                canvas,
                "Dạng mở rộng (Expanded)",
                TextFormatSlot::Small,
                &ts,
                UiRectDip {
                    left: stage.left + 12.0,
                    top: stage.top + 74.0,
                    right: stage.right - 12.0,
                    bottom: stage.top + 90.0,
                },
            );
        }
        let (ew, eh, er, _) = target_dimensions_for_view(IslandMode::AntiExpanded, 0, 0);
        let exp_pill = PillRectDip {
            left: cx - ew * 0.5,
            top: stage.top + 94.0,
            width: ew,
            height: eh,
            corner_radius: er,
        };
        let exp_input = RenderFrameInput {
            pill: exp_pill,
            mode: IslandMode::AntiExpanded,
            ..compact_input
        };
        unsafe {
            self.draw_pill_shell(
                canvas,
                exp_pill,
                1.0,
                false,
                show_theme,
                input.config.theme_dark_overlay_pct,
                crop,
                false,
                emphasis.as_ref(),
            );
            self.draw_anti_expanded(canvas, &exp_input);
            self.draw_text(
                canvas,
                &format!(
                    "{} • {} — Chọn nguồn hoặc trạng thái phía trên để xem trước",
                    src.display_name(),
                    st.label_vi()
                ),
                TextFormatSlot::Small,
                &ts,
                UiRectDip {
                    left: stage.left + 12.0,
                    top: stage.bottom - 22.0,
                    right: stage.right - 12.0,
                    bottom: stage.bottom - 4.0,
                },
            );
        }
    }

    unsafe fn draw_tab_update(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        view: UiRectDip,
        scroll: f32,
        hbs: &[UiHitbox],
    ) {
        let tp = self.brushes.text_primary.clone();
        let ts = self.brushes.text_secondary.clone();
        let sys_accent = self.brushes.sys_accent.clone();
        let power_ok = self.brushes.power_ok.clone();
        let y0 = view.top - scroll;
        let has_upd = input.available_update_tag.is_some();
        let summary_rect = UiRectDip {
            left: view.left,
            top: y0 + 22.0,
            right: view.right,
            bottom: y0 + 102.0,
        };
        let badge_txt = if input.update_in_progress {
            String::from("Đang xử lý...")
        } else if let Some(tag) = input.available_update_tag {
            format!("Có bản mới {tag}")
        } else {
            String::from("Đã mới nhất")
        };
        let detail_txt = if input.update_in_progress || has_upd {
            input.update_status_text.unwrap_or(if has_upd {
                "Sẵn sàng tải và cài đặt bản phát hành mới từ GitHub Releases."
            } else {
                "Kênh GitHub Releases chính thức (kha0305/dynamic-island-win)."
            })
        } else if let Some(status) = input.update_status_text
            && !status.contains("phiên bản mới nhất")
        {
            status
        } else {
            "Kênh GitHub Releases chính thức (kha0305/dynamic-island-win)."
        };
        unsafe {
            self.draw_section_heading(canvas, "Trạng thái cập nhật", view.left, y0 + 2.0, view.width());
            self.draw_card_box(canvas, summary_rect, 12.0, false, has_upd, false);
            self.draw_text(
                canvas,
                "Win Dynamic Island",
                TextFormatSlot::Title,
                &tp,
                UiRectDip {
                    left: summary_rect.left + 14.0,
                    top: summary_rect.top + 10.0,
                    right: (summary_rect.right - 160.0).max(summary_rect.left + 120.0),
                    bottom: summary_rect.top + 38.0,
                },
            );
            self.draw_text(
                canvas,
                &badge_txt,
                TextFormatSlot::SmallRight,
                if has_upd || input.update_in_progress {
                    &sys_accent
                } else {
                    &power_ok
                },
                UiRectDip {
                    left: (summary_rect.right - 156.0).max(summary_rect.left + 120.0),
                    top: summary_rect.top + 12.0,
                    right: summary_rect.right - 14.0,
                    bottom: summary_rect.top + 36.0,
                },
            );
            self.draw_text(
                canvas,
                detail_txt,
                TextFormatSlot::BodyLeft,
                &ts,
                UiRectDip {
                    left: summary_rect.left + 14.0,
                    top: summary_rect.top + 42.0,
                    right: summary_rect.right - 14.0,
                    bottom: summary_rect.bottom - 10.0,
                },
            );
            self.draw_section_heading(
                canvas,
                "Kênh phát hành & Ghi chú",
                view.left,
                y0 + 160.0,
                view.width(),
            );
        }

        for hb in hbs {
            let hovered = input.state.hovered_action == Some(hb.action);
            match hb.action {
                UiAction::CheckUpdate => {
                    let btn_label = if input.update_in_progress {
                        "Đang kiểm tra..."
                    } else if has_upd {
                        "Kiểm tra lại"
                    } else {
                        "Kiểm tra cập nhật"
                    };
                    let tag_txt = if has_upd { "Có bản mới" } else { "" };
                    let tag_w = if tag_txt.is_empty() {
                        0.0
                    } else {
                        unsafe {
                            self.measure_text_width(
                                tag_txt,
                                TextFormatSlot::SmallRight,
                                96.0,
                                hb.rect.height(),
                            )
                        }
                        .unwrap_or(56.0)
                    };
                    let dot_cx = Self::check_update_live_dot_cx(hb.rect.right, tag_w);
                    let dot_cy = hb.rect.top + hb.rect.height() * 0.5;
                    unsafe {
                        self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                        self.draw_text(
                            canvas,
                            btn_label,
                            TextFormatSlot::Button,
                            &tp,
                            UiRectDip {
                                left: hb.rect.left + 10.0,
                                top: hb.rect.top,
                                right: (dot_cx - 8.0).max(hb.rect.left + 90.0),
                                bottom: hb.rect.bottom,
                            },
                        );
                        self.draw_live_dot(
                            canvas,
                            dot_cx,
                            dot_cy,
                            if has_upd { &sys_accent } else { &power_ok },
                        );
                        if !tag_txt.is_empty() {
                            self.draw_text(
                                canvas,
                                tag_txt,
                                TextFormatSlot::SmallRight,
                                &sys_accent,
                                UiRectDip {
                                    left: dot_cx + 6.0,
                                    top: hb.rect.top,
                                    right: hb.rect.right - 10.0,
                                    bottom: hb.rect.bottom,
                                },
                            );
                        }
                    }
                }
                UiAction::InstallAvailableUpdate if has_upd => {
                    let can_install = !input.update_in_progress;
                    let title = if let Some(tag) = input.available_update_tag {
                        format!("Cập nhật ngay ({tag})")
                    } else {
                        String::from("Cập nhật ngay")
                    };
                    let right_label = if input.update_in_progress {
                        "Đang tải..."
                    } else {
                        "Tải & cài đặt"
                    };
                    unsafe {
                        self.draw_card_box(
                            canvas,
                            hb.rect,
                            10.0,
                            hovered && can_install,
                            can_install,
                            false,
                        );
                        self.draw_kv_tile(
                            canvas,
                            hb.rect,
                            &title,
                            right_label,
                            &tp,
                            &sys_accent,
                        );
                    }
                }
                UiAction::OpenReleasesPage => unsafe {
                    self.draw_card_box(canvas, hb.rect, 10.0, hovered, false, false);
                    self.draw_kv_tile(
                        canvas,
                        hb.rect,
                        "Trang phát hành GitHub Releases",
                        "Mở trình duyệt",
                        &tp,
                        &sys_accent,
                    );
                },
                _ => {}
            }
        }
    }

    unsafe fn draw_card_box(
        &self,
        canvas: DrawCanvas<'_>,
        rect: UiRectDip,
        radius: f32,
        hovered: bool,
        active: bool,
        danger: bool,
    ) {
        let card = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: rect.left,
                top: rect.top,
                right: rect.right,
                bottom: rect.bottom,
            },
            radiusX: radius,
            radiusY: radius,
        };
        let fill = if danger {
            if hovered {
                &self.brushes.danger_hover
            } else {
                &self.brushes.danger_bg
            }
        } else if active {
            &self.brushes.sys_accent_soft
        } else if hovered {
            &self.brushes.surface_hover
        } else {
            &self.brushes.surface_card
        };
        let border = if danger {
            &self.brushes.danger_border
        } else if active {
            &self.brushes.sys_accent
        } else {
            &self.brushes.card_border
        };
        unsafe {
            canvas.ctx.FillRoundedRectangle(&card, fill);
            canvas.ctx.DrawRoundedRectangle(&card, border, 0.85, None);
        }
    }

    unsafe fn draw_section_heading(
        &mut self,
        canvas: DrawCanvas<'_>,
        title: &str,
        left: f32,
        top: f32,
        width: f32,
    ) {
        let ts = self.brushes.text_secondary.clone();
        unsafe {
            self.draw_text(
                canvas,
                title,
                TextFormatSlot::SmallLeft,
                &ts,
                UiRectDip {
                    left: left + 2.0,
                    top,
                    right: left + width,
                    bottom: top + 16.0,
                },
            );
        }
    }

    unsafe fn draw_kv_tile(
        &mut self,
        canvas: DrawCanvas<'_>,
        rect: UiRectDip,
        left_label: &str,
        right_label: &str,
        left_brush: &ID2D1SolidColorBrush,
        right_brush: &ID2D1SolidColorBrush,
    ) {
        let right_w = (rect.width() * 0.42).clamp(64.0, 190.0);
        unsafe {
            self.draw_text(
                canvas,
                left_label,
                TextFormatSlot::Button,
                left_brush,
                UiRectDip {
                    left: rect.left + 10.0,
                    top: rect.top,
                    right: rect.right - right_w - 6.0,
                    bottom: rect.bottom,
                },
            );
            self.draw_text(
                canvas,
                right_label,
                TextFormatSlot::SmallRight,
                right_brush,
                UiRectDip {
                    left: rect.right - right_w,
                    top: rect.top,
                    right: rect.right - 10.0,
                    bottom: rect.bottom,
                },
            );
        }
    }

    unsafe fn draw_live_dot(
        &self,
        canvas: DrawCanvas<'_>,
        cx: f32,
        cy: f32,
        brush: &ID2D1SolidColorBrush,
    ) {
        let halo = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: cx - 4.4,
                top: cy - 4.4,
                right: cx + 4.4,
                bottom: cy + 4.4,
            },
            radiusX: 4.4,
            radiusY: 4.4,
        };
        let core = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: cx - 2.4,
                top: cy - 2.4,
                right: cx + 2.4,
                bottom: cy + 2.4,
            },
            radiusX: 2.4,
            radiusY: 2.4,
        };
        unsafe {
            brush.SetOpacity(0.28);
            canvas.ctx.FillRoundedRectangle(&halo, brush);
            brush.SetOpacity(1.0);
            canvas.ctx.FillRoundedRectangle(&core, brush);
        }
    }

    unsafe fn draw_maximize_glyph(
        &self,
        canvas: DrawCanvas<'_>,
        rect: UiRectDip,
        maximized: bool,
        brush: &ID2D1SolidColorBrush,
    ) {
        let cx = (rect.left + rect.right) * 0.5;
        let cy = (rect.top + rect.bottom) * 0.5;
        let r = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: cx - 4.5,
                top: cy - 4.0,
                right: cx + 4.5,
                bottom: cy + 4.0,
            },
            radiusX: 1.5,
            radiusY: 1.5,
        };
        unsafe {
            canvas.ctx.DrawRoundedRectangle(&r, brush, 1.4, None);
            if maximized {
                canvas.ctx.DrawLine(
                    Vector2 {
                        X: cx - 2.2,
                        Y: cy - 6.0,
                    },
                    Vector2 {
                        X: cx + 6.5,
                        Y: cy - 6.0,
                    },
                    brush,
                    1.2,
                    Some(&self.icons.round_stroke),
                );
                canvas.ctx.DrawLine(
                    Vector2 {
                        X: cx + 6.5,
                        Y: cy - 6.0,
                    },
                    Vector2 {
                        X: cx + 6.5,
                        Y: cy + 2.0,
                    },
                    brush,
                    1.2,
                    Some(&self.icons.round_stroke),
                );
            }
        }
    }

    unsafe fn draw_close_x_glyph(
        &self,
        canvas: DrawCanvas<'_>,
        rect: UiRectDip,
        brush: &ID2D1SolidColorBrush,
    ) {
        let cx = (rect.left + rect.right) * 0.5;
        let cy = (rect.top + rect.bottom) * 0.5;
        let r = 4.2;
        unsafe {
            canvas.ctx.DrawLine(
                Vector2 { X: cx - r, Y: cy - r },
                Vector2 { X: cx + r, Y: cy + r },
                brush,
                1.6,
                Some(&self.icons.round_stroke),
            );
            canvas.ctx.DrawLine(
                Vector2 { X: cx + r, Y: cy - r },
                Vector2 { X: cx - r, Y: cy + r },
                brush,
                1.6,
                Some(&self.icons.round_stroke),
            );
        }
    }

    unsafe fn draw_switch_pill(
        &self,
        canvas: DrawCanvas<'_>,
        sw_x: f32,
        sw_y: f32,
        enabled: bool,
        track_on: &ID2D1SolidColorBrush,
    ) {
        let sw_w = 30.0;
        let sw_h = 16.0;
        let track = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: sw_x,
                top: sw_y,
                right: sw_x + sw_w,
                bottom: sw_y + sw_h,
            },
            radiusX: 8.0,
            radiusY: 8.0,
        };
        let knob_x = if enabled {
            sw_x + sw_w - 14.0
        } else {
            sw_x + 2.0
        };
        let knob = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: knob_x,
                top: sw_y + 2.0,
                right: knob_x + 12.0,
                bottom: sw_y + 14.0,
            },
            radiusX: 6.0,
            radiusY: 6.0,
        };
        unsafe {
            canvas.ctx.FillRoundedRectangle(
                &track,
                if enabled {
                    track_on
                } else {
                    &self.brushes.switch_off
                },
            );
            canvas.ctx.FillRoundedRectangle(&knob, &self.brushes.knob);
        }
    }

    pub(super) unsafe fn draw_notice(&mut self, canvas: DrawCanvas<'_>, input: &RenderFrameInput<'_>) {
        let Some(notice) = input.notice else {
            return;
        };
        let p = virtual_pill_anchored(input.pill, 416.0, 136.0, false);
        let text_primary = self.brushes.text_primary.clone();
        let text_secondary = self.brushes.text_secondary.clone();
        let accent_brush = match notice.kind {
            NoticeKind::UpToDate => self.brushes.power_ok.clone(),
            NoticeKind::Error => self.brushes.danger_border.clone(),
            NoticeKind::Checking | NoticeKind::UpdateAvailable | NoticeKind::Downloading => {
                self.brushes.accent.clone()
            }
        };
        let badge_fill = if notice.kind == NoticeKind::Error {
            self.brushes.danger_bg.clone()
        } else {
            self.brushes.surface_card.clone()
        };

        let cx = p.left + 35.0;
        let cy = p.top + 42.0;
        let badge_r = 17.5;
        let badge = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: cx - badge_r,
                top: cy - badge_r,
                right: cx + badge_r,
                bottom: cy + badge_r,
            },
            radiusX: badge_r,
            radiusY: badge_r,
        };
        unsafe {
            canvas.ctx.FillRoundedRectangle(&badge, &badge_fill);
            canvas
                .ctx
                .DrawRoundedRectangle(&badge, &accent_brush, 1.25, None);
            self.draw_notice_glyph(canvas, cx, cy, notice.kind, &accent_brush);
            self.draw_text(
                canvas,
                notice.title,
                TextFormatSlot::Title,
                &text_primary,
                UiRectDip {
                    left: p.left + 64.0,
                    top: p.top + 14.0,
                    right: p.left + p.width - 18.0,
                    bottom: p.top + 36.0,
                },
            );
            self.draw_text(
                canvas,
                notice.message,
                TextFormatSlot::BodyLeft,
                &text_secondary,
                UiRectDip {
                    left: p.left + 64.0,
                    top: p.top + 38.0,
                    right: p.left + p.width - 18.0,
                    bottom: p.top + 88.0,
                },
            );
        }

        fill_notice_hitboxes(p, notice.secondary_label.is_some(), &mut self.hitbox_scratch);
        let count = self.hitbox_scratch.len();
        for idx in 0..count {
            let hb = self.hitbox_scratch[idx];
            let hovered = input.hovered_action == Some(hb.action);
            let card = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: hb.rect.left,
                    top: hb.rect.top,
                    right: hb.rect.right,
                    bottom: hb.rect.bottom,
                },
                radiusX: 11.0,
                radiusY: 11.0,
            };
            match hb.action {
                UiAction::NoticePrimary => {
                    let is_err = notice.kind == NoticeKind::Error;
                    let fill = if is_err {
                        if hovered {
                            &self.brushes.danger_hover
                        } else {
                            &self.brushes.danger_bg
                        }
                    } else if hovered {
                        &self.brushes.surface_hover
                    } else {
                        &self.brushes.accent_soft
                    };
                    let border = if is_err {
                        &self.brushes.danger_border
                    } else {
                        &self.brushes.accent
                    };
                    unsafe {
                        canvas.ctx.FillRoundedRectangle(&card, fill);
                        canvas.ctx.DrawRoundedRectangle(&card, border, 1.0, None);
                        self.draw_text(
                            canvas,
                            notice.primary_label,
                            TextFormatSlot::ButtonCenter,
                            &text_primary,
                            hb.rect,
                        );
                    }
                }
                UiAction::NoticeSecondary => {
                    let label = notice.secondary_label.unwrap_or("Đóng");
                    let fill = if hovered {
                        &self.brushes.surface_hover
                    } else {
                        &self.brushes.surface_card
                    };
                    unsafe {
                        canvas.ctx.FillRoundedRectangle(&card, fill);
                        canvas.ctx.DrawRoundedRectangle(
                            &card,
                            &self.brushes.card_border,
                            0.85,
                            None,
                        );
                        self.draw_text(
                            canvas,
                            label,
                            TextFormatSlot::ButtonCenter,
                            &text_secondary,
                            hb.rect,
                        );
                    }
                }
                _ => {}
            }
        }
    }

    pub(super) unsafe fn draw_notice_glyph(
        &self,
        canvas: DrawCanvas<'_>,
        cx: f32,
        cy: f32,
        kind: NoticeKind,
        brush: &ID2D1SolidColorBrush,
    ) {
        let stroke = Some(&self.icons.round_stroke);
        unsafe {
            match kind {
                NoticeKind::UpToDate => {
                    canvas.ctx.DrawLine(
                        Vector2 { X: cx - 5.5, Y: cy + 0.4 },
                        Vector2 { X: cx - 1.5, Y: cy + 4.4 },
                        brush,
                        2.1,
                        stroke,
                    );
                    canvas.ctx.DrawLine(
                        Vector2 { X: cx - 1.5, Y: cy + 4.4 },
                        Vector2 { X: cx + 6.0, Y: cy - 4.4 },
                        brush,
                        2.1,
                        stroke,
                    );
                }
                NoticeKind::UpdateAvailable | NoticeKind::Downloading => {
                    canvas.ctx.DrawLine(
                        Vector2 { X: cx, Y: cy - 6.2 },
                        Vector2 { X: cx, Y: cy + 3.4 },
                        brush,
                        2.0,
                        stroke,
                    );
                    canvas.ctx.DrawLine(
                        Vector2 { X: cx - 4.4, Y: cy - 0.6 },
                        Vector2 { X: cx, Y: cy + 3.8 },
                        brush,
                        2.0,
                        stroke,
                    );
                    canvas.ctx.DrawLine(
                        Vector2 { X: cx + 4.4, Y: cy - 0.6 },
                        Vector2 { X: cx, Y: cy + 3.8 },
                        brush,
                        2.0,
                        stroke,
                    );
                    canvas.ctx.DrawLine(
                        Vector2 { X: cx - 5.5, Y: cy + 6.8 },
                        Vector2 { X: cx + 5.5, Y: cy + 6.8 },
                        brush,
                        1.8,
                        stroke,
                    );
                }
                NoticeKind::Checking => {
                    let dot = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - 1.3,
                            top: cy - 6.2,
                            right: cx + 1.3,
                            bottom: cy - 3.6,
                        },
                        radiusX: 1.3,
                        radiusY: 1.3,
                    };
                    canvas.ctx.FillRoundedRectangle(&dot, brush);
                    canvas.ctx.DrawLine(
                        Vector2 { X: cx, Y: cy - 1.2 },
                        Vector2 { X: cx, Y: cy + 6.0 },
                        brush,
                        2.1,
                        stroke,
                    );
                }
                NoticeKind::Error => {
                    canvas.ctx.DrawLine(
                        Vector2 { X: cx, Y: cy - 6.0 },
                        Vector2 { X: cx, Y: cy + 1.8 },
                        brush,
                        2.2,
                        stroke,
                    );
                    let dot = D2D1_ROUNDED_RECT {
                        rect: D2D_RECT_F {
                            left: cx - 1.4,
                            top: cy + 4.4,
                            right: cx + 1.4,
                            bottom: cy + 7.2,
                        },
                        radiusX: 1.4,
                        radiusY: 1.4,
                    };
                    canvas.ctx.FillRoundedRectangle(&dot, brush);
                }
            }
        }
    }

    pub(super) unsafe fn draw_toggle_tile(
        &mut self,
        canvas: DrawCanvas<'_>,
        rect: UiRectDip,
        label: &str,
        enabled: bool,
        text_brush: &ID2D1SolidColorBrush,
        track_on_brush: &ID2D1SolidColorBrush,
    ) {
        let text_rect = UiRectDip {
            left: rect.left + 10.0,
            top: rect.top,
            right: rect.right - 44.0,
            bottom: rect.bottom,
        };
        unsafe {
            self.draw_text(canvas, label, TextFormatSlot::Button, text_brush, text_rect);
        }

        let sw_w = 30.0;
        let sw_h = 16.0;
        let sw_x = rect.right - sw_w - 10.0;
        let sw_y = rect.top + (rect.height() - sw_h) * 0.5;
        let track = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: sw_x,
                top: sw_y,
                right: sw_x + sw_w,
                bottom: sw_y + sw_h,
            },
            radiusX: sw_h * 0.5,
            radiusY: sw_h * 0.5,
        };
        let track_brush = if enabled {
            track_on_brush
        } else {
            &self.brushes.switch_off
        };
        unsafe {
            canvas.ctx.FillRoundedRectangle(&track, track_brush);
        }

        let knob_size = 12.0;
        let knob_x = if enabled {
            sw_x + sw_w - knob_size - 2.0
        } else {
            sw_x + 2.0
        };
        let knob_y = sw_y + 2.0;
        let knob = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: knob_x,
                top: knob_y,
                right: knob_x + knob_size,
                bottom: knob_y + knob_size,
            },
            radiusX: knob_size * 0.5,
            radiusY: knob_size * 0.5,
        };
        unsafe {
            canvas.ctx.FillRoundedRectangle(&knob, &self.brushes.knob);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) unsafe fn draw_settings_slider_row(
        &mut self,
        canvas: DrawCanvas<'_>,
        rect: UiRectDip,
        label: &str,
        value_label: &str,
        ratio: f32,
        hovered: bool,
        text_brush: &ID2D1SolidColorBrush,
        value_brush: &ID2D1SolidColorBrush,
        fill_brush: &ID2D1SolidColorBrush,
    ) {
        let track = settings_slider_track_rect(rect);
        let label_rect = UiRectDip {
            left: rect.left + 10.0,
            top: rect.top,
            right: (track.left - 8.0).max(rect.left + 80.0),
            bottom: rect.bottom,
        };
        let value_rect = UiRectDip {
            left: (track.right + 6.0).min(rect.right - 10.0),
            top: rect.top,
            right: rect.right - 10.0,
            bottom: rect.bottom,
        };
        unsafe {
            self.draw_text(canvas, label, TextFormatSlot::Button, text_brush, label_rect);
            self.draw_text(canvas, value_label, TextFormatSlot::SmallRight, value_brush, value_rect);
        }

        let clamped = ratio.clamp(0.0, 1.0);
        let track_bg = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: track.left,
                top: track.top,
                right: track.right,
                bottom: track.bottom,
            },
            radiusX: track.height() * 0.5,
            radiusY: track.height() * 0.5,
        };
        unsafe {
            canvas.ctx.FillRoundedRectangle(&track_bg, &self.brushes.switch_off);
        }
        let fill_w = track.width() * clamped;
        if fill_w > 0.8 {
            let fill_rect = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: track.left,
                    top: track.top,
                    right: (track.left + fill_w).min(track.right),
                    bottom: track.bottom,
                },
                radiusX: track.height() * 0.5,
                radiusY: track.height() * 0.5,
            };
            unsafe {
                canvas.ctx.FillRoundedRectangle(&fill_rect, fill_brush);
            }
        }
        let knob_r = if hovered { 7.2 } else { 5.8 };
        let knob_cx = track.left + fill_w;
        let knob_cy = track.top + track.height() * 0.5;
        let knob = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: knob_cx - knob_r,
                top: knob_cy - knob_r,
                right: knob_cx + knob_r,
                bottom: knob_cy + knob_r,
            },
            radiusX: knob_r,
            radiusY: knob_r,
        };
        unsafe {
            canvas.ctx.FillRoundedRectangle(&knob, fill_brush);
        }
    }

    pub(super) fn check_update_live_dot_cx(card_right: f32, tag_w: f32) -> f32 {
        if tag_w <= 0.5 {
            card_right - 16.0
        } else {
            (card_right - 10.0) - tag_w.clamp(24.0, 56.0) - 9.0
        }
    }
}
