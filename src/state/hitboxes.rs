use super::{
    DetachedSettingsState, IslandMode, MAX_AUDIO_DEVICES_VISIBLE, PillRectDip, SettingsTab,
    ShelfPosition, ThemePreviewMode, UiAction, UiHitbox, UiRectDip,
};

pub const MAX_MEDIA_SESSION_CHIPS: usize = 4;

/// Shared interactive button layout between `renderer` and `window` hit-testing.
pub fn fill_interactive_hitboxes(pill: PillRectDip, mode: IslandMode, out: &mut Vec<UiHitbox>) {
    out.clear();
    match mode {
        IslandMode::Expanded => fill_expanded_hitboxes(pill, out),
        IslandMode::AntiExpanded => fill_anti_expanded_hitboxes(pill, out),
        IslandMode::AppNotification => fill_app_notification_hitboxes(pill, false, out),
        IslandMode::AudioDevices => fill_audio_devices_hitboxes(pill, 0, out),
        IslandMode::Notice => fill_notice_hitboxes(pill, false, out),
        _ => {}
    }
}

pub fn fill_app_notification_hitboxes(
    pill: PillRectDip,
    has_next: bool,
    out: &mut Vec<UiHitbox>,
) {
    out.clear();
    let pad_x = 16.0;
    let inner_right = pill.left + pill.width - pad_x;
    let header_top = pill.top + 11.0;
    let header_bottom = pill.top + 35.0;

    if has_next {
        out.push(UiHitbox {
            rect: UiRectDip {
                left: inner_right - 84.0,
                top: header_top,
                right: inner_right - 30.0,
                bottom: header_bottom,
            },
            action: UiAction::AppNotifNext,
        });
    }

    out.push(UiHitbox {
        rect: UiRectDip {
            left: inner_right - 24.0,
            top: header_top,
            right: inner_right,
            bottom: header_bottom,
        },
        action: UiAction::AppNotifDismiss,
    });

    out.push(UiHitbox {
        rect: UiRectDip {
            left: pill.left + 14.0,
            top: pill.top + 38.0,
            right: pill.left + pill.width - 14.0,
            bottom: pill.top + pill.height - 8.0,
        },
        action: UiAction::AppNotifOpen,
    });
}

pub fn fill_compact_media_hitboxes(pill: PillRectDip, out: &mut Vec<UiHitbox>) {
    out.clear();
    let audio_btn = UiRectDip {
        left: pill.left + pill.width - 58.0,
        top: pill.top + 6.0,
        right: pill.left + pill.width - 34.0,
        bottom: pill.top + pill.height - 6.0,
    };
    out.push(UiHitbox {
        rect: audio_btn,
        action: UiAction::OpenAudioDevices,
    });
}

pub fn fill_anti_expanded_hitboxes(pill: PillRectDip, out: &mut Vec<UiHitbox>) {
    out.clear();
    let pad_x = 16.0;
    let gap = 8.0;
    let inner_left = pill.left + pad_x;
    let inner_right = pill.left + pill.width - pad_x;
    let btn_bottom = pill.top + pill.height - 12.0;
    let btn_top = btn_bottom - 32.0;

    let settings_w = 94.0;
    let dismiss_w = 88.0;
    let settings_left = inner_right - settings_w;
    let dismiss_left = settings_left - gap - dismiss_w;
    let focus_right = dismiss_left - gap;

    out.extend_from_slice(&[
        UiHitbox {
            rect: UiRectDip {
                left: inner_left,
                top: btn_top,
                right: focus_right,
                bottom: btn_bottom,
            },
            action: UiAction::FocusAntiWindow,
        },
        UiHitbox {
            rect: UiRectDip {
                left: dismiss_left,
                top: btn_top,
                right: dismiss_left + dismiss_w,
                bottom: btn_bottom,
            },
            action: UiAction::DismissAnti,
        },
        UiHitbox {
            rect: UiRectDip {
                left: settings_left,
                top: btn_top,
                right: inner_right,
                bottom: btn_bottom,
            },
            action: UiAction::OpenSettings,
        },
    ]);
}

pub fn fill_notice_hitboxes(pill: PillRectDip, has_secondary: bool, out: &mut Vec<UiHitbox>) {
    out.clear();
    let pad_x = 16.0;
    let right_edge = pill.left + pill.width - pad_x;
    let btn_bottom = pill.top + pill.height - 14.0;
    let btn_top = btn_bottom - 32.0;
    let primary_w = if has_secondary { 126.0 } else { 114.0 };
    let primary_left = right_edge - primary_w;

    if has_secondary {
        let gap = 8.0;
        let sec_w = 98.0;
        let sec_right = primary_left - gap;
        out.push(UiHitbox {
            rect: UiRectDip {
                left: sec_right - sec_w,
                top: btn_top,
                right: sec_right,
                bottom: btn_bottom,
            },
            action: UiAction::NoticeSecondary,
        });
    }

    out.push(UiHitbox {
        rect: UiRectDip {
            left: primary_left,
            top: btn_top,
            right: right_edge,
            bottom: btn_bottom,
        },
        action: UiAction::NoticePrimary,
    });
}

