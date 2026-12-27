use std::time::Instant;

use super::animator::SpringScalar;
use super::*;

#[test]
fn spring_converges_and_stays_stable_on_large_dt_spike() {
    let mut spring = SpringScalar::new(156.0);
    spring.set_target(424.0);
    // Simulating a heavy 1.0s frame hitch must never diverge.
    let _ = spring.step(1.0, 330.0, 28.5);
    assert!(spring.value.is_finite());
    assert!(spring.value > 156.0 && spring.value < 600.0);

    for _ in 0..240 {
        if !spring.step(1.0 / 120.0, 330.0, 28.5) {
            break;
        }
    }
    assert!(spring.is_settled());
    assert_eq!(spring.value, 424.0);
    assert_eq!(spring.velocity, 0.0);
}

#[test]
fn spring_preserves_velocity_when_interrupted() {
    let mut spring = SpringScalar::new(156.0);
    spring.set_target(412.0);
    for _ in 0..8 {
        spring.step(1.0 / 120.0, 330.0, 28.5);
    }
    let mid_val = spring.value;
    let mid_vel = spring.velocity;
    assert!(mid_vel > 0.0);

    spring.set_target(156.0);
    assert_eq!(spring.value, mid_val);
    assert_eq!(spring.velocity, mid_vel);
}

#[test]
fn animator_stops_after_reaching_target() {
    let mut anim = IslandAnimator::new(IslandMode::Slim);
    assert!(!anim.is_animating());

    anim.set_target_mode(IslandMode::Expanded);
    assert!(anim.is_animating());

    let mut now = Instant::now();
    let mut ticks = 0;
    while ticks < 300 {
        now += std::time::Duration::from_millis(8);
        ticks += 1;
        if !anim.step(now) {
            break;
        }
    }
    assert!(!anim.is_animating());
    let pill = anim.current_pill();
    assert!((pill.width - 424.0).abs() < 0.5);
    assert!((pill.height - 160.0).abs() < 0.5);
}

