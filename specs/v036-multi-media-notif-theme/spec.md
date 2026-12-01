# ĐẶC TẢ KỸ THUẬT: WIN DYNAMIC ISLAND v0.3.6

- **Mã tính năng (Slug):** `v036-multi-media-notif-theme`
- **Phiên bản mục tiêu:** `0.3.6`
- **Ngày lập:** 2026-12-01
- **Trạng thái:** Đã chốt Phase 3 & duyệt Plan Phase 4 — bắt đầu triển khai `v0.3.6`

---

## 1. Tổng quan phạm vi v0.3.6
Phiên bản `v0.3.6` bổ sung 3 nhóm tính năng lớn trên nền kiến trúc thuần Rust Native (`Win32` + `WinRT Composition` + `Direct2D/DirectWrite` + `WIC`) của `v0.3.5`:
1. **Multi-session media GSMTC:** Hỗ trợ nhiều nguồn phát nhạc cùng lúc qua `GetSessions()`, chuyển thủ công hoặc tự động theo nguồn phát mới nhất.
2. **Thông báo ứng dụng Windows theo skin từng app:** Hiển thị thông báo hệ thống với icon và màu chủ đạo của từng ứng dụng, tự bung 4 giây, xếp chồng khi nhiều thông báo, và lọc từng app từ khay hệ thống.
3. **Theme ảnh tự chọn:** Cho phép chọn ảnh `.jpg`/`.png` trong `Settings`, sao chép vào thư mục dữ liệu riêng của app (không lưu đường dẫn gốc), làm nền mờ sau lớp kính và trích màu chủ đạo ưu tiên hơn ảnh bìa nhạc.

---

## 2. Yêu cầu chi tiết từng tính năng

### 2.1. Multi-session media GSMTC
- **Nguồn dữ liệu thuần GSMTC:**
  - Sử dụng duy nhất `GlobalSystemMediaTransportControlsSessionManager::GetSessions()`, sự kiện `SessionsChanged`, `CurrentSessionChanged` và các sự kiện trên từng phiên (`MediaPropertiesChanged`, `PlaybackInfoChanged`, `TimelinePropertiesChanged`).
  - Tuyệt đối không đọc tiêu đề cửa sổ (`GetWindowTextW`) hay WASAPI để suy đoán tên bài hát hoặc phiên đang phát.
- **Lựa chọn mặc định & chuyển phiên:**
  - Mặc định hiển thị phiên đang ở trạng thái `Playing` (nếu có nhiều phiên từng phát, chọn phiên chuyển sang `Playing` gần nhất).
  - Bổ sung cài đặt chế độ chuyển `MediaSwitchMode`:
    - `AutoFollow`: Tự động chuyển theo phiên vừa bắt đầu phát (`Playing`) gần nhất.
    - `Manual`: Khi người dùng bấm chọn tên app trên giao diện, giữ cố định phiên đó bất kể app khác bắt đầu phát; chỉ tự động rơi về phiên khác khi phiên đang chọn bị đóng khỏi danh sách GSMTC.
- **Tương thích ngược khi có 0 hoặc 1 phiên:**
  - Khi chỉ có `<= 1` session, giao diện (`Compact` / `Expanded` / `Slim`) và hành vi giữ nguyên như `v0.3.5`.
  - Khi có `>= 2` sessions, hiển thị danh sách tên các app (`Chrome`, `Spotify`, `VLC`...) trong `Expanded` để bấm chuyển nhanh, thêm menu con chọn nhanh phiên phát trong menu chuột phải System Tray, và thêm tùy chọn chuyển `AutoFollow` (mặc định) / `Manual` trong `Settings`.