pub fn fill_audio_devices_hitboxes(
    pill: PillRectDip,
    visible_count: usize,
    out: &mut Vec<UiHitbox>,
) {
    out.clear();
    let pad_x = 16.0;
    let inner_left = pill.left + pad_x;
    let inner_right = pill.left + pill.width - pad_x;

    let back_btn = UiRectDip {
        left: inner_right - 74.0,
        top: pill.top + 12.0,
        right: inner_right,
        bottom: pill.top + 36.0,
    };
    out.push(UiHitbox {
        rect: back_btn,
        action: UiAction::BackToMedia,
    });

    let count = visible_count.min(MAX_AUDIO_DEVICES_VISIBLE);
    let list_top = pill.top + 56.0;
    let row_h = 37.0;
    let gap = 6.0;
    for idx in 0..count {
        let top = list_top + idx as f32 * (row_h + gap);
        out.push(UiHitbox {
            rect: UiRectDip {
                left: inner_left,
                top,
                right: inner_right,
                bottom: top + row_h,
            },
            action: UiAction::SelectAudioDevice(idx),
        });
    }
}

pub fn fill_volume_hud_hitboxes(pill: PillRectDip, out: &mut Vec<UiHitbox>) {
    out.clear();
    let mute_btn = UiRectDip {
        left: pill.left + 6.0,
        top: pill.top + 3.0,
        right: pill.left + 36.0,
        bottom: pill.top + pill.height - 3.0,
    };
    let slider = UiRectDip {
        left: pill.left + 44.0,
        top: pill.top + 2.0,
        right: (pill.left + pill.width - 50.0).max(pill.left + 84.0),
        bottom: pill.top + pill.height - 2.0,
    };
    out.extend_from_slice(&[
        UiHitbox {
            rect: mute_btn,
            action: UiAction::ToggleVolumeMute,
        },
        UiHitbox {
            rect: slider,
            action: UiAction::SeekVolume,
        },
    ]);
}

pub fn volume_seek_hit_bounds(track: UiRectDip) -> UiRectDip {
    UiRectDip {
        left: track.left - 8.0,
        top: track.top,
        right: track.right + 8.0,
        bottom: track.bottom,
    }
}

pub fn pill_contains_dip(pill: PillRectDip, x_dip: f32, y_dip: f32, pad: f32) -> bool {
    x_dip >= pill.left - pad
        && x_dip <= pill.left + pill.width + pad
        && y_dip >= pill.top - pad
        && y_dip <= pill.top + pill.height + pad
}

pub fn fill_expanded_media_hitboxes(
    pill: PillRectDip,
    session_count: usize,
    out: &mut Vec<UiHitbox>,
) {
    out.clear();
    fill_expanded_hitboxes(pill, out);
    if session_count < 2 {
        return;
    }
    let count = session_count.min(MAX_MEDIA_SESSION_CHIPS);
    let pad_x = 16.0;
    let gap = 6.0;
    let inner_left = pill.left + pad_x;
    let inner_w = (pill.width - pad_x * 2.0).max(80.0);
    let chip_w = ((inner_w - gap * (count as f32 - 1.0)) / count as f32).max(40.0);
    let chip_top = pill.top + 156.0;
    let chip_bottom = chip_top + 26.0;
    for idx in 0..count {
        let left = inner_left + idx as f32 * (chip_w + gap);
        let right = if idx + 1 == count {
            pill.left + pill.width - pad_x
        } else {
            left + chip_w
        };
        out.push(UiHitbox {
            rect: UiRectDip {
                left,
                top: chip_top,
                right,
                bottom: chip_bottom,
            },
            action: UiAction::SelectMediaSession(idx),
        });
    }
}

fn fill_expanded_hitboxes(pill: PillRectDip, out: &mut Vec<UiHitbox>) {
    let timeline_track = UiRectDip {
        left: pill.left + 60.0,
        top: pill.top + 81.0,
        right: pill.left + pill.width - 60.0,
        bottom: pill.top + 110.0,
    };

    let controls_bottom = pill.top + 150.0;
    let center_x = pill.left + pill.width * 0.5;

    let prev_btn = UiRectDip {
        left: center_x - 60.0,
        top: controls_bottom - 36.0,
        right: center_x - 26.0,
        bottom: controls_bottom - 2.0,
    };
    let play_btn = UiRectDip {
        left: center_x - 19.0,
        top: controls_bottom - 38.0,
        right: center_x + 19.0,
        bottom: controls_bottom,
    };
    let next_btn = UiRectDip {
        left: center_x + 26.0,
        top: controls_bottom - 36.0,
        right: center_x + 60.0,
        bottom: controls_bottom - 2.0,
    };
    let audio_btn = UiRectDip {
        left: pill.left + 16.0,
        top: controls_bottom - 34.0,
        right: center_x - 68.0,
        bottom: controls_bottom - 2.0,
    };
    let settings_btn = UiRectDip {
        left: pill.left + pill.width - 110.0,
        top: controls_bottom - 34.0,
        right: pill.left + pill.width - 16.0,
        bottom: controls_bottom - 2.0,
    };

    out.extend_from_slice(&[
        UiHitbox {
            rect: timeline_track,
            action: UiAction::SeekTimeline,
        },
        UiHitbox {
            rect: prev_btn,
            action: UiAction::MediaPrev,
        },
        UiHitbox {
            rect: play_btn,
            action: UiAction::MediaPlayPause,
        },
        UiHitbox {
            rect: next_btn,
            action: UiAction::MediaNext,
        },
        UiHitbox {
            rect: audio_btn,
            action: UiAction::OpenAudioDevices,
        },
        UiHitbox {
            rect: settings_btn,
            action: UiAction::OpenSettings,
        },
    ]);
}