#[test]
fn settings_hitboxes_stay_inside_window_and_do_not_overlap() {
    assert_eq!(MAX_SURFACE_HEIGHT_DIP, 340.0);
    let sizes = [
        (SETTINGS_RESTORE_W_DIP, SETTINGS_RESTORE_H_DIP),
        (1920.0, 1032.0),
    ];
    let mut hitboxes = Vec::with_capacity(32);
    for (w, h) in sizes {
        assert!(settings_titlebar_drag_allowed(w, h, 180.0, 20.0));
        assert!(!settings_titlebar_drag_allowed(w, h, w - 20.0, 20.0));

        for tab in SettingsTab::ALL {
            let mut state = DetachedSettingsState {
                open: true,
                tab,
                theme_preview: ThemePreviewMode::All,
                anti_preview_source: crate::anti::AntiSource::AgyCli,
                anti_preview_state: crate::anti::AntiAgentState::Coding,
                has_available_update: false,
                width_dip: w,
                height_dip: h,
                maximized: w > 1000.0,
                scroll_dip: 0.0,
                max_scroll_dip: 0.0,
                hovered_action: None,
                pressed_action: None,
                dragging_slider: None,
            };
            let _max_scroll = fill_detached_settings_hitboxes(&state, 2, 4, 6, &mut hitboxes);
            assert!(hitboxes.iter().any(|hb| hb.action == UiAction::CloseSettingsWindow));
            assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ToggleSettingsMaximize));
            assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ExitApp));
            if tab == SettingsTab::Theme {
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ChooseThemeImage));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ClearThemeImage));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ToggleThemeBg));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ToggleThemeAccent));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::DragThemeCropBox));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::SeekThemeFocusX));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::SeekThemeFocusY));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::SeekThemeZoom));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ResetThemeCrop));
                assert!(
                    hitboxes
                        .iter()
                        .any(|hb| hb.action == UiAction::SelectThemePreview(ThemePreviewMode::Expanded))
                );
                let blur_card = hitboxes
                    .iter()
                    .find(|hb| hb.action == UiAction::SeekThemeBlur)
                    .expect("SeekThemeBlur")
                    .rect;
                let dark_card = hitboxes
                    .iter()
                    .find(|hb| hb.action == UiAction::SeekThemeDarkOverlay)
                    .expect("SeekThemeDarkOverlay")
                    .rect;
                let blur_track = super::settings_slider_track_rect(blur_card);
                assert!((blur_track.height() - 5.0).abs() < 0.01);
                assert!(blur_track.top > blur_card.top && blur_track.bottom < blur_card.bottom);
                let blur_hit = super::settings_slider_hit_bounds(blur_card);
                assert!(blur_hit.contains(blur_track.left - 8.0, blur_card.top + 2.0));
                assert!(blur_hit.contains(blur_track.right + 8.0, blur_card.bottom - 2.0));
                assert!((super::settings_slider_track_rect(dark_card).height() - 5.0).abs() < 0.01);
            }
            if tab == SettingsTab::Notifications {
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ToggleNotifications));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ScanInstalledApps));
            }
            if tab == SettingsTab::Shelf {
                for action in [
                    UiAction::ToggleShelfEnabled,
                    UiAction::ToggleShelfAutoHideEmpty,
                    UiAction::ToggleShelfPosition,
                    UiAction::ToggleShelfThemeBg,
                    UiAction::ToggleShelfDoubleClickOpen,
                    UiAction::ToggleShelfAutoCloseAfterDrag,
                    UiAction::ToggleShelfAutoClearAfterDrag,
                    UiAction::ToggleShelfClearOnExit,
                ] {
                    assert!(hitboxes.iter().any(|hb| hb.action == action));
                }
            }
            if tab == SettingsTab::AntiSystem {
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ToggleAntiMonitor));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ToggleAutostart));
                assert!(
                    hitboxes
                        .iter()
                        .any(|hb| hb.action == UiAction::SelectAntiPreviewSource(crate::anti::AntiSource::AntiIde))
                );
                assert!(
                    hitboxes
                        .iter()
                        .any(|hb| hb.action == UiAction::SelectAntiPreviewState(crate::anti::AntiAgentState::WaitingApproval))
                );
            }
            if tab == SettingsTab::Update {
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::CheckUpdate));
                assert!(!hitboxes.iter().any(|hb| hb.action == UiAction::InstallAvailableUpdate));
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::OpenReleasesPage));

                state.has_available_update = true;
                let _ = fill_detached_settings_hitboxes(&state, 2, 4, 6, &mut hitboxes);
                assert!(hitboxes.iter().any(|hb| hb.action == UiAction::InstallAvailableUpdate));
            }
            for hb in &hitboxes {
                assert!(hb.rect.left >= 0.0 && hb.rect.right <= w);
                assert!(hb.rect.top >= 0.0 && hb.rect.bottom <= h);
                assert!(hb.rect.width() >= 24.0 && hb.rect.height() >= 20.0);
            }
            for i in 0..hitboxes.len() {
                for j in (i + 1)..hitboxes.len() {
                    let a = hitboxes[i].rect;
                    let b = hitboxes[j].rect;
                    let overlap_x = a.left < b.right && a.right > b.left;
                    let overlap_y = a.top < b.bottom && a.bottom > b.top;
                    assert!(
                        !(overlap_x && overlap_y),
                        "Tab {:?} ({w}x{h}) Hitbox {i} va {j} bi chong cheo: {:?} vs {:?}",
                        tab,
                        a,
                        b
                    );
                }
            }
        }
    }
}

