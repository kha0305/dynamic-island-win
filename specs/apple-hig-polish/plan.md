# KẾ HOẠCH TRIỂN KHAI: NÂNG CẤP UI/UX & TRỢ NĂNG THEO APPLE HIG (`apple-hig-polish`)

- **Đặc tả nguồn:** [spec.md](spec.md)
- **Phiên bản mục tiêu:** `v0.4.2`
- **Trạng thái:** Phase 4 (Plan) — **DỪNG CHỜ NGƯỜI DÙNG DUYỆT** trước khi tạo `tasks.md` và viết mã nguồn.

---

## 1. Kiến trúc tổng quan (Gọn tối thiểu theo thang Ponytail)
Không thêm crate ngoài hay feature `Cargo.toml` mới; tận dụng trực tiếp API Win32/Direct2D/DirectWrite sẵn có:

1. **Tầng Trợ năng hệ thống (`AccessibilityPrefs`):**
   - Khai báo struct nhỏ `AccessibilityPrefs { reduce_transparency: bool, reduce_motion: bool, high_contrast: bool }` trong `src/state/mod.rs` kèm hàm đọc Win32 tại `src/watcher.rs` (`read_accessibility_prefs()`).
   - Dùng `RegGetValueW` đọc `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency`, dùng `SystemParametersInfoW` đọc `SPI_GETCLIENTAREAANIMATION` và `SPI_GETHIGHCONTRAST`.
   - Lắng nghe `WM_SETTINGCHANGE` trong `src/window/mod.rs` và `src/window/settings_win.rs` để cập nhật nóng `self.accessibility` mà không cần khởi động lại app.
2. **Tầng Lò xo & Kính mờ thích ứng:**
   - Truyền `reduce_motion: bool` vào `IslandAnimator::step_with_prefs` (`src/state/animator.rs`): khi `true`, tăng hệ số tắt dần tới hạn (`damping = 2 * sqrt(stiffness)`) hoặc bước nhanh không overshoot.
   - Truyền `blur_sigma: f32` vào `create_winrt_backdrop_layer` (`src/renderer/compositor.rs`): viên thuốc Island giữ `7.5` (*Clear*), `DetachedSurfaceHost` dùng `22.0` (*Regular*).
   - Khi `reduce_transparency || high_contrast`: ẩn `WinRtBackdropLayer` (`hide_backdrop()`), vẽ nền đục `bg (0.96)` và tăng nét viền (`1.5 DIP`) trong `draw_pill_shell` và `draw_detached_settings`.
3. **Tầng Điều hướng bàn phím & Trải nghiệm Cửa sổ Cài đặt:**
   - Bổ sung `focused_action: Option<UiAction>`, `confirm_exit_until: Option<Instant>` vào `DetachedSettingsState` và `last_settings_tab: SettingsTab` vào `AppConfig` (`src/config.rs`).
   - Tại `src/window/settings_win.rs`: mở rộng `WM_KEYDOWN` xử lý `VK_TAB` (+ `GetKeyState(VK_SHIFT)`), `VK_UP`, `VK_DOWN`, `VK_LEFT`, `VK_RIGHT`, `VK_SPACE`, `VK_RETURN`, `Ctrl + '1'..'7'` và `VK_ESCAPE`; tự động chỉnh `scroll_dip` để giữ control đang focus trong vùng nhìn thấy.
   - Tại `src/renderer/settings_views.rs`: vẽ tấm nền nội dung (`m.content_view`) tách lớp khỏi Sidebar kính mờ; nâng cỡ chữ đọc `13.0 DIP` + `Heading` `17.0 DIP`; cập nhật tiêu đề `"Cài đặt · <Tên Tab>"`; bỏ chấm xanh thừa cạnh `v0.4.x`; đổi `"Ẩn tạm thời"` -> `"Ẩn Island"`; vẽ vòng focus `2.0 DIP` màu `sys_accent`; hỗ trợ nút `"Bấm lại để thoát"` cho `ExitApp`.
4. **Tầng Hitbox & Bo góc đồng tâm:**
   - Chỉnh `fill_shelf_hitboxes` và `fill_app_notification_hitboxes` trong `src/state/hitboxes.rs` (khe `8 DIP`, chiều cao tối thiểu `26 DIP`).
   - Chỉnh bán kính bo góc trong `src/renderer/expanded_view.rs` (`12.0 DIP`) và `src/renderer/notification_view.rs` (`10.0 DIP`).

---

## 2. Danh sách tệp sẽ chỉnh sửa
Không tạo tệp mới ngoài thư mục `specs/apple-hig-polish/`. Chỉ chỉnh sửa các tệp hiện có:

