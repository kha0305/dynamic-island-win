# KẾ HOẠCH KIẾN TRÚC: ĐẾM THƯ MỤC VÀ TAB CÀI ĐẶT KHAY TỆP

- **Đặc tả tham chiếu:** [spec.md](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/specs/file-shelf-settings/spec.md)
- **Trạng thái:** Phase 4 — Chờ người dùng duyệt trước khi viết mã nguồn

---

## 1. Kiến trúc tổng thể
1. **Cấu hình & Trạng thái (`src/state/mod.rs`, `src/config.rs`):**
   - Thêm enum `ShelfPosition { Right, Left }` (mặc định `Right`).
   - Thêm 8 trường vào `AppConfig` kèm `parse_config` / `serialize_config`:
     `shelf_enabled`, `shelf_auto_hide_empty`, `shelf_position`, `shelf_theme_bg_enabled`, `shelf_auto_close_after_drag`, `shelf_auto_clear_after_drag`, `shelf_clear_on_exit`, `shelf_double_click_open`.
   - Thêm `SettingsTab::Shelf` (`"Khay tệp"`) vào `SettingsTab::ALL` (đặt sau `Theme` hoặc `Thông báo`), cùng 8 `UiAction` tương ứng (`ToggleShelfEnabled`, `ToggleShelfAutoHideEmpty`, `ToggleShelfPosition`, `ToggleShelfThemeBg`, `ToggleShelfAutoCloseAfterDrag`, `ToggleShelfAutoClearAfterDrag`, `ToggleShelfClearOnExit`, `ToggleShelfDoubleClickOpen`).
   - Cập nhật `shelf_pill_rect` và `secondary_anti_pill_rect` (từ `left_anti_pill_rect`) trong `src/state/hitboxes.rs` để hỗ trợ cả vị trí `Left`/`Right` và tránh chồng đè giữa Khay tệp và viên Anti phụ.
   - Thêm `fill_settings_shelf_tab` trong `src/state/hitboxes.rs`.

2. **Đếm thư mục trên luồng nền (`src/shelf.rs`):**
   - Trong `build_shelf_item`: nếu `is_dir`, đặt `size_label = "Đang đếm..."`, `ext_badge = "DIR"`.
   - Thêm `ShelfCountWorker` (chứa `Sender<PathBuf>`, `Receiver<ShelfDirCountResult>`, `cancel: Arc<AtomicBool>`, `JoinHandle<()>`, hằng `WM_APP_SHELF_COUNT = WM_APP + 11`):
     - Hàm thuần `count_directory_stats(root: &Path, cancel: &AtomicBool) -> ShelfDirStats { files: usize, bytes: u64, truncated: bool }`: dùng stack `Vec<PathBuf>`, bỏ qua symlink & `FILE_ATTRIBUTE_REPARSE_POINT`, dừng khi `files >= 10_000` (đánh dấu `truncated = true`) hoặc `dirs >= 20_000` hoặc `cancel.load(...)`.
     - Hàm định dạng `format_dir_stats_label(stats: ShelfDirStats) -> String`.
   - Sửa `start_shelf_drag_out(paths: &[PathBuf]) -> bool` kiểm tra thêm `effect != DROPEFFECT_NONE` để chắc chắn ứng dụng đích đã nhận thả.
   - Bổ sung `open_shelf_item_path(path: &Path)` dùng `ShellExecuteW(..., "open", ...)` sau khi kiểm tra `path.exists()`.

3. **Giao diện Khay & Tab Cài đặt (`src/renderer/shelf_view.rs`, `src/renderer/settings_views.rs`, `src/renderer/mod.rs`, `src/renderer/compositor.rs`):**
   - `src/renderer/shelf_view.rs`: Truyền `show_custom_theme` từ `input.config.theme_bg_enabled && input.config.shelf_theme_bg_enabled` vào `draw_pill_shell` (kèm `theme_dark_overlay_pct` và crop).
   - `src/renderer/settings_views.rs`: Bổ sung `draw_tab_shelf` hiển thị 8 điều khiển rõ ràng theo 2 nhóm (`Hiển thị & Giao diện`, `Thao tác & Dọn dẹp`).
   - `src/renderer/mod.rs` & `compositor.rs`: Đảm bảo `left_anti_backdrop` (đổi tên hoặc giữ slot phụ theo vị trí `secondary_anti_rect`) và `shelf_backdrop` đặt đúng `rect` dù Khay ở bên Trái hay Phải.

