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
| Nhật ký hoạt động | `NHAT_KY_HOAT_DONG.md` | HOÀN TẤT | Đã ghi `Mục #001–#056` đến bản phát hành `v0.4.1` và kế hoạch `apple-hig-polish` (`v0.4.2`) |
| Sổ tay kiểm tra bug | `SO_TAY_KIEM_TRA_BUG.md` | HOÀN TẤT | Đã ghi `Lỗi #001–#036` và đối chiếu trước khi giao (`63/63` + `1/1`) |
| Đặc tả & Backlog ý tưởng | `specs/apple-hig-polish/spec.md`, `specs/dynamic-island/ideas.md` | CHỜ DUYỆT `v0.4.2` | Đã soạn xong đặc tả nâng cấp UI/UX theo Apple HIG (`apple-hig-polish`) và lưu 13 ý tưởng backlog |
| Kế hoạch & Công việc | `specs/apple-hig-polish/plan.md` | CHỜ DUYỆT (PHASE 4) | Đã lập kế hoạch 4 nhóm nâng cấp (0 crate mới), tạm dừng chờ phiên mai duyệt và triển khai |
| Mã nguồn & Bản dựng | `Cargo.toml`, `build.rs`, `assets/app.ico`, `src/**/*.rs` | ĐÃ PHÁT HÀNH `v0.4.1` | `clippy --locked` (`0` cảnh báo), `63/63` + `1/1` tests đạt; đã cài bản `v0.4.1` và dọn sạch `target/`/`dist/` để giữ gọn nhẹ |

---

## 4. Trạng thái hiện tại & Việc cần làm tiếp theo
1. **Điểm dừng hiện tại (2026-12-11, chưa sửa mã nguồn `src/`):**
   - Đã rà soát toàn bộ UI/UX của bản `v0.4.1` bằng skill `apple-design` và lập xong [specs/apple-hig-polish/spec.md](specs/apple-hig-polish/spec.md) + [specs/apple-hig-polish/plan.md](specs/apple-hig-polish/plan.md) ở **Phase 4**.
   - 4 nhóm hạng mục dự kiến cho `v0.4.2`: (1) Trợ năng hệ thống Windows (`EnableTransparency`, `SPI_GETCLIENTAREAANIMATION`, `SPI_GETHIGHCONTRAST`, `WM_SETTINGCHANGE`); (2) Điều hướng bàn phím đầy đủ + vòng focus trong Cửa sổ Cài đặt; (3) Tách lớp Liquid Glass (`Regular sigma=22.0` vs `Clear sigma=7.5`) + Content Layer + tương phản Theme sáng + tiêu đề theo Tab + nhớ `last_settings_tab` + xác nhận thoát 2 bước; (4) Công thái học Hitbox Khay tệp/Thông báo + bo góc đồng tâm.
2. **Việc cần làm ở phiên tiếp theo:**
   - Người dùng xác nhận duyệt (hoặc điều chỉnh) `specs/apple-hig-polish/plan.md` -> tạo `specs/apple-hig-polish/tasks.md` (Phase 5) -> triển khai cuốn chiếu 5 bước (Phase 6) và kiểm chứng phát hành `v0.4.2`.
3. **Bản phát hành ổn định hiện hành:**
   - Đã hoàn tất và đẩy `v0.4.1` lên `main` + tag `v0.4.1`, đã cài bản `v0.4.1` lên máy (`AppData\Local\Programs\WinDynamicIsland`) và dọn sạch `target/`/`dist/`.
