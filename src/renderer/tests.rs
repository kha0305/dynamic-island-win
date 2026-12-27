use super::*;
use crate::state::IslandAnimator;
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_CPU_READ, D2D1_BITMAP_OPTIONS_TARGET,
    D2D1_MAP_OPTIONS_READ,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP,
    WS_EX_TOOLWINDOW, WS_POPUP,
};

#[test]
fn low_power_adapter_prefers_integrated_gpu() {
    let factory6: IDXGIFactory6 =
        unsafe { CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)) }
            .expect("CreateDXGIFactory2 must succeed");
    let (_dev, name) =
        create_low_power_d3d11_device(&factory6).expect("Low-power D3D11 device must succeed");
    println!("Selected DXGI minimum-power adapter: {name}");
    assert!(!name.is_empty());
    assert!(
        !name.to_ascii_uppercase().contains("NVIDIA"),
        "Adapter duoc chon khong duoc la GPU roi NVIDIA: {name}"
    );
}

#[test]
fn winrt_glass_backdrop_initializes_and_renders() {
    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    let _com = ComGuard(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok());
    let hinstance = unsafe { GetModuleHandleW(None) }.expect("GetModuleHandleW");
    let class_name = to_wide_null("STATIC");
    let title = to_wide_null("GlassTestWindow");
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP | WS_EX_NOACTIVATE,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            444,
            200,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
    }
    .expect("CreateWindowExW");

    let mut renderer = IslandRenderer::new(hwnd, 1.0).expect("IslandRenderer::new");
    println!(
        "WinRT Glass backdrop active: {} | Blur effect active: {} | GPU: {}",
        renderer.has_glass_backdrop(),
        renderer.has_blur_effect(),
        renderer.adapter_name()
    );
    assert!(
        renderer.has_glass_backdrop(),
        "HostBackdropBrush phai hoat dong tren Windows 11"
    );
    assert!(
        renderer.has_blur_effect(),
        "GaussianBlur CompositionEffectBrush phai hoat dong tren Windows 11"
    );

    let media = MediaDisplayState::default();
    let sample_devices = vec![
        AudioOutputDevice {
            id: String::from("dev-1"),
            name: String::from("Speakers (Realtek Audio)"),
            kind: AudioOutputKind::Speaker,
            is_default: true,
        },
        AudioOutputDevice {
            id: String::from("dev-2"),
            name: String::from("Headphones (USB DAC)"),
            kind: AudioOutputKind::Headphones,
            is_default: false,
        },
        AudioOutputDevice {
            id: String::from("dev-3"),
            name: String::from("Diamond Stereo"),
            kind: AudioOutputKind::Bluetooth,
            is_default: false,
        },
    ];
    let vol_snap = VolumeSnapshot {
        level: 0.64,
        muted: false,
        available: true,
    };
    let default_cfg = AppConfig::default();
    for mode in [
        IslandMode::Slim,
        IslandMode::Compact,
        IslandMode::Expanded,
        IslandMode::AntiExpanded,
        IslandMode::AppNotification,
        IslandMode::AudioDevices,
        IslandMode::Notice,
        IslandMode::Hidden,
    ] {
        let pill = IslandAnimator::new(mode).current_pill();
        let sample_notice = if mode == IslandMode::Notice {
            Some(IslandNoticeView {
                kind: NoticeKind::UpToDate,
                title: "Đã là bản mới nhất",
                message: "Bạn đang sử dụng phiên bản mới nhất (v0.1.3).",
                primary_label: "Đã hiểu",
                secondary_label: None,
            })
        } else {
            None
        };
        let sample_notif = (mode == IslandMode::AppNotification).then(|| {
            crate::state::AppNotificationItem {
                db_id: 1,
                aumid: String::from("ZaloDesktop"),
                app_name: String::from("Zalo"),
                title: String::from("Tin nhắn mới"),
                body: String::from("Đã kiểm tra thử nghiệm thẻ thông báo."),
                accent_rgb: [0, 145, 255],
                arrival_ticks: 0,
            }
        });
        let input = RenderFrameInput {
            pill,
            mode,
            pill_opacity: if mode == IslandMode::Hidden { 0.0 } else { 1.0 },
            content_alpha: if mode == IslandMode::Hidden { 0.0 } else { 1.0 },
            config: &default_cfg,
            media: &media,
            active_hud: None,
            volume_scrub_ratio: None,
            hovered_action: None,
            timeline_scrub_ratio: None,
            visualizer_phase: 0.4,
            audio_devices: &sample_devices,
            audio_device_scroll: 0,
            volume_snapshot: vol_snap,
            current_audio_device_name: Some("Speakers (Realtek Audio)"),
            current_audio_device_kind: AudioOutputKind::Speaker,
            hud_device_name: None,
            notice: sample_notice,
            anti: None,
            anti_secondary: None,
            anti_spinner_phase: 0.0,
            app_notification: sample_notif.as_ref(),
            app_notif_index: 0,
            app_notif_total: 2,
            shelf: ShelfRenderInput::default(),
        };
        renderer.render(&input).expect("renderer.render");
    }
    for (kind, sec) in [
        (NoticeKind::Checking, None),
        (NoticeKind::UpdateAvailable, Some("Để sau")),
        (NoticeKind::Downloading, None),
        (NoticeKind::Error, Some("Thử lại")),
    ] {
        let notice_input = RenderFrameInput {
            pill: IslandAnimator::new(IslandMode::Notice).current_pill(),
            mode: IslandMode::Notice,
            pill_opacity: 1.0,
            content_alpha: 1.0,
            config: &default_cfg,
            media: &media,
            active_hud: None,
            volume_scrub_ratio: None,
            hovered_action: Some(UiAction::NoticePrimary),
            timeline_scrub_ratio: None,
            visualizer_phase: 0.0,
            audio_devices: &[],
            audio_device_scroll: 0,
            volume_snapshot: vol_snap,
            current_audio_device_name: None,
            current_audio_device_kind: AudioOutputKind::Speaker,
            hud_device_name: None,
            notice: Some(IslandNoticeView {
                kind,
                title: "Kiểm tra thông báo",
                message: "Nội dung thông báo mẫu nhiều dòng hiển thị đẹp trên thẻ kính khói.",
                primary_label: "Cập nhật ngay",
                secondary_label: sec,
            }),
            anti: None,
            anti_secondary: None,
            anti_spinner_phase: 0.0,
            app_notification: None,
            app_notif_index: 0,
            app_notif_total: 0,
            shelf: ShelfRenderInput::default(),
        };
        renderer
            .render(&notice_input)
            .expect("render IslandNoticeView");
    }
    let sample_art = DecodedArtwork {
        width: 32,
        height: 20,
        bgra: [30, 50, 210, 255].repeat(32 * 20),
    };
    renderer.update_artwork(ArtworkUpdate::Set(sample_art), default_cfg.theme_accent_enabled);
    assert!(renderer.artwork_aura_bitmap.is_some());
    let mut active_media = media.clone();
    active_media.has_session = true;
    active_media.is_playing = true;
    active_media.sessions = vec![
        crate::state::MediaSessionSummary {
            id: 1,
            aumid: String::from("Spotify"),
            source_app: String::from("Spotify"),
            title: String::from("Bài 1"),
            is_playing: true,
            is_active: true,
        },
        crate::state::MediaSessionSummary {
            id: 2,
            aumid: String::from("Chrome"),
            source_app: String::from("Google Chrome"),
            title: String::from("Video 2"),
            is_playing: false,
            is_active: false,
        },
    ];
    active_media.timeline = crate::state::TimelineState {
        available: true,
        start_ticks: 0,
        end_ticks: 100_000_000,
        base_position_ticks: 45_000_000,
        last_updated_filetime_ticks: 0,
    };
    let slim_active_input = RenderFrameInput {
        pill: IslandAnimator::new(IslandMode::Slim).current_pill(),
        mode: IslandMode::Slim,
        pill_opacity: 1.0,
        content_alpha: 1.0,
        config: &default_cfg,
        media: &active_media,
        active_hud: None,
        volume_scrub_ratio: None,
        hovered_action: None,
        timeline_scrub_ratio: None,
        visualizer_phase: 0.4,
        audio_devices: &sample_devices,
        audio_device_scroll: 0,
        volume_snapshot: vol_snap,
        current_audio_device_name: Some("Speakers (Realtek Audio)"),
        current_audio_device_kind: AudioOutputKind::Bluetooth,
        hud_device_name: None,
        notice: None,
        anti: None,
        anti_secondary: None,
        anti_spinner_phase: 0.0,
        app_notification: None,
        app_notif_index: 0,
        app_notif_total: 0,
        shelf: ShelfRenderInput::default(),
    };
    renderer
        .render(&slim_active_input)
        .expect("render active Slim Notch");
    let compact_active_input = RenderFrameInput {
        pill: IslandAnimator::new(IslandMode::Compact).current_pill(),
        mode: IslandMode::Compact,
        pill_opacity: 1.0,
        content_alpha: 1.0,
        config: &default_cfg,
        media: &active_media,
        active_hud: None,
        volume_scrub_ratio: None,
        hovered_action: None,
        timeline_scrub_ratio: None,
        visualizer_phase: 0.4,
        audio_devices: &sample_devices,
        audio_device_scroll: 0,
        volume_snapshot: vol_snap,
        current_audio_device_name: Some("Speakers (Realtek Audio)"),
        current_audio_device_kind: AudioOutputKind::Bluetooth,
        hud_device_name: None,
        notice: None,
        anti: None,
        anti_secondary: None,
        anti_spinner_phase: 0.0,
        app_notification: None,
        app_notif_index: 0,
        app_notif_total: 0,
        shelf: ShelfRenderInput::default(),
    };
    renderer
        .render(&compact_active_input)
        .expect("render active Compact pill");
    let mut paused_media = active_media.clone();
    paused_media.is_playing = false;
    let compact_paused_input = RenderFrameInput {
        media: &paused_media,
        ..compact_active_input
    };
    renderer
        .render(&compact_paused_input)
        .expect("render paused Compact pill");
    let mut exp_multi_anim = IslandAnimator::new(IslandMode::Slim);
    exp_multi_anim.set_target_mode_with_counts(IslandMode::Expanded, 0, active_media.sessions.len());
    let mut t_exp = std::time::Instant::now();
    for _ in 0..300 {
        t_exp += std::time::Duration::from_millis(8);
        if !exp_multi_anim.step(t_exp) {
            break;
        }
    }
    let custom_theme = crate::theme_image::CustomThemeAssets {
        file_name: String::from("theme-bg.png"),
        base_bg: DecodedArtwork {
            width: 8,
            height: 8,
            bgra: [210, 120, 40, 255].repeat(64),
        },
        preview: DecodedArtwork {
            width: 8,
            height: 8,
            bgra: [210, 120, 40, 255].repeat(64),
        },
    };
    renderer.set_custom_theme(Some(&custom_theme), 14, true);
    renderer.update_theme_blur(20);
    renderer.sync_theme_accent(false);
    renderer.sync_theme_accent(true);
    let expanded_input = RenderFrameInput {
        pill: exp_multi_anim.current_pill(),
        mode: IslandMode::Expanded,
        pill_opacity: 1.0,
        content_alpha: 1.0,
        config: &default_cfg,
        media: &active_media,
        active_hud: None,
        volume_scrub_ratio: None,
        hovered_action: None,
        timeline_scrub_ratio: None,
        visualizer_phase: 0.4,
        audio_devices: &sample_devices,
        audio_device_scroll: 0,
        volume_snapshot: vol_snap,
        current_audio_device_name: Some("Speakers (Realtek Audio)"),
        current_audio_device_kind: AudioOutputKind::Bluetooth,
        hud_device_name: None,
        notice: None,
        anti: None,
        anti_secondary: None,
        anti_spinner_phase: 0.0,
        app_notification: None,
        app_notif_index: 0,
        app_notif_total: 0,
        shelf: ShelfRenderInput::default(),
    };
    renderer
        .render(&expanded_input)
        .expect("render multi-session Expanded with custom theme");
    renderer.set_custom_theme(None, 14, true);
    let mut dev_anim = IslandAnimator::new(IslandMode::Slim);
    dev_anim.set_target_mode_with_counts(IslandMode::AudioDevices, sample_devices.len(), 0);
    let mut t = std::time::Instant::now();
    for _ in 0..300 {
        t += std::time::Duration::from_millis(8);
        if !dev_anim.step(t) {
            break;
        }
    }
    let audio_dev_input = RenderFrameInput {
        pill: dev_anim.current_pill(),
        mode: IslandMode::AudioDevices,
        pill_opacity: 1.0,
        content_alpha: 1.0,
        config: &default_cfg,
        media: &active_media,
        active_hud: None,
        volume_scrub_ratio: None,
        hovered_action: None,
        timeline_scrub_ratio: None,
        visualizer_phase: 0.0,
        audio_devices: &sample_devices,
        audio_device_scroll: 0,
        volume_snapshot: vol_snap,
        current_audio_device_name: Some("Speakers (Realtek Audio)"),
        current_audio_device_kind: AudioOutputKind::Bluetooth,
        hud_device_name: None,
        notice: None,
        anti: None,
        anti_secondary: None,
        anti_spinner_phase: 0.0,
        app_notification: None,
        app_notif_index: 0,
        app_notif_total: 0,
        shelf: ShelfRenderInput::default(),
    };
    renderer
        .render(&audio_dev_input)
        .expect("render compact dynamic AudioDevices");
    for hud in [
        HudContent::Volume {
            level: 0.64,
            muted: false,
            show_device_name: false,
        },
        HudContent::Volume {
            level: 0.64,
            muted: false,
            show_device_name: true,
        },
        HudContent::Volume {
            level: 0.64,
            muted: true,
            show_device_name: false,
        },
        HudContent::Power {
            on_ac: true,
            percent: Some(84),
            low_battery: false,
        },
        HudContent::Power {
            on_ac: false,
            percent: Some(12),
            low_battery: true,
        },
        HudContent::Device {
            category: DeviceHudCategory::Bluetooth,
            connected: true,
            battery_percent: Some(85),
        },
        HudContent::Device {
            category: DeviceHudCategory::Usb,
            connected: false,
            battery_percent: None,
        },
    ] {
        let hud_input = RenderFrameInput {
            pill: IslandAnimator::new(IslandMode::Compact).current_pill(),
            mode: IslandMode::Compact,
            pill_opacity: 1.0,
            content_alpha: 1.0,
            config: &default_cfg,
            media: &active_media,
            active_hud: Some(hud),
            volume_scrub_ratio: None,
            hovered_action: Some(UiAction::SeekVolume),
            timeline_scrub_ratio: None,
            visualizer_phase: 0.0,
            audio_devices: &sample_devices,
            audio_device_scroll: 0,
            volume_snapshot: vol_snap,
            current_audio_device_name: Some("Headphones (USB DAC)"),
            current_audio_device_kind: AudioOutputKind::Headphones,
            hud_device_name: Some("Diamond Stereo"),
            notice: None,
            anti: None,
            anti_secondary: None,
            anti_spinner_phase: 0.0,
            app_notification: None,
            app_notif_index: 0,
            app_notif_total: 0,
            shelf: ShelfRenderInput::default(),
        };
        renderer.render(&hud_input).expect("render HUD Compact");
    }
    renderer.update_artwork(ArtworkUpdate::Clear, default_cfg.theme_accent_enabled);
    assert!(renderer.artwork_aura_bitmap.is_none());

    renderer.hide_backdrop();
    drop(renderer);
    unsafe {
        let _ = DestroyWindow(hwnd);
    }
}

