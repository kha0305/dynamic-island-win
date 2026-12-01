# KẾ HOẠCH KIẾN TRÚC: CỬA SỔ CÀI ĐẶT ĐỘC LẬP (`detached-settings-window`)

- **Slug:** `detached-settings-window`
- **Đặc tả:** [spec.md](spec.md)
- **Trạng thái:** Chờ người dùng duyệt Plan (Phase 4) — chỉ triển khai local để test trước khi đẩy Git.

---

## 1. Thiết kế kỹ thuật cốt lõi

### A. Tái sử dụng tài nguyên GPU từ `IslandRenderer` (Single Device, Lazy Surface)
Trên một UI thread chỉ cho phép một `DispatcherQueueController`. Do đó `IslandRenderer` chia sẻ cùng `ID3D11Device`, `ID2D1Device`, `ID2D1DeviceContext`, `IDWriteFactory`, `BrushPalette`, `TextFormats`, `IconGeometries`, `custom_theme_preview_brush` và `notif_icons` cho cả hai cửa sổ:

```text
IslandRenderer (Single D3D11 / D2D / DirectWrite / Compositor trên UI thread)
  ├── comp_host: CompositionHost (gắn với island_hwnd, 1040 x 320 DIP)
  └── settings_host: Option<DetachedSurfaceHost> (chỉ tạo khi mở cửa sổ Cài đặt)
        ├── WinRtGlass: DesktopWindowTarget(settings_hwnd) + ContainerVisual
        │     + WinRtBackdropLayer (HostBackdropBrush -> Saturation -> GaussianBlur)
        │     + CompositionDrawingSurface (kích thước cửa sổ động theo Maximize rcWork / Restore 720x520 * dpi_scale)
        └── DirectCompFallback: IDCompositionTarget(settings_hwnd) + IDXGISwapChain1
```

- Khi đóng cửa sổ Cài đặt (`WM_CLOSE` / `Esc` / chuột phải đảo): gọi `renderer.detach_settings_host()` + `DestroyWindow(settings_hwnd)` -> giải phóng hoàn toàn `CompositionDrawingSurface`, `DesktopWindowTarget` và bộ nhớ bề mặt cửa sổ Settings.
- Khi mở lại: tạo `settings_hwnd` (`WS_POPUP | WS_CLIPCHILDREN | WS_MAXIMIZEBOX | WS_THICKFRAME`, `WS_EX_APPWINDOW` để nhận `WM_KEYDOWN(VK_ESCAPE)` và `SW_SHOWMAXIMIZED` mặc định theo `rcWork`, gắn `load_app_icon_for_window`) + gọi `renderer.attach_settings_host(settings_hwnd, win_w_px, win_h_px)` và vẽ ngay khung đầu tiên.
- **Chặn che Taskbar khi Maximize:** Xử lý `WM_GETMINMAXINFO` bằng `MonitorFromWindow(..., MONITOR_DEFAULTTONEAREST)` + `GetMonitorInfoW` gán `ptMaxPosition` / `ptMaxSize` theo `mi.rcWork` (giống chuẩn cửa sổ borderless Windows 11); đồng thời xử lý `WM_SIZE` (gọi `resize_settings_host`) và `WM_NCLBUTTONDBLCLK` trên thanh tiêu đề để chuyển đổi `Maximize` <-> `Restore`.

### B. Tương tác Windows chuẩn (Kéo cửa sổ mượt & Slider không reentrancy)
- `settings_window_proc` dùng một struct con trỏ riêng (`SettingsWindowBridge` hoặc gửi thẳng thao tác về `WindowController` thông qua con trỏ `main_hwnd` / `GWLP_USERDATA` trỏ tới `Rc<RefCell<WindowController>>`?):
  - **Giải pháp an toàn không chồng mượn `&mut`:** Tạo một `Rc<RefCell<WindowController>>` hoặc lưu con trỏ tới một state chung, NHƯNG đơn giản và sạch nhất trên cùng một UI thread là dùng `SetWindowLongPtrW(settings_hwnd, GWLP_USERDATA, controller_ptr)` giống `island_hwnd` và đảm bảo mọi lời gọi từ `settings_window_proc` không bao giờ lồng nhau với `island_hwnd` trong cùng frame (vì cửa sổ modal `IFileOpenDialog` vẫn thoát borrow `&mut WindowController` trước khi gọi, giống quy chuẩn `GEMINI.md`).
  - **Kéo cửa sổ tự do:** Trong `WM_NCHITTEST` của `settings_hwnd`, nếu con trỏ nằm trong thanh tiêu đề (`0..44 DIP`) và **không** trùng nút `Ẩn tạm đảo` hoặc nút `Đóng (X)` -> trả về `HTCAPTION` để Windows quản lý kéo thả cửa sổ mượt ở tốc độ gốc màn hình.
  - **Cuộn nội dung tab (`WM_MOUSEWHEEL`):** Dùng `scroll_offset_dip` kẹp theo `[0.0, max_scroll]`; reset `scroll_offset_dip = 0.0` khi đổi tab; vẽ nội dung cột phải qua `PushAxisAlignedClip` (hoặc `clip_layer`) để không tràn vào thanh tiêu đề hay viền bo tròn.

