use std::fs;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeMedianCut,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FileOpenDialog, IFileOpenDialog,
    SIGDN_FILESYSPATH,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HICON, IMAGE_ICON, LR_DEFAULTCOLOR, LR_SHARED, LoadImageW,
};
use windows::core::{Interface, PCWSTR};

use crate::config::app_data_dir;
use crate::media::{DecodedArtwork, compute_scaled_dimensions};
use crate::tray::{IDI_APP_ICON, to_wide_null};

const MAX_THEME_FILE_BYTES: u64 = 25 * 1024 * 1024;
const THEME_BG_MAX_DIM_PX: u32 = 1024;
const THEME_PREVIEW_MAX_DIM_PX: u32 = 320;

#[derive(Debug, Clone)]
pub struct CustomThemeAssets {
    pub file_name: String,
    pub base_bg: DecodedArtwork,
    pub preview: DecodedArtwork,
}

pub fn load_embedded_app_icon() -> Option<DecodedArtwork> {
    let hmod = unsafe { GetModuleHandleW(None) }.ok()?;
    let handle = unsafe {
        LoadImageW(
            Some(hmod.into()),
            PCWSTR(IDI_APP_ICON as usize as *const u16),
            IMAGE_ICON,
            48,
            48,
            LR_DEFAULTCOLOR | LR_SHARED,
        )
    }
    .ok()?;
    let hicon = HICON(handle.0);
    if hicon.is_invalid() {
        return None;
    }
    let wic: IWICImagingFactory =
        unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let bmp = unsafe { wic.CreateBitmapFromHICON(hicon) }.ok()?;
    let (mut w, mut h) = (0_u32, 0_u32);
    unsafe { bmp.GetSize(&mut w, &mut h) }.ok()?;
    if w == 0 || h == 0 {
        return None;
    }
    let source: IWICBitmapSource = bmp.cast().ok()?;
    let converter = unsafe { wic.CreateFormatConverter() }.ok()?;
    unsafe {
        converter.Initialize(
            &source,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeMedianCut,
        )
    }
    .ok()?;
    let stride = w.checked_mul(4)?;
    let len = (stride as usize).checked_mul(h as usize)?;
    let mut bgra = vec![0_u8; len];
    unsafe { converter.CopyPixels(std::ptr::null(), stride, &mut bgra) }.ok()?;
    Some(DecodedArtwork {
        width: w,
        height: h,
        bgra,
    })
}

pub fn blur_theme_artwork(base: &DecodedArtwork, blur_px: u8) -> DecodedArtwork {
    let mut out = base.clone();
    let clamped = blur_px.min(28);
    if clamped == 0 {
        return out;
    }
    let radius = ((clamped as f32 * 0.45).round() as usize).clamp(1, 13);
    box_blur_bgra(&mut out, radius);
    if clamped >= 6 {
        box_blur_bgra(&mut out, (radius * 3 / 4).max(1));
    }
    out
}

pub fn pick_theme_image_dialog(owner: HWND) -> Option<PathBuf> {
    let dialog: IFileOpenDialog =
        unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let title_w = to_wide_null("Chọn ảnh nền cho Dynamic Island");
    let filter_name = to_wide_null("Ảnh nền (JPG, PNG)");
    let filter_spec = to_wide_null("*.jpg;*.jpeg;*.png");
    let specs = [COMDLG_FILTERSPEC {
        pszName: PCWSTR(filter_name.as_ptr()),
        pszSpec: PCWSTR(filter_spec.as_ptr()),
    }];

    unsafe {
        let mut opts = dialog.GetOptions().ok()?;
        opts |= FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_NOCHANGEDIR;
        let _ = dialog.SetOptions(opts);
        let _ = dialog.SetTitle(PCWSTR(title_w.as_ptr()));
        let _ = dialog.SetFileTypes(&specs);
        let _ = dialog.SetFileTypeIndex(1);

        if dialog.Show(Some(owner)).is_err() {
            return None;
        }
        let result = dialog.GetResult().ok()?;
        let pwstr = result.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let chosen = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.0.cast()));
        chosen.map(PathBuf::from)
    }
}

