# ĐẶC TẢ TÍNH NĂNG: ĐẾM THƯ MỤC VÀ CÀI ĐẶT KHAY TỆP

- **Mã tính năng (Slug):** `file-shelf-settings`
- **Ngày lập:** 2026-12-01
- **Phiên bản mục tiêu:** `v0.4.1` (gộp cùng đợt tối ưu hiệu năng đã hoàn tất)
- **Trạng thái:** Chờ duyệt kế hoạch triển khai (Phase 4)

---

## 1. Bối cảnh và mục tiêu
`Khay tệp` hiện tại đã hỗ trợ kéo thả hai chiều (`CF_HDROP`), đánh dấu từng dòng, chọn tất cả và xóa khỏi khay (giữ nguyên tệp gốc). Tuy nhiên còn 2 điểm hạn chế:
1. Khi kéo thư mục vào khay, nhãn phụ chỉ hiển thị chữ tĩnh `"Thư mục"` thay vì số lượng tệp và tổng dung lượng bên trong.
2. Toàn bộ hành vi của `Khay tệp` đang cố định cứng (luôn hiện nút `Khay` bên phải đảo chính kể cả khi trống, không thể ẩn, không đổi vị trí Trái/Phải, không đồng bộ ảnh nền Theme, không tự đóng/dọn sau khi kéo ra hoặc thoát app, chưa có nhấp đúp mở nhanh).

---

## 2. Yêu cầu chức năng đã chốt với người dùng

### 2.1. Đếm đệ quy số tệp và dung lượng thư mục trên luồng nền (`src/shelf.rs`)
1. Khi thêm thư mục vào khay (từ kéo thả hoặc nạp lại `shelf-items.txt` khi mở app):
   - Khởi tạo tức thời với nhãn `"Đang đếm..."` để không chặn luồng giao diện chính.
   - Đẩy đường dẫn thư mục sang luồng nền (`ShelfCountWorker`, ngủ hoàn toàn khi rảnh bằng `mpsc::Receiver::recv()`).
2. Thuật toán đếm đệ quy an toàn:
   - Duyệt cây thư mục theo chiều sâu dùng stack lặp (không dùng đệ quy hàm tránh tràn stack).
   - Dùng `fs::symlink_metadata` kiểm tra trước khi đi vào thư mục con: **bỏ qua symlink và Windows reparse point / junction (`FILE_ATTRIBUTE_REPARSE_POINT`)** để tránh lặp vô hạn hoặc đếm thoát ra ngoài.
   - Giới hạn ngưỡng an toàn: tối đa **`10.000` tệp** (`MAX_DIR_SCAN_FILES = 10_000`) và **`20.000` thư mục** (`MAX_DIR_SCAN_DIRS = 20_000`).
   - Định dạng kết quả hiển thị trên dòng thông tin phụ của `ShelfItem`:
     - Đủ toàn bộ cây thư mục (`<= 10.000` tệp): `"{N} tệp · {dung lượng}"` (ví dụ `128 tệp · 42.5 MB`, thư mục rỗng `0 tệp · 0 B`).
     - Chạm ngưỡng an toàn (`> 10.000` tệp): `"10.000+ tệp · {dung lượng}+"`.
3. Cập nhật giao diện và hủy sạch:
   - Luồng nền gửi kết quả về luồng UI qua `mpsc` + `PostMessageW(..., WM_APP_SHELF_COUNT, ...)`.
   - Khi người dùng xóa mục khỏi khay hoặc thoát app, cờ hủy (`Arc<AtomicBool>`) dừng ngay vòng lặp đếm mà không để sót luồng nền.

### 2.2. Tab riêng `"Khay tệp"` trong cửa sổ Cài đặt và các tùy chọn cấu hình
Bổ sung tab thứ 7 `SettingsTab::Shelf` (`"Khay tệp"`) vào cửa sổ Cài đặt độc lập với 8 tùy chọn lưu bền vững trong `config.ini`:
1. **Bật Khay tệp (`shelf_enabled`, mặc định `true`):** Bật/tắt toàn bộ `Khay tệp`. Khi tắt, không hiển thị nút/khung khay và không mở khay khi kéo tệp tới.
2. **Tự ẩn khi trống (`shelf_auto_hide_empty`, mặc định `false`):** Khi `items.is_empty()` và không đang mở/không kéo tệp tới (`!open && !drag_hover`), ẩn nút `Khay`. Khi người dùng kéo tệp từ Explorer lướt qua đảo chính (nếu `shelf_enabled == true`), khay vẫn tự bung để nhận thả tệp; khi rời đi mà khay vẫn trống thì tự ẩn lại.
3. **Vị trí Khay tệp (`shelf_position`: `Right` mặc định / `Left`):** Đặt `Khay tệp` bên **Phải** hoặc bên **Trái** đảo chính. Nếu đang hiển thị đồng thời viên Anti phụ (`Dual Anti`), viên Anti phụ tự động dời sang phía đối diện với `Khay tệp` để không bao giờ chồng đè.
4. **Dùng ảnh nền Theme cho Khay tệp (`shelf_theme_bg_enabled`, mặc định `false`):** Đồng bộ ảnh nền Theme (và lớp phủ tối) của đảo chính lên vỏ `Khay tệp` khi `theme_bg_enabled` bật và đã chọn ảnh.
5. **Tự đóng khay sau khi kéo ra (`shelf_auto_close_after_drag`, mặc định `false`):** Khi kết thúc thao tác kéo tệp từ `Khay tệp` thả vào ứng dụng khác thành công (`DRAGDROP_S_DROP` với `effect != DROPEFFECT_NONE`), tự thu gọn `shelf.open = false`.
6. **Tự dọn mục đã kéo ra (`shelf_auto_clear_after_drag`, mặc định `false`):** Khi kéo tệp ra ứng dụng đích thành công (`effect != DROPEFFECT_NONE`), tự xóa các đường dẫn vừa kéo khỏi danh sách khay và lưu lại `shelf-items.txt` (không xóa tệp gốc trên đĩa).
7. **Dọn khay khi thoát app (`shelf_clear_on_exit`, mặc định `false`):** Khi thoát ứng dụng, làm rỗng danh sách khay và ghi `shelf-items.txt` rỗng (không xóa tệp gốc trên đĩa).
8. **Nhấp đúp mở tệp / thư mục (`shelf_double_click_open`, mặc định `true`):** Nhấp đúp lên một hàng `ShelfRow` trong `Khay tệp` sẽ mở tệp/thư mục đó bằng ứng dụng mặc định của Windows (`ShellExecuteW` `open`).

---

## 3. Yêu cầu phi chức năng và an toàn Win32
- **Không đụng tới tệp gốc trên đĩa:** Mọi thao tác xóa/dọn khay chỉ xóa mục khỏi `ShelfState::items` và `shelf-items.txt`.
- **Không chặn UI thread:** Toàn bộ việc duyệt thư mục và gọi `ShellExecuteW` không giữ borrow `&mut WindowController`.
- **Không xung đột vùng chạm/kính mờ:** Khi đổi `shelf_position` giữa Phải và Trái, `WinRtBackdropLayer`, `SetWindowRgn`, `WM_NCHITTEST` và `active_drag_bridge_rect` phải cập nhật đồng pha, giữ khe nối kéo thả thông suốt.
- **Không emoji, tiếng Việt có dấu đầy đủ, 0 cảnh báo `clippy`.**
