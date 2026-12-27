mod anti_view;
mod compositor;
mod expanded_view;
mod hud_views;
mod media_views;
mod notification_view;
mod settings_views;
mod shelf_view;
#[cfg(test)]
mod tests;
mod theme;
mod theme_preview;

use compositor::{
    CompositionHost, DetachedSurfaceHost, attach_swapchain_backbuffer,
    create_low_power_d3d11_device,
};
use theme::{
    BrushPalette, IconGeometries, apply_sys_theme_accent, bitmap_rect_transform,
    boost_accent_for_readability, build_ambient_aura_bgra, compute_center_crop_rect,
    compute_cover_crop_rect_with_focus, create_ambient_glow_brush, create_brushes,
    create_icon_geometries, extract_vibrant_accent_rgb,
};
pub(crate) use theme::{compute_crop_box_layout, focus_from_crop_box_pointer};

use std::mem::ManuallyDrop;

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED,
    D2D1_GRADIENT_STOP, D2D1_PIXEL_FORMAT, D2D_RECT_F, D2D_SIZE_U,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_BRUSH_PROPERTIES,
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_BITMAP_PROPERTIES1, D2D1_BRUSH_PROPERTIES,
    D2D1_CAP_STYLE_ROUND, D2D1_DEVICE_CONTEXT_OPTIONS_NONE, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_EXTEND_MODE_CLAMP, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_GAMMA_2_2,
    D2D1_LAYER_OPTIONS1_NONE, D2D1_LAYER_PARAMETERS1, D2D1_LINE_JOIN_ROUND,
    D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES, D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES,
    D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES, D2D1CreateFactory, ID2D1Bitmap, ID2D1Bitmap1,
    ID2D1BitmapBrush, ID2D1Device, ID2D1DeviceContext, ID2D1Factory, ID2D1Factory1, ID2D1Geometry,
    ID2D1Image, ID2D1Layer, ID2D1LinearGradientBrush, ID2D1PathGeometry, ID2D1RadialGradientBrush,
    ID2D1RenderTarget, ID2D1SolidColorBrush, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::Direct3D11::ID3D11Device;
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_MEDIUM, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_WEIGHT_SEMI_BOLD,
    DWRITE_PARAGRAPH_ALIGNMENT, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_PARAGRAPH_ALIGNMENT_NEAR, DWRITE_TEXT_ALIGNMENT, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
    DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWRITE_WORD_WRAPPING_WRAP, DWriteCreateFactory, IDWriteFactory,
    IDWriteInlineObject, IDWriteTextFormat, IDWriteTextLayout,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory2, DXGI_CREATE_FACTORY_FLAGS, DXGI_PRESENT, IDXGIDevice, IDXGIFactory6,
};
use windows::core::{Interface, PCWSTR};
use windows_numerics::{Matrix3x2, Vector2};

use crate::hud::{AudioOutputDevice, VolumeSnapshot};
use crate::media::{ArtworkUpdate, DecodedArtwork};
use crate::state::{
    AppConfig, AppNotificationItem, AudioOutputKind, DetachedSettingsState, DeviceHudCategory,
    HudContent, IslandMode, IslandNoticeView, MAX_AUDIO_DEVICES_VISIBLE, MAX_SHELF_VISIBLE_ROWS,
    MediaDisplayState, MediaSwitchMode, NoticeKind, PillRectDip, SettingsTab, ThemePreviewMode,
    UiAction, UiHitbox, UiRectDip, audio_devices_height_for_count, compute_surface_size_px,
    current_windows_filetime_ticks, expanded_height_for_sessions, fill_anti_expanded_hitboxes,
    fill_app_notification_hitboxes, fill_audio_devices_hitboxes, fill_compact_media_hitboxes,
    fill_detached_settings_hitboxes, fill_expanded_media_hitboxes,
    fill_notice_hitboxes, fill_volume_hud_hitboxes, format_duration_ticks,
    secondary_anti_pill_rect, settings_slider_track_rect, settings_theme_preview_grid_rects,
    settings_window_metrics, shelf_pill_rect_with_position, target_dimensions_for_mode,
    target_dimensions_for_view,
};
use crate::tray::to_wide_null;
use crate::updater::APP_VERSION;

#[derive(Clone, Copy, Default)]
pub struct ShelfRenderInput<'a> {
    pub visible: bool,
    pub open: bool,
    pub drag_hover: bool,
    pub items: &'a [crate::shelf::ShelfItem],
    pub scroll: usize,
}

pub struct RenderFrameInput<'a> {
    pub pill: PillRectDip,
    pub mode: IslandMode,
    pub pill_opacity: f32,
    pub content_alpha: f32,
    pub config: &'a AppConfig,
    pub media: &'a MediaDisplayState,
    pub active_hud: Option<HudContent>,
    pub volume_scrub_ratio: Option<f32>,
    pub hovered_action: Option<UiAction>,
    pub timeline_scrub_ratio: Option<f32>,
    pub visualizer_phase: f32,
    pub audio_devices: &'a [AudioOutputDevice],
    pub audio_device_scroll: usize,
    pub volume_snapshot: VolumeSnapshot,
    pub current_audio_device_name: Option<&'a str>,
    pub current_audio_device_kind: AudioOutputKind,
    pub hud_device_name: Option<&'a str>,
    pub notice: Option<IslandNoticeView<'a>>,
    pub anti: Option<&'a crate::anti::AntiProgressSnapshot>,
    pub anti_secondary: Option<&'a crate::anti::AntiProgressSnapshot>,
    pub anti_spinner_phase: f32,
    pub app_notification: Option<&'a AppNotificationItem>,
    pub app_notif_index: usize,
    pub app_notif_total: usize,
    pub shelf: ShelfRenderInput<'a>,
}

pub struct SettingsRenderInput<'a> {
    pub state: &'a DetachedSettingsState,
    pub dpi_scale: f32,
    pub config: &'a AppConfig,
    pub monitors: &'a [crate::watcher::DisplayMonitor],
    pub audio_devices: &'a [AudioOutputDevice],
    pub known_apps: &'a [crate::notifications::KnownNotifyApp],
    pub scanning_apps: bool,
    pub available_update_tag: Option<&'a str>,
    pub update_in_progress: bool,
    pub update_status_text: Option<&'a str>,
    pub anti_hooks_installed: bool,
    pub media: &'a MediaDisplayState,
    pub anti: Option<&'a crate::anti::AntiProgressSnapshot>,
    pub volume_snapshot: VolumeSnapshot,
    pub current_audio_device_kind: AudioOutputKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TextFormatSlot {
    Title,
    Subtitle,
    BodyLeft,
    Compact,
    CompactSub,
    Button,
    ButtonCenter,
    Small,
    SmallLeft,
    SmallRight,
}

struct TextLayoutCacheEntry {
    slot: TextFormatSlot,
    text: String,
    w_tenth: i32,
    h_tenth: i32,
    layout: IDWriteTextLayout,
}

struct TextFormats {
    title: IDWriteTextFormat,
    subtitle: IDWriteTextFormat,
    body_left: IDWriteTextFormat,
    compact: IDWriteTextFormat,
    compact_sub: IDWriteTextFormat,
    button: IDWriteTextFormat,
    button_center: IDWriteTextFormat,
    small: IDWriteTextFormat,
    small_left: IDWriteTextFormat,
    small_right: IDWriteTextFormat,
}

