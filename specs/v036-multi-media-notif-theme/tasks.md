# DANH SÁCH ĐẦU VIỆC: WIN DYNAMIC ISLAND v0.3.6

- **Slug:** `v036-multi-media-notif-theme`
- **Đặc tả:** [spec.md](spec.md)
- **Kế hoạch:** [plan.md](plan.md)

---

## Danh sách Tasks (Phase 5)
1. **T1 — Cấu hình, State & Hitboxes (`Cargo.toml`, `src/state/`, `src/config.rs`):**
   - Nâng phiên bản lên `0.3.6`, kiểm tra chỉ bật feature Win32 tối thiểu cần thiết (`Win32_UI_Shell_Common`).
   - Thêm `MediaSwitchMode` (`AutoFollow` mặc định, `Manual`), `MediaSessionItem`, `AppNotificationItem`, `IslandMode::AppNotification`, các `UiAction` mới, cấu hình `notifications_enabled`, `disabled_notify_apps`, `custom_theme_file` (tuyệt đối không lưu đường dẫn gốc).
   - Cập nhật `target_dimensions_for_mode`, `target_top_for_mode`, `fill_app_notification_hitboxes`, chip chọn session trong `Expanded`, và bố cục `Settings` mới (kèm unit tests hitbox/config).
2. **T2 — Multi-session media GSMTC (`src/media.rs`):**
   - Dùng `GetSessions()` + `SessionsChanged` + gắn sự kiện từng session (thuần GSMTC, không đọc tiêu đề cửa sổ hay WASAPI).
   - Hỗ trợ `AutoFollow` (theo phiên mới `Playing` nhất) và `Manual` (ghim phiên người dùng bấm chọn), giữ nguyên hành vi như `v0.3.5` khi `<= 1` session.
   - Bổ sung unit tests logic chọn phiên `AutoFollow` / `Manual`.
3. **T3 — Thông báo Windows theo skin từng app (`src/notifications.rs`):**
   - Theo dõi thư mục `%LOCALAPPDATA%\Microsoft\Windows\Notifications` bằng `ReadDirectoryChangesW` (`0% CPU` lúc rảnh).
   - Đọc read-only `wpndatabase.db` qua `winsqlite3.dll`, parse XML `<toast>` lấy tiêu đề + 1–2 dòng nội dung, bỏ qua thông báo từ `disabled_notify_apps`.
   - Trích icon ứng dụng (`shell:AppsFolder\<AUMID>` / `.exe` / `HandlerAssets`) + tính màu nhấn skin từng app (giới hạn cache <= 16 icon `48x48` giữ RAM nhẹ) và kích hoạt mở app khi bấm thẻ.
   - Bổ sung unit tests parser XML toast & lọc app.
4. **T4 — Theme ảnh tự chọn (`src/theme_image.rs`):**
   - Mở `IFileOpenDialog` chọn `.jpg`/`.png`, sao chép tệp vào `%LOCALAPPDATA%\WinDynamicIsland\`, xóa ảnh cũ khi xóa theme (cô lập `temp_dir` khi `cfg!(test)`).
   - Giải mã & thu nhỏ ảnh bằng WIC (`<= 480x480 px`), trích màu chủ đạo, tạo nền mờ giữ RAM nhẹ.
   - Bổ sung unit tests copy/xóa/trích màu không lưu đường dẫn gốc.
5. **T5 — Giao diện Direct2D, System Tray & Điều phối (`src/renderer/`, `src/tray.rs`, `src/window/`):**
   - Vẽ `AppNotification` (icon, tên app, tiêu đề, 1–2 dòng nội dung, skin màu app, nút `X`, huy hiệu xếp chồng `1/N`), hàng chip session ở `Expanded` khi `>= 2` sessions, mục chọn/xem trước/xóa Theme ảnh & `Chuyển nhạc` trong `Settings`.
   - Áp dụng nền mờ + màu chủ đạo Theme ảnh cho viên chính ở mọi trạng thái mở (`Compact`, `Expanded`, `Settings`, `AudioDevices`, `AntiExpanded`, `Notice`, `AppNotification`), ưu tiên hơn ảnh bìa nhạc, giữ `Slim` tối giản và không phủ sang `Khay tệp` / viên trái.
   - Bổ sung menu con `"Phiên phát nhạc"` (khi `>= 2` sessions) và `"Thông báo ứng dụng"` trong `TrayIcon`.
   - Nối hàng đợi thông báo (tối đa 15 mục, tự nở 4 giây, bấm `X` bỏ qua/trượt cái sau, giữ ẩn khi fullscreen), chọn ảnh ngoài `&mut WindowController`, điều khiển 4 tùy chọn Theme mở rộng (`Dùng ảnh làm nền island`, `Lấy màu nhấn từ ảnh`, `Độ mờ nền 0..28px`, `Lớp phủ tối 0..100%`), và test tích hợp `HWND`.
6. **T6 — Kiểm chứng Phase 7 & Hoàn thiện tài liệu:**
   - Chạy `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --release --locked`.
   - Kiểm thử chạy thật bản release trên Windows 11, đối chiếu [SO_TAY_KIEM_TRA_BUG.md](../../SO_TAY_KIEM_TRA_BUG.md), cập nhật [NHAT_KY_HOAT_DONG.md](../../NHAT_KY_HOAT_DONG.md) và [TASK_MEMORY.md](../../TASK_MEMORY.md), và đưa mã nguồn/bản `v0.3.6` lên Git theo yêu cầu.
