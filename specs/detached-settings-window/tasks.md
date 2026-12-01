# DANH SÁCH CÔNG VIỆC: CỬA SỔ CÀI ĐẶT ĐỘC LẬP (`detached-settings-window`)

- **Slug:** `detached-settings-window`
- **Kế hoạch:** [plan.md](plan.md)
- **Trạng thái:** Đã hoàn tất triển khai & kiểm chứng bản local `v0.4.0`

---

## Danh sách công việc chi tiết

- [x] **T1 — Cập nhật trạng thái, hình học & hitbox cửa sổ Cài đặt (`src/state/`):**
  - Giảm `MAX_SURFACE_HEIGHT_DIP` xuống `320.0`, gỡ `IslandMode::Settings` khỏi `IslandMode` và `animator.rs`.
  - Thêm `SettingsTab` (5 tab), `ThemePreviewMode`, `DetachedSettingsState`, các biến thể `UiAction` mới và bố cục hitbox 2 cột co giãn theo kích thước cửa sổ (`Maximize` / `Restore 720 x 520 DIP`) hỗ trợ cuộn dọc cột phải.
  - Bổ sung unit test hitbox không chồng lấn cho cả 5 tab của cửa sổ Cài đặt ở cả kích thước `Restore` lẫn `Maximize` (`1920 x 1032`).

- [x] **T2 — Mở rộng `Compositor` & `IslandRenderer` hỗ trợ `DetachedSurfaceHost` (`src/renderer/`):**
  - Tách phần tạo `DesktopWindowTarget` + `WinRtBackdropLayer` + `CompositionDrawingSurface` trong `compositor.rs` thành `DetachedSurfaceHost` dùng chung `Compositor`, `CompositionGraphicsDevice`, `ID3D11Device`, `ID2D1Device`, `ID2D1DeviceContext` từ `IslandRenderer`.
  - Hỗ trợ `attach_settings_host`, `detach_settings_host`, `resize_settings_host`, `render_settings_window` (kèm fallback `DirectComposition`).
  - Viết test kiểm chứng tạo/vẽ/hủy `DetachedSurfaceHost` trên Win32 `HWND` thật không làm tăng refcount/rò rỉ.

- [x] **T3 — Thiết kế giao diện Liquid Glass 5 tab (`src/renderer/settings_views.rs`):**
  - Vẽ thanh tiêu đề (`Ẩn tạm`, `Đóng X`, phiên bản + chấm `live`), cột tab trái 5 mục + nút `Thoát ứng dụng`.
  - Vẽ chi tiết 5 trang nội dung (`Hiển thị`, `HUD & Âm thanh`, `Thông báo` có icon thật từng app + switch, `Theme ảnh` có **Preview tất cả các dạng** `Tất cả | Thu gọn | Mở rộng | Thông báo | Anti | HUD | Thiết bị phát` + 2 slider, `Anti & Hệ thống`) với `PushAxisAlignedClip` theo vùng cuộn cột phải.

- [x] **T4 — Tạo cửa sổ Cài đặt Win32 và nối luồng sự kiện (`src/window/settings_win.rs` & `src/window/`):**
  - Tạo `settings_win.rs` quản lý vòng đời lazy `HWND` (mở mặc định `SW_SHOWMAXIMIZED` theo `rcWork`, xử lý `WM_GETMINMAXINFO`, `WM_SIZE` resize surface, `WM_NCLBUTTONDBLCLK` & nút `Maximize/Restore`), `WM_NCHITTEST -> HTCAPTION` kéo cửa sổ khi Restore, `VK_ESCAPE` / `WM_CLOSE`, `WM_MOUSEWHEEL` cuộn nội dung, `SetCapture` kéo slider mượt 144Hz, `WM_DPICHANGED`.
  - Cập nhật `handle_right_click`, `OpenSettings`, System Tray (`IDM_OPEN_SETTINGS`) để bật/tắt/focus cửa sổ Cài đặt, giữ viên thuốc mép trên hoạt động bình thường với Live Preview, và đồng bộ `config.ini` + `Tray` + `known_apps`.
  - Mở `IFileOpenDialog` (`ChooseThemeImage`) với `settings_hwnd` làm owner ngoài `&mut WindowController`.

- [x] **T5 — Kiểm thử tích hợp, build local & đối chiếu nghiệm thu (Phase 7):**
  - Cập nhật `src/window/tests.rs` và `Cargo.toml`/`Cargo.lock` (`0.4.0`), chạy `cargo clippy --locked --all-targets -- -D warnings` và `cargo test --locked`.
  - Biên dịch bản release local (`dist/`), kiểm thử mở/đóng/kéo cửa sổ Settings nhiều chu kỳ (`HANDLES`, `PRIV_MB`, `0% CPU` lúc chờ, `NV_MODULES=0`, `EMOJI_HITS=0`), đối chiếu `SO_TAY_KIEM_TRA_BUG.md` và cập nhật `NHAT_KY_HOAT_DONG.md` (chưa push Git).
