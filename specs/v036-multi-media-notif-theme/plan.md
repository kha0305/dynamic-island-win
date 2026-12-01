# KẾ HOẠCH KIẾN TRÚC: WIN DYNAMIC ISLAND v0.3.6

- **Slug:** `v036-multi-media-notif-theme`
- **Đặc tả:** [spec.md](spec.md)
- **Trạng thái:** Đã hoàn tất triển khai & kiểm chứng Phase 7 (`v0.3.6`)

---

## 1. Kiến trúc tổng thể & Luồng dữ liệu

```text
[1] Multi-session GSMTC (src/media.rs)
    SessionManager::GetSessions() + SessionsChanged + per-session events
      ├── Danh sách MediaSessionSummary (id, source_app, is_playing, title)
      ├── Quy tắc chọn: Manual (ghim session người dùng chọn) | AutoFollow (mới Playing nhất)
      └── <= 1 session: giữ nguyên hành vi & UI như v0.3.5

[2] Thông báo Windows (src/notifications.rs)
    ReadDirectoryChangesW(%LOCALAPPDATA%\Microsoft\Windows\Notifications) -> 0% CPU khi chờ
      ├── Đọc read-only wpndatabase.db qua winsqlite3.dll (System32)
      ├── Parse XML <toast> -> tiêu đề + 1-2 dòng nội dung + AUMID
      ├── Shell Icon (IShellItemImageFactory) + trích màu nhấn theo app -> skin từng app
      ├── Lọc theo disabled_notify_apps (Tray submenu + config.ini)
      └── Hàng đợi thông báo (tối đa 15 mục) -> IslandMode::AppNotification (nở 4s, bấm mở app, X bỏ qua)

[3] Theme ảnh tự chọn (src/theme_image.rs + src/renderer/theme.rs)
    IFileOpenDialog (*.jpg;*.png) -> Copy vào %LOCALAPPDATA%\WinDynamicIsland\theme-bg.<ext>
      ├── Không lưu đường dẫn gốc trong config.ini (chỉ lưu tên tệp cục bộ / cờ bật)
      ├── WIC giải mã & thu nhỏ tối đa 480x480 px (< 900 KB) để giữ RAM nhẹ
      ├── Trích màu chủ đạo (extract_vibrant_accent_rgb) + tạo bản mờ mềm
      └── Ưu tiên cao hơn aura/màu nhấn của ảnh bìa nhạc trong draw_pill_shell
```

### Thứ tự ưu tiên hiển thị tại `WindowController`
1. `Hidden` / `auto_hide_fullscreen`: Ẩn hoàn toàn.
2. Lớp thao tác chủ động của người dùng (`Settings`, `AudioDevices`, `AntiExpanded`, `Notice`): Không bị thông báo tự động cướp màn hình khi đang mở.
3. Thông báo ứng dụng mới (`AppNotification`, tự thu sau 4 giây trừ khi đang rê chuột) và HUD phần cứng ngắn (`Volume`/`Power`/`Device` 2–2.6 giây).
4. Thẻ Anti (`AntiProgressSnapshot`) / Trình phát nhạc (`Compact` / `Expanded`) / Thanh chờ (`Slim`).

---

## 2. Danh sách tệp dự kiến tạo mới / sửa đổi