/// Expands timeline hit bounds on both ends so 0% and 100% are easy to grab.
pub fn timeline_seek_hit_bounds(track: UiRectDip) -> UiRectDip {
    UiRectDip {
        left: track.left - 14.0,
        top: track.top,
        right: track.right + 14.0,
        bottom: track.bottom,
    }
}

pub fn timeline_ratio_for_x(track: UiRectDip, x_dip: f32) -> f32 {
    let width = track.width().max(1.0);
    ((x_dip - track.left) / width).clamp(0.0, 1.0)
}

fn is_compact_click(down_pos: (f32, f32), up_pos: (f32, f32)) -> bool {
    let dx = up_pos.0 - down_pos.0;
    let dy = up_pos.1 - down_pos.1;
    (dx * dx + dy * dy).sqrt() <= 8.0
}

/// Allows collapsing only on clean clicks in the upper header area, avoiding stray clicks near timeline/controls.
pub fn should_collapse_expanded_on_blank_click(
    pill: PillRectDip,
    down_pos: (f32, f32),
    up_pos: (f32, f32),
) -> bool {
    if !is_compact_click(down_pos, up_pos) {
        return false;
    }
    let header_limit_y = pill.top + 80.0;
    down_pos.1 < header_limit_y && up_pos.1 < header_limit_y
}

/// Allows clicking the top header bar of Settings / AudioDevices to navigate back quickly.
pub fn should_close_subview_on_header_click(
    pill: PillRectDip,
    down_pos: (f32, f32),
    up_pos: (f32, f32),
) -> bool {
    if !is_compact_click(down_pos, up_pos) {
        return false;
    }
    let header_limit_y = pill.top + 38.0;
    pill_contains_dip(pill, down_pos.0, down_pos.1, 0.0)
        && pill_contains_dip(pill, up_pos.0, up_pos.1, 0.0)
        && down_pos.1 < header_limit_y
        && up_pos.1 < header_limit_y
}

/// Allows clicking the top header bar of the File Shelf to collapse quickly.
pub fn should_collapse_shelf_on_header_click(
    rect: PillRectDip,
    down_pos: (f32, f32),
    up_pos: (f32, f32),
) -> bool {
    if !is_compact_click(down_pos, up_pos) {
        return false;
    }
    let header_limit_y = rect.top + 34.0;
    shelf_contains_dip(rect, down_pos.0, down_pos.1, 0.0)
        && shelf_contains_dip(rect, up_pos.0, up_pos.1, 0.0)
        && down_pos.1 < header_limit_y
        && up_pos.1 < header_limit_y
}

#[derive(Debug, Clone, Copy)]
pub struct SettingsWindowMetrics {
    pub win_w: f32,
    pub win_h: f32,
    pub title_h: f32,
    pub sidebar_right: f32,
    pub content_view: UiRectDip,
    pub btn_hide_island: UiRectDip,
    pub btn_maximize: UiRectDip,
    pub btn_close: UiRectDip,
    pub btn_exit: UiRectDip,
}

pub fn settings_window_metrics(win_w: f32, win_h: f32) -> SettingsWindowMetrics {
    let w = win_w.max(600.0);
    let h = win_h.max(420.0);
    let title_h = 46.0;
    let sidebar_w = (w * 0.23).clamp(178.0, 224.0);
    let content_left = sidebar_w + 18.0;
    let content_right = (w - 22.0).max(content_left + 320.0);
    SettingsWindowMetrics {
        win_w: w,
        win_h: h,
        title_h,
        sidebar_right: sidebar_w,
        content_view: UiRectDip {
            left: content_left,
            top: title_h + 12.0,
            right: content_right,
            bottom: (h - 14.0).max(title_h + 180.0),
        },
        btn_hide_island: UiRectDip {
            left: w - 178.0,
            top: 10.0,
            right: w - 82.0,
            bottom: 36.0,
        },
        btn_maximize: UiRectDip {
            left: w - 74.0,
            top: 10.0,
            right: w - 46.0,
            bottom: 36.0,
        },
        btn_close: UiRectDip {
            left: w - 40.0,
            top: 10.0,
            right: w - 12.0,
            bottom: 36.0,
        },
        btn_exit: UiRectDip {
            left: 14.0,
            top: h - 50.0,
            right: sidebar_w - 6.0,
            bottom: h - 16.0,
        },
    }
}

