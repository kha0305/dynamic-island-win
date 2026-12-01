# BỘ NHỚ TRẠNG THÁI DỰ ÁN & NGỮ CẢNH (TASK MEMORY)

> Tài liệu này lưu giữ toàn bộ bối cảnh hình thành dự án, thông số môi trường thật trên máy và điểm dừng hiện tại theo Quy tắc 22 (Session Continuity) của `global_rules.md`.

---

## 1. Bối cảnh hình thành dự án (Conversation Context)
- **Nhu cầu gốc của người dùng:** Muốn tự làm một công cụ bằng **Rust** trên máy Windows cá nhân; sau khi trao đổi các hướng ý tưởng, người dùng đã chốt ý tưởng làm **Dynamic Island cho Windows 11** (mô phỏng trải nghiệm viên thuốc / Notch thông minh trên iOS và macOS như NotchNook / Alcove / BoringNotch).
- **Lý do kỹ thuật được lưu ý từ môi trường máy:**
  - Người dùng ưu tiên phần mềm gọn nhẹ, hạn chế phát sinh hàng chục GB thư mục biên dịch rác (`target/`, `node_modules/`).
  - Trên máy đang chạy song song hai card đồ họa (AMD Radeon tích hợp + NVIDIA RTX 3050 Laptop GPU), nên ứng dụng chạy nền cần thiết kế tối ưu để không đánh thức card rời NVIDIA khi đang chờ.
  - Người dùng cũng hay sử dụng các công cụ cục bộ trên máy (như app dịch màn hình `D:\tool\dich-AI`, công cụ `GoodbyeDPI` trong `C:\Users\ASUS\Desktop\New folder`, các launcher/script tiện ích), có thể tích hợp ở Giai đoạn 3 nếu cần.

---

## 2. Thông số hệ thống đã kiểm chứng (Verified Environment)
- **Thư mục gốc dự án:** `C:\Users\ASUS\Desktop\New folder\win-dynamic-island`
- **Hệ điều hành:** Microsoft Windows 11 Pro (Version `10.0.26300.0`, Build `26300`)
- **Trình biên dịch Rust:**
  - `rustc 1.100.0 (0ef1bc386 2026-11-09)`
  - `cargo 1.100.0 (3acc79c0c 2026-11-05)`
- **Đồ họa:** AMD Radeon(TM) Graphics + NVIDIA GeForce RTX 3050 Laptop GPU

---

## 3. Trạng thái các tệp và pha phát triển
| Thành phần | Đường dẫn | Trạng thái | Ghi chú |
| :--- | :--- | :--- | :--- |
| Luật riêng dự án | `GEMINI.md` | HOÀN TẤT | Kế thừa `global_rules.md` + ràng buộc Win32/Rust |
| Nhật ký hoạt động | `NHAT_KY_HOAT_DONG.md` | HOÀN TẤT | Đã ghi `Mục #001–#053` đến bản phát hành `v0.4.0` |
| Sổ tay kiểm tra bug | `SO_TAY_KIEM_TRA_BUG.md` | HOÀN TẤT | Đã ghi `Lỗi #001–#035` và đối chiếu trước khi giao (`63/63` + `1/1`) |
| Đặc tả tính năng | `specs/detached-settings-window/spec.md`, `specs/file-shelf-settings/spec.md` | ĐÃ PHÁT HÀNH | Đặc tả cửa sổ Cài đặt độc lập & Tab Khay tệp + Đếm thư mục (`v0.4.0`) |
| Kế hoạch & Công việc | `specs/detached-settings-window/{plan,tasks}.md`, `specs/file-shelf-settings/plan.md` | HOÀN TẤT `v0.4.0` | Đã hoàn tất triển khai, sửa bug toàn diện và phát hành `v0.4.0` |
| Mã nguồn & Bản dựng | `Cargo.toml`, `build.rs`, `assets/app.ico`, `src/**/*.rs`, `dist/` | ĐÃ PHÁT HÀNH `v0.4.0` | `clippy --locked` (`0` cảnh báo), `63/63` + `1/1` tests đạt; `dist/win-dynamic-island.exe` `1,406,976 bytes`, `dist/WinDynamicIsland-Setup.exe` `1,893,888 bytes`, `dist/WinDynamicIsland-win64.zip` `702,045 bytes` |

---

## 4. Trạng thái hiện tại & Việc cần làm tiếp theo
1. **Những gì đã hoàn tất ở bản phát hành `v0.4.0` (`Mục #044–#053`):**
   - Tách cửa sổ Cài đặt Liquid Glass độc lập (`SW_SHOWNORMAL`, `1040 x 680` DIP, `Esc`/`X`/chuột phải bật-tắt nhanh) với **7 tab**: `Hiển thị`, `HUD & Âm thanh`, `Thông báo`, `Khay tệp`, `Theme ảnh`, `Anti & Hệ thống`, `Cập nhật`.
   - **Icon app, Thông báo & Anti:** Icon thật ở tiêu đề Cài đặt; nạp icon + tên thật từ `IShellItem` (`SIGDN_NORMALDISPLAY`); nút `Quét app trên máy` (`160` app); khu xem trước đủ 10 trạng thái Anti cho 3 nguồn (`agy CLI`, `Anti IDE`, `Anti App`).
   - **Theme ảnh nâng cao:** Nạp `1024px`, làm mờ `O(w * h)`, cắt/thu phóng `25%..=250%`, phủ kín góc bo tròn, đồng bộ nền & màu nhấn cửa sổ Cài đặt, vùng kéo thanh trượt toàn chiều cao hàng + lăn chuột chỉnh tinh.
   - **Tối ưu hiệu năng (`Mục #051`):** `text_cache` `128` LRU, chia sẻ GPU bitmap khi `theme_blur_px == 0` + `preview <= 320px`, bỏ tính lặp hitbox thanh trượt, trì hoãn trích xuất icon hàng loạt lúc khởi động, cache `ID2D1RoundedRectangleGeometry`.
   - **Khay tệp nâng cao (`Mục #052`):** Đếm đệ quy số tệp + tổng dung lượng thư mục trên luồng nền (`"Đang đếm..."` -> `"{N} tệp · {dung lượng}"`, ngưỡng `10.000+`, bỏ qua symlink/reparse point) với khung nới rộng `336 x 36 DIP/hàng` và tab `Khay tệp` 8 tùy chọn (`Bật`, `Tự ẩn khi trống`, `Bên phải / Bên trái` tự dời Anti phụ đối diện, `Đồng bộ nền Theme`, `Nhấp đúp mở tệp`, `Tự đóng sau khi kéo ra`, `Tự dọn mục đã kéo ra`, `Dọn khay khi thoát app`).
   - **Rà soát bug & An toàn thoát (`Mục #053`):** Sửa triệt để lỗi COM test `Lỗi #034` và nguy cơ Use-After-Free khi thoát từ Cài đặt/Tray `Lỗi #035` (hoãn `DestroyWindow` sang `WM_CLOSE` ngoài borrow `&mut WindowController`).
2. **Trạng thái Git & Release:**
   - Đã commit, push nhánh `main` và đẩy tag `v0.4.0` lên GitHub để CI `.github/workflows/release.yml` tự build và phát hành bản chính thức.
