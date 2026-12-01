use super::*;

impl IslandRenderer {
    pub(super) unsafe fn draw_theme_preview_panel(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        preview_box: UiRectDip,
    ) {
        let box_round = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: preview_box.left,
                top: preview_box.top,
                right: preview_box.right,
                bottom: preview_box.bottom,
            },
            radiusX: 14.0,
            radiusY: 14.0,
        };
        let tp = self.brushes.text_primary.clone();
        let ts = self.brushes.text_secondary.clone();
        unsafe {
            canvas.ctx.FillRoundedRectangle(&box_round, &self.brushes.surface_card);
            canvas
                .ctx
                .DrawRoundedRectangle(&box_round, &self.brushes.card_border, 0.9, None);
        }

        let bar_top = preview_box.top + 8.0;
        let bar_h = 24.0;
        let gap = 5.0;
        let chip_w = ((preview_box.width() - 16.0 - gap * 6.0) / 7.0).max(46.0);
        for (i, mode) in ThemePreviewMode::ALL.iter().enumerate() {
            let left = preview_box.left + 8.0 + i as f32 * (chip_w + gap);
            let rect = UiRectDip {
                left,
                top: bar_top,
                right: left + chip_w,
                bottom: bar_top + bar_h,
            };
            let active = input.state.theme_preview == *mode;
            let hovered = input.state.hovered_action == Some(UiAction::SelectThemePreview(*mode));
            let card = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: rect.left,
                    top: rect.top,
                    right: rect.right,
                    bottom: rect.bottom,
                },
                radiusX: 12.0,
                radiusY: 12.0,
            };
            let fill = if active {
                &self.brushes.sys_accent_soft
            } else if hovered {
                &self.brushes.surface_hover
            } else {
                &self.brushes.switch_off
            };
            let border = if active {
                &self.brushes.sys_accent
            } else {
                &self.brushes.card_border
            };
            let fg = if active { &tp } else { &ts };
            unsafe {
                canvas.ctx.FillRoundedRectangle(&card, fill);
                canvas.ctx.DrawRoundedRectangle(&card, border, 0.85, None);
                self.draw_text(canvas, mode.label(), TextFormatSlot::Small, fg, rect);
            }
        }

        let stage = UiRectDip {
            left: preview_box.left + 10.0,
            top: bar_top + bar_h + 8.0,
            right: preview_box.right - 10.0,
            bottom: preview_box.bottom - 10.0,
        };
        unsafe {
            self.draw_preview_stage_backdrop(canvas, stage);
        }

        let (cells, single) = settings_theme_preview_grid_rects(stage, input.state.theme_preview);
        if let Some(single_rect) = single {
            unsafe {
                self.draw_single_theme_preview(
                    canvas,
                    input,
                    input.state.theme_preview,
                    single_rect,
                );
            }
        } else {
            for cell in cells {
                let UiAction::SelectThemePreview(mode) = cell.action else {
                    continue;
                };
                let hovered = input.state.hovered_action == Some(cell.action);
                let cell_round = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: cell.rect.left,
                        top: cell.rect.top,
                        right: cell.rect.right,
                        bottom: cell.rect.bottom,
                    },
                    radiusX: 10.0,
                    radiusY: 10.0,
                };
                let border = if hovered {
                    &self.brushes.sys_accent
                } else {
                    &self.brushes.card_border
                };
                unsafe {
                    canvas.ctx.DrawRoundedRectangle(&cell_round, border, 0.85, None);
                }
                let label_rect = UiRectDip {
                    left: cell.rect.left + 8.0,
                    top: cell.rect.top + 4.0,
                    right: cell.rect.right - 8.0,
                    bottom: cell.rect.top + 20.0,
                };
                unsafe {
                    self.draw_text(
                        canvas,
                        mode.label(),
                        TextFormatSlot::SmallLeft,
                        &ts,
                        label_rect,
                    );
                }
                let inner = UiRectDip {
                    left: cell.rect.left + 6.0,
                    top: cell.rect.top + 20.0,
                    right: cell.rect.right - 6.0,
                    bottom: cell.rect.bottom - 6.0,
                };
                unsafe {
                    self.draw_single_theme_preview(canvas, input, mode, inner);
                }
            }
        }
    }

    unsafe fn draw_preview_stage_backdrop(&self, canvas: DrawCanvas<'_>, stage: UiRectDip) {
        let mid_x = stage.left + stage.width() * 0.5;
        let left_half = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: stage.left,
                top: stage.top,
                right: mid_x,
                bottom: stage.bottom,
            },
            radiusX: 10.0,
            radiusY: 10.0,
        };
        let full = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: stage.left,
                top: stage.top,
                right: stage.right,
                bottom: stage.bottom,
            },
            radiusX: 10.0,
            radiusY: 10.0,
        };
        unsafe {
            self.brushes.bg.SetOpacity(0.52);
            canvas.ctx.FillRoundedRectangle(&full, &self.brushes.bg);
            self.brushes.bg.SetOpacity(1.0);
            self.brushes.knob.SetOpacity(0.24);
            canvas.ctx.FillRoundedRectangle(&left_half, &self.brushes.knob);
            self.brushes.knob.SetOpacity(1.0);
            canvas
                .ctx
                .DrawRoundedRectangle(&full, &self.brushes.card_border, 0.8, None);
        }
    }

    unsafe fn draw_single_theme_preview(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &SettingsRenderInput<'_>,
        mode: ThemePreviewMode,
        bounds: UiRectDip,
    ) {
        let sample_media = if input.media.has_session {
            input.media.clone()
        } else {
            MediaDisplayState {
                has_session: true,
                is_playing: true,
                title: String::from("Lofi Chill Mix"),
                artist: String::from("Win Dynamic Island"),
                source_app: String::from("Google Chrome"),
                active_session_id: 1,
                timeline: crate::state::TimelineState {
                    available: true,
                    start_ticks: 0,
                    end_ticks: 2_100_000_000,
                    base_position_ticks: 840_000_000,
                    last_updated_filetime_ticks: 0,
                },
                sessions: Vec::new(),
            }
        };
        let sample_notif = AppNotificationItem {
            db_id: 1,
            aumid: String::from("ZaloDesktop"),
            app_name: String::from("Zalo"),
            title: String::from("Tin nhắn mới"),
            body: String::from("Xem trước nền Theme trên thẻ thông báo"),
            accent_rgb: [0, 145, 255],
            arrival_ticks: 0,
        };
        let sample_anti = input.anti.cloned().unwrap_or(crate::anti::AntiProgressSnapshot {
            source: crate::anti::AntiSource::AntiIde,
            conversation_id: String::new(),
            state: crate::anti::AntiAgentState::Coding,
            detail: String::from("Đang xem trước giao diện Theme"),
            recent_steps: vec![String::from("Đọc cấu hình"), String::from("Cập nhật giao diện")],
            had_error: false,
            updated_unix_ms: 0,
        });
        let sample_devices = if input.audio_devices.is_empty() {
            vec![
                AudioOutputDevice {
                    id: String::from("sp"),
                    name: String::from("Loa mặc định (Realtek)"),
                    kind: AudioOutputKind::Speaker,
                    is_default: true,
                },
                AudioOutputDevice {
                    id: String::from("bt"),
                    name: String::from("Tai nghe Bluetooth"),
                    kind: AudioOutputKind::Bluetooth,
                    is_default: false,
                },
            ]
        } else {
            input.audio_devices.to_vec()
        };

        let (island_mode, active_hud, anti_ref) = match mode {
            ThemePreviewMode::All | ThemePreviewMode::Compact => (IslandMode::Compact, None, None),
            ThemePreviewMode::Expanded => (IslandMode::Expanded, None, None),
            ThemePreviewMode::Notification => (IslandMode::AppNotification, None, None),
            ThemePreviewMode::Anti => (IslandMode::AntiExpanded, None, Some(&sample_anti)),
            ThemePreviewMode::Hud => (
                IslandMode::Compact,
                Some(HudContent::Volume {
                    level: input.volume_snapshot.level.max(0.65),
                    muted: false,
                    show_device_name: false,
                }),
                None,
            ),
            ThemePreviewMode::AudioDevices => (IslandMode::AudioDevices, None, None),
        };
        let (target_w, target_h, corner_r, _) =
            target_dimensions_for_view(island_mode, sample_devices.len(), sample_media.sessions.len());
        let scale_factor = (bounds.width() / target_w)
            .min(bounds.height() / target_h)
            .clamp(0.25, 1.0);
        let drawn_w = target_w * scale_factor;
        let drawn_h = target_h * scale_factor;
        let ox = bounds.left + (bounds.width() - drawn_w) * 0.5;
        let oy = bounds.top + (bounds.height() - drawn_h) * 0.5;

        let sub_canvas = DrawCanvas {
            ctx: canvas.ctx,
            scale: canvas.scale * scale_factor,
            offset_x_px: canvas.offset_x_px + ox * canvas.scale,
            offset_y_px: canvas.offset_y_px + oy * canvas.scale,
        };
        sub_canvas.reset_transform();

        let pill = PillRectDip {
            left: 0.0,
            top: 0.0,
            width: target_w,
            height: target_h,
            corner_radius: corner_r,
        };
        let preview_input = RenderFrameInput {
            pill,
            mode: island_mode,
            pill_opacity: 1.0,
            content_alpha: 1.0,
            config: input.config,
            media: &sample_media,
            active_hud,
            volume_scrub_ratio: None,
            hovered_action: None,
            timeline_scrub_ratio: None,
            visualizer_phase: 0.75,
            audio_devices: &sample_devices,
            audio_device_scroll: 0,
            volume_snapshot: input.volume_snapshot,
            current_audio_device_name: None,
            current_audio_device_kind: input.current_audio_device_kind,
            hud_device_name: None,
            notice: None,
            anti: anti_ref,
            anti_secondary: None,
            anti_spinner_phase: 0.5,
            app_notification: (island_mode == IslandMode::AppNotification).then_some(&sample_notif),
            app_notif_index: 0,
            app_notif_total: 1,
            shelf: ShelfRenderInput::default(),
        };

        let show_custom_theme = input.config.theme_bg_enabled && self.custom_theme_brush.is_some();
        let show_media_aura = !show_custom_theme
            && matches!(island_mode, IslandMode::Compact | IslandMode::Expanded)
            && active_hud.is_none()
            && anti_ref.is_none();
        unsafe {
            self.draw_pill_shell(
                sub_canvas,
                pill,
                1.0,
                false,
                show_custom_theme,
                input.config.theme_dark_overlay_pct,
                (
                    input.config.theme_focus_x,
                    input.config.theme_focus_y,
                    input.config.theme_zoom_pct,
                ),
                show_media_aura,
                None,
            );
            match island_mode {
                IslandMode::Compact => self.draw_compact(sub_canvas, &preview_input),
                IslandMode::Expanded => self.draw_expanded(sub_canvas, &preview_input),
                IslandMode::AppNotification => self.draw_app_notification(sub_canvas, &preview_input),
                IslandMode::AntiExpanded => self.draw_anti_expanded(sub_canvas, &preview_input),
                IslandMode::AudioDevices => self.draw_audio_devices(sub_canvas, &preview_input),
                _ => {}
            }
        }
        canvas.reset_transform();
    }
}