### C. Bố cục dữ liệu & Trạng thái mới (`src/state/`)
- Xóa `IslandMode::Settings` (hoặc gỡ khỏi các nhánh kích thước/vẽ của viên thuốc chính).
- Giảm `MAX_SURFACE_HEIGHT_DIP` trong [src/state/mod.rs](../../src/state/mod.rs) từ `676.0` xuống **`320.0`** (vẫn đủ cho `Expanded` `194 DIP`, `AudioDevices` `293 DIP`, `Shelf` tối đa `280+ DIP`).
  - Bổ sung:
    - `SettingsTab` (`Display`, `HudAudio`, `Notifications`, `Theme`, `AntiSystem`)
    - `ThemePreviewMode` (`All`, `Compact`, `Expanded`, `Notification`, `Anti`, `Hud`, `AudioDevices`)
    - `DetachedSettingsState` (`open: bool`, `tab: SettingsTab`, `theme_preview_mode: ThemePreviewMode`, `scroll_dip: f32`, `max_scroll_dip: f32`, `hovered_action: Option<UiAction>`, `pressed_action: Option<UiAction>`, `dragging_slider: Option<UiAction>`)
    - Các `UiAction` mới phục vụ cửa sổ Cài đặt: `SelectSettingsTab(SettingsTab)`, `SelectThemePreview(ThemePreviewMode)`, `CloseSettingsWindow`, `SelectMonitor(usize)`, `ToggleAppNotification(usize)` (lưu theo `known_apps[idx].aumid`).

---

## 2. Danh sách tệp dự kiến tạo mới / sửa đổi