impl TextFormats {
    fn by_slot(&self, slot: TextFormatSlot) -> &IDWriteTextFormat {
        match slot {
            TextFormatSlot::Title => &self.title,
            TextFormatSlot::Subtitle => &self.subtitle,
            TextFormatSlot::BodyLeft => &self.body_left,
            TextFormatSlot::Compact => &self.compact,
            TextFormatSlot::CompactSub => &self.compact_sub,
            TextFormatSlot::Button => &self.button,
            TextFormatSlot::ButtonCenter => &self.button_center,
            TextFormatSlot::Small => &self.small,
            TextFormatSlot::SmallLeft => &self.small_left,
            TextFormatSlot::SmallRight => &self.small_right,
        }
    }
}

#[derive(Clone, Copy)]
struct DrawCanvas<'a> {
    ctx: &'a ID2D1DeviceContext,
    scale: f32,
    offset_x_px: f32,
    offset_y_px: f32,
}

impl<'a> DrawCanvas<'a> {
    fn base_transform(&self) -> Matrix3x2 {
        Matrix3x2 {
            M11: self.scale,
            M12: 0.0,
            M21: 0.0,
            M22: self.scale,
            M31: self.offset_x_px,
            M32: self.offset_y_px,
        }
    }

    fn set_local_translation(&self, tx: f32, ty: f32) {
        let mat = Matrix3x2 {
            M11: self.scale,
            M12: 0.0,
            M21: 0.0,
            M22: self.scale,
            M31: self.offset_x_px + tx * self.scale,
            M32: self.offset_y_px + ty * self.scale,
        };
        unsafe {
            self.ctx.SetTransform(&mat);
        }
    }

    fn reset_transform(&self) {
        let mat = self.base_transform();
        unsafe {
            self.ctx.SetTransform(&mat);
        }
    }
}

const MAX_TEXT_LAYOUT_CACHE: usize = 128;
const MAX_ROUNDED_GEOM_CACHE: usize = 8;

struct CachedNotifIcon {
    aumid: String,
    _bitmap: ID2D1Bitmap1,
    brush: ID2D1BitmapBrush,
    size_px: (u32, u32),
}

struct CachedRoundedGeometry {
    key: [i32; 5],
    geom: ID2D1Geometry,
}

pub struct IslandRenderer {
    factory6: IDXGIFactory6,
    _d3d_device: ID3D11Device,
    d2d_factory: ID2D1Factory1,
    _d2d_device: ID2D1Device,
    d2d_context: ID2D1DeviceContext,
    dwrite_factory: IDWriteFactory,
    comp_host: CompositionHost,
    settings_host: Option<DetachedSurfaceHost>,
    settings_dpi_scale: f32,
    artwork_bitmap: Option<ID2D1Bitmap1>,
    artwork_brush: Option<ID2D1BitmapBrush>,
    artwork_aura_bitmap: Option<ID2D1Bitmap1>,
    artwork_aura_brush: Option<ID2D1BitmapBrush>,
    artwork_size_px: (u32, u32),
    custom_theme_bitmap: Option<ID2D1Bitmap1>,
    custom_theme_brush: Option<ID2D1BitmapBrush>,
    custom_theme_size_px: (u32, u32),
    custom_theme_base_bg: Option<DecodedArtwork>,
    custom_theme_preview_src: Option<DecodedArtwork>,
    last_theme_blur_px: u8,
    custom_theme_preview_bitmap: Option<ID2D1Bitmap1>,
    custom_theme_preview_brush: Option<ID2D1BitmapBrush>,
    custom_theme_preview_size_px: (u32, u32),
    custom_theme_accent: Option<[f32; 3]>,
    app_icon_bitmap: Option<ID2D1Bitmap1>,
    app_icon_brush: Option<ID2D1BitmapBrush>,
    app_icon_size_px: (u32, u32),
    last_media_accent: [f32; 3],
    last_media_glow: f32,
    notif_icons: Vec<CachedNotifIcon>,
    ambient_glow_brush: ID2D1RadialGradientBrush,
    clip_layer: ID2D1Layer,
    brushes: BrushPalette,
    fonts: TextFormats,
    icons: IconGeometries,
    utf16_scratch: Vec<u16>,
    text_cache: Vec<TextLayoutCacheEntry>,
    geom_cache: Vec<CachedRoundedGeometry>,
    hitbox_scratch: Vec<UiHitbox>,
    adapter_name: String,
    dpi_scale: f32,
}