pub fn install_custom_theme_from_path(src: &Path) -> Option<CustomThemeAssets> {
    if !src.is_file() {
        return None;
    }
    let meta = fs::metadata(src).ok()?;
    if meta.len() == 0 || meta.len() > MAX_THEME_FILE_BYTES {
        return None;
    }

    let ext = src.extension()?.to_string_lossy().to_ascii_lowercase();
    let local_name = match ext.as_str() {
        "png" => "theme-bg.png",
        "jpg" | "jpeg" => "theme-bg.jpg",
        _ => return None,
    };

    let data_dir = app_data_dir()?;
    fs::create_dir_all(&data_dir).ok()?;
    remove_existing_theme_files(&data_dir);

    let dest = data_dir.join(local_name);
    fs::copy(src, &dest).ok()?;

    // Load only from the internal copy in app data; never retain the original source path.
    let loaded = load_custom_theme_assets(local_name);
    if loaded.is_none() {
        let _ = fs::remove_file(&dest);
    }
    loaded
}

pub fn remove_custom_theme_file(file_name: Option<&str>) {
    let Some(data_dir) = app_data_dir() else {
        return;
    };
    if let Some(name) = file_name
        && is_safe_theme_filename(name)
    {
        let _ = fs::remove_file(data_dir.join(name));
    }
    remove_existing_theme_files(&data_dir);
}

pub fn load_custom_theme_assets(file_name: &str) -> Option<CustomThemeAssets> {
    if !is_safe_theme_filename(file_name) {
        return None;
    }
    let data_dir = app_data_dir()?;
    let path = data_dir.join(file_name);
    if !path.is_file() {
        return None;
    }
    let meta = fs::metadata(&path).ok()?;
    if meta.len() == 0 || meta.len() > MAX_THEME_FILE_BYTES {
        return None;
    }
    let bytes = fs::read(&path).ok()?;
    let wic: IWICImagingFactory =
        unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let base_bg = decode_scaled_bgra_wic(&wic, &bytes, THEME_BG_MAX_DIM_PX)?;
    let preview = if base_bg.width.max(base_bg.height) > THEME_PREVIEW_MAX_DIM_PX {
        decode_scaled_bgra_wic(&wic, &bytes, THEME_PREVIEW_MAX_DIM_PX)?
    } else {
        base_bg.clone()
    };
    Some(CustomThemeAssets {
        file_name: file_name.to_string(),
        base_bg,
        preview,
    })
}

fn is_safe_theme_filename(name: &str) -> bool {
    let t = name.trim();
    if t.is_empty() || t.contains('\\') || t.contains('/') || t.contains(':') || t.contains("..") {
        return false;
    }
    let lower = t.to_ascii_lowercase();
    lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".jpeg")
}

fn remove_existing_theme_files(dir: &Path) {
    for candidate in ["theme-bg.png", "theme-bg.jpg", "theme-bg.jpeg"] {
        let p = dir.join(candidate);
        if p.is_file() {
            let _ = fs::remove_file(p);
        }
    }
}