#[test]
fn expanded_hitboxes_stay_inside_pill_and_do_not_overlap() {
    let anim = IslandAnimator::new(IslandMode::Expanded);
    let pill = anim.current_pill();
    let mut hitboxes = Vec::with_capacity(6);
    fill_interactive_hitboxes(pill, IslandMode::Expanded, &mut hitboxes);
    assert_eq!(hitboxes.len(), 6);
    let audio_rect = hitboxes
        .iter()
        .find(|hb| hb.action == UiAction::OpenAudioDevices)
        .expect("OpenAudioDevices")
        .rect;
    let prev_rect = hitboxes
        .iter()
        .find(|hb| hb.action == UiAction::MediaPrev)
        .expect("MediaPrev")
        .rect;
    let next_rect = hitboxes
        .iter()
        .find(|hb| hb.action == UiAction::MediaNext)
        .expect("MediaNext")
        .rect;
    let settings_rect = hitboxes
        .iter()
        .find(|hb| hb.action == UiAction::OpenSettings)
        .expect("OpenSettings")
        .rect;
    assert!(audio_rect.right <= prev_rect.left);
    assert!(next_rect.right <= settings_rect.left);
    assert!((settings_rect.width() - 94.0).abs() < 0.1);
    assert!(audio_rect.width() >= 120.0);
    assert!(settings_rect.top >= pill.top + 110.0);

    for hb in &hitboxes {
        assert!(hb.rect.left >= pill.left);
        assert!(hb.rect.right <= pill.left + pill.width);
        assert!(hb.rect.top >= pill.top);
        assert!(hb.rect.bottom <= pill.top + pill.height);
        if hb.action == UiAction::SeekTimeline {
            assert!(hb.rect.height() >= 26.0);
        }
    }

    for i in 0..hitboxes.len() {
        for j in (i + 1)..hitboxes.len() {
            let a = hitboxes[i].rect;
            let b = hitboxes[j].rect;
            let overlap_x = a.left < b.right && a.right > b.left;
            let overlap_y = a.top < b.bottom && a.bottom > b.top;
            assert!(!(overlap_x && overlap_y));
        }
    }

    let tl = hitboxes
        .iter()
        .find(|hb| hb.action == UiAction::SeekTimeline)
        .expect("SeekTimeline")
        .rect;
    let grab_bounds = timeline_seek_hit_bounds(tl);
    assert!(grab_bounds.contains(tl.left - 5.0, tl.top + 10.0));
    assert_eq!(timeline_ratio_for_x(tl, tl.left - 10.0), 0.0);
    assert_eq!(timeline_ratio_for_x(tl, tl.right + 10.0), 1.0);
    assert!(should_collapse_expanded_on_blank_click(
        pill,
        (pill.left + 120.0, pill.top + 30.0),
        (pill.left + 121.0, pill.top + 31.0),
    ));
    assert!(!should_collapse_expanded_on_blank_click(
        pill,
        (pill.left + 120.0, pill.top + 30.0),
        (pill.left + 160.0, pill.top + 32.0),
    ));
    assert!(!should_collapse_expanded_on_blank_click(
        pill,
        (pill.left + 32.0, pill.top + 96.0),
        (pill.left + 32.0, pill.top + 96.0),
    ));
}

#[test]
fn timeline_progress_and_formatting_work_accurately() {
    let tl = TimelineState {
        available: true,
        start_ticks: 0,
        end_ticks: 250 * 10_000_000,
        base_position_ticks: 60 * 10_000_000,
        last_updated_filetime_ticks: 1_000_000_000,
    };
    let now = 1_000_000_000 + 24 * 10_000_000;
    assert_eq!(tl.current_position_ticks(now, true), 84 * 10_000_000);
    assert_eq!(tl.current_position_ticks(now, false), 60 * 10_000_000);
    assert_eq!(format_duration_ticks(84 * 10_000_000), "01:24");
    assert_eq!(format_duration_ticks(3665 * 10_000_000), "1:01:05");
    assert_eq!(tl.seek_ticks_for_ratio(0.5), Some(125 * 10_000_000));
}

#[test]
fn center_window_on_primary_and_negative_secondary_monitors() {
    let (sw, _sh) = compute_surface_size_px(1.0);
    let (x, y) = compute_window_origin_px(0, 1920, 0, sw);
    assert_eq!(x, (1920 - sw) / 2);
    assert_eq!(y, 0);

    let (sw150, _) = compute_surface_size_px(1.5);
    let (x2, y2) = compute_window_origin_px(-1920, 0, 32, sw150);
    assert_eq!(x2, -1920 + (1920 - sw150) / 2);
    assert_eq!(y2, 32);
}