#[test]
fn artwork_aura_and_accent_match_video_colors() {
    // Warm red left half, blue right half -> color grid and accent must preserve spatial color correlation.
    let w = 16_usize;
    let h = 10_usize;
    let mut bgra = Vec::with_capacity(w * h * 4);
    for _y in 0..h {
        for x in 0..w {
            if x < w / 2 {
                bgra.extend_from_slice(&[28, 45, 220, 255]); // Warm red (BGR)
            } else {
                bgra.extend_from_slice(&[215, 130, 30, 255]); // Blue (BGR)
            }
        }
    }
    let art = DecodedArtwork {
        width: w as u32,
        height: h as u32,
        bgra,
    };
    let (aura, aw, ah) = build_ambient_aura_bgra(&art);
    assert_eq!((aw, ah), (16, 10));
    // Left column favors red (R > B), right column favors blue (B > R).
    let left_idx = (5 * 16 + 1) * 4;
    let right_idx = (5 * 16 + 14) * 4;
    assert!(aura[left_idx + 2] > aura[left_idx]);
    assert!(aura[right_idx] > aura[right_idx + 2]);

    let accent = boost_accent_for_readability(extract_vibrant_accent_rgb(&art.bgra));
    assert!(accent.iter().copied().fold(0.0_f32, f32::max) >= 0.70);

    let white_art = DecodedArtwork {
        width: 8,
        height: 8,
        bgra: [255, 255, 255, 255].repeat(64),
    };
    let (white_aura, _, _) = build_ambient_aura_bgra(&white_art);
    assert!(
        white_aura[2] <= 168 && white_aura[1] <= 168 && white_aura[0] <= 168,
        "Aura từ ảnh trắng phải được hãm sáng để không tẩy nhạt chữ: {:?}",
        &white_aura[0..4]
    );
}

