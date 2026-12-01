use std::fs;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant, WICBitmapPaletteTypeMedianCut,
    WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR, FileOpenDialog, IFileOpenDialog,
    SIGDN_FILESYSPATH,
};
use windows::core::{Interface, PCWSTR};

use crate::config::app_data_dir;
use crate::media::{DecodedArtwork, compute_scaled_dimensions};
use crate::tray::to_wide_null;

const MAX_THEME_FILE_BYTES: u64 = 25 * 1024 * 1024;
const THEME_BG_MAX_DIM_PX: u32 = 240;
const THEME_PREVIEW_MAX_DIM_PX: u32 = 112;

#[derive(Debug, Clone)]
pub struct CustomThemeAssets {
    pub file_name: String,
    pub base_bg: DecodedArtwork,
    pub preview: DecodedArtwork,
}

pub fn blur_theme_artwork(base: &DecodedArtwork, blur_px: u8) -> DecodedArtwork {
    let mut out = base.clone();
    let clamped = blur_px.min(28);
    if clamped == 0 {
        return out;
    }
    let radius = ((clamped as f32 * 0.52).round() as usize).clamp(1, 15);
    box_blur_bgra(&mut out, radius);
    box_blur_bgra(&mut out, (radius * 4 / 5).max(1));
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

    // Chỉ nạp từ bản sao đã nằm trong thư mục dữ liệu của ứng dụng, không giữ đường dẫn gốc.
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
    let preview = decode_scaled_bgra_wic(&wic, &bytes, THEME_PREVIEW_MAX_DIM_PX)?;
    let base_bg = decode_scaled_bgra_wic(&wic, &bytes, THEME_BG_MAX_DIM_PX)?;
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
    let max_x = (w - 1) as isize;
    let max_y = (h - 1) as isize;

    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let (mut sb, mut sg, mut sr, mut sa, mut cnt) = (0_u32, 0_u32, 0_u32, 0_u32, 0_u32);
            for dx in -r..=r {
                let sx = (x as isize + dx).clamp(0, max_x) as usize;
                let i = (row + sx) * 4;
                sb += art.bgra[i] as u32;
                sg += art.bgra[i + 1] as u32;
                sr += art.bgra[i + 2] as u32;
                sa += art.bgra[i + 3] as u32;
                cnt += 1;
            }
            let out = (row + x) * 4;
            tmp[out] = (sb / cnt) as u8;
            tmp[out + 1] = (sg / cnt) as u8;
            tmp[out + 2] = (sr / cnt) as u8;
            tmp[out + 3] = (sa / cnt) as u8;
        }
    }

    for y in 0..h {
        for x in 0..w {
            let (mut sb, mut sg, mut sr, mut sa, mut cnt) = (0_u32, 0_u32, 0_u32, 0_u32, 0_u32);
            for dy in -r..=r {
                let sy = (y as isize + dy).clamp(0, max_y) as usize;
                let i = (sy * w + x) * 4;
                sb += tmp[i] as u32;
                sg += tmp[i + 1] as u32;
                sr += tmp[i + 2] as u32;
                sa += tmp[i + 3] as u32;
                cnt += 1;
            }
            let out = (y * w + x) * 4;
            art.bgra[out] = (sb / cnt) as u8;
            art.bgra[out + 1] = (sg / cnt) as u8;
            art.bgra[out + 2] = (sr / cnt) as u8;
            art.bgra[out + 3] = (sa / cnt) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};

    #[test]
    fn install_and_clear_theme_copies_to_app_data_without_keeping_original_path() {
        let com_ok = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let src_dir = std::env::temp_dir().join("wdi_theme_src_test");
        let _ = fs::create_dir_all(&src_dir);
        let src_file = src_dir.join("external_wallpaper_pic.png");

        // Tạo ảnh PNG 4x4 tối giản hợp lệ bằng WIC.
        let wic: IWICImagingFactory =
            unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
                .expect("WIC factory");
        {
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

        // Xóa ảnh nguồn ban đầu, ảnh theme đã copy vào data dir vẫn tải được bình thường.
        let _ = fs::remove_file(&src_file);
        let _ = fs::remove_dir_all(&src_dir);
        let reloaded = load_custom_theme_assets(&assets.file_name).expect("reload local copy");
        assert_eq!(reloaded.preview.width, 4);

        remove_custom_theme_file(Some(&assets.file_name));
        assert!(load_custom_theme_assets(&assets.file_name).is_none());

        if com_ok {
            unsafe { CoUninitialize() };
        }
    }
}