pub fn settings_titlebar_drag_allowed(win_w: f32, win_h: f32, x_dip: f32, y_dip: f32) -> bool {
    let m = settings_window_metrics(win_w, win_h);
    y_dip >= 0.0
        && y_dip <= m.title_h
        && x_dip >= 0.0
        && x_dip <= m.win_w
        && !m.btn_hide_island.contains(x_dip, y_dip)
        && !m.btn_maximize.contains(x_dip, y_dip)
        && !m.btn_close.contains(x_dip, y_dip)
}

pub fn settings_slider_track_rect(card: UiRectDip) -> UiRectDip {
    let cy = card.top + card.height() * 0.5;
    let half_h = 2.5;
    UiRectDip {
        left: card.left + 108.0,
        top: cy - half_h,
        right: (card.right - 56.0).max(card.left + 148.0),
        bottom: cy + half_h,
    }
}

pub fn settings_slider_hit_bounds(card: UiRectDip) -> UiRectDip {
    let track = settings_slider_track_rect(card);
    UiRectDip {
        left: (track.left - 18.0).max(card.left),
        top: card.top,
        right: (track.right + 18.0).min(card.right),
        bottom: card.bottom,
    }
}

pub fn settings_theme_preview_grid_rects(
    stage: UiRectDip,
    mode: ThemePreviewMode,
) -> (Vec<UiHitbox>, Option<UiRectDip>) {
    if mode != ThemePreviewMode::All {
        return (Vec::new(), Some(stage));
    }
    let cols = if stage.width() >= 760.0 { 3 } else { 2 };
    let rows = ThemePreviewMode::SINGLE_MODES.len().div_ceil(cols);
    let gap = 8.0;
    let cell_w = ((stage.width() - gap * (cols - 1) as f32) / cols as f32).max(90.0);
    let cell_h = ((stage.height() - gap * (rows - 1) as f32) / rows as f32).max(52.0);
    let mut cells = Vec::with_capacity(ThemePreviewMode::SINGLE_MODES.len());
    for (i, m) in ThemePreviewMode::SINGLE_MODES.iter().enumerate() {
        let r = i / cols;
        let c = i % cols;
        let left = stage.left + c as f32 * (cell_w + gap);
        let top = stage.top + r as f32 * (cell_h + gap);
        cells.push(UiHitbox {
            rect: UiRectDip {
                left,
                top,
                right: left + cell_w,
                bottom: top + cell_h,
            },
            action: UiAction::SelectThemePreview(*m),
        });
    }
    (cells, None)
}

fn push_clipped_hitbox(out: &mut Vec<UiHitbox>, view: UiRectDip, rect: UiRectDip, action: UiAction) {
    let clipped = UiRectDip {
        left: rect.left.max(view.left),
        top: rect.top.max(view.top),
        right: rect.right.min(view.right),
        bottom: rect.bottom.min(view.bottom),
    };
    if clipped.right > clipped.left + 1.0 && clipped.bottom > clipped.top + 1.0 {
        out.push(UiHitbox {
            rect: clipped,
            action,
        });
    }
}

fn push_two_col_row(
    out: &mut Vec<UiHitbox>,
    view: UiRectDip,
    top: f32,
    row_h: f32,
    left_action: UiAction,
    right_action: UiAction,
) {
    let gap = 8.0;
    let col_w = ((view.width() - gap) * 0.5).max(120.0);
    push_clipped_hitbox(
        out,
        view,
        UiRectDip {
            left: view.left,
            top,
            right: view.left + col_w,
            bottom: top + row_h,
        },
        left_action,
    );
    push_clipped_hitbox(
        out,
        view,
        UiRectDip {
            left: view.left + col_w + gap,
            top,
            right: view.right,
            bottom: top + row_h,
        },
        right_action,
    );
}

fn fill_settings_display_tab(
    view: UiRectDip,
    scroll: f32,
    monitor_count: usize,
    out: &mut Vec<UiHitbox>,
) -> f32 {
    let mut y = view.top + 22.0 - scroll;
    let row_h = 34.0;
    push_two_col_row(
        out,
        view,
        y,
        row_h,
        UiAction::ToggleAutoHideIdle,
        UiAction::ToggleAutoHideFullscreen,
    );
    y += row_h + 8.0;
    push_two_col_row(
        out,
        view,
        y,
        row_h,
        UiAction::ToggleNotchCollapse,
        UiAction::ToggleVisualizer,
    );
    y += row_h + 26.0;
    push_clipped_hitbox(
        out,
        view,
        UiRectDip {
            left: view.left,
            top: y,
            right: view.right,
            bottom: y + row_h,
        },
        UiAction::ToggleMediaSwitchMode,
    );
    y += row_h + 26.0;
    let count = monitor_count.max(1);
    for idx in 0..count {
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left: view.left,
                top: y,
                right: view.right,
                bottom: y + row_h,
            },
            UiAction::SelectMonitor(idx),
        );
        y += row_h + 6.0;
    }
    (y + scroll - view.top + 8.0 - view.height()).max(0.0)
}