#[test]
fn smoked_glass_preserves_translucency_and_contrast_over_white() {
    fn srgb_to_rel_lum(r: f32, g: f32, b: f32) -> f32 {
        let lin = |c: f32| {
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
    }

    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    let _com = ComGuard(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok());
    let hinstance = unsafe { GetModuleHandleW(None) }.expect("GetModuleHandleW");
    let class_name = to_wide_null("STATIC");
    let title = to_wide_null("ContrastTestWindow");
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP | WS_EX_NOACTIVATE,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            444,
            260,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
    }
    .expect("CreateWindowExW");

    let mut renderer = IslandRenderer::new(hwnd, 1.0).expect("IslandRenderer::new");
    let win_w = crate::state::SETTINGS_RESTORE_W_DIP;
    let win_h = crate::state::SETTINGS_RESTORE_H_DIP;
    let bmp_size = D2D_SIZE_U {
        width: win_w as u32,
        height: win_h as u32,
    };
    let target_props = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET,
        ..Default::default()
    };
    let gpu_bmp = unsafe {
        renderer
            .d2d_context
            .CreateBitmap(bmp_size, None, 0, &target_props)
    }
    .expect("Create offscreen target bitmap");
    let target_img: ID2D1Image = gpu_bmp.cast().expect("ID2D1Image");
    let media = MediaDisplayState::default();
    let default_cfg = AppConfig::default();
    let mut det_state = crate::state::DetachedSettingsState {
        open: true,
        tab: crate::state::SettingsTab::Theme,
        theme_preview: crate::state::ThemePreviewMode::All,
        width_dip: win_w,
        height_dip: win_h,
        maximized: false,
        ..Default::default()
    };
    let render_tab = |r: &mut IslandRenderer, st: &crate::state::DetachedSettingsState| {
        let s_input = SettingsRenderInput {
            state: st,
            dpi_scale: 1.0,
            config: &default_cfg,
            monitors: &[],
            audio_devices: &[],
            known_apps: &[],
            scanning_apps: false,
            available_update_tag: None,
            update_in_progress: false,
            update_status_text: None,
            anti_hooks_installed: false,
            media: &media,
            anti: None,
            volume_snapshot: VolumeSnapshot::default(),
            current_audio_device_kind: AudioOutputKind::Speaker,
        };
        let clear = D2D1_COLOR_F {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };
        unsafe {
            let off_ctx = r.d2d_context.clone();
            let canvas = DrawCanvas {
                ctx: &off_ctx,
                scale: 1.0,
                offset_x_px: 0.0,
                offset_y_px: 0.0,
            };
            off_ctx.SetTarget(&target_img);
            off_ctx.BeginDraw();
            off_ctx.SetDpi(96.0, 96.0);
            off_ctx.SetTransform(&canvas.base_transform());
            off_ctx.Clear(Some(&clear));
            r.draw_detached_settings(canvas, &s_input, true);
            off_ctx.EndDraw(None, None).expect("EndDraw");
        }
    };
    render_tab(&mut renderer, &det_state);
    det_state.tab = crate::state::SettingsTab::Update;
    render_tab(&mut renderer, &det_state);

    let cpu_props = D2D1_BITMAP_PROPERTIES1 {
        pixelFormat: D2D1_PIXEL_FORMAT {
            format: DXGI_FORMAT_B8G8R8A8_UNORM,
            alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
        },
        dpiX: 96.0,
        dpiY: 96.0,
        bitmapOptions: D2D1_BITMAP_OPTIONS_CPU_READ | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
        ..Default::default()
    };
    let cpu_bmp = unsafe {
        renderer
            .d2d_context
            .CreateBitmap(bmp_size, None, 0, &cpu_props)
    }
    .expect("Create CPU_READ bitmap");
    let src_bmp: ID2D1Bitmap = gpu_bmp.cast().expect("ID2D1Bitmap");
    unsafe {
        cpu_bmp
            .CopyFromBitmap(None, &src_bmp, None)
            .expect("CopyFromBitmap");
    }
    let mapped = unsafe { cpu_bmp.Map(D2D1_MAP_OPTIONS_READ) }.expect("Map");
    let pitch = mapped.pitch as usize;
    let total_bytes = pitch * bmp_size.height as usize;
    let buf = unsafe { std::slice::from_raw_parts(mapped.bits, total_bytes) };

    let sample_over_white = |x_f: f32, y_f: f32| -> (f32, f32, f32, f32) {
        let x = (x_f.round() as usize).min(bmp_size.width as usize - 1);
        let y = (y_f.round() as usize).min(bmp_size.height as usize - 1);
        let off = y * pitch + x * 4;
        let b_p = buf[off] as f32 / 255.0;
        let g_p = buf[off + 1] as f32 / 255.0;
        let r_p = buf[off + 2] as f32 / 255.0;
        let a = buf[off + 3] as f32 / 255.0;
        // Premultiplied alpha composite over pure white (1.0, 1.0, 1.0)
        (r_p + (1.0 - a), g_p + (1.0 - a), b_p + (1.0 - a), a)
    };

    let m = crate::state::settings_window_metrics(win_w, win_h);
    let glass = sample_over_white(win_w - 26.0, win_h - 32.0);
    let card = sample_over_white(m.btn_hide_island.left + 8.0, m.btn_hide_island.top + 4.0);
    let exit = sample_over_white(m.btn_exit.left + 16.0, m.btn_exit.top + 16.0);
    let mut check_hbs = Vec::new();
    crate::state::fill_detached_settings_hitboxes(&det_state, 1, 0, 0, &mut check_hbs);
    let check_rect = check_hbs
        .iter()
        .find(|hb| hb.action == UiAction::CheckUpdate)
        .expect("CheckUpdate hitbox")
        .rect;
    let ver_w = 0.0_f32;
    let live_dot_cx = IslandRenderer::check_update_live_dot_cx(check_rect.right, ver_w);
    let live_dot_cy = check_rect.top + check_rect.height() * 0.5;
    let live_dot = sample_over_white(live_dot_cx, live_dot_cy);

    unsafe {
        let _ = cpu_bmp.Unmap();
    }
    renderer.hide_backdrop();
    drop(renderer);
    unsafe {
        let _ = DestroyWindow(hwnd);
    }

    let glass_contrast = (1.0 + 0.05) / (srgb_to_rel_lum(glass.0, glass.1, glass.2) + 0.05);
    println!(
        "Over pure #FFFFFF -> glass={glass:?} (contrast={glass_contrast:.2}:1), card={card:?}, exit={exit:?}, live_dot={live_dot:?} (ver_w={ver_w:.1})"
    );

    assert!(
        glass.3 >= 0.55 && glass.3 <= 0.80,
        "Kính phải giữ độ xuyên sáng vừa phải (0.55..0.80), hiện tại: {:.3}",
        glass.3
    );
    assert!(
        glass_contrast >= 4.5,
        "Độ tương phản chữ trắng trên kính đặt lên nền #FFFFFF phải >= 4.5:1, hiện tại: {glass_contrast:.2}"
    );
    assert!(
        card.0 <= 0.32 && card.1 <= 0.34 && card.2 <= 0.38,
        "Thẻ cài đặt trên nền trắng phải đầm tối, không tẩy xám sáng: {card:?}"
    );
    assert!(
        exit.0 > exit.1 * 1.45 && exit.0 <= 0.62,
        "Nút Thoát ứng dụng trên nền trắng phải giữ đỏ trầm, không bạc hồng: {exit:?}"
    );
    assert!(
        live_dot.1 > live_dot.0 * 1.35 && live_dot.1 > live_dot.2 * 1.20,
        "Chấm live cạnh phiên bản phải hiển thị xanh lục sắc nét: {live_dot:?}"
    );
}