### 2.2. Thông báo app theo skin từng app
- **Nghe thông báo Windows 11:**
  - Thực hiện trên luồng nền riêng, không chặn UI thread, giữ `0% CPU` khi đứng yên.
  - Ràng buộc kỹ thuật Win32 unpackaged: trên Windows 11, API `UserNotificationListener` yêu cầu Package Identity (Sparse MSIX + chứng chỉ tin cậy). Để giữ nguyên khả năng chạy Portable `.zip` và Setup `.exe` chuẩn `asInvoker` không cần MSIX, hướng đề xuất là dùng `ReadDirectoryChangesW` theo dõi thư mục `%LOCALAPPDATA%\Microsoft\Windows\Notifications\` (`wpndatabase.db` / `wpndatabase.db-wal`) và truy vấn read-only qua `winsqlite3.dll` có sẵn trong `System32` (cần xác nhận tại Phase 3).
- **Nội dung & Skin từng app:**
  - Lấy đúng **icon** (qua Win32 Shell `shell:AppsFolder\<AUMID>` / `.exe` icon) và **màu chủ đạo** trích từ icon/bảng nhận diện từng ứng dụng (ví dụ Zalo, Discord, Messenger, Chrome, Edge, Outlook...).
  - Hiển thị trên Island: icon app, tên app, tiêu đề thông báo, 1–2 dòng nội dung tóm tắt, nút `X` bỏ qua và chỉ báo số lượng xếp chồng khi có nhiều thông báo.
- **Hành vi & Xếp chồng:**
  - Có thông báo mới: Island nở ra trong **4 giây** (khi không bị chặn bởi Fullscreen hoặc bảng `Settings`/`AudioDevices` đang mở) rồi tự thu gọn về trạng thái nghỉ trước đó. Nếu đang rê chuột lên thẻ thông báo thì hoãn tự thu cho đến khi rời chuột.
  - Bấm vào thân thông báo: kích hoạt/mở đúng ứng dụng nguồn (`IApplicationActivationManager::ActivateApplication` hoặc `ShellExecuteW`).
  - Bấm nút `X`: bỏ qua thông báo đang xem; nếu hàng đợi còn thông báo xếp chồng thì chuyển ngay sang thông báo kế tiếp, nếu hết thì thu gọn.
  - Bấm vào chỉ báo xếp chồng / nút chuyển tiếp: xem lần lượt các thông báo đang chờ trong hàng đợi (giới hạn hàng đợi gọn nhẹ để không tăng RAM).
- **Lọc theo từng app ở khay hệ thống:**
  - Bổ sung menu con `"Thông báo ứng dụng"` trong `System Tray` gồm công tắc tổng và danh sách các ứng dụng đã từng gửi thông báo để người dùng tick bật/tắt riêng từng app; lưu danh sách app bị tắt vào `config.ini`.

### 2.3. Theme ảnh tự chọn
- **Giao diện chọn trong `Settings`:**
  - Thêm mục `"Theme ảnh nền"` với nút chọn ảnh (mở hộp thoại chọn tệp chuẩn Win32 `IFileOpenDialog` chỉ lọc `*.jpg;*.jpeg;*.png`), khung xem trước ảnh thu nhỏ ngay trong `Settings`, và nút `"Xóa"` để gỡ theme ảnh và quay về theme mặc định hệ thống.
- **Sao chép cục bộ & Không lưu đường dẫn gốc:**
  - Khi người dùng chọn ảnh từ ổ đĩa, ứng dụng sao chép tệp vào thư mục dữ liệu riêng (`%LOCALAPPDATA%\WinDynamicIsland\`) rồi mới nạp từ bản sao cục bộ.
  - Tệp cấu hình `config.ini` không được lưu đường dẫn gốc của tệp nguồn mà người dùng đã chọn.
- **Hiển thị, Tùy chỉnh & Ưu tiên màu sắc:**
  - Dùng ảnh tự chọn (thu nhỏ hợp lý qua WIC để tiết kiệm RAM/VRAM) làm lớp nền mờ phía sau kính `Liquid Glass` và trích màu chủ đạo từ ảnh để làm màu nhấn (`accent` / `accent_soft` / `ambient_glow`).
  - Bổ sung 4 tùy chọn điều chỉnh trực tiếp trong mục `"Theme ảnh nền"` của `Settings` (đồng bộ lưu vào `config.ini`):
    - `"Dùng ảnh làm nền island"` (bật/tắt, mặc định bật).
    - `"Lấy màu nhấn từ ảnh"` (bật/tắt, mặc định bật).
    - `"Độ mờ nền"` (thanh trượt `0px..=28px`, mặc định `14px`).
    - `"Lớp phủ tối"` (thanh trượt `0%..=100%`, mặc định `45%`).
  - **Độ ưu tiên:** Khi Theme ảnh tự chọn đang bật, nền mờ và màu nhấn của Theme ảnh được ưu tiên cao hơn màu/aura từ ảnh bìa nhạc (vẫn giữ ảnh bìa nhỏ để nhận diện bài hát đang phát).

---

## 3. Yêu cầu phi chức năng & Tuân thủ `GEMINI.md`
- **Ngôn ngữ & Ký tự:** Toàn bộ chuỗi giao diện, log, tài liệu dùng tiếng Việt có dấu đầy đủ; tuyệt đối không dùng emoji.
- **Tài nguyên & GPU:** Giữ mức RAM nhẹ tương đương `v0.3.5` (~19–25 MB Private Memory, ~45–50 MB Working Set), `0% CPU` lúc rảnh, không đánh thức GPU rời NVIDIA RTX 3050 (`NV_MODULES=0`), chạy ở `Medium IL` (`0x2000`).
- **Tương tác Windows 11:** Tự ẩn hoàn toàn khi ứng dụng foreground đang chạy toàn màn hình (`auto_hide_fullscreen`), không chiếm focus (`WS_EX_NOACTIVATE`), giữ xuyên chuột vùng trống qua `SetWindowRgn`.
- **Kiểm chứng bắt buộc khi triển khai:** `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --release --locked`, kiểm thử chạy thật bản release trên Windows 11. Không tự ý commit/push nếu người dùng chưa yêu cầu.