#[test]
fn effective_mode_respects_fullscreen_visibility_and_auto_hide() {
    let cfg = AppConfig::default();
    assert_eq!(
        effective_mode(IslandMode::Slim, &cfg, false, false, false),
        IslandMode::Slim
    );
    assert_eq!(
        effective_mode(IslandMode::Expanded, &cfg, true, true, true),
        IslandMode::Hidden
    );

    let mut auto_idle = cfg;
    auto_idle.auto_hide_when_idle = true;
    assert_eq!(
        effective_mode(IslandMode::Slim, &auto_idle, false, false, false),
        IslandMode::Hidden
    );
    // When a HUD triggers while auto-hide-when-idle is enabled, the pill still expands to Compact.
    assert_eq!(
        effective_mode(IslandMode::Slim, &auto_idle, false, false, true),
        IslandMode::Compact
    );
    // Must not override when already in Expanded or AudioDevices.
    assert_eq!(
        effective_mode(IslandMode::Expanded, &auto_idle, false, true, true),
        IslandMode::Expanded
    );
    assert_eq!(
        effective_mode(IslandMode::AudioDevices, &auto_idle, false, false, true),
        IslandMode::AudioDevices
    );
    assert_eq!(
        effective_mode(IslandMode::Notice, &auto_idle, false, false, true),
        IslandMode::Notice
    );
    assert_eq!(
        effective_mode(IslandMode::AppNotification, &auto_idle, false, false, false),
        IslandMode::AppNotification
    );
    assert_eq!(
        effective_mode(IslandMode::AppNotification, &auto_idle, true, false, false),
        IslandMode::Hidden
    );
}

#[test]
fn app_notification_and_multi_session_expanded_hitboxes_are_valid() {
    let notif_pill = IslandAnimator::new(IslandMode::AppNotification).current_pill();
    let mut n_boxes = Vec::new();
    fill_app_notification_hitboxes(notif_pill, true, &mut n_boxes);
    assert_eq!(n_boxes.len(), 3);
    assert!(n_boxes.iter().any(|hb| hb.action == UiAction::AppNotifNext));
    assert!(n_boxes.iter().any(|hb| hb.action == UiAction::AppNotifDismiss));
    assert!(n_boxes.iter().any(|hb| hb.action == UiAction::AppNotifOpen));
    for (i, a) in n_boxes.iter().enumerate() {
        assert!(a.rect.left >= notif_pill.left && a.rect.right <= notif_pill.left + notif_pill.width);
        assert!(a.rect.top >= notif_pill.top && a.rect.bottom <= notif_pill.top + notif_pill.height);
        for b in n_boxes.iter().skip(i + 1) {
            let overlap_x = a.rect.left < b.rect.right && a.rect.right > b.rect.left;
            let overlap_y = a.rect.top < b.rect.bottom && a.rect.bottom > b.rect.top;
            assert!(!(overlap_x && overlap_y));
        }
    }

    let mut exp_anim = IslandAnimator::new(IslandMode::Slim);
    exp_anim.set_target_mode_with_counts(IslandMode::Expanded, 0, 3);
    assert!((exp_anim.height.target - 194.0).abs() < 0.1);
    let exp_pill = PillRectDip {
        left: 308.0,
        top: TOP_MARGIN_DIP,
        width: 424.0,
        height: 194.0,
        corner_radius: 28.0,
    };
    let mut m_boxes = Vec::new();
    fill_expanded_media_hitboxes(exp_pill, 3, &mut m_boxes);
    assert_eq!(m_boxes.len(), 9);
    assert!(m_boxes.iter().any(|hb| hb.action == UiAction::SelectMediaSession(0)));
    assert!(m_boxes.iter().any(|hb| hb.action == UiAction::SelectMediaSession(2)));
    for (i, a) in m_boxes.iter().enumerate() {
        assert!(a.rect.left >= exp_pill.left && a.rect.right <= exp_pill.left + exp_pill.width);
        assert!(a.rect.top >= exp_pill.top && a.rect.bottom <= exp_pill.top + exp_pill.height);
        for b in m_boxes.iter().skip(i + 1) {
            let overlap_x = a.rect.left < b.rect.right && a.rect.right > b.rect.left;
            let overlap_y = a.rect.top < b.rect.bottom && a.rect.bottom > b.rect.top;
            assert!(!(overlap_x && overlap_y));
        }
    }
}