fn fill_settings_hud_tab(
    view: UiRectDip,
    scroll: f32,
    audio_device_count: usize,
    out: &mut Vec<UiHitbox>,
) -> f32 {
    let mut y = view.top + 22.0 - scroll;
    let row_h = 34.0;
    push_two_col_row(
        out,
        view,
        y,
        row_h,
        UiAction::ToggleHudVolume,
        UiAction::ToggleHudWheel,
    );
    y += row_h + 8.0;
    push_two_col_row(
        out,
        view,
        y,
        row_h,
        UiAction::ToggleHudPower,
        UiAction::ToggleHudDevice,
    );
    y += row_h + 28.0;
    for idx in 0..audio_device_count {
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left: view.left,
                top: y,
                right: view.right,
                bottom: y + 38.0,
            },
            UiAction::SelectAudioDevice(idx),
        );
        y += 44.0;
    }
    if audio_device_count == 0 {
        y += 38.0;
    }
    (y + scroll - view.top + 8.0 - view.height()).max(0.0)
}

fn fill_settings_shelf_tab(view: UiRectDip, scroll: f32, out: &mut Vec<UiHitbox>) -> f32 {
    let mut y = view.top + 22.0 - scroll;
    let row_h = 34.0;
    push_two_col_row(
        out,
        view,
        y,
        row_h,
        UiAction::ToggleShelfEnabled,
        UiAction::ToggleShelfAutoHideEmpty,
    );
    y += row_h + 8.0;
    push_two_col_row(
        out,
        view,
        y,
        row_h,
        UiAction::ToggleShelfPosition,
        UiAction::ToggleShelfThemeBg,
    );
    y += row_h + 28.0;
    push_two_col_row(
        out,
        view,
        y,
        row_h,
        UiAction::ToggleShelfDoubleClickOpen,
        UiAction::ToggleShelfAutoCloseAfterDrag,
    );
    y += row_h + 8.0;
    push_two_col_row(
        out,
        view,
        y,
        row_h,
        UiAction::ToggleShelfAutoClearAfterDrag,
        UiAction::ToggleShelfClearOnExit,
    );
    y += row_h;
    (y + scroll - view.top + 8.0 - view.height()).max(0.0)
}

fn fill_settings_notif_tab(
    view: UiRectDip,
    scroll: f32,
    notify_app_count: usize,
    out: &mut Vec<UiHitbox>,
) -> f32 {
    let mut y = view.top + 22.0 - scroll;
    push_two_col_row(
        out,
        view,
        y,
        36.0,
        UiAction::ToggleNotifications,
        UiAction::ScanInstalledApps,
    );
    y += 36.0 + 28.0;
    for idx in 0..notify_app_count {
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left: view.left,
                top: y,
                right: view.right,
                bottom: y + 38.0,
            },
            UiAction::ToggleAppNotification(idx),
        );
        y += 44.0;
    }
    if notify_app_count == 0 {
        y += 44.0;
    }
    (y + scroll - view.top + 8.0 - view.height()).max(0.0)
}