4. **Điều phối Win32 & Sự kiện (`src/window/mod.rs`, `src/window/modes.rs`, `src/window/input.rs`, `src/window/workers.rs`):**
   - Bật `CS_DBLCLKS` cho `WNDCLASSEXW` của cửa sổ chính và xử lý `WM_LBUTTONDBLCLK`: nếu `config.shelf_double_click_open` bật và bấm đúp trúng `UiAction::ShelfDragItem(idx)`, trả `PathBuf` ra ngoài borrow `&mut WindowController` rồi gọi `open_shelf_item_path`.
   - `active_shelf_rect` / `shelf_visible` kiểm tra `config.shelf_enabled` và `(!config.shelf_auto_hide_empty || self.shelf.open || self.shelf.drag_hover || !self.shelf.items.is_empty())`; truyền `self.config.shelf_position` vào `shelf_pill_rect` và `active_drag_bridge_rect`.
   - `WindowController` giữ `shelf_count_worker: Option<ShelfCountWorker>`, tự gửi các thư mục từ `load_shelf_state` và `handle_shelf_drop_paths` sang đếm nền, xử lý `WM_APP_SHELF_COUNT` cập nhật nhãn và vẽ lại khay.
   - `WM_MOUSEMOVE` (`start_shelf_drag_out`): truyền `(paths, dropped_ok)` sang `finish_shelf_drag_out(dragged_paths, dropped_ok)` để áp dụng `shelf_auto_clear_after_drag` (chỉ xóa khi `dropped_ok`) và `shelf_auto_close_after_drag`.
   - `WM_DESTROY` / `ExitApp`: nếu `config.shelf_clear_on_exit` bật, xóa danh sách `shelf.items` và ghi `save_shelf_state` trước khi thoát.

---

## 2. Danh sách tệp sẽ tạo / sửa
- [src/state/mod.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/state/mod.rs) — Thêm `ShelfPosition`, `SettingsTab::Shelf`, 8 trường `AppConfig`, 8 `UiAction`.
- [src/state/hitboxes.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/state/hitboxes.rs) — Cập nhật `shelf_pill_rect`, vị trí viên Anti phụ đối diện, và `fill_settings_shelf_tab`.
- [src/config.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/config.rs) — Lưu/đọc 8 khóa mới của Khay tệp.
- [src/shelf.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/shelf.rs) — Đếm đệ quy thư mục trên luồng nền (`ShelfCountWorker`), `count_directory_stats`, `open_shelf_item_path`, kiểm tra `DROPEFFECT_NONE`.
- [src/renderer/mod.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/renderer/mod.rs), [src/renderer/anti_view.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/renderer/anti_view.rs), [src/renderer/shelf_view.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/renderer/shelf_view.rs), [src/renderer/settings_views.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/renderer/settings_views.rs) — Đồng bộ vị trí Khay/Anti phụ, nền Theme cho Khay, và giao diện tab `Khay tệp`.
- [src/window/mod.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/window/mod.rs), [src/window/modes.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/window/modes.rs), [src/window/input.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/window/input.rs), [src/window/workers.rs](file:///C:/Users/ASUS/Desktop/New%20folder/win-dynamic-island/src/window/workers.rs) — Nối `ShelfCountWorker`, `CS_DBLCLKS`/`WM_LBUTTONDBLCLK`, vị trí/ẩn khi trống, tự đóng/dọn sau drag-out và dọn khi thoát.
- Bổ sung unit test & integration test trong `src/config.rs`, `src/shelf.rs`, `src/state/tests.rs`, `src/window/tests.rs`.