fn decode_scaled_bgra_wic(
    wic: &IWICImagingFactory,
    bytes: &[u8],
    max_dim: u32,
) -> Option<DecodedArtwork> {
    let mem_stream = unsafe { wic.CreateStream() }.ok()?;
    unsafe { mem_stream.InitializeFromMemory(bytes) }.ok()?;
    let decoder = unsafe {
        wic.CreateDecoderFromStream(&mem_stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
    }
    .ok()?;
    let frame = unsafe { decoder.GetFrame(0) }.ok()?;
    let (mut src_w, mut src_h) = (0_u32, 0_u32);
    unsafe { frame.GetSize(&mut src_w, &mut src_h) }.ok()?;
    if src_w == 0 || src_h == 0 {
        return None;
    }

    let (dst_w, dst_h) = compute_scaled_dimensions(src_w, src_h, max_dim);
    let source: IWICBitmapSource = if dst_w != src_w || dst_h != src_h {
        let scaler = unsafe { wic.CreateBitmapScaler() }.ok()?;
        unsafe { scaler.Initialize(&frame, dst_w, dst_h, WICBitmapInterpolationModeFant) }.ok()?;
        scaler.cast().ok()?
    } else {
        frame.cast().ok()?
    };

    let converter = unsafe { wic.CreateFormatConverter() }.ok()?;
    unsafe {
        converter.Initialize(
            &source,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeMedianCut,
        )
    }
    .ok()?;

    let stride = dst_w.checked_mul(4)?;
    let buf_len = (stride as usize).checked_mul(dst_h as usize)?;
    let mut bgra = vec![0_u8; buf_len];
    unsafe { converter.CopyPixels(std::ptr::null(), stride, &mut bgra) }.ok()?;
    Some(DecodedArtwork {
        width: dst_w,
        height: dst_h,
        bgra,
    })
}

pub fn box_blur_bgra(art: &mut DecodedArtwork, radius: usize) {
    let w = art.width as usize;
    let h = art.height as usize;
    if w == 0 || h == 0 || radius == 0 || art.bgra.len() < w * h * 4 {
        return;
    }
    let mut tmp = vec![0_u8; w * h * 4];
    let r = radius as isize;
    let denom = (radius * 2 + 1) as u32;
    let max_x = (w - 1) as isize;
    let max_y = (h - 1) as isize;

    for y in 0..h {
        let row = y * w;
        let (mut sb, mut sg, mut sr, mut sa) = (0_u32, 0_u32, 0_u32, 0_u32);
        for k in -r..=r {
            let sx = k.clamp(0, max_x) as usize;
            let i = (row + sx) * 4;
            sb += art.bgra[i] as u32;
            sg += art.bgra[i + 1] as u32;
            sr += art.bgra[i + 2] as u32;
            sa += art.bgra[i + 3] as u32;
        }
        let out0 = row * 4;
        tmp[out0] = (sb / denom) as u8;
        tmp[out0 + 1] = (sg / denom) as u8;
        tmp[out0 + 2] = (sr / denom) as u8;
        tmp[out0 + 3] = (sa / denom) as u8;
        for x in 1..w {
            let out_i = (row + (x as isize - 1 - r).clamp(0, max_x) as usize) * 4;
            let in_i = (row + (x as isize + r).clamp(0, max_x) as usize) * 4;
            sb = sb + art.bgra[in_i] as u32 - art.bgra[out_i] as u32;
            sg = sg + art.bgra[in_i + 1] as u32 - art.bgra[out_i + 1] as u32;
            sr = sr + art.bgra[in_i + 2] as u32 - art.bgra[out_i + 2] as u32;
            sa = sa + art.bgra[in_i + 3] as u32 - art.bgra[out_i + 3] as u32;
            let out = (row + x) * 4;
            tmp[out] = (sb / denom) as u8;
            tmp[out + 1] = (sg / denom) as u8;
            tmp[out + 2] = (sr / denom) as u8;
            tmp[out + 3] = (sa / denom) as u8;
        }
    }

    for x in 0..w {
        let (mut sb, mut sg, mut sr, mut sa) = (0_u32, 0_u32, 0_u32, 0_u32);
        for k in -r..=r {
            let sy = k.clamp(0, max_y) as usize;
            let i = (sy * w + x) * 4;
            sb += tmp[i] as u32;
            sg += tmp[i + 1] as u32;
            sr += tmp[i + 2] as u32;
            sa += tmp[i + 3] as u32;
        }
        let out0 = x * 4;
        art.bgra[out0] = (sb / denom) as u8;
        art.bgra[out0 + 1] = (sg / denom) as u8;
        art.bgra[out0 + 2] = (sr / denom) as u8;
        art.bgra[out0 + 3] = (sa / denom) as u8;
        for y in 1..h {
            let out_i = ((y as isize - 1 - r).clamp(0, max_y) as usize * w + x) * 4;
            let in_i = ((y as isize + r).clamp(0, max_y) as usize * w + x) * 4;
            sb = sb + tmp[in_i] as u32 - tmp[out_i] as u32;
            sg = sg + tmp[in_i + 1] as u32 - tmp[out_i + 1] as u32;
            sr = sr + tmp[in_i + 2] as u32 - tmp[out_i + 2] as u32;
            sa = sa + tmp[in_i + 3] as u32 - tmp[out_i + 3] as u32;
            let out = (y * w + x) * 4;
            art.bgra[out] = (sb / denom) as u8;
            art.bgra[out + 1] = (sg / denom) as u8;
            art.bgra[out + 2] = (sr / denom) as u8;
            art.bgra[out + 3] = (sa / denom) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};

    #[test]
    fn install_and_clear_theme_copies_to_app_data_without_keeping_original_path() {
        struct ComTestGuard(bool);
        impl Drop for ComTestGuard {
            fn drop(&mut self) {
                if self.0 {
                    unsafe { CoUninitialize() };
                }
            }
        }
        let _com = ComTestGuard(unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok());
        let src_dir = std::env::temp_dir().join("wdi_theme_src_test");
        let _ = fs::create_dir_all(&src_dir);
        let src_file = src_dir.join("external_wallpaper_pic.png");

        // Generate a minimal valid 4x4 PNG using WIC.
        {
            let wic: IWICImagingFactory =
                unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
                    .expect("WIC factory");
            let file_w = to_wide_null(&src_file.to_string_lossy());
            let stream = unsafe { wic.CreateStream() }.expect("stream");
            unsafe { stream.InitializeFromFilename(PCWSTR(file_w.as_ptr()), 0x40000000) }
                .expect("open write stream");
            let encoder = unsafe {
                wic.CreateEncoder(
                    &windows::Win32::Graphics::Imaging::GUID_ContainerFormatPng,
                    std::ptr::null(),
                )
            }
            .expect("png encoder");
            unsafe {
                encoder.Initialize(&stream, windows::Win32::Graphics::Imaging::WICBitmapEncoderNoCache)
            }
            .expect("init encoder");
            let mut frame = None;
            let mut bag = None;
            unsafe { encoder.CreateNewFrame(&mut frame, &mut bag) }.expect("new frame");
            let frame = frame.expect("frame");
            unsafe { frame.Initialize(bag.as_ref()) }.expect("init frame");
            unsafe { frame.SetSize(4, 4) }.expect("set size");
            let mut fmt = GUID_WICPixelFormat32bppPBGRA;
            unsafe { frame.SetPixelFormat(&mut fmt) }.expect("set fmt");
            let px = vec![240_u8; 4 * 4 * 4];
            unsafe { frame.WritePixels(4, 16, &px) }.expect("write pixels");
            unsafe { frame.Commit() }.expect("commit frame");
            unsafe { encoder.Commit() }.expect("commit encoder");
        }

        let assets = install_custom_theme_from_path(&src_file).expect("install theme");
        assert_eq!(assets.file_name, "theme-bg.png");
        assert!(!assets.file_name.contains('\\'));
        assert!(!assets.file_name.contains("external_wallpaper_pic"));

        // After deleting the original source image, the copied theme image in app data still loads normally.
        let _ = fs::remove_file(&src_file);
        let _ = fs::remove_dir_all(&src_dir);
        let reloaded = load_custom_theme_assets(&assets.file_name).expect("reload local copy");
        assert_eq!(reloaded.preview.width, 4);

        remove_custom_theme_file(Some(&assets.file_name));
        assert!(load_custom_theme_assets(&assets.file_name).is_none());
    }

    #[test]
    fn high_res_scale_and_sliding_blur_preserve_sharpness_at_zero() {
        assert_eq!(
            compute_scaled_dimensions(1920, 1080, THEME_BG_MAX_DIM_PX),
            (1024, 576)
        );
        assert_eq!(
            compute_scaled_dimensions(1920, 1080, THEME_PREVIEW_MAX_DIM_PX),
            (320, 180)
        );
        let base = DecodedArtwork {
            width: 5,
            height: 5,
            bgra: (0..25)
                .flat_map(|i| {
                    let v = if i == 12 { 255 } else { 20 };
                    [v, v, v, 255]
                })
                .collect(),
        };
        let sharp = blur_theme_artwork(&base, 0);
        assert_eq!(sharp.bgra[12 * 4], 255);
        assert_eq!(sharp.bgra[0], 20);

        let blurred = blur_theme_artwork(&base, 8);
        assert!(blurred.bgra[12 * 4] < 255);
        assert!(blurred.bgra[12 * 4] >= blurred.bgra[0]);
    }
}