fn fill_settings_theme_tab(
    view: UiRectDip,
    scroll: f32,
    preview_mode: ThemePreviewMode,
    out: &mut Vec<UiHitbox>,
) -> f32 {
    let mut y = view.top + 4.0 - scroll;
    let preview_h = (view.height() * 0.50).clamp(212.0, 440.0);
    let preview_box = UiRectDip {
        left: view.left,
        top: y,
        right: view.right,
        bottom: y + preview_h,
    };
    let bar_top = preview_box.top + 8.0;
    let bar_h = 24.0;
    let gap = 5.0;
    let chip_w = ((preview_box.width() - 16.0 - gap * 6.0) / 7.0).max(46.0);
    for (i, mode) in ThemePreviewMode::ALL.iter().enumerate() {
        let left = preview_box.left + 8.0 + i as f32 * (chip_w + gap);
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left,
                top: bar_top,
                right: left + chip_w,
                bottom: bar_top + bar_h,
            },
            UiAction::SelectThemePreview(*mode),
        );
    }
    let stage = UiRectDip {
        left: preview_box.left + 10.0,
        top: bar_top + bar_h + 8.0,
        right: preview_box.right - 10.0,
        bottom: preview_box.bottom - 10.0,
    };
    let (cells, _) = settings_theme_preview_grid_rects(stage, preview_mode);
    for cell in cells {
        push_clipped_hitbox(out, view, cell.rect, cell.action);
    }

    y += preview_h + 10.0;
    let file_h = 42.0;
    push_clipped_hitbox(
        out,
        view,
        UiRectDip {
            left: view.left,
            top: y,
            right: view.right - 84.0,
            bottom: y + file_h,
        },
        UiAction::ChooseThemeImage,
    );
    push_clipped_hitbox(
        out,
        view,
        UiRectDip {
            left: view.right - 76.0,
            top: y,
            right: view.right,
            bottom: y + file_h,
        },
        UiAction::ClearThemeImage,
    );
    y += file_h + 8.0;
    push_two_col_row(
        out,
        view,
        y,
        34.0,
        UiAction::ToggleThemeBg,
        UiAction::ToggleThemeAccent,
    );
    y += 42.0;
    if view.width() >= 760.0 {
        push_two_col_row(
            out,
            view,
            y,
            34.0,
            UiAction::SeekThemeBlur,
            UiAction::SeekThemeDarkOverlay,
        );
        y += 42.0;
    } else {
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left: view.left,
                top: y,
                right: view.right,
                bottom: y + 32.0,
            },
            UiAction::SeekThemeBlur,
        );
        y += 38.0;
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left: view.left,
                top: y,
                right: view.right,
                bottom: y + 32.0,
            },
            UiAction::SeekThemeDarkOverlay,
        );
        y += 38.0;
    }

    if view.width() >= 680.0 {
        let crop_w = (view.width() * 0.36).clamp(184.0, 320.0);
        let crop_h = 146.0;
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left: view.left,
                top: y,
                right: view.left + crop_w,
                bottom: y + crop_h,
            },
            UiAction::DragThemeCropBox,
        );
        let ctrl_left = view.left + crop_w + 12.0;
        let mut cy = y;
        for action in [
            UiAction::SeekThemeFocusX,
            UiAction::SeekThemeFocusY,
            UiAction::SeekThemeZoom,
            UiAction::ResetThemeCrop,
        ] {
            push_clipped_hitbox(
                out,
                view,
                UiRectDip {
                    left: ctrl_left,
                    top: cy,
                    right: view.right,
                    bottom: cy + 32.0,
                },
                action,
            );
            cy += 38.0;
        }
        y += crop_h + 8.0;
    } else {
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left: view.left,
                top: y,
                right: view.right,
                bottom: y + 132.0,
            },
            UiAction::DragThemeCropBox,
        );
        y += 140.0;
        for action in [
            UiAction::SeekThemeFocusX,
            UiAction::SeekThemeFocusY,
            UiAction::SeekThemeZoom,
            UiAction::ResetThemeCrop,
        ] {
            push_clipped_hitbox(
                out,
                view,
                UiRectDip {
                    left: view.left,
                    top: y,
                    right: view.right,
                    bottom: y + 32.0,
                },
                action,
            );
            y += 38.0;
        }
    }
    (y + scroll - view.top + 4.0 - view.height()).max(0.0)
}

fn fill_settings_anti_tab(view: UiRectDip, scroll: f32, out: &mut Vec<UiHitbox>) -> f32 {
    let mut y = view.top + 22.0 - scroll;
    let row_h = 36.0;
    push_two_col_row(
        out,
        view,
        y,
        row_h,
        UiAction::ToggleAntiMonitor,
        UiAction::ToggleAntiHooks,
    );
    y += row_h + 28.0;
    push_clipped_hitbox(
        out,
        view,
        UiRectDip {
            left: view.left,
            top: y,
            right: view.right,
            bottom: y + row_h,
        },
        UiAction::ToggleAutostart,
    );
    y += row_h + 32.0;
    let src_cols = crate::anti::AntiSource::PREVIEW_SOURCES.len();
    let src_gap = 8.0;
    let src_w = ((view.width() - src_gap * (src_cols - 1) as f32) / src_cols as f32).max(80.0);
    for (i, src) in crate::anti::AntiSource::PREVIEW_SOURCES.iter().enumerate() {
        let left = view.left + i as f32 * (src_w + src_gap);
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left,
                top: y,
                right: left + src_w,
                bottom: y + 28.0,
            },
            UiAction::SelectAntiPreviewSource(*src),
        );
    }
    y += 36.0;
    let st_cols = 5usize;
    let st_gap = 6.0;
    let st_w = ((view.width() - st_gap * (st_cols - 1) as f32) / st_cols as f32).max(80.0);
    for (i, st) in crate::anti::AntiAgentState::ALL.iter().enumerate() {
        let r = i / st_cols;
        let c = i % st_cols;
        let left = view.left + c as f32 * (st_w + st_gap);
        let top = y + r as f32 * 34.0;
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left,
                top,
                right: left + st_w,
                bottom: top + 28.0,
            },
            UiAction::SelectAntiPreviewState(*st),
        );
    }
    let stage_bottom = y + 72.0 + 286.0;
    (stage_bottom + scroll - view.top + 8.0 - view.height()).max(0.0)
}