| Tệp | Vai trò & Thay đổi dự kiến |
| :--- | :--- |
| [Cargo.toml](../../Cargo.toml) & [Cargo.lock](../../Cargo.lock) | Nâng phiên bản lên `0.4.0` (chỉ kiểm chứng local trước, chưa push Git). |
| [src/state/mod.rs](../../src/state/mod.rs) | Gỡ `IslandMode::Settings`, giảm `MAX_SURFACE_HEIGHT_DIP = 320.0`, bổ sung `SettingsTab`, `ThemePreviewMode`, `DetachedSettingsState` (gồm `width_dip`, `height_dip`, `maximized`), `SETTINGS_RESTORE_W_DIP = 720.0`, `SETTINGS_RESTORE_H_DIP = 520.0` và các biến thể `UiAction` cho Tab/Preview/MaximizeRestore/Đóng/Chọn màn hình/Bật tắt thông báo từng app. |
| [src/state/animator.rs](../../src/state/animator.rs) | Bỏ kích thước `IslandMode::Settings` khỏi `target_dimensions_for_mode` và `target_top_for_mode`. |
| [src/state/hitboxes.rs](../../src/state/hitboxes.rs) | Thay `fill_settings_hitboxes` (dạng pill dọc) bằng hệ thống hitbox co giãn theo `(win_w, win_h)` cho cửa sổ Cài đặt 2 cột: thanh tiêu đề (`Ẩn tạm`, `Phóng to/Thu nhỏ`, `Đóng`), 5 tab cột trái, nút `Thoát ứng dụng`, và hitbox cột phải theo từng `SettingsTab` + `scroll_dip` (gồm nút chọn dạng Preview trong Tab `Theme ảnh`). |
| [src/renderer/compositor.rs](../../src/renderer/compositor.rs) | Tách logic khởi tạo `DesktopWindowTarget` + `WinRtBackdropLayer` + `CompositionDrawingSurface` để tái sử dụng cho `DetachedSurfaceHost` trên `settings_hwnd` dùng chung `Compositor`, `CompositionGraphicsDevice`, `ID2D1Device`, `IDXGIFactory6` và hỗ trợ `resize` khi Maximize/Restore. |
| [src/renderer/mod.rs](../../src/renderer/mod.rs) | Thêm trường `settings_host: Option<DetachedSurfaceHost>`, phương thức `attach_settings_host` / `detach_settings_host` / `resize_settings_host` / `render_settings_window`; gỡ nhánh vẽ `IslandMode::Settings` khỏi `render_frame`. |
| [src/renderer/settings_views.rs](../../src/renderer/settings_views.rs) | Thiết kế lại hoàn toàn hàm vẽ `draw_detached_settings` co giãn responsive theo `(win_w, win_h)`: thanh tiêu đề Liquid Glass (`Ẩn tạm`, `Maximize/Restore`, `Đóng`), cột tab trái 5 mục + nút `Thoát ứng dụng`, và 5 trang nội dung chi tiết (`Hiển thị`, `HUD & Âm thanh`, `Thông báo` có icon app + switch, `Theme ảnh` có **vùng hiển thị Preview lớn trên nền mẫu sáng/tối** cho tất cả các dạng ngay phía trên 2 công tắc + 2 thanh trượt, `Anti & Hệ thống`) có clipping khi cuộn. |
| [src/window/settings_win.rs](../../src/window/settings_win.rs) *(tạo mới)* | Đăng ký lớp cửa sổ `WinDynamicIslandSettingsClass`, quản lý vòng đời lazy `open_settings_window` (mở mặc định `SW_SHOWMAXIMIZED` theo `rcWork`) / `close_settings_window` / `toggle_settings_window`, `settings_window_proc` (`WM_GETMINMAXINFO` theo `rcWork`, `WM_SIZE` resize surface, `WM_NCHITTEST -> HTCAPTION` khi không Maximize, `WM_NCLBUTTONDBLCLK` bật/tắt Maximize, `WM_KEYDOWN(VK_ESCAPE)`, `WM_MOUSEMOVE`, `WM_LBUTTONDOWN`/`UP` + `SetCapture` cho thanh trượt, `WM_MOUSEWHEEL` cuộn tab, `WM_DPICHANGED`, `WM_CLOSE`). |
| [src/window/mod.rs](../../src/window/mod.rs), [modes.rs](../../src/window/modes.rs), [input.rs](../../src/window/input.rs), [workers.rs](../../src/window/workers.rs) | Điều hướng `OpenSettings` và `handle_right_click` sang `toggle_settings_window` / `open_settings_window`; khi đang mở cửa sổ Settings thì đảo chính thu về chế độ bình thường (`Compact`/`Slim`) và vẽ lại cả hai cửa sổ khi config/media/device/known_apps thay đổi; giải phóng `settings_hwnd` sạch trong `WM_DESTROY`. |
| [src/tray.rs](../../src/tray.rs) | Cập nhật nhãn `"Cài đặt"` / `"Cài đặt nhanh"` mở/đưa cửa sổ Cài đặt lên trước. |
| `*tests.rs` | Cập nhật và bổ sung test hitbox cửa sổ Cài đặt 5 tab ở cả `Restore (720 x 520)` lẫn `Maximize (1920 x 1032)`, test `MAX_SURFACE_HEIGHT_DIP == 320.0`, test `DetachedSettingsState` cuộn/chuyển tab/chuyển chế độ Preview, test mở/đóng/toggle chuột phải & `WM_GETMINMAXINFO` Win32 `HWND` thật. |

---

## 3. Lưu ý tránh lỗi & kiểm chứng
- **Không tự tạo `DispatcherQueueController` lần 2:** Tái sử dụng trực tiếp `Compositor` và `CompositionGraphicsDevice` đã khởi tạo trong `IslandRenderer`.
- **Tránh lỗi `SetCapture` / `IFileOpenDialog` reentrancy:** Giải phóng `&mut WindowController` trước khi mở `pick_theme_image_dialog(settings_hwnd)` (truyền `settings_hwnd` làm owner của `IFileOpenDialog` để hộp thoại chọn ảnh căn giữa ngay cửa sổ Cài đặt!) và trước `ReleaseCapture()`.
- **Kiểm tra sau khi làm (Phase 7):** Chạy `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --release --locked`, kiểm thử thực tế trên màn hình Desktop (`Medium IL`, 0 rò rỉ handle khi mở/đóng cửa sổ Settings nhiều lần, `NV_MODULES=0`, `0% CPU` lúc chờ), để bạn test trực tiếp ở local trước khi quyết định đưa lên Git.