#[test]
fn notice_hitboxes_stay_inside_pill_and_do_not_overlap() {
    let pill = IslandAnimator::new(IslandMode::Notice).current_pill();
    let mut hitboxes = Vec::with_capacity(2);
    fill_notice_hitboxes(pill, false, &mut hitboxes);
    assert_eq!(hitboxes.len(), 1);
    assert_eq!(hitboxes[0].action, UiAction::NoticePrimary);

    fill_notice_hitboxes(pill, true, &mut hitboxes);
    assert_eq!(hitboxes.len(), 2);
    assert_eq!(hitboxes[0].action, UiAction::NoticeSecondary);
    assert_eq!(hitboxes[1].action, UiAction::NoticePrimary);
    for hb in &hitboxes {
        assert!(hb.rect.left >= pill.left);
        assert!(hb.rect.right <= pill.left + pill.width);
        assert!(hb.rect.top >= pill.top + 86.0);
        assert!(hb.rect.bottom <= pill.top + pill.height);
    }
    assert!(hitboxes[0].rect.right < hitboxes[1].rect.left);
}

#[test]
fn audio_devices_hitboxes_stay_inside_pill_and_do_not_overlap() {
    let anim = IslandAnimator::new(IslandMode::AudioDevices);
    let pill = anim.current_pill();
    let mut hitboxes = Vec::with_capacity(6);
    fill_audio_devices_hitboxes(pill, 7, &mut hitboxes);
    assert_eq!(hitboxes.len(), 1 + MAX_AUDIO_DEVICES_VISIBLE);
    assert_eq!(hitboxes[0].action, UiAction::BackToMedia);

    for hb in &hitboxes {
        assert!(hb.rect.left >= pill.left);
        assert!(hb.rect.right <= pill.left + pill.width);
        assert!(hb.rect.top >= pill.top);
        assert!(hb.rect.bottom <= pill.top + pill.height);
    }
    for i in 0..hitboxes.len() {
        for j in (i + 1)..hitboxes.len() {
            let a = hitboxes[i].rect;
            let b = hitboxes[j].rect;
            let overlap_x = a.left < b.right && a.right > b.left;
            let overlap_y = a.top < b.bottom && a.bottom > b.top;
            assert!(!(overlap_x && overlap_y));
        }
    }
}

#[test]
fn audio_devices_height_scales_with_device_count() {
    assert_eq!(audio_devices_height_for_count(0), 107.0);
    assert_eq!(audio_devices_height_for_count(1), 107.0);
    assert_eq!(audio_devices_height_for_count(3), 193.0);
    assert_eq!(audio_devices_height_for_count(5), 279.0);
    assert_eq!(audio_devices_height_for_count(7), 293.0);
}

#[test]
fn volume_hud_hitboxes_stay_inside_compact_pill_and_do_not_overlap() {
    let pill = IslandAnimator::new(IslandMode::Compact).current_pill();
    let mut hitboxes = Vec::with_capacity(2);
    fill_volume_hud_hitboxes(pill, &mut hitboxes);
    assert_eq!(hitboxes.len(), 2);
    let mute = hitboxes[0].rect;
    let slider = hitboxes[1].rect;
    assert!(mute.left >= pill.left && mute.right <= pill.left + pill.width);
    assert!(slider.left >= mute.right && slider.right <= pill.left + pill.width);
    let grab = volume_seek_hit_bounds(slider);
    assert!(grab.contains(slider.left - 4.0, slider.top + 8.0));
    assert!(pill_contains_dip(
        pill,
        pill.left + pill.width * 0.5,
        pill.top + 12.0,
        1.0
    ));
}

#[test]
fn slim_notch_and_compact_preserve_top_edge_hit_area() {
    let slim_pill = IslandAnimator::new(IslandMode::Slim).current_pill();
    assert_eq!(slim_pill.top, 0.0);
    assert_eq!(slim_pill.width, 152.0);
    assert_eq!(slim_pill.height, 16.0);
    let (slim_rgn, _) = compute_pill_region_px(slim_pill, 1.0);
    assert_eq!(slim_rgn.top, 0);

    let compact_pill = IslandAnimator::new(IslandMode::Compact).current_pill();
    assert_eq!(compact_pill.top, 2.0);
    let (compact_rgn, _) = compute_pill_region_px(compact_pill, 1.0);
    assert_eq!(compact_rgn.top, 0);
}