fn fill_settings_update_tab(
    view: UiRectDip,
    scroll: f32,
    has_available_update: bool,
    out: &mut Vec<UiHitbox>,
) -> f32 {
    let mut y = view.top + 114.0 - scroll;
    let row_h = 38.0;
    if has_available_update {
        push_two_col_row(
            out,
            view,
            y,
            row_h,
            UiAction::CheckUpdate,
            UiAction::InstallAvailableUpdate,
        );
    } else {
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left: view.left,
                top: y,
                right: view.right,
                bottom: y + row_h,
            },
            UiAction::CheckUpdate,
        );
    }
    y += row_h + 28.0;
    push_clipped_hitbox(
        out,
        view,
        UiRectDip {
            left: view.left,
            top: y,
            right: view.right,
            bottom: y + row_h,
        },
        UiAction::OpenReleasesPage,
    );
    y += row_h + 32.0;
    let src_cols = crate::anti::AntiSource::PREVIEW_SOURCES.len();
    let src_gap = 8.0;
    let src_w = ((view.width() - src_gap * (src_cols - 1) as f32) / src_cols as f32).max(80.0);
    for (i, src) in crate::anti::AntiSource::PREVIEW_SOURCES.iter().enumerate() {
        let left = view.left + i as f32 * (src_w + src_gap);
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left,
                top: y,
                right: left + src_w,
                bottom: y + 28.0,
            },
            UiAction::SelectAntiPreviewSource(*src),
        );
    }
    y += 36.0;
    let st_cols = 5usize;
    let st_gap = 6.0;
    let st_w = ((view.width() - st_gap * (st_cols - 1) as f32) / st_cols as f32).max(80.0);
    for (i, st) in crate::anti::AntiAgentState::ALL.iter().enumerate() {
        let r = i / st_cols;
        let c = i % st_cols;
        let left = view.left + c as f32 * (st_w + st_gap);
        let top = y + r as f32 * 34.0;
        push_clipped_hitbox(
            out,
            view,
            UiRectDip {
                left,
                top,
                right: left + st_w,
                bottom: top + 28.0,
            },
            UiAction::SelectAntiPreviewState(*st),
        );
    }
    let stage_bottom = y + 72.0 + 286.0;
    (stage_bottom + scroll - view.top + 8.0 - view.height()).max(0.0)
}

pub fn fill_detached_settings_hitboxes(
    state: &DetachedSettingsState,
    monitor_count: usize,
    audio_device_count: usize,
    notify_app_count: usize,
    out: &mut Vec<UiHitbox>,
) -> f32 {
    out.clear();
    let m = settings_window_metrics(state.width_dip, state.height_dip);
    out.extend_from_slice(&[
        UiHitbox {
            rect: m.btn_hide_island,
            action: UiAction::HideIsland,
        },
        UiHitbox {
            rect: m.btn_maximize,
            action: UiAction::ToggleSettingsMaximize,
        },
        UiHitbox {
            rect: m.btn_close,
            action: UiAction::CloseSettingsWindow,
        },
        UiHitbox {
            rect: m.btn_exit,
            action: UiAction::ExitApp,
        },
    ]);

    let mut tab_y = m.title_h + 14.0;
    for tab in SettingsTab::ALL {
        out.push(UiHitbox {
            rect: UiRectDip {
                left: 14.0,
                top: tab_y,
                right: m.sidebar_right - 6.0,
                bottom: tab_y + 36.0,
            },
            action: UiAction::SelectSettingsTab(tab),
        });
        tab_y += 42.0;
    }

    let scroll = state.scroll_dip.max(0.0);
    match state.tab {
        SettingsTab::Display => fill_settings_display_tab(m.content_view, scroll, monitor_count, out),
        SettingsTab::HudAudio => fill_settings_hud_tab(m.content_view, scroll, audio_device_count, out),
        SettingsTab::Notifications => {
            fill_settings_notif_tab(m.content_view, scroll, notify_app_count, out)
        }
        SettingsTab::Shelf => fill_settings_shelf_tab(m.content_view, scroll, out),
        SettingsTab::Theme => {
            fill_settings_theme_tab(m.content_view, scroll, state.theme_preview, out)
        }
        SettingsTab::AntiSystem => fill_settings_anti_tab(m.content_view, scroll, out),
        SettingsTab::Update => {
            fill_settings_update_tab(m.content_view, scroll, state.has_available_update, out)
        }
    }
}

pub const MAX_SHELF_VISIBLE_ROWS: usize = 5;