#[test]
fn file_shelf_and_anti_spinner_render_cleanly_offscreen() {
    struct ComGuard(bool);
    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    let _com = ComGuard(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok());
    let hinstance = unsafe { GetModuleHandleW(None) }.expect("GetModuleHandleW");
    let class_name = to_wide_null("STATIC");
    let title = to_wide_null("ShelfAntiRenderTestWindow");
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP | WS_EX_NOACTIVATE,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP,
            0,
            0,
            1040,
            440,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
    }
    .expect("CreateWindowExW");

    let mut renderer = IslandRenderer::new(hwnd, 1.0).expect("IslandRenderer::new");
    let media = MediaDisplayState::default();
    let anti = crate::anti::AntiProgressSnapshot {
        state: crate::anti::AntiAgentState::Coding,
        source: crate::anti::AntiSource::AntiIde,
        detail: String::from("Sửa anti_view.rs"),
        recent_steps: vec![
            String::from("Đang code: Sửa anti_view.rs"),
            String::from("Đang phân tích: Kiểm tra cấu trúc"),
        ],
        conversation_id: String::new(),
        had_error: false,
        updated_unix_ms: 0,
    };
    let sample_items = [
        crate::shelf::ShelfItem {
            path: std::path::PathBuf::from(r"C:\Temp\bao_cao_tai_chinh.pdf"),
            name: String::from("bao_cao_tai_chinh.pdf"),
            size_label: String::from("1.4 MB"),
            ext_badge: String::from("PDF"),
            selected: false,
        },
        crate::shelf::ShelfItem {
            path: std::path::PathBuf::from(r"C:\Temp\anh_chup_man_hinh.png"),
            name: String::from("anh_chup_man_hinh.png"),
            size_label: String::from("320 KB"),
            ext_badge: String::from("PNG"),
            selected: true,
        },
    ];

    let default_cfg = AppConfig::default();
    for (open, items, hover) in [
        (false, &[][..], None),
        (true, &sample_items[..1], Some(UiAction::ShelfToggleSelect(0))),
        (true, &sample_items[..], Some(UiAction::ShelfDeleteAll)),
    ] {
        let input = RenderFrameInput {
            pill: IslandAnimator::new(IslandMode::Compact).current_pill(),
            mode: IslandMode::Compact,
            pill_opacity: 1.0,
            content_alpha: 1.0,
            config: &default_cfg,
            media: &media,
            active_hud: None,
            volume_scrub_ratio: None,
            hovered_action: hover,
            timeline_scrub_ratio: None,
            visualizer_phase: 0.2,
            audio_devices: &[],
            audio_device_scroll: 0,
            volume_snapshot: VolumeSnapshot::default(),
            current_audio_device_name: None,
            current_audio_device_kind: AudioOutputKind::Speaker,
            hud_device_name: None,
            notice: None,
            anti: Some(&anti),
            anti_secondary: None,
            anti_spinner_phase: 1.75,
            app_notification: None,
            app_notif_index: 0,
            app_notif_total: 0,
            shelf: ShelfRenderInput {
                visible: true,
                open,
                drag_hover: !open,
                items,
                scroll: 0,
            },
        };
        renderer.render(&input).expect("render Anti + Shelf");
    }

    let anti_exp_input = RenderFrameInput {
        pill: IslandAnimator::new(IslandMode::AntiExpanded).current_pill(),
        mode: IslandMode::AntiExpanded,
        pill_opacity: 1.0,
        content_alpha: 1.0,
        config: &default_cfg,
        media: &media,
        active_hud: None,
        volume_scrub_ratio: None,
        hovered_action: Some(UiAction::FocusAntiWindow),
        timeline_scrub_ratio: None,
        visualizer_phase: 0.0,
        audio_devices: &[],
        audio_device_scroll: 0,
        volume_snapshot: VolumeSnapshot::default(),
        current_audio_device_name: None,
        current_audio_device_kind: AudioOutputKind::Speaker,
        hud_device_name: None,
        notice: None,
        anti: Some(&anti),
        anti_secondary: None,
        anti_spinner_phase: 1.75,
        app_notification: None,
        app_notif_index: 0,
        app_notif_total: 0,
        shelf: ShelfRenderInput::default(),
    };
    renderer
        .render(&anti_exp_input)
        .expect("render AntiExpanded");

    renderer.hide_backdrop();
    drop(renderer);
    unsafe {
        let _ = DestroyWindow(hwnd);
    }
}