#[test]
fn file_shelf_stays_right_of_island_and_gates_delete_all_on_selection() {
    let expanded = IslandAnimator::new(IslandMode::Expanded).current_pill();
    let dock = shelf_pill_rect_with_position(
        expanded,
        IslandMode::Expanded,
        false,
        0,
        ShelfPosition::Right,
    )
    .expect("Shelf dock must exist beside Expanded island");
    assert!(dock.left >= expanded.left + expanded.width + 8.0);
    assert!(dock.left + dock.width <= MAX_SURFACE_WIDTH_DIP);

    let panel = shelf_pill_rect_with_position(
        expanded,
        IslandMode::Expanded,
        true,
        3,
        ShelfPosition::Right,
    )
    .expect("Shelf panel must fit inside FHD surface beside Expanded island");
    assert!(panel.left >= expanded.left + expanded.width + 8.0);
    assert!(panel.left + panel.width <= MAX_SURFACE_WIDTH_DIP);
    assert!(panel.top + panel.height <= MAX_SURFACE_HEIGHT_DIP);

    // With Shelf on the left, Shelf stays left of Island and secondary Anti shifts right without overlapping.
    let left_panel = shelf_pill_rect_with_position(
        expanded,
        IslandMode::Expanded,
        true,
        3,
        ShelfPosition::Left,
    )
    .expect("Left Shelf panel must fit inside FHD surface");
    assert!(left_panel.left >= 6.0);
    assert!(left_panel.left + left_panel.width <= expanded.left - 8.0);
    let opp_anti = secondary_anti_pill_rect(expanded, IslandMode::Expanded, ShelfPosition::Left)
        .expect("Secondary anti pill must move to opposite side");
    assert!(opp_anti.left >= expanded.left + expanded.width + 8.0);
    assert!(opp_anti.left + opp_anti.width <= MAX_SURFACE_WIDTH_DIP);

    let mut hitboxes = Vec::new();
    fill_shelf_hitboxes(panel, true, 3, 0, 0, &mut hitboxes);
    assert!(
        !hitboxes.iter().any(|hb| hb.action == UiAction::ShelfDeleteAll),
        "Delete All hitbox must be hidden when 0 tickboxes are selected"
    );
    assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ShelfToggleSelect(0)));
    assert!(hitboxes.iter().any(|hb| hb.action == UiAction::ShelfDragItem(0)));

    fill_shelf_hitboxes(panel, true, 3, 0, 2, &mut hitboxes);
    assert!(
        hitboxes.iter().any(|hb| hb.action == UiAction::ShelfDeleteAll),
        "Delete All hitbox must appear once >= 1 tickboxes are selected"
    );

    // No pair of hitboxes inside the Shelf panel may overlap.
    for (i, a) in hitboxes.iter().enumerate() {
        assert!(a.rect.left >= panel.left && a.rect.right <= panel.left + panel.width);
        assert!(a.rect.top >= panel.top && a.rect.bottom <= panel.top + panel.height);
        for b in hitboxes.iter().skip(i + 1) {
            let overlap_x = a.rect.left < b.rect.right && a.rect.right > b.rect.left;
            let overlap_y = a.rect.top < b.rect.bottom && a.rect.bottom > b.rect.top;
            assert!(!(overlap_x && overlap_y));
        }
    }
}

#[test]
fn compact_media_and_anti_expanded_hitboxes_are_valid() {
    let compact = IslandAnimator::new(IslandMode::Compact).current_pill();
    let mut c_boxes = Vec::new();
    fill_compact_media_hitboxes(compact, &mut c_boxes);
    assert_eq!(c_boxes.len(), 1);
    assert_eq!(c_boxes[0].action, UiAction::OpenAudioDevices);
    assert!(
        c_boxes[0].rect.left >= compact.left && c_boxes[0].rect.right <= compact.left + compact.width
    );

    let anti = IslandAnimator::new(IslandMode::AntiExpanded).current_pill();
    let mut a_boxes = Vec::new();
    fill_interactive_hitboxes(anti, IslandMode::AntiExpanded, &mut a_boxes);
    assert_eq!(a_boxes.len(), 3);
    for (i, a) in a_boxes.iter().enumerate() {
        assert!(a.rect.left >= anti.left && a.rect.right <= anti.left + anti.width);
        assert!(a.rect.top >= anti.top && a.rect.bottom <= anti.top + anti.height);
        for b in a_boxes.iter().skip(i + 1) {
            let overlap_x = a.rect.left < b.rect.right && a.rect.right > b.rect.left;
            let overlap_y = a.rect.top < b.rect.bottom && a.rect.bottom > b.rect.top;
            assert!(!(overlap_x && overlap_y));
        }
    }
}
