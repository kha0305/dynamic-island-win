# DANH SÁCH Ý TƯỞNG MỞ RỘNG (BACKLOG CHỜ DUYỆT)

> **Trạng thái:** Chỉ ghi chú tham khảo cho các phiên bản sau (`v0.4.2+`), **chưa duyệt triển khai**.
> Khi người dùng chọn một hoặc nhiều ý tưởng bên dưới, bắt buộc đi qua đủ quy trình `spec-ponytail` (`GEMINI.md` mục 4) trước khi viết mã nguồn.

---

## 1. Ý tưởng còn lại từ đặc tả gốc (`specs/dynamic-island/spec.md`)

1. **Pomodoro / Hẹn giờ đếm ngược mini trên Island:**
   - Rê chuột, cuộn hoặc chọn nhanh mốc thời gian (`5p`, `15p`, `25p`, tùy chỉnh) trong chế độ mở rộng.
   - Khi thu gọn (`Compact`), hiển thị vòng tròn tiến độ + thời gian còn lại nhỏ gọn; hết giờ bung HUD nhắc nhẹ.
   - *Lưu ý kỹ thuật:* Chỉ bật `SetTimer` nhịp 1 giây khi có bộ đếm đang chạy, giữ `0%` CPU khi rảnh.

2. **Quick Actions / Thanh mở nhanh công cụ cục bộ:**
   - Bổ sung `3–6` nút tắt nhanh trong chế độ mở rộng: bật/tắt Mic toàn hệ thống, chuyển Dark/Light Mode Windows, khóa màn hình, hoặc mở nhanh ứng dụng/script cục bộ của người dùng (tham chiếu `TASK_MEMORY.md`).
   - *Lưu ý kỹ thuật:* Ứng dụng GUI khởi chạy qua `explorer.exe` để đảm bảo mức quyền chuẩn `Medium IL` (`0x2000`).

3. **Theo dõi phần cứng tối giản (CPU / RAM / Tốc độ mạng):**
   - Hiển thị `% CPU`, `RAM đang dùng`, `Upload/Download` trong chế độ mở rộng (chỉ lấy mẫu khi mở rộng hoặc bật tùy chọn).
   - *Lưu ý kỹ thuật:* Chỉ dùng API Win32 (`GetSystemTimes`, `GlobalMemoryStatusEx`, `GetIfTable2`); tuyệt đối không poll NVIDIA RTX 3050 khi rảnh để tránh đánh thức dGPU.

---

## 2. Tiện ích hằng ngày tận dụng hạ tầng sẵn có (ít tăng dung lượng `.exe`)

4. **Lịch sử Clipboard mini & Ghim nhanh ảnh chụp màn hình vào Khay tệp:**
   - Lắng nghe sự kiện thụ động qua `AddClipboardFormatListener` (`0%` CPU lúc chờ).
   - Khi vừa chụp màn hình (`Win + Shift + S`) hoặc sao chép ảnh/đoạn văn bản, hiện HUD ngắn cho phép ghim thẳng ảnh thành tệp `.png` vào `Khay tệp` để kéo thả vào ứng dụng đích.

5. **Theo dõi tải xuống trình duyệt (`Downloads` Live Pill):**
   - Dùng `ReadDirectoryChangesW` theo dõi thư mục `Downloads` khi xuất hiện tệp tạm `.crdownload` / `.part` / `.tmp`.
   - Hiển thị tiến độ dung lượng đang tải; khi tải xong hiện nút đưa nhanh vào `Khay tệp` hoặc mở thư mục chứa.

6. **Cân bằng âm lượng từng ứng dụng (Per-App Volume Mixer mini):**
   - Mở rộng từ `src/hud/` dùng WASAPI `IAudioSessionManager2` để hiển thị và điều chỉnh/tắt tiếng riêng từng ứng dụng đang phát âm thanh (trình duyệt, game, nhạc, chat) ngay trong Island.

7. **Xem trước thumbnail & Nén/thu nhỏ ảnh ngay trong `Khay tệp`:**
   - Dùng `IShellItemImageFactory` giải mã thumbnail nhỏ cho tệp ảnh trong `Khay tệp` thay cho icon mặc định.
   - Tận dụng `IWICImagingFactory` có sẵn để nén sang `.jpg` hoặc thu gọn độ phân giải (`1280px` / `1920px`) phục vụ gửi qua app chat giới hạn dung lượng.
   - Tùy chọn gom nhiều tệp đang tick thành một tệp `.zip` kéo thả ra ngoài.

8. **Chế độ giữ sáng màn hình tạm thời (Keep Awake / Caffeine):**
   - Dùng `SetThreadExecutionState(ES_DISPLAY_REQUIRED | ES_CONTINUOUS)` với các mốc `30 phút / 1 giờ / Vô thời hạn`, kèm chấm báo trạng thái trên dải `Slim`.

---

## 3. Bảo mật, quyền riêng tư & Điều khiển nâng cao

9. **Privacy Pill (Phát hiện Mic / Camera) & Chế độ bảo mật khi Share Screen:**
   - Lắng nghe thay đổi từ Registry `ConsentStore\microphone` và `ConsentStore\webcam` qua `RegNotifyChangeKeyValue` (không poll định kỳ).
   - Hiện chấm cam/xanh lá báo ứng dụng nào đang dùng Mic/Camera kèm nút Mute Mic nhanh; tùy chọn tự ẩn nội dung thông báo nhạy cảm (chỉ báo tên app + `"Có tin nhắn mới"`) khi đang gọi video hoặc chia sẻ màn hình.

10. **Trích chữ từ ảnh (Win11 Native OCR) từ `Khay tệp` hoặc Clipboard:**
    - Dùng `Windows.Media.Ocr` tích hợp sẵn của Windows 11 để chép chữ từ ảnh trong Khay/Clipboard hoặc đẩy sang công cụ dịch màn hình cục bộ.

11. **Phím tắt toàn cục (`RegisterHotKey`) & Tiện ích cửa sổ:**
    - Gán phím tắt bung nhanh `Expanded`, mở `Khay tệp`, bật/tắt `Keep Awake`, hoặc ẩn khẩn cấp toàn bộ Island (`Boss Key`).
    - Ghim cửa sổ đang chọn nổi lên trên (`HWND_TOPMOST`), thông báo chuyển `Virtual Desktop`, và thanh trượt độ sáng màn hình (`Brightness HUD` qua DDC/CI hoặc WMI).

12. **Tùy biến dải `Slim` & Ghi chú nhanh (Scratchpad):**
    - Tùy chọn thay chuỗi `"Dynamic Island"` trên dải `Slim` khi rảnh bằng đồng hồ `HH:MM`, `% Pin`, hoặc số thông báo chưa đọc.
    - Ghi chú nhanh 1 trang lưu tại `%LOCALAPPDATA%\WinDynamicIsland\notes.txt`.

---

## 4. Nâng cấp riêng cho theo dõi `Anti`

13. **Đếm thời gian chạy live, âm báo hoàn tất & Lịch sử phiên gần nhất:**
    - Hiển thị bộ đếm thời gian tác vụ đang chạy (`mm:ss`) trên `AntiExpanded` / viên `Anti`.
    - Phát âm thanh hệ thống nhẹ (tùy chọn tắt/bật) khi trạng thái chuyển sang `Đang chờ duyệt` hoặc `Hoàn tất` trong lúc cửa sổ Anti không foreground.
    - Lưu danh sách `5` phiên hoàn tất gần nhất trong `AntiExpanded` để bấm mở lại đúng workspace.