#[test]
fn theme_crop_focus_and_zoom_math_respects_bounds() {
    let crop_center = super::theme::compute_cover_crop_rect_with_focus(
        (1600, 900),
        424.0,
        160.0,
        50,
        50,
        100,
    );
    assert!((crop_center.left - 0.0).abs() < 0.5);
    assert!((crop_center.right - 1600.0).abs() < 0.5);

    let crop_zoomed = super::theme::compute_cover_crop_rect_with_focus(
        (1600, 900),
        424.0,
        160.0,
        100,
        0,
        200,
    );
    assert!(crop_zoomed.right <= 1600.0 + 0.01);
    assert!(crop_zoomed.left > 750.0);
    assert!((crop_zoomed.top - 0.0).abs() < 0.01);

    let box_rect = D2D_RECT_F {
        left: 10.0,
        top: 10.0,
        right: 210.0,
        bottom: 150.0,
    };
    let layout_in = super::theme::compute_crop_box_layout(
        (1600, 900),
        424.0,
        160.0,
        box_rect,
        100,
        0,
        200,
    );
    assert!(layout_in.img_rect.left >= 10.0 && layout_in.img_rect.right <= 210.01);
    assert!(layout_in.frame_rect.left >= layout_in.img_rect.left - 0.01);
    assert!(layout_in.frame_rect.right <= layout_in.img_rect.right + 0.01);

    let (nx, ny) = super::theme::focus_from_crop_box_pointer(
        (1600, 900),
        (424.0, 160.0),
        box_rect,
        (100, 0, 200),
        layout_in.img_rect.left,
        layout_in.img_rect.bottom,
    );
    assert_eq!(nx, Some(0));
    assert_eq!(ny, Some(100));

    // Zooming out (< 100%) expands the crop rect while preserving aspect ratio instead of stretching.
    let layout_out = super::theme::compute_crop_box_layout(
        (1600, 900),
        424.0,
        160.0,
        box_rect,
        50,
        50,
        50,
    );
    assert!(layout_out.crop_src.left < 0.0 && layout_out.crop_src.right > 1600.0);
    assert!(layout_out.frame_rect.left >= 9.99 && layout_out.frame_rect.right <= 210.01);
    assert!(layout_out.img_rect.left > layout_out.frame_rect.left);
    let (ox, oy) = super::theme::focus_from_crop_box_pointer(
        (1600, 900),
        (424.0, 160.0),
        box_rect,
        (50, 50, 50),
        layout_out.frame_rect.left,
        layout_out.frame_rect.bottom,
    );
    assert_eq!(ox, Some(0));
    assert_eq!(oy, Some(100));
}