pub fn shelf_pill_rect_with_position(
    pill: PillRectDip,
    mode: IslandMode,
    shelf_open: bool,
    item_count: usize,
    position: ShelfPosition,
) -> Option<PillRectDip> {
    if !matches!(
        mode,
        IslandMode::Slim | IslandMode::Compact | IslandMode::Expanded
    ) {
        return None;
    }
    let gap = 10.0;
    if !shelf_open {
        let dock_w = if item_count > 0 { 96.0 } else { 88.0 };
        let dock_h = if mode == IslandMode::Slim { 24.0 } else { 28.0 };
        let top = if mode == IslandMode::Slim {
            2.0
        } else {
            pill.top + (pill.height.min(40.0) - dock_h) * 0.5
        };
        let left = match position {
            ShelfPosition::Right => {
                (pill.left + pill.width + gap).min(super::MAX_SURFACE_WIDTH_DIP - dock_w - 6.0)
            }
            ShelfPosition::Left => (pill.left - gap - dock_w).max(6.0),
        };
        return Some(PillRectDip {
            left,
            top,
            width: dock_w,
            height: dock_h,
            corner_radius: dock_h * 0.5,
        });
    }

    let panel_w = 336.0;
    let left = match position {
        ShelfPosition::Right => {
            (pill.left + pill.width + gap).min(super::MAX_SURFACE_WIDTH_DIP - panel_w - 6.0)
        }
        ShelfPosition::Left => (pill.left - gap - panel_w).max(6.0),
    };
    let top = if mode == IslandMode::Slim {
        pill.top.max(2.0)
    } else {
        pill.top.max(6.0)
    };
    let visible = item_count.min(MAX_SHELF_VISIBLE_ROWS);
    let body_h = if visible == 0 {
        74.0
    } else {
        visible as f32 * 36.0 + visible.saturating_sub(1) as f32 * 5.0
    };
    let select_bar_h = if visible > 0 { 28.0 } else { 0.0 };
    let footer_h = if visible > 0 { 38.0 } else { 0.0 };
    let panel_h = 34.0 + select_bar_h + body_h + footer_h + 10.0;
    Some(PillRectDip {
        left,
        top,
        width: panel_w,
        height: panel_h,
        corner_radius: 20.0,
    })
}

pub fn shelf_contains_dip(rect: PillRectDip, x_dip: f32, y_dip: f32, margin: f32) -> bool {
    pill_contains_dip(rect, x_dip, y_dip, margin)
}

pub fn secondary_anti_pill_rect(
    pill: PillRectDip,
    mode: IslandMode,
    shelf_pos: ShelfPosition,
) -> Option<PillRectDip> {
    if !matches!(
        mode,
        IslandMode::Slim | IslandMode::Compact | IslandMode::Expanded | IslandMode::AntiExpanded
    ) {
        return None;
    }
    let width = 232.0;
    let height = 40.0;
    let gap = 10.0;
    let left = match shelf_pos {
        ShelfPosition::Right => (pill.left - gap - width).max(6.0),
        ShelfPosition::Left => {
            (pill.left + pill.width + gap).min(super::MAX_SURFACE_WIDTH_DIP - width - 6.0)
        }
    };
    let top = if mode == IslandMode::Slim {
        2.0
    } else {
        (pill.top + (pill.height.min(40.0) - height) * 0.5).max(2.0)
    };
    Some(PillRectDip {
        left,
        top,
        width,
        height,
        corner_radius: height * 0.5,
    })
}

pub fn fill_shelf_hitboxes(
    rect: PillRectDip,
    open: bool,
    items_len: usize,
    scroll: usize,
    selected_count: usize,
    out: &mut Vec<UiHitbox>,
) {
    out.clear();
    if !open {
        out.push(UiHitbox {
            rect: UiRectDip {
                left: rect.left,
                top: rect.top,
                right: rect.left + rect.width,
                bottom: rect.top + rect.height,
            },
            action: UiAction::ToggleShelf,
        });
        return;
    }

    let pad_x = 12.0;
    let inner_left = rect.left + pad_x;
    let inner_right = rect.left + rect.width - pad_x;

    out.push(UiHitbox {
        rect: UiRectDip {
            left: inner_right - 66.0,
            top: rect.top + 8.0,
            right: inner_right,
            bottom: rect.top + 30.0,
        },
        action: UiAction::ShelfClose,
    });

    if items_len == 0 {
        return;
    }

    let select_bar_top = rect.top + 34.0;
    out.push(UiHitbox {
        rect: UiRectDip {
            left: inner_left,
            top: select_bar_top,
            right: inner_left + 136.0,
            bottom: select_bar_top + 22.0,
        },
        action: UiAction::ShelfToggleSelectAll,
    });

    let list_top = select_bar_top + 28.0;
    let row_h = 36.0;
    let gap = 5.0;
    let visible = items_len.saturating_sub(scroll).min(MAX_SHELF_VISIBLE_ROWS);
    for vis_idx in 0..visible {
        let actual_idx = scroll + vis_idx;
        let top = list_top + vis_idx as f32 * (row_h + gap);
        let bottom = top + row_h;
        out.push(UiHitbox {
            rect: UiRectDip {
                left: inner_left,
                top,
                right: inner_left + 26.0,
                bottom,
            },
            action: UiAction::ShelfToggleSelect(actual_idx),
        });
        out.push(UiHitbox {
            rect: UiRectDip {
                left: inner_left + 28.0,
                top,
                right: inner_right,
                bottom,
            },
            action: UiAction::ShelfDragItem(actual_idx),
        });
    }

    // Only emit the Delete All hitbox when at least one tickbox is checked.
    if selected_count > 0 {
        let footer_top = list_top + visible as f32 * row_h + visible.saturating_sub(1) as f32 * gap + 6.0;
        out.push(UiHitbox {
            rect: UiRectDip {
                left: inner_left,
                top: footer_top,
                right: inner_right,
                bottom: footer_top + 30.0,
            },
            action: UiAction::ShelfDeleteAll,
        });
    }
}
