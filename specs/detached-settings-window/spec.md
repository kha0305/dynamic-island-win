# ĐẶC TẢ TÍNH NĂNG: CỬA SỔ CÀI ĐẶT ĐỘC LẬP (DETACHED SETTINGS WINDOW)

- **Mã tính năng (Slug):** `detached-settings-window`
- **Phiên bản mục tiêu:** `v0.4.0` (thử nghiệm local trước khi đưa lên Git)
- **Ngày lập:** 2026-12-01
- **Trạng thái:** Chờ duyệt Plan (Phase 4)

---

## 1. Bối cảnh & Vấn đề cần giải quyết
Bảng `Cài đặt` hiện tại (`IslandMode::Settings`) vẽ trực tiếp bên trong viên thuốc Dynamic Island trên mép trên màn hình với kích thước `424 x 650 DIP` (`MAX_SURFACE_HEIGHT_DIP = 676.0`). Điều này gây ra 3 hạn chế:
1. Che khuất quá sâu xuống giữa màn hình khi mở Cài đặt và không kéo di chuyển sang chỗ khác được.
2. Ép bề mặt GPU (`CompositionDrawingSurface` / SwapChain) của Dynamic Island luôn phải cấp phát vùng dự phòng cao `676 DIP` suốt thời gian chạy nền.
3. Không đủ không gian để quản lý các danh sách dài (bật/tắt thông báo từng ứng dụng, chọn màn hình, chọn thiết bị phát) hay mở rộng tính năng mới về sau.

---

## 2. Mục tiêu chức năng
1. **Tách `Cài đặt` thành cửa sổ riêng độc lập (mặc định mở ở trạng thái Phóng to `Maximize` toàn vùng làm việc `rcWork`):**
   - Dùng phong cách **Liquid Glass** đồng bộ với Dynamic Island (kính khói mờ xuyên hậu cảnh; không che Taskbar nhờ `WM_GETMINMAXINFO` theo `rcWork`, trong khi Dynamic Island `WS_EX_TOPMOST` vẫn nổi ở mép trên để xem Live Preview).
   - Có thanh tiêu đề (`46 DIP`) hỗ trợ bấm đúp hoặc bấm nút `Phóng to / Thu nhỏ` để chuyển qua lại giữa chế độ `Maximize` (toàn vùng làm việc) và `Restore` (`720 x 520 DIP` kéo di chuyển tự do qua `WM_NCHITTEST -> HTCAPTION`), hiển thị icon ứng dụng, tiêu đề `Cài đặt Win Dynamic Island`, phiên bản hiện hành kèm chấm `live`, nút `Ẩn tạm đảo`, nút `Maximize/Restore` và nút đóng `X`.
   - Giao diện bên trong co giãn linh hoạt (`responsive layout`) theo kích thước cửa sổ thực tế (`Maximize` hoặc `Restore`).
   - **Tạo lười & giải phóng sạch (Lazy Lifecycle):** Chỉ tạo `HWND` và bề mặt đồ họa khi người dùng mở Cài đặt; khi đóng (`X`, `Esc` hoặc chuột phải lên đảo để tắt), hủy `HWND` và bề mặt của cửa sổ Cài đặt ngay để không giữ VRAM/RAM thừa lúc chạy nền.
2. **Giữ nguyên toàn bộ lối mở quen thuộc:**
   - **Chuột phải trực tiếp lên Dynamic Island (`WM_RBUTTONUP`):** Bật/tắt nhanh (nếu cửa sổ Cài đặt đang đóng thì mở lên; nếu đang mở thì đóng lại).
   - **Bấm nút `Cài đặt` trong `Expanded` / `AntiExpanded`:** Mở và đưa cửa sổ Cài đặt lên trước (`SetForegroundWindow`).
   - **Menu System Tray (`Cài đặt nhanh` / `Cài đặt`):** Mở và đưa cửa sổ Cài đặt lên trước.