impl IslandRenderer {
    pub fn new(hwnd: HWND, dpi_scale: f32) -> windows::core::Result<Self> {
        let factory6: IDXGIFactory6 =
            unsafe { CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)) }?;
        let (d3d_device, adapter_name) = create_low_power_d3d11_device(&factory6)?;
        let dxgi_device: IDXGIDevice = d3d_device.cast()?;

        let d2d_factory: ID2D1Factory1 =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }?;
        let d2d_device = unsafe { d2d_factory.CreateDevice(&dxgi_device) }?;
        let d2d_context =
            unsafe { d2d_device.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE) }?;

        let clamped_dpi = dpi_scale.clamp(0.5, 4.0);
        let (surface_w, surface_h) = compute_surface_size_px(clamped_dpi);
        let mut comp_host = CompositionHost::new(
            hwnd,
            &d3d_device,
            &dxgi_device,
            &d2d_device,
            &factory6,
            surface_w as f32,
            surface_h as f32,
        )?;

        if let CompositionHost::DirectCompFallback {
            swap_chain,
            target_bitmap,
            ..
        } = &mut comp_host
        {
            *target_bitmap = Some(attach_swapchain_backbuffer(&d2d_context, swap_chain)?);
        }

        let clip_layer = unsafe { d2d_context.CreateLayer(None) }?;
        let dwrite_factory: IDWriteFactory =
            unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }?;

        let brushes = create_brushes(&d2d_context)?;
        let ambient_glow_brush = create_ambient_glow_brush(&d2d_context, [0.32, 0.80, 1.0], 0.14)?;
        let fonts = create_text_formats(&dwrite_factory)?;
        let icons = create_icon_geometries(&d2d_factory)?;

        let mut renderer = Self {
            factory6,
            _d3d_device: d3d_device,
            d2d_factory,
            _d2d_device: d2d_device,
            d2d_context,
            dwrite_factory,
            comp_host,
            settings_host: None,
            settings_dpi_scale: clamped_dpi,
            artwork_bitmap: None,
            artwork_brush: None,
            artwork_aura_bitmap: None,
            artwork_aura_brush: None,
            artwork_size_px: (0, 0),
            custom_theme_bitmap: None,
            custom_theme_brush: None,
            custom_theme_size_px: (0, 0),
            custom_theme_base_bg: None,
            custom_theme_preview_src: None,
            last_theme_blur_px: 0,
            custom_theme_preview_bitmap: None,
            custom_theme_preview_brush: None,
            custom_theme_preview_size_px: (0, 0),
            custom_theme_accent: None,
            app_icon_bitmap: None,
            app_icon_brush: None,
            app_icon_size_px: (0, 0),
            last_media_accent: [0.38, 0.85, 1.0],
            last_media_glow: 0.14,
            notif_icons: Vec::with_capacity(16),
            ambient_glow_brush,
            clip_layer,
            brushes,
            fonts,
            icons,
            utf16_scratch: Vec::with_capacity(128),
            text_cache: Vec::with_capacity(MAX_TEXT_LAYOUT_CACHE),
            geom_cache: Vec::with_capacity(MAX_ROUNDED_GEOM_CACHE),
            hitbox_scratch: Vec::with_capacity(8),
            adapter_name,
            dpi_scale: clamped_dpi,
        };
        if let Some(icon_art) = crate::theme_image::load_embedded_app_icon()
            && let Ok(icon_bmp) = renderer.upload_artwork_bitmap(&icon_art)
        {
            renderer.app_icon_brush = renderer.create_clamped_bitmap_brush(&icon_bmp).ok();
            renderer.app_icon_size_px = (icon_art.width, icon_art.height);
            renderer.app_icon_bitmap = Some(icon_bmp);
        }
        renderer.warm_up_text_formats();
        Ok(renderer)
    }

    pub fn hide_backdrop(&mut self) {
        self.comp_host.hide_backdrop();
    }

    pub fn has_glass_backdrop(&self) -> bool {
        self.comp_host.has_live_backdrop()
    }

    pub fn has_blur_effect(&self) -> bool {
        matches!(
            &self.comp_host,
            CompositionHost::WinRtGlass {
                backdrop: Some(layer),
                ..
            } if layer.blur_effect_active
        )
    }

    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    pub fn update_artwork(&mut self, update: ArtworkUpdate, theme_accent_enabled: bool) {
        match update {
            ArtworkUpdate::Unchanged => {}
            ArtworkUpdate::Clear => {
                self.artwork_brush = None;
                self.artwork_bitmap = None;
                self.artwork_aura_brush = None;
                self.artwork_aura_bitmap = None;
                self.artwork_size_px = (0, 0);
                self.last_media_accent = [0.38, 0.85, 1.0];
                self.last_media_glow = 0.14;
                if !(theme_accent_enabled && self.custom_theme_accent.is_some()) {
                    self.apply_media_theme_colors(self.last_media_accent, self.last_media_glow);
                }
            }
            ArtworkUpdate::Set(art) => {
                let sz = (art.width, art.height);
                let accent = boost_accent_for_readability(extract_vibrant_accent_rgb(&art.bgra));
                self.last_media_accent = accent;
                self.last_media_glow = 0.28;
                if !(theme_accent_enabled && self.custom_theme_accent.is_some()) {
                    self.apply_media_theme_colors(accent, 0.28);
                }

                let (aura_bgra, aura_w, aura_h) = build_ambient_aura_bgra(&art);
                self.artwork_aura_bitmap = self
                    .upload_bgra_bitmap(aura_w, aura_h, &aura_bgra)
                    .ok();
                self.artwork_aura_brush = self
                    .artwork_aura_bitmap
                    .as_ref()
                    .and_then(|bmp| self.create_clamped_bitmap_brush(bmp).ok());

                match self.upload_artwork_bitmap(&art) {
                    Ok(bmp) => {
                        self.artwork_brush = self.create_clamped_bitmap_brush(&bmp).ok();
                        self.artwork_bitmap = Some(bmp);
                        self.artwork_size_px = sz;
                    }
                    Err(_) => {
                        self.artwork_brush = None;
                        self.artwork_bitmap = None;
                        self.artwork_size_px = (0, 0);
                    }
                }
            }
        }
    }

    pub fn set_custom_theme(
        &mut self,
        assets: Option<&crate::theme_image::CustomThemeAssets>,
        blur_px: u8,
        accent_enabled: bool,
    ) {
        let Some(data) = assets else {
            self.custom_theme_brush = None;
            self.custom_theme_bitmap = None;
            self.custom_theme_size_px = (0, 0);
            self.custom_theme_base_bg = None;
            self.custom_theme_preview_src = None;
            self.custom_theme_preview_brush = None;
            self.custom_theme_preview_bitmap = None;
            self.custom_theme_preview_size_px = (0, 0);
            self.custom_theme_accent = None;
            self.apply_media_theme_colors(self.last_media_accent, self.last_media_glow);
            apply_sys_theme_accent(&self.brushes, None);
            return;
        };

        let accent =
            boost_accent_for_readability(extract_vibrant_accent_rgb(&data.preview.bgra));
        self.custom_theme_accent = Some(accent);
        self.sync_theme_accent(accent_enabled);

        self.custom_theme_base_bg = Some(data.base_bg.clone());
        self.custom_theme_preview_src = Some(data.preview.clone());
        self.last_theme_blur_px = blur_px.min(28);
        if self.last_theme_blur_px == 0 {
            if let Ok(bg_bmp) = self.upload_artwork_bitmap(&data.base_bg) {
                let brush = self.create_clamped_bitmap_brush(&bg_bmp).ok();
                self.custom_theme_brush = brush.clone();
                self.custom_theme_bitmap = Some(bg_bmp.clone());
                self.custom_theme_size_px = (data.base_bg.width, data.base_bg.height);
                self.custom_theme_preview_brush = brush;
                self.custom_theme_preview_bitmap = Some(bg_bmp);
                self.custom_theme_preview_size_px = (data.base_bg.width, data.base_bg.height);
            } else {
                self.custom_theme_brush = None;
                self.custom_theme_bitmap = None;
                self.custom_theme_size_px = (0, 0);
                self.custom_theme_preview_brush = None;
                self.custom_theme_preview_bitmap = None;
                self.custom_theme_preview_size_px = (0, 0);
            }
            return;
        }

        let blurred = crate::theme_image::blur_theme_artwork(&data.base_bg, self.last_theme_blur_px);
        if let Ok(bg_bmp) = self.upload_artwork_bitmap(&blurred) {
            self.custom_theme_brush = self.create_clamped_bitmap_brush(&bg_bmp).ok();
            self.custom_theme_bitmap = Some(bg_bmp);
            self.custom_theme_size_px = (blurred.width, blurred.height);
        } else {
            self.custom_theme_brush = None;
            self.custom_theme_bitmap = None;
            self.custom_theme_size_px = (0, 0);
        }

        if let Ok(prev_bmp) = self.upload_artwork_bitmap(&data.preview) {
            self.custom_theme_preview_brush = self.create_clamped_bitmap_brush(&prev_bmp).ok();
            self.custom_theme_preview_bitmap = Some(prev_bmp);
            self.custom_theme_preview_size_px = (data.preview.width, data.preview.height);
        } else {
            self.custom_theme_preview_brush = None;
            self.custom_theme_preview_bitmap = None;
            self.custom_theme_preview_size_px = (0, 0);
        }
    }

    pub fn update_theme_blur(&mut self, blur_px: u8) {
        let clamped = blur_px.min(28);
        if clamped == self.last_theme_blur_px {
            return;
        }
        let Some(base) = self.custom_theme_base_bg.as_ref() else {
            self.last_theme_blur_px = clamped;
            return;
        };
        let was_zero = self.last_theme_blur_px == 0;
        self.last_theme_blur_px = clamped;
        if clamped == 0 {
            if let Ok(bg_bmp) = self.upload_artwork_bitmap(base) {
                let brush = self.create_clamped_bitmap_brush(&bg_bmp).ok();
                self.custom_theme_brush = brush.clone();
                self.custom_theme_bitmap = Some(bg_bmp.clone());
                self.custom_theme_size_px = (base.width, base.height);
                self.custom_theme_preview_brush = brush;
                self.custom_theme_preview_bitmap = Some(bg_bmp);
                self.custom_theme_preview_size_px = (base.width, base.height);
            }
            return;
        }

        let blurred = crate::theme_image::blur_theme_artwork(base, clamped);
        if let Ok(bg_bmp) = self.upload_artwork_bitmap(&blurred) {
            self.custom_theme_brush = self.create_clamped_bitmap_brush(&bg_bmp).ok();
            self.custom_theme_bitmap = Some(bg_bmp);
            self.custom_theme_size_px = (blurred.width, blurred.height);
        }
        if was_zero
            && let Some(preview_src) = self.custom_theme_preview_src.as_ref()
            && let Ok(prev_bmp) = self.upload_artwork_bitmap(preview_src)
        {
            self.custom_theme_preview_brush = self.create_clamped_bitmap_brush(&prev_bmp).ok();
            self.custom_theme_preview_bitmap = Some(prev_bmp);
            self.custom_theme_preview_size_px = (preview_src.width, preview_src.height);
        }
    }

    pub fn custom_theme_preview_size_px(&self) -> Option<(u32, u32)> {
        let (bw, bh) = self.custom_theme_preview_size_px;
        (bw > 0 && bh > 0).then_some((bw, bh))
    }

    pub fn sync_theme_accent(&mut self, accent_enabled: bool) {
        if accent_enabled && let Some(accent) = self.custom_theme_accent {
            self.apply_media_theme_colors(accent, 0.28);
            apply_sys_theme_accent(&self.brushes, Some(accent));
        } else {
            self.apply_media_theme_colors(self.last_media_accent, self.last_media_glow);
            apply_sys_theme_accent(&self.brushes, None);
        }
    }

    pub fn cache_notification_icon(
        &mut self,
        aumid: &str,
        art: Option<&DecodedArtwork>,
    ) {
        let Some(icon) = art else {
            return;
        };
        if self
            .notif_icons
            .iter()
            .any(|e| e.aumid.eq_ignore_ascii_case(aumid))
        {
            return;
        }
        let Ok(bmp) = self.upload_artwork_bitmap(icon) else {
            return;
        };
        let Ok(brush) = self.create_clamped_bitmap_brush(&bmp) else {
            return;
        };
        if self.notif_icons.len() >= 160 {
            self.notif_icons.remove(0);
        }
        self.notif_icons.push(CachedNotifIcon {
            aumid: aumid.to_string(),
            _bitmap: bmp,
            brush,
            size_px: (icon.width, icon.height),
        });
    }

    fn warm_up_text_formats(&mut self) {
        let samples: &[(TextFormatSlot, &str)] = &[
            (TextFormatSlot::Title, "Win Dynamic Island"),
            (TextFormatSlot::Title, "Thiết bị phát âm thanh"),
            (TextFormatSlot::Title, "Có bản cập nhật mới"),
            (TextFormatSlot::Subtitle, "Win Dynamic Island"),
            (TextFormatSlot::BodyLeft, "Bạn đang sử dụng phiên bản mới nhất."),
            (TextFormatSlot::Compact, "Đang cắm sạc"),
            (TextFormatSlot::Compact, "Đang dùng pin"),
            (TextFormatSlot::Compact, "Pin yếu"),
            (TextFormatSlot::Compact, "Win Dynamic Island"),
            (TextFormatSlot::CompactSub, "Bấm để mở rộng hoặc cuộn chỉnh loa"),
            (TextFormatSlot::Button, "Bảng điều khiển nhanh"),
            (TextFormatSlot::ButtonCenter, "Cập nhật ngay"),
            (TextFormatSlot::ButtonCenter, "Thoát ứng dụng"),
            (TextFormatSlot::Small, "Cài đặt"),
            (TextFormatSlot::SmallLeft, "Âm thanh"),
            (TextFormatSlot::SmallRight, "Đang dùng"),
            (TextFormatSlot::SmallRight, "100%"),
            (TextFormatSlot::CompactSub, "HUD & Âm thanh"),
            (TextFormatSlot::Button, "Kiểm tra cập nhật"),
            (TextFormatSlot::Button, "Thiết bị phát"),
        ];
        for &(slot, text) in samples {
            let wide = to_wide_null(text);
            let fmt = self.fonts.by_slot(slot);
            if let Ok(layout) = unsafe { self.dwrite_factory.CreateTextLayout(&wide, fmt, 180.0, 28.0) } {
                let mut metrics = Default::default();
                let _ = unsafe { layout.GetMetrics(&mut metrics) };
            }
        }
    }

    pub fn resize_for_dpi(&mut self, dpi_scale: f32) -> windows::core::Result<()> {
        let clamped = dpi_scale.clamp(0.5, 4.0);
        if (self.dpi_scale - clamped).abs() < 0.001 {
            return Ok(());
        }
        let (surface_w, surface_h) = compute_surface_size_px(clamped);
        self.comp_host
            .resize_content(&self.d2d_context, surface_w as f32, surface_h as f32)?;
        self.dpi_scale = clamped;
        self.text_cache.clear();
        Ok(())
    }

    pub fn attach_settings_host(
        &mut self,
        hwnd: HWND,
        dpi_scale: f32,
        width_px: i32,
        height_px: i32,
    ) -> windows::core::Result<()> {
        self.detach_settings_host();
        let clamped = dpi_scale.clamp(0.5, 4.0);
        let host = self.comp_host.create_detached_host(
            hwnd,
            &self._d3d_device,
            &self.d2d_context,
            &self.factory6,
            width_px.max(1) as f32,
            height_px.max(1) as f32,
        )?;
        self.settings_dpi_scale = clamped;
        self.settings_host = Some(host);
        Ok(())
    }

    pub fn detach_settings_host(&mut self) {
        if self.settings_host.is_some() {
            unsafe { self.d2d_context.SetTarget(None) };
            self.settings_host = None;
        }
    }

    pub fn resize_settings_host(
        &mut self,
        dpi_scale: f32,
        width_px: i32,
        height_px: i32,
    ) -> windows::core::Result<()> {
        let clamped = dpi_scale.clamp(0.5, 4.0);
        self.settings_dpi_scale = clamped;
        if let Some(host) = &mut self.settings_host {
            host.resize(&self.d2d_context, width_px.max(1) as f32, height_px.max(1) as f32)?;
        }
        Ok(())
    }

    #[cfg(test)]
    pub fn has_settings_host(&self) -> bool {
        self.settings_host.is_some()
    }

    pub fn render_settings_window(
        &mut self,
        input: &SettingsRenderInput<'_>,
    ) -> windows::core::Result<()> {
        let scale = input.dpi_scale.clamp(0.5, 4.0);
        self.settings_dpi_scale = scale;
        let corner = if input.state.maximized { 0.0 } else { 18.0 };
        let Some(host) = &mut self.settings_host else {
            return Ok(());
        };
        host.update_backdrop(input.state.width_dip, input.state.height_dip, corner, scale);
        let has_backdrop = host.has_live_backdrop();
        let clear = D2D1_COLOR_F {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };
        match host {
            DetachedSurfaceHost::WinRtGlass {
                surface_interop, ..
            } => {
                let surface_interop = surface_interop.clone();
                let mut offset = POINT::default();
                let draw_ctx: ID2D1DeviceContext =
                    unsafe { surface_interop.BeginDraw(None, &mut offset) }?;
                let canvas = DrawCanvas {
                    ctx: &draw_ctx,
                    scale,
                    offset_x_px: offset.x as f32,
                    offset_y_px: offset.y as f32,
                };
                let base_transform = canvas.base_transform();
                unsafe {
                    draw_ctx.SetDpi(96.0, 96.0);
                    draw_ctx.SetTransform(&base_transform);
                    draw_ctx.Clear(Some(&clear));
                    self.draw_detached_settings(canvas, input, has_backdrop);
                    draw_ctx.SetTransform(&Matrix3x2::identity());
                }
                drop(draw_ctx);
                unsafe { surface_interop.EndDraw()? };
                Ok(())
            }
            DetachedSurfaceHost::DirectCompFallback {
                swap_chain,
                target_bitmap,
                ..
            } => {
                let Some(bitmap) = target_bitmap.clone() else {
                    return Ok(());
                };
                let swap_chain = swap_chain.clone();
                let d2d_ctx = self.d2d_context.clone();
                let target_image: ID2D1Image = bitmap.cast()?;
                let canvas = DrawCanvas {
                    ctx: &d2d_ctx,
                    scale,
                    offset_x_px: 0.0,
                    offset_y_px: 0.0,
                };
                let base_transform = canvas.base_transform();
                unsafe {
                    d2d_ctx.SetTarget(&target_image);
                    d2d_ctx.BeginDraw();
                    d2d_ctx.SetDpi(96.0, 96.0);
                    d2d_ctx.SetTransform(&base_transform);
                    d2d_ctx.Clear(Some(&clear));
                    self.draw_detached_settings(canvas, input, false);
                    d2d_ctx.SetTransform(&Matrix3x2::identity());
                    d2d_ctx.EndDraw(None, None)?;
                    swap_chain.Present(0, DXGI_PRESENT(0)).ok()?;
                }
                Ok(())
            }
        }
    }

    pub fn render(&mut self, input: &RenderFrameInput<'_>) -> windows::core::Result<()> {
        let scale = self.dpi_scale.clamp(0.5, 4.0);
        let shelf_rect = if input.shelf.visible && input.pill_opacity > 0.02 {
            shelf_pill_rect_with_position(
                input.pill,
                input.mode,
                input.shelf.open,
                input.shelf.items.len(),
                input.config.shelf_position,
            )
        } else {
            None
        };
        let left_anti_rect = if input.anti_secondary.is_some() && input.pill_opacity > 0.02 {
            secondary_anti_pill_rect(input.pill, input.mode, input.config.shelf_position)
        } else {
            None
        };
        self.comp_host.update_backdrops(
            input.pill,
            shelf_rect,
            left_anti_rect,
            input.pill_opacity,
            scale,
        );

        let clear = D2D1_COLOR_F {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };
        let has_backdrop = self.comp_host.has_live_backdrop();

        match &self.comp_host {
            CompositionHost::WinRtGlass {
                surface_interop, ..
            } => {
                let surface_interop = surface_interop.clone();
                let mut offset = POINT::default();
                let draw_ctx: ID2D1DeviceContext =
                    unsafe { surface_interop.BeginDraw(None, &mut offset) }?;
                // Keep 96 DPI baseline and scale explicitly via the world transform so HiDPI monitors never fall back to 1x.
                let canvas = DrawCanvas {
                    ctx: &draw_ctx,
                    scale,
                    offset_x_px: offset.x as f32,
                    offset_y_px: offset.y as f32,
                };
                let base_transform = canvas.base_transform();
                unsafe {
                    draw_ctx.SetDpi(96.0, 96.0);
                    draw_ctx.SetTransform(&base_transform);
                    draw_ctx.Clear(Some(&clear));
                }
                self.draw_scene(canvas, input, shelf_rect, left_anti_rect, has_backdrop);
                unsafe {
                    draw_ctx.SetTransform(&Matrix3x2::identity());
                }
                drop(draw_ctx);
                unsafe {
                    surface_interop.EndDraw()?;
                }
                Ok(())
            }
            CompositionHost::DirectCompFallback {
                swap_chain,
                target_bitmap,
                ..
            } => {
                let Some(bitmap) = target_bitmap.clone() else {
                    return Ok(());
                };
                let swap_chain = swap_chain.clone();
                let d2d_ctx = self.d2d_context.clone();
                let target_image: ID2D1Image = bitmap.cast()?;
                let canvas = DrawCanvas {
                    ctx: &d2d_ctx,
                    scale,
                    offset_x_px: 0.0,
                    offset_y_px: 0.0,
                };
                let base_transform = canvas.base_transform();
                unsafe {
                    d2d_ctx.SetTarget(&target_image);
                    d2d_ctx.BeginDraw();
                    d2d_ctx.SetDpi(96.0, 96.0);
                    d2d_ctx.SetTransform(&base_transform);
                    d2d_ctx.Clear(Some(&clear));
                }
                self.draw_scene(canvas, input, shelf_rect, left_anti_rect, false);
                unsafe {
                    d2d_ctx.SetTransform(&Matrix3x2::identity());
                    d2d_ctx.EndDraw(None, None)?;
                    swap_chain.Present(0, DXGI_PRESENT(0)).ok()?;
                }
                Ok(())
            }
        }
    }

    fn draw_scene(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &RenderFrameInput<'_>,
        shelf_rect: Option<PillRectDip>,
        left_anti_rect: Option<PillRectDip>,
        has_backdrop: bool,
    ) {
        if input.pill_opacity > 0.02 && input.pill.height >= 2.0 {
            let allow_custom_theme = input.config.theme_bg_enabled
                && !matches!(input.mode, IslandMode::Slim | IslandMode::Hidden)
                && self.custom_theme_brush.is_some();
            let show_media_aura = !allow_custom_theme
                && !matches!(
                    input.mode,
                    IslandMode::Slim
                        | IslandMode::AntiExpanded
                        | IslandMode::AppNotification
                        | IslandMode::AudioDevices
                        | IslandMode::Notice
                )
                && input.active_hud.is_none()
                && input.anti.is_none()
                && input.media.has_session;
            let anti_emphasis = if input.mode == IslandMode::AppNotification
                && let Some(notif) = input.app_notification
            {
                let rgb = boost_accent_for_readability([
                    notif.accent_rgb[0] as f32 / 255.0,
                    notif.accent_rgb[1] as f32 / 255.0,
                    notif.accent_rgb[2] as f32 / 255.0,
                ]);
                let brush = self.brushes.anti_accent.clone();
                unsafe {
                    brush.SetColor(&D2D1_COLOR_F {
                        r: rgb[0],
                        g: rgb[1],
                        b: rgb[2],
                        a: 0.92,
                    });
                }
                Some(brush)
            } else if input.active_hud.is_none()
                && matches!(input.mode, IslandMode::Compact | IslandMode::AntiExpanded)
            {
                input.anti.and_then(|s| match s.state {
                    crate::anti::AntiAgentState::WaitingApproval => Some(self.brushes.power_warn.clone()),
                    crate::anti::AntiAgentState::Error => Some(self.brushes.danger_border.clone()),
                    _ => None,
                })
            } else {
                None
            };
            unsafe {
                self.draw_pill_shell(
                    canvas,
                    input.pill,
                    input.pill_opacity,
                    has_backdrop,
                    allow_custom_theme,
                    input.config.theme_dark_overlay_pct,
                    (
                        input.config.theme_focus_x,
                        input.config.theme_focus_y,
                        input.config.theme_zoom_pct,
                    ),
                    show_media_aura,
                    anti_emphasis.as_ref(),
                );
            }
            let (_, target_h, _, _) = target_dimensions_for_view(
                input.mode,
                input.audio_devices.len(),
                input.media.sessions.len(),
            );
            let effective_alpha = input.content_alpha.clamp(0.0, 1.0)
                * mode_content_reveal_alpha(input.pill, input.mode, target_h);
            if effective_alpha > 0.03 && input.mode != IslandMode::Hidden {
                unsafe {
                    self.draw_clipped_contents(canvas, input, effective_alpha);
                }
            }
        }
        if let (Some(l_rect), Some(sec_anti)) = (left_anti_rect, input.anti_secondary) {
            unsafe {
                self.draw_left_anti_surface(
                    canvas,
                    l_rect,
                    sec_anti,
                    input.anti_spinner_phase,
                    input.pill_opacity,
                    has_backdrop,
                    input.hovered_action == Some(UiAction::SelectSecondaryAnti),
                );
            }
        }
        if let Some(s_rect) = shelf_rect {
            let show_shelf_theme = input.config.theme_bg_enabled
                && input.config.shelf_theme_bg_enabled
                && self.custom_theme_brush.is_some();
            unsafe {
                self.draw_shelf_surface(
                    canvas,
                    s_rect,
                    input.shelf,
                    input.pill_opacity,
                    has_backdrop,
                    show_shelf_theme,
                    input.config.theme_dark_overlay_pct,
                    (
                        input.config.theme_focus_x,
                        input.config.theme_focus_y,
                        input.config.theme_zoom_pct,
                    ),
                    input.hovered_action,
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn draw_pill_shell(
        &mut self,
        canvas: DrawCanvas<'_>,
        pill: PillRectDip,
        opacity: f32,
        has_backdrop: bool,
        show_custom_theme: bool,
        theme_dark_overlay_pct: u8,
        theme_crop: (u8, u8, u8),
        show_media_aura: bool,
        emphasis_border: Option<&ID2D1SolidColorBrush>,
    ) {
        let top = pill.top + 0.5;
        let bottom = pill.top + pill.height - 0.5;
        let center_x = pill.left + pill.width * 0.5;
        let fill_rounded = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: pill.left,
                top: pill.top,
                right: pill.left + pill.width,
                bottom: pill.top + pill.height,
            },
            radiusX: pill.corner_radius,
            radiusY: pill.corner_radius,
        };
        let rounded = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: pill.left + 0.55,
                top: pill.top + 0.55,
                right: pill.left + pill.width - 0.55,
                bottom: pill.top + pill.height - 0.55,
            },
            radiusX: (pill.corner_radius - 0.55).max(1.0),
            radiusY: (pill.corner_radius - 0.55).max(1.0),
        };
        let inner_rim_rect = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: pill.left + 1.6,
                top: pill.top + 1.6,
                right: pill.left + pill.width - 1.6,
                bottom: pill.top + pill.height - 1.6,
            },
            radiusX: (pill.corner_radius - 1.1).max(1.0),
            radiusY: (pill.corner_radius - 1.1).max(1.0),
        };

        let start = Vector2 { X: center_x, Y: top };
        let end = Vector2 {
            X: center_x,
            Y: bottom,
        };
        let glow_center = Vector2 {
            X: pill.left + (pill.width * 0.24).min(96.0),
            Y: pill.top + pill.height * 0.45,
        };
        let opacity = opacity.clamp(0.0, 1.0);
        let has_custom_theme = show_custom_theme && self.custom_theme_brush.is_some();
        let has_video_aura = !has_custom_theme && show_media_aura && self.artwork_aura_brush.is_some();

        unsafe {
            if !has_backdrop || has_custom_theme {
                self.brushes.bg.SetOpacity(opacity);
                canvas.ctx.FillRoundedRectangle(&fill_rounded, &self.brushes.bg);
            }

            if has_custom_theme
                && let Some(theme_brush) = self.custom_theme_brush.clone()
                && self.custom_theme_size_px.0 > 0
                && self.custom_theme_size_px.1 > 0
            {
                let dst = fill_rounded.rect;
                let (bw, bh) = self.custom_theme_size_px;
                let dst_w = (dst.right - dst.left).max(1.0);
                let dst_h = (dst.bottom - dst.top).max(1.0);
                let crop = compute_cover_crop_rect_with_focus(
                    (bw, bh),
                    dst_w,
                    dst_h,
                    theme_crop.0,
                    theme_crop.1,
                    theme_crop.2,
                );
                self.fill_rounded_custom_theme(
                    canvas,
                    &fill_rounded,
                    &theme_brush,
                    (bw, bh),
                    crop,
                    opacity * 0.96,
                );

                // Light text readability glaze + user-configured dark overlay (0%..100%).
                self.brushes.glass_fill.SetStartPoint(start);
                self.brushes.glass_fill.SetEndPoint(end);
                self.brushes.glass_fill.SetOpacity(opacity * 0.28);
                canvas
                    .ctx
                    .FillRoundedRectangle(&fill_rounded, &self.brushes.glass_fill);
                let dark_alpha = (theme_dark_overlay_pct.min(100) as f32) / 100.0;
                if dark_alpha > 0.005 {
                    self.brushes.bg.SetOpacity(opacity * dark_alpha);
                    canvas.ctx.FillRoundedRectangle(&fill_rounded, &self.brushes.bg);
                }
            } else if has_video_aura && let Some(aura_brush) = &self.artwork_aura_brush {
                // Keep smoked dark base (~0.48-0.56) under aura so white backgrounds do not wash out video colors.
                self.brushes.glass_fill.SetStartPoint(start);
                self.brushes.glass_fill.SetEndPoint(end);
                self.brushes.glass_fill.SetOpacity(opacity * 0.78);
                canvas
                    .ctx
                    .FillRoundedRectangle(&fill_rounded, &self.brushes.glass_fill);

                let dst = fill_rounded.rect;
                let mat = bitmap_rect_transform(0.0, 0.0, 16.0, 10.0, dst);
                aura_brush.SetTransform(&mat);
                aura_brush.SetOpacity(opacity * 0.54);
                canvas.ctx.FillRoundedRectangle(&fill_rounded, aura_brush);
            } else {
                // Preserve full smoked-glass density without aura (Settings/Slim/idle) to prevent glare over white backgrounds.
                self.brushes.glass_fill.SetStartPoint(start);
                self.brushes.glass_fill.SetEndPoint(end);
                self.brushes.glass_fill.SetOpacity(opacity);
                canvas
                    .ctx
                    .FillRoundedRectangle(&fill_rounded, &self.brushes.glass_fill);
            }

            let glow_scale = if has_video_aura { 0.92 } else { 0.24 };
            self.ambient_glow_brush.SetCenter(glow_center);
            self.ambient_glow_brush
                .SetRadiusX((pill.width * 0.62).max(40.0));
            self.ambient_glow_brush
                .SetRadiusY((pill.height * 0.96).max(24.0));
            self.ambient_glow_brush.SetOpacity(opacity * glow_scale);
            canvas
                .ctx
                .FillRoundedRectangle(&fill_rounded, &self.ambient_glow_brush);

            self.brushes.glass_sheen.SetStartPoint(start);
            self.brushes.glass_sheen.SetEndPoint(end);
            self.brushes.glass_sheen.SetOpacity(if has_custom_theme {
                opacity * 0.36
            } else {
                opacity
            });
            canvas
                .ctx
                .FillRoundedRectangle(&fill_rounded, &self.brushes.glass_sheen);

            self.brushes.glass_inner_rim.SetStartPoint(start);
            self.brushes.glass_inner_rim.SetEndPoint(end);
            self.brushes.glass_inner_rim.SetOpacity(if has_custom_theme {
                opacity * 0.45
            } else {
                opacity
            });
            canvas.ctx.DrawRoundedRectangle(
                &inner_rim_rect,
                &self.brushes.glass_inner_rim,
                0.9,
                None,
            );

            if !has_custom_theme {
                self.brushes.glass_edge_shadow.SetOpacity(opacity);
                canvas.ctx.DrawRoundedRectangle(
                    &rounded,
                    &self.brushes.glass_edge_shadow,
                    2.0,
                    None,
                );
            }

            self.brushes.glass_border.SetStartPoint(start);
            self.brushes.glass_border.SetEndPoint(end);
            self.brushes.glass_border.SetOpacity(opacity);
            canvas
                .ctx
                .DrawRoundedRectangle(&rounded, &self.brushes.glass_border, 1.15, None);

            if let Some(alert_brush) = emphasis_border {
                alert_brush.SetOpacity(opacity * 0.85);
                canvas
                    .ctx
                    .DrawRoundedRectangle(&rounded, alert_brush, 1.65, None);
                alert_brush.SetOpacity(1.0);
            }
        }
    }

    fn get_or_create_rounded_geometry(
        &mut self,
        rounded: &D2D1_ROUNDED_RECT,
    ) -> Option<ID2D1Geometry> {
        let key = [
            (rounded.rect.left * 10.0).round() as i32,
            (rounded.rect.top * 10.0).round() as i32,
            (rounded.rect.right * 10.0).round() as i32,
            (rounded.rect.bottom * 10.0).round() as i32,
            (rounded.radiusX * 10.0).round() as i32,
        ];
        if let Some(idx) = self.geom_cache.iter().rposition(|e| e.key == key) {
            if idx + 1 < self.geom_cache.len() {
                let hit = self.geom_cache.remove(idx);
                self.geom_cache.push(hit);
            }
            return self.geom_cache.last().map(|e| e.geom.clone());
        }
        let geom = unsafe { self.d2d_factory.CreateRoundedRectangleGeometry(rounded) }.ok()?;
        let geom_base: ID2D1Geometry = geom.cast().ok()?;
        if self.geom_cache.len() >= MAX_ROUNDED_GEOM_CACHE {
            self.geom_cache.remove(0);
        }
        self.geom_cache.push(CachedRoundedGeometry {
            key,
            geom: geom_base.clone(),
        });
        Some(geom_base)
    }

    unsafe fn fill_rounded_custom_theme(
        &mut self,
        canvas: DrawCanvas<'_>,
        rounded: &D2D1_ROUNDED_RECT,
        theme_brush: &ID2D1BitmapBrush,
        src_size: (u32, u32),
        crop: D2D_RECT_F,
        opacity: f32,
    ) {
        let dst = rounded.rect;
        let wf = src_size.0.max(1) as f32;
        let hf = src_size.1.max(1) as f32;
        let mat = bitmap_rect_transform(crop.left, crop.top, crop.right, crop.bottom, dst);
        unsafe {
            theme_brush.SetTransform(&mat);
            theme_brush.SetOpacity(opacity.clamp(0.0, 1.0));
        }
        let full_cover = crop.left >= -0.5
            && crop.top >= -0.5
            && crop.right <= wf + 0.5
            && crop.bottom <= hf + 0.5;
        if full_cover {
            unsafe {
                canvas.ctx.FillRoundedRectangle(rounded, theme_brush);
                theme_brush.SetOpacity(1.0);
            }
            return;
        }

        let dst_w = (dst.right - dst.left).max(1.0);
        let dst_h = (dst.bottom - dst.top).max(1.0);
        let crop_w = (crop.right - crop.left).max(1.0);
        let crop_h = (crop.bottom - crop.top).max(1.0);
        let img_dst = D2D_RECT_F {
            left: dst.left + (0.0 - crop.left) / crop_w * dst_w,
            top: dst.top + (0.0 - crop.top) / crop_h * dst_h,
            right: dst.left + (wf - crop.left) / crop_w * dst_w,
            bottom: dst.top + (hf - crop.top) / crop_h * dst_h,
        };
        let Some(geom_base) = self.get_or_create_rounded_geometry(rounded) else {
            unsafe {
                canvas.ctx.FillRoundedRectangle(rounded, theme_brush);
                theme_brush.SetOpacity(1.0);
            }
            return;
        };
        let mut layer_params = D2D1_LAYER_PARAMETERS1 {
            contentBounds: dst,
            geometricMask: ManuallyDrop::new(Some(geom_base)),
            maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            maskTransform: Matrix3x2::identity(),
            opacity: 1.0,
            opacityBrush: ManuallyDrop::new(None),
            layerOptions: D2D1_LAYER_OPTIONS1_NONE,
        };
        unsafe {
            canvas.ctx.PushLayer(&layer_params, &self.clip_layer);
            ManuallyDrop::drop(&mut layer_params.geometricMask);
            ManuallyDrop::drop(&mut layer_params.opacityBrush);
            canvas.ctx.FillRectangle(&img_dst, theme_brush);
            canvas.ctx.PopLayer();
            theme_brush.SetOpacity(1.0);
        }
    }

    unsafe fn draw_clipped_contents(
        &mut self,
        canvas: DrawCanvas<'_>,
        input: &RenderFrameInput<'_>,
        effective_alpha: f32,
    ) {
        let (target_w, target_h, target_r, _) = target_dimensions_for_view(
            input.mode,
            input.audio_devices.len(),
            input.media.sessions.len(),
        );
        let need_clip = effective_alpha < 0.995
            || (input.pill.width - target_w).abs() > 0.5
            || (input.pill.height - target_h).abs() > 0.5
            || (input.pill.corner_radius - target_r).abs() > 0.25;

        if need_clip {
            let inner_rounded = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: input.pill.left + 1.0,
                    top: input.pill.top + 1.0,
                    right: input.pill.left + input.pill.width - 1.0,
                    bottom: input.pill.top + input.pill.height - 1.0,
                },
                radiusX: (input.pill.corner_radius - 1.0).max(1.0),
                radiusY: (input.pill.corner_radius - 1.0).max(1.0),
            };

            let Some(geom_base) = self.get_or_create_rounded_geometry(&inner_rounded) else {
                return;
            };

            let mut layer_params = D2D1_LAYER_PARAMETERS1 {
                contentBounds: inner_rounded.rect,
                geometricMask: ManuallyDrop::new(Some(geom_base)),
                maskAntialiasMode: D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                maskTransform: Matrix3x2::identity(),
                opacity: effective_alpha.clamp(0.0, 1.0),
                opacityBrush: ManuallyDrop::new(None),
                layerOptions: D2D1_LAYER_OPTIONS1_NONE,
            };

            unsafe {
                canvas.ctx.PushLayer(&layer_params, &self.clip_layer);
                // Release ManuallyDrop COM refcount immediately after PushLayer to avoid leaks.
                ManuallyDrop::drop(&mut layer_params.geometricMask);
                ManuallyDrop::drop(&mut layer_params.opacityBrush);
            }
        }

        match input.mode {
            IslandMode::Slim => unsafe { self.draw_slim(canvas, input) },
            IslandMode::Compact => unsafe { self.draw_compact(canvas, input) },
            IslandMode::Expanded => unsafe { self.draw_expanded(canvas, input) },
            IslandMode::AntiExpanded => unsafe { self.draw_anti_expanded(canvas, input) },
            IslandMode::AppNotification => unsafe { self.draw_app_notification(canvas, input) },
            IslandMode::AudioDevices => unsafe { self.draw_audio_devices(canvas, input) },
            IslandMode::Notice => unsafe { self.draw_notice(canvas, input) },
            IslandMode::Hidden => {}
        }

        if need_clip {
            unsafe {
                canvas.ctx.PopLayer();
            }
        }
    }

    unsafe fn get_or_create_text_layout(
        &mut self,
        text: &str,
        slot: TextFormatSlot,
        max_w: f32,
        max_h: f32,
    ) -> Option<IDWriteTextLayout> {
        let w_tenth = (max_w * 10.0).round() as i32;
        let h_tenth = (max_h * 10.0).round() as i32;

        if let Some(idx) = self.text_cache.iter().rposition(|e| {
            e.slot == slot && e.w_tenth == w_tenth && e.h_tenth == h_tenth && e.text == text
        }) {
            if idx + 1 < self.text_cache.len() {
                let hit = self.text_cache.remove(idx);
                self.text_cache.push(hit);
            }
            return self.text_cache.last().map(|e| e.layout.clone());
        }

        self.utf16_scratch.clear();
        self.utf16_scratch.extend(text.encode_utf16());
        let format = self.fonts.by_slot(slot);
        let created = unsafe {
            self.dwrite_factory
                .CreateTextLayout(&self.utf16_scratch, format, max_w, max_h)
        }
        .ok()?;
        if self.text_cache.len() >= MAX_TEXT_LAYOUT_CACHE {
            self.text_cache.remove(0);
        }
        self.text_cache.push(TextLayoutCacheEntry {
            slot,
            text: text.to_owned(),
            w_tenth,
            h_tenth,
            layout: created.clone(),
        });
        Some(created)
    }

    unsafe fn measure_text_width(
        &mut self,
        text: &str,
        slot: TextFormatSlot,
        max_w: f32,
        max_h: f32,
    ) -> Option<f32> {
        let layout = unsafe { self.get_or_create_text_layout(text, slot, max_w, max_h) }?;
        let mut metrics = DWRITE_TEXT_METRICS::default();
        unsafe { layout.GetMetrics(&mut metrics) }.ok()?;
        Some(metrics.width)
    }

    unsafe fn draw_text(
        &mut self,
        canvas: DrawCanvas<'_>,
        text: &str,
        slot: TextFormatSlot,
        brush: &ID2D1SolidColorBrush,
        rect: UiRectDip,
    ) {
        if rect.width() <= 1.0 || rect.height() <= 1.0 {
            return;
        }
        let Some(layout) =
            (unsafe { self.get_or_create_text_layout(text, slot, rect.width(), rect.height()) })
        else {
            return;
        };

        unsafe {
            canvas.ctx.DrawTextLayout(
                Vector2 {
                    X: rect.left,
                    Y: rect.top + 0.6,
                },
                &layout,
                &self.brushes.text_shadow,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
            canvas.ctx.DrawTextLayout(
                Vector2 {
                    X: rect.left,
                    Y: rect.top,
                },
                &layout,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
    }
}

fn create_text_formats(factory: &IDWriteFactory) -> windows::core::Result<TextFormats> {
    Ok(TextFormats {
        title: make_format(
            factory,
            14.2,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            DWRITE_WORD_WRAPPING_NO_WRAP,
        )?,
        subtitle: make_format(
            factory,
            12.0,
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            DWRITE_WORD_WRAPPING_NO_WRAP,
        )?,
        body_left: make_format(
            factory,
            12.0,
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_NEAR,
            DWRITE_WORD_WRAPPING_WRAP,
        )?,
        compact: make_format(
            factory,
            12.2,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            DWRITE_WORD_WRAPPING_NO_WRAP,
        )?,
        compact_sub: make_format(
            factory,
            10.8,
            DWRITE_FONT_WEIGHT_NORMAL,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            DWRITE_WORD_WRAPPING_NO_WRAP,
        )?,
        button: make_format(
            factory,
            12.2,
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            DWRITE_WORD_WRAPPING_NO_WRAP,
        )?,
        button_center: make_format(
            factory,
            12.2,
            DWRITE_FONT_WEIGHT_SEMI_BOLD,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            DWRITE_WORD_WRAPPING_NO_WRAP,
        )?,
        small: make_format(
            factory,
            11.2,
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_CENTER,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            DWRITE_WORD_WRAPPING_NO_WRAP,
        )?,
        small_left: make_format(
            factory,
            11.2,
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            DWRITE_WORD_WRAPPING_NO_WRAP,
        )?,
        small_right: make_format(
            factory,
            11.2,
            DWRITE_FONT_WEIGHT_MEDIUM,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
            DWRITE_WORD_WRAPPING_NO_WRAP,
        )?,
    })
}

fn make_format(
    factory: &IDWriteFactory,
    size: f32,
    weight: windows::Win32::Graphics::DirectWrite::DWRITE_FONT_WEIGHT,
    align: DWRITE_TEXT_ALIGNMENT,
    paragraph_align: DWRITE_PARAGRAPH_ALIGNMENT,
    wrapping: DWRITE_WORD_WRAPPING,
) -> windows::core::Result<IDWriteTextFormat> {
    let family = to_wide_null("Segoe UI Variable Text");
    let locale = to_wide_null("vi-VN");
    let fmt = unsafe {
        factory.CreateTextFormat(
            PCWSTR(family.as_ptr()),
            None,
            weight,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            PCWSTR(locale.as_ptr()),
        )
    }?;

    unsafe {
        fmt.SetTextAlignment(align)?;
        fmt.SetParagraphAlignment(paragraph_align)?;
        fmt.SetWordWrapping(wrapping)?;
        let trimming_sign: IDWriteInlineObject = factory.CreateEllipsisTrimmingSign(&fmt)?;
        let trimming = DWRITE_TRIMMING {
            granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
            delimiter: 0,
            delimiterCount: 0,
        };
        fmt.SetTrimming(&trimming, &trimming_sign)?;
    }
    Ok(fmt)
}

fn mode_content_reveal_alpha(pill: PillRectDip, mode: IslandMode, target_h: f32) -> f32 {
    match mode {
        IslandMode::Hidden => 0.0,
        IslandMode::Slim => {
            let w_fade = ((235.0 - pill.width) / 55.0).clamp(0.0, 1.0);
            let h_fade = ((46.0 - pill.height) / 18.0).clamp(0.0, 1.0);
            w_fade.min(h_fade)
        }
        IslandMode::Compact => {
            let w_fade = ((pill.width - 176.0) / 72.0).clamp(0.0, 1.0);
            let h_fade = ((88.0 - pill.height) / 42.0).clamp(0.0, 1.0);
            w_fade.min(h_fade)
        }
        IslandMode::Expanded | IslandMode::AntiExpanded | IslandMode::Notice => {
            let grow_fade = ((pill.height - 58.0) / 52.0).clamp(0.0, 1.0);
            let shrink_fade = ((260.0 - pill.height) / 60.0).clamp(0.0, 1.0);
            grow_fade.min(shrink_fade)
        }
        IslandMode::AudioDevices | IslandMode::AppNotification => {
            let start = (target_h * 0.45).min(120.0);
            let span = (target_h * 0.35).max(36.0);
            ((pill.height - start) / span).clamp(0.0, 1.0)
        }
    }
}

fn virtual_pill_anchored(
    pill: PillRectDip,
    target_w: f32,
    target_h: f32,
    center_y: bool,
) -> PillRectDip {
    let top = if center_y {
        pill.top + ((pill.height - target_h) * 0.5).clamp(-10.0, 0.0)
    } else {
        pill.top
    };
    PillRectDip {
        left: pill.left + (pill.width - target_w) * 0.5,
        top,
        width: target_w,
        height: target_h,
        corner_radius: pill.corner_radius,
    }
}
