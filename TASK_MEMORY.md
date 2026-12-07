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
| Nhật ký hoạt động | `NHAT_KY_HOAT_DONG.md` | HOÀN TẤT | Đã ghi `Mục #001–#054` đến bản phát hành hotfix `v0.4.1` |
| Sổ tay kiểm tra bug | `SO_TAY_KIEM_TRA_BUG.md` | HOÀN TẤT | Đã ghi `Lỗi #001–#036` và đối chiếu trước khi giao (`63/63` + `1/1`) |
| Đặc tả tính năng | `specs/detached-settings-window/spec.md`, `specs/file-shelf-settings/spec.md` | ĐÃ PHÁT HÀNH | Đặc tả cửa sổ Cài đặt độc lập & Tab Khay tệp + Đếm thư mục (`v0.4.0`) |
| Kế hoạch & Công việc | `specs/detached-settings-window/{plan,tasks}.md`, `specs/file-shelf-settings/plan.md` | HOÀN TẤT `v0.4.0` | Đã hoàn tất triển khai, sửa bug toàn diện và phát hành `v0.4.0` |
| Mã nguồn & Bản dựng | `Cargo.toml`, `build.rs`, `assets/app.ico`, `src/**/*.rs` | ĐÃ PHÁT HÀNH `v0.4.1` | `clippy --locked` (`0` cảnh báo), `63/63` + `1/1` tests đạt; đã cài bản `v0.4.1` và dọn sạch `target/`/`dist/` để giữ gọn nhẹ |

---

## 4. Trạng thái hiện tại & Việc cần làm tiếp theo
1. **Những gì đã hoàn tất ở bản phát hành `v0.4.1` (`Mục #054`, kế thừa `v0.4.0`):**
   - Sửa `Lỗi #036`: xác thực tồn tại `.exe` trong `are_anti_hooks_installed()`, tự đồng bộ đường dẫn `.exe` trong `~/.gemini/config/hooks.json` khi khởi động nếu lệch/mất, và lên lịch `TIMER_ANTI_EXPIRE_ID` theo `stale_limit_ms()` cho cả slot Anti `is_running()`.
   - Đã cài đặt bản `v0.4.1` lên máy (`AppData\Local\Programs\WinDynamicIsland`) và dọn sạch `target/`/`dist/` giữ thư mục dự án gọn nhẹ.
   - Đã hoàn tất trước đó từ `v0.4.0` (`Mục #044–#053`): Cửa sổ Cài đặt Liquid Glass 7 tab, Theme ảnh `1024px` + cắt/zoom `25%..=250%`, Thông báo đa kênh + quét `160` app, xem trước 10 trạng thái Anti, Khay tệp `336 DIP` đếm đệ quy thư mục + 8 tùy chọn và sửa Use-After-Free khi thoát (`Lỗi #035`).
2. **Trạng thái Git & Release:**
   - Đã commit, push nhánh `main` và đẩy tag `v0.4.1` lên GitHub để CI `.github/workflows/release.yml` tự build và phát hành bản hotfix chính thức.