3. **Bố cục 2 cột với 5 Tab bên trái (`172 DIP`) và nội dung cuộn mượt bên phải:**
   - **Tab 1 — `Hiển thị`:**
     - `Tự ẩn khi rảnh`, `Ẩn toàn màn hình`, `Thu gọn sau 4s`, `Sóng nhạc động`.
     - `Chuyển phiên nhạc`: `Tự động` / `Thủ công`.
     - `Màn hình hiển thị`: liệt kê đầy đủ các màn hình phát hiện được (`1 - Chính 1920x1080`, màn hình phụ...) để bấm chọn trực tiếp.
   - **Tab 2 — `HUD & Âm thanh`:**
     - `HUD Âm lượng`, `Cuộn chỉnh loa`, `HUD Pin / Sạc`, `HUD Thiết bị`.
     - Khối **Thiết bị phát âm thanh**: liệt kê thiết bị `eRender` kèm icon (`Loa` / `Tai nghe` / `Bluetooth`) và trạng thái `"Đang dùng"`, bấm chọn chuyển ngay qua `IPolicyConfig`.
   - **Tab 3 — `Thông báo`:**
     - Công tắc tổng `Thông báo ứng dụng`.
     - Danh sách ứng dụng đã ghi nhận (`Zalo`, `Google Chrome`, `Discord`...) kèm icon và công tắc bật/tắt riêng từng app đồng bộ 2 chiều với System Tray & `config.ini`.
   - **Tab 4 — `Theme ảnh`:**
     - **Vùng hiển thị Preview lớn cố định ngay phía trên (co giãn rộng theo cửa sổ Maximize, tối thiểu `>= 220 DIP` chiều cao)**, đặt trên nền mẫu chuyển sắc sáng/tối để nhìn rõ độ trong suốt, lớp phủ tối và độ tương phản chữ.
     - Thanh chuyển dạng ngay trong vùng Preview (`Tất cả | Thu gọn | Mở rộng | Thông báo | Anti | HUD | Thiết bị phát`): mặc định `Tất cả` hiển thị đồng thời lưới **tất cả các dạng** (khi Maximize đủ chỗ trưng bày rõ ràng nhiều dạng ở cỡ lớn/nguyên cỡ); bấm vào từng dạng (hoặc bấm trực tiếp lên mẫu) sẽ tập trung hiển thị đúng dạng đó ở tỷ lệ thật `1:1`.
     - Ngay bên dưới vùng Preview (hiển thị đồng thời không bị che khuất khi kéo thanh trượt): hàng `Chọn ảnh` / `Xóa`, 2 công tắc `Dùng ảnh làm nền Island`, `Lấy màu nhấn từ ảnh`, và hai thanh trượt kéo mượt (`SetCapture`): `Độ mờ nền (0..28px)` và `Lớp phủ tối (0..100%)`.
   - **Tab 5 — `Anti & Hệ thống`:**
     - `Theo dõi Anti` + nút `Cài / Gỡ Hook Anti`.
     - `Khởi động cùng Windows`.
     - Thẻ `Kiểm tra cập nhật` (hiển thị phiên bản `v0.4.0` + chấm `live` / trạng thái có bản mới).
   - **Chân cột trái:** Giữ cố định 2 nút thao tác nhanh `Ẩn tạm đảo` và `Thoát ứng dụng` (màu đỏ trầm).
4. **Live Preview trên Dynamic Island:**
   - Khi mở cửa sổ Cài đặt, viên thuốc Dynamic Island ở mép trên không bị thay thế bởi bảng Cài đặt mà giữ nguyên hoạt động (`Compact` / `Expanded` / `Slim`) để người dùng thấy trực tiếp mọi thay đổi (Theme, độ mờ, lớp phủ tối, `Thu gọn sau 4s`, sóng nhạc...) theo thời gian thực.

---

## 3. Ràng buộc kỹ thuật & Phi chức năng
- **Dùng chung GPU Device & Compositor:** Tuyệt đối không tạo `D3D11Device`, `D2D1Device`, `IDWriteFactory` hay `DispatcherQueueController` thứ hai; cửa sổ Cài đặt chia sẻ `Compositor` / `CompositionGraphicsDevice` / `ID2D1DeviceContext` / `BrushPalette` / `TextFormats` của `IslandRenderer`, chỉ cấp thêm một `DesktopWindowTarget` + `CompositionDrawingSurface` riêng lúc mở và drop sạch khi đóng.
- **Thu gọn bề mặt viên thuốc chính:** Giảm `MAX_SURFACE_HEIGHT_DIP` của Dynamic Island từ `676.0` xuống còn **`320.0`** (đủ cho `Expanded`, `AudioDevices`, `AppNotification`, `Notice` và `File Shelf`).
- **Tái sử dụng helper & an toàn modal:** Toàn bộ hộp thoại `IFileOpenDialog` (`Chọn ảnh`), `MessageBox`-free `Notice` cập nhật và `SetCapture` thanh trượt tiếp tục giải phóng borrow `&mut WindowController` trước khi chạy vòng lặp modal.
- **Không emoji, tiếng Việt có dấu chuẩn xác, `0% CPU` khi đứng yên, không đánh thức GPU rời NVIDIA RTX 3050.**

---

## 4. Tiêu chí nghiệm thu (Acceptance Criteria)
1. Bấm chuột phải lên đảo / nút `Cài đặt` / menu Tray mở đúng cửa sổ Cài đặt Liquid Glass ở trạng thái `Maximize` phủ đúng vùng làm việc `rcWork` (không đè Taskbar, đảo vẫn nổi phía trên), và hỗ trợ thu nhỏ về `720 x 520 DIP` / kéo di chuyển tự do; ấn chuột phải lần nữa lên đảo hoặc bấm `X` / `Esc` đóng sạch cửa sổ.
2. Thay đổi từng mục trên 5 tab đều có hiệu lực tức thì trên đảo, lưu vào `config.ini` và đồng bộ menu System Tray.
3. Cuộn chuột mượt ở các danh sách dài trong tab (Thông báo ứng dụng, Thiết bị phát, Màn hình) không vượt biên vẽ.
4. Kéo 2 thanh trượt Theme ảnh mượt trên `144Hz`, cập nhật Live Preview ngay trên viên thuốc mép trên.
5. Khi đóng cửa sổ Cài đặt, `HWND` và `CompositionDrawingSurface` phụ được hủy sạch, `MAX_SURFACE_HEIGHT_DIP` của đảo chính chỉ còn `320 DIP`, `HANDLES` và `PrivateMemory` không rò rỉ sau nhiều chu kỳ mở/đóng.
6. Vượt qua `cargo clippy --locked --all-targets -- -D warnings`, toàn bộ `cargo test --locked`, và chạy kiểm chứng thực tế trên bản release local.