| STT | Tệp | Phạm vi thay đổi |
| :--- | :--- | :--- |
| 1 | `src/state/mod.rs` | Thêm `AccessibilityPrefs`, `focused_action` & `confirm_exit_armed` trong `DetachedSettingsState`, `last_settings_tab` trong `AppConfig` |
| 2 | `src/state/animator.rs` | Thêm nhánh tắt dần tới hạn không overshoot khi `reduce_motion == true` |
| 3 | `src/state/hitboxes.rs` | Nới khe `ShelfToggleSelect`–`ShelfDragItem` lên `8 DIP`; nâng chiều cao `AppNotifDismiss`, `ShelfClose`, `ShelfToggleSelectAll` lên `26 DIP` |
| 4 | `src/config.rs` | Lưu/đọc khóa `last_settings_tab` trong `config.ini` (mặc định `display`) |
| 5 | `src/watcher.rs` | Thêm `read_accessibility_prefs()` dùng Win32 API gốc (`RegGetValueW`, `SystemParametersInfoW`) |
| 6 | `src/renderer/compositor.rs` | Tham số hóa `blur_sigma` (`7.5` cho Island, `22.0` cho Cửa sổ Cài đặt); hỗ trợ ẩn backdrop khi `reduce_transparency`/`high_contrast` |
| 7 | `src/renderer/mod.rs` | Thêm slot `Heading` (`17.0 DIP` SemiBold), điều chỉnh `body_left`/`button` (`13.0 DIP`), truyền `AccessibilityPrefs` vào `RenderFrameInput`/`SettingsRenderInput` và xử lý nền đục/viền đậm trong `draw_pill_shell` |
| 8 | `src/renderer/settings_views.rs` | Phủ lớp nền Content Layer trong `m.content_view`, tăng độ đục `surface_card` (`0.68`) khi bật Theme ảnh, cập nhật tiêu đề theo tab, ẩn chấm xanh thừa, đổi `"Ẩn Island"`, trạng thái `"Bấm lại để thoát"`, vẽ vòng focus bàn phím |
| 9 | `src/renderer/expanded_view.rs` & `src/renderer/notification_view.rs` | Chỉnh bo góc đồng tâm ảnh bìa (`12.0 DIP`) và icon thông báo (`10.0 DIP`) |
| 10 | `src/window/mod.rs` & `src/window/settings_win.rs` | Lắng nghe `WM_SETTINGCHANGE`, khôi phục/lưu `last_settings_tab`, điều hướng bàn phím đầy đủ + auto-scroll focus + xác nhận thoát 2 bước |
| 11 | `src/state/tests.rs`, `src/renderer/tests.rs`, `src/window/tests.rs` | Bổ sung unit test & integration test cho cả 6 tiêu chí AC1–AC6 |

---

## 3. Thứ tự thực hiện đề xuất (Cuốn chiếu, xong bước nào test bước đó)
1. **Bước 1 — Trợ năng hệ thống & Lò xo (`state`, `watcher`, `compositor`, `window`):** Đọc `AccessibilityPrefs`, xử lý `WM_SETTINGCHANGE`, thích ứng `IslandAnimator` và `WinRtBackdropLayer`. Chạy `cargo test`.
2. **Bước 2 — Tách lớp Liquid Glass, Tương phản Theme & Typography Cửa sổ Cài đặt (`config`, `renderer`):** Tách `blur_sigma = 22.0`, phủ lớp Content Layer, nâng độ đục `surface_card` khi bật Theme, thêm `Heading` `17 DIP` + `body/button` `13 DIP`, nhớ `last_settings_tab`, tiêu đề theo tab, xác nhận thoát 2 bước. Chạy `cargo test` (kèm test GPU `CPU_READ` độ tương phản trên ảnh trắng).
3. **Bước 3 — Điều hướng bàn phím Cửa sổ Cài đặt (`window/settings_win.rs`, `renderer/settings_views.rs`):** Xử lý `Tab`/`Shift+Tab`, mũi tên, `Space`/`Enter`, `Ctrl+1..7`, auto-scroll và vẽ vòng focus. Chạy `cargo test`.
4. **Bước 4 — Công thái học Hitbox & Bo góc đồng tâm (`hitboxes.rs`, `expanded_view.rs`, `notification_view.rs`):** Nới khe Khay tệp, nâng chiều cao nút nhỏ, chỉnh bo góc đồng tâm. Chạy `cargo test`.
5. **Bước 5 — Kiểm chứng tổng thể (`Converge`):** `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --release --locked`, chạy thử thực tế bản `.exe` (qua `explorer.exe` giữ `Medium IL 0x2000`), đối chiếu `SO_TAY_KIEM_TRA_BUG.md`, cập nhật `NHAT_KY_HOAT_DONG.md` & `TASK_MEMORY.md`.

---

## 4. Rủi ro & Biện pháp phòng ngừa
- **Rủi ro tràn chữ khi nâng `body_left`/`button` từ `12.0–12.2` lên `13.0 DIP`:** Kiểm tra lại toàn bộ nhãn trong 7 tab Cài đặt và các thẻ `Expanded`/`Shelf` (giữ `Compact`/`Slim` ở cỡ cũ `12.2`/`11.2` để không cắt chữ sớm trên viên thuốc nhỏ; chỉ nâng cỡ đọc cho Cửa sổ Cài đặt hoặc dùng format riêng nếu cần).
- **Rủi ro `WM_SETTINGCHANGE` kích hoạt nhiều lần liên tiếp:** So sánh `next_prefs != self.accessibility` trước khi cập nhật/vẽ lại để tránh render thừa.
- **Rủi ro vòng lặp bàn phím trong Cửa sổ Cài đặt bỏ sót hoặc kẹt khi đổi tab:** Reset `focused_action = None` khi đổi tab bằng chuột, và chọn mục hợp lệ đầu tiên khi nhấn `Tab`.
- **Rủi ro `SetWindowRgn` hoặc `ExitApp` Use-After-Free:** Giữ nguyên cơ chế `PostMessageW(WM_CLOSE)` (`Lỗi #035`) và `update_window_region` (`Lỗi #012`).