| Tệp | Vai trò & Thay đổi dự kiến |
| :--- | :--- |
| [Cargo.toml](../../Cargo.toml) | Nâng phiên bản lên `0.3.6`; kiểm tra và chỉ bật thêm feature Win32 gốc thật sự cần (như `Win32_UI_Shell_Common` nếu dùng `IApplicationActivationManager` / `IFileOpenDialog` từ `Win32_UI_Shell`), không thêm crate ngoài để giữ binary gọn và build nhanh. |
| [src/notifications.rs](../../src/notifications.rs) *(tạo mới)* | Luồng nền theo dõi thông báo Windows (`ReadDirectoryChangesW`, `0% CPU` lúc chờ), nạp động `winsqlite3.dll` (`LoadLibraryW`/`GetProcAddress`, giải phóng qua `Drop`), đọc bảng `Notification` + `NotificationHandler`, parse XML `<toast>` gọn nhẹ không phụ thuộc ngoài, trích icon app từ `shell:AppsFolder\<AUMID>` (hoặc đường dẫn `.exe`) bằng WIC + cache giới hạn theo AUMID (ví dụ tối đa 16 icon nhỏ `48x48` để giữ RAM nhẹ), và hàm mở ứng dụng theo AUMID (`IApplicationActivationManager` / `ShellExecuteW`). |
| [src/theme_image.rs](../../src/theme_image.rs) *(tạo mới)* | Xử lý sao chép tệp ảnh `.jpg`/`.png` được chọn vào `%LOCALAPPDATA%\WinDynamicIsland\` (cô lập sang `temp_dir` khi `cfg!(test)`), xóa tệp cũ, mở hộp thoại chọn ảnh `IFileOpenDialog` (`FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST`) và giải mã + thu nhỏ ảnh qua WIC về kích thước vừa khung viên thuốc + trích màu chủ đạo. |
| [src/media.rs](../../src/media.rs) | Mở rộng `SessionTracker` thành bộ theo dõi đa phiên từ `GetSessions()` và `SessionsChanged`; gắn sự kiện `PlaybackInfoChanged` / `MediaPropertiesChanged` / `TimelinePropertiesChanged` lên từng phiên để biết chính xác thời điểm mỗi phiên bắt đầu `Playing`; bổ sung `MediaCommand::SelectSession(u64)` và `MediaCommand::SetSwitchMode(MediaSwitchMode)`; gửi kèm `Vec<MediaSessionItem>` trong `MediaUpdate`. |
| [src/state/mod.rs](../../src/state/mod.rs) | Bổ sung `MediaSwitchMode` (`AutoFollow`, `Manual`), `MediaSessionItem`, `AppNotificationItem`, `IslandMode::AppNotification` (`424 x 106 DIP`), các `UiAction` mới (`SelectMediaSession(usize)`, `ToggleMediaSwitchMode`, `AppNotifOpen`, `AppNotifDismiss`, `AppNotifNext`, `ChooseThemeImage`, `ClearThemeImage`), trường `AppConfig` mới (`media_switch_mode`, `notifications_enabled`, `disabled_notify_apps`, `custom_theme_file`), nâng nhẹ `MAX_SURFACE_HEIGHT_DIP` nếu cần cho hàng Theme ảnh trong `Settings`. |
| [src/state/animator.rs](../../src/state/animator.rs) | Thêm kích thước đích và `target_top_for_mode` cho `IslandMode::AppNotification` và chiều cao mới của `Settings`. |
| [src/state/hitboxes.rs](../../src/state/hitboxes.rs) | Thêm `fill_app_notification_hitboxes` (thân thẻ mở app, nút `X` bỏ qua, nút/huy hiệu chuyển tiếp khi xếp chồng); bổ sung hitbox các chip chọn app ở `Expanded` khi `sessions.len() >= 2`; cập nhật `fill_settings_hitboxes` thêm nút `Chuyển nhạc`, `Chọn ảnh` theme, vùng xem trước và nút `Xóa` theme. |
| [src/config.rs](../../src/config.rs) | Lưu/đọc `media_switch_mode`, `notifications_enabled`, `disabled_notify_apps` (danh sách AUMID ngăn cách rõ ràng) và tên tệp tương đối `custom_theme_file` (tuyệt đối không lưu đường dẫn gốc bên ngoài thư mục dữ liệu app). |
| [src/tray.rs](../../src/tray.rs) | Bổ sung menu con `"Phiên phát nhạc"` (khi `>= 2` sessions: `IDM_MEDIA_SESSION_BASE..=IDM_MEDIA_SESSION_MAX`) và menu con `"Thông báo ứng dụng"` (`IDM_TOGGLE_NOTIFICATIONS` + danh sách động `IDM_NOTIFY_APP_BASE..=IDM_NOTIFY_APP_MAX` cho từng app đã nhận thông báo để bật/tắt nhanh). |
| [src/renderer/mod.rs](../../src/renderer/mod.rs) & [src/renderer/theme.rs](../../src/renderer/theme.rs) | Lưu `custom_theme_bitmap` + `custom_theme_blur_bitmap` + `custom_theme_preview` + `custom_theme_accent`; vẽ lớp nền mờ ảnh tự chọn trong `draw_pill_shell` và ưu tiên màu chủ đạo của ảnh tự chọn hơn màu ảnh bìa nhạc; quản lý slot bitmap icon thông báo hiện hành (giới hạn dung lượng nhỏ gọn). |
| [src/renderer/expanded_view.rs](../../src/renderer/expanded_view.rs) | Khi `sessions.len() >= 2`, vẽ hàng chip chọn nguồn phát (`Chrome`, `Spotify`, `VLC`...) gọn gàng; giữ nguyên giao diện `v0.3.5` khi `sessions.len() <= 1`. |
| [src/renderer/notification_view.rs](../../src/renderer/notification_view.rs) *(tạo mới)* | Vẽ `IslandMode::AppNotification` theo skin từng app (viền/aura màu app, icon bo tròn, tên app, tiêu đề, 1–2 dòng nội dung wrap mượt, huy hiệu xếp chồng `1/N` + nút `X` đóng). |
| [src/renderer/settings_views.rs](../../src/renderer/settings_views.rs) | Thêm thẻ chuyển `Chuyển nhạc: Tự động / Thủ công` và mục `Theme ảnh nền` có ô xem trước thumbnail, nút `Chọn ảnh` và nút `Xóa`. |
| [src/window/mod.rs](../../src/window/mod.rs), [modes.rs](../../src/window/modes.rs), [input.rs](../../src/window/input.rs), [workers.rs](../../src/window/workers.rs) | Kết nối `NotificationWorker` (`WM_APP_NOTIFICATION`), quản lý hàng đợi thông báo + `TIMER_APP_NOTIF_EXPIRE_ID` (`4000 ms`), giữ ẩn khi Fullscreen, xử lý mở hộp thoại chọn ảnh ngoài `&mut WindowController` (tránh modal reentrancy), xử lý bấm mở app / `X` / chuyển tiếp / bật tắt từng app trên Tray, và cập nhật `RenderFrameInput`. |
| `*tests.rs` | Unit tests cho logic chọn phiên `Manual`/`AutoFollow`, parser XML toast & lọc `disabled_notify_apps`, copy/clear theme ảnh cô lập vào `temp_dir` (không lưu đường dẫn gốc), hitbox `AppNotification` & `Settings`, và tích hợp Win32 `HWND`. |

---

## 3. Ràng buộc an toàn, RAM và kiểm chứng
- **Giữ RAM nhẹ như `v0.3.5`:**
  - Ảnh theme tự chọn được thu nhỏ bằng WIC trước khi đưa lên GPU (`<= 480x480 px`), không giữ byte ảnh gốc 4K trên RAM.
  - Hàng đợi thông báo giới hạn tối đa 15 mục văn bản; cache icon app tối đa 16 icon `48x48 px` (`~147 KB` tổng cộng).
- **Tránh lỗi reentrancy & khóa Win32:**
  - `IFileOpenDialog` là vòng lặp modal nên phải chạy sau khi giải phóng borrow `&mut WindowController` (tương tự `DoDragDrop` / `ReleaseCapture` trong `GEMINI.md`).
  - Thao tác `winsqlite3.dll` luôn sao chép tách file `wpndatabase.db` + `-wal` (không copy `-shm` sống) sang bản tạm riêng theo `PID`/`seq`, mở bản sao tạm với `SQLITE_OPEN_READWRITE` để SQLite phục hồi trọn vẹn WAL frame chưa checkpoint, theo dõi con trỏ đơn điệu `n.Id > last_id` (`LOWER(n.Type) = 'toast'`), và đặt lại `ReadDirectoryChangesW` ngay trước khi đọc để tránh lọt commit giữa hai nhịp.
- **Kiểm chứng sau triển khai (Phase 7):**
  - Chạy `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --release --locked`.
  - Đo kiểm bản release trên Windows 11 (`WS_MB`, `PRIV_MB`, `HANDLES`, `NV_MODULES=0`, `0% CPU` lúc rảnh, `EMOJI_HITS=0`), đối chiếu [SO_TAY_KIEM_TRA_BUG.md](../../SO_TAY_KIEM_TRA_BUG.md) và cập nhật [NHAT_KY_HOAT_DONG.md](../../NHAT_KY_HOAT_DONG.md). Không push Git nếu chưa có lệnh mới.
