# ĐẶC TẢ TÍNH NĂNG: NÂNG CẤP UI/UX & TRỢ NĂNG THEO APPLE HIG (`apple-hig-polish`)

- **Mã tính năng (Slug):** `apple-hig-polish`
- **Phiên bản mục tiêu:** `v0.4.2`
- **Ngày lập:** 2026-12-11
- **Trạng thái:** Phase 2 (Specify) — Chờ duyệt Kế hoạch Phase 4 (`plan.md`).

---

## 1. Constitution (Nguyên tắc bất biến của dự án)
Tham chiếu [GEMINI.md](../../GEMINI.md):
1. **Thuần Rust Native, không thêm phụ thuộc mới:** Chỉ sử dụng stdlib Rust và các feature Win32/WinRT đã có sẵn trong `Cargo.toml` (`windows = "0.62.2"`).
2. **Bảo toàn hiệu năng Hybrid GPU & 0% CPU khi rảnh:** Tuyệt đối không đánh thức card rời NVIDIA RTX 3050, không chạy poll định kỳ cho cài đặt hệ thống (chỉ đọc lúc khởi động và khi nhận `WM_SETTINGCHANGE`).
3. **Đồng bộ nguyên tử Liquid Glass 144Hz:** Duy trì kiến trúc `CompositionDrawingSurface` + `WinRtBackdropLayer` và quy tắc chỉ cắt `CreateRoundRectRgn` sau khi hoạt ảnh dừng hẳn (`Lỗi #012`).
4. **Không cắt giảm Trợ năng, Kiểm tra đầu vào & An toàn tài nguyên:** Đóng mọi handle Win32/Registry an toàn (RAII), không dùng `unwrap()`/`expect()` trên dữ liệu từ hệ điều hành, không dùng emoji và giữ tiếng Việt có dấu chuẩn xác.

---

## 2. Vấn đề & Mục tiêu
Từ đợt rà soát toàn diện UI/UX bản `v0.4.1` theo chuẩn Apple Human Interface Guidelines (skill `apple-design`), dự án còn 4 khoảng trống lớn cần giải quyết để hoàn thiện trải nghiệm desktop chuyên nghiệp:
1. **Thiếu phản hồi Trợ năng Windows:** Chưa tôn trọng cài đặt `Reduce Transparency`, `Reduce Motion` và `High Contrast` của hệ điều hành.
2. **Thiếu điều khiển bằng bàn phím trong Cửa sổ Cài đặt:** Hiện mới hỗ trợ duy nhất phím `Esc`; chưa có `Tab`, mũi tên, `Space`/`Enter` và vòng hiển thị focus.
3. **Chưa tách lớp Liquid Glass & tinh chỉnh Cửa sổ Cài đặt:** Cửa sổ Cài đặt đang dùng chung mức mờ mỏng (`sigma = 7.5` — biến thể *Clear*) với viên thuốc nổi và không tách lớp nội dung; ảnh nền sáng với `dark_overlay` thấp làm giảm tương phản chữ; tiêu đề cửa sổ cố định không đổi theo Tab; chưa nhớ Tab gần nhất; nút `"Thoát ứng dụng"` ở đáy sidebar thoát tức thì không có bước xác nhận.
4. **Công thái học vùng chạm & Bo góc đồng tâm:** Một số nút ở Khay tệp và Thông báo còn hẹp (`22–24 DIP`) hoặc quá sát nhau (`2 DIP` giữa tickbox và vùng kéo); bán kính bo góc ảnh bìa/icon chưa đồng tâm hoàn toàn với vỏ viên thuốc.

---

## 3. Người dùng & User Stories
- **US1 (Trợ năng hệ thống):** Là người dùng bật *Tắt hiệu ứng trong suốt*, *Tắt hiệu ứng chuyển động* hoặc *Tương phản cao* trong Windows Settings, tôi muốn Dynamic Island và Cửa sổ Cài đặt tự động thích ứng tức thì mà không phải chỉnh tay lại trong app.
- **US2 (Bàn phím):** Là người dùng quen thao tác bàn phím, tôi muốn mở Cửa sổ Cài đặt và dùng `Tab` / `Shift+Tab`, phím mũi tên, `Space`/`Enter`, `Ctrl+1..7` để duyệt tab, bật công tắc và chỉnh thanh trượt với vòng focus nhìn thấy rõ.
- **US3 (Cửa sổ Cài đặt Liquid Glass chuẩn phân cấp):** Là người dùng cấu hình nhiều mục (160 app thông báo, cắt ảnh Theme), tôi muốn khung nội dung đọc sắc nét trên nền phân tách khỏi Sidebar kính mờ (biến thể Regular), chữ đạt cỡ đọc thoải mái `13 DIP`, nhớ Tab mở lần cuối và không bị thoát nhầm khi lỡ bấm nút Thoát.
- **US4 (Tương tác chính xác trên Island & Khay tệp):** Là người dùng kéo thả tệp và đọc thông báo nhanh, tôi muốn không bấm nhầm giữa tickbox và vùng kéo tệp, dễ bấm nút Đóng/Chọn tất cả, và thấy ảnh bìa/icon bo góc hài hòa đồng tâm với vỏ viên thuốc.

---

## 4. Yêu cầu chức năng
1. **Thích ứng Trợ năng Windows (System Accessibility):**
   - Đọc `EnableTransparency` (Registry `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`), `SPI_GETCLIENTAREAANIMATION` và `SPI_GETHIGHCONTRAST` khi khởi động và khi nhận `WM_SETTINGCHANGE`.
   - `reduce_transparency == true`: tắt `WinRtBackdropLayer` trên cả Island lẫn Cửa sổ Cài đặt, vẽ nền đục `bg (0.96)`.
   - `high_contrast == true`: dùng nền đục + viền tương phản cao (`1.5 DIP`).
   - `reduce_motion == true`: tắt độ nảy của lò xo `IslandAnimator` (chuyển sang tắt dần tới hạn nhanh / không overshoot).
2. **Điều hướng bàn phím Cửa sổ Cài đặt:**
   - Quản lý `focused_action: Option<UiAction>` trong `DetachedSettingsState`.
   - Hỗ trợ `Tab` / `Shift+Tab` (duyệt tuần tự control khả dụng), `Up`/`Down`, `Left`/`Right` (chỉnh giá trị slider đang focus), `Space`/`Enter` (kích hoạt), `Ctrl+1..7` (chuyển nhanh 7 tab), `Esc` (đóng cửa sổ).
   - Tự cuộn khung nội dung nếu control đang focus nằm ngoài vùng nhìn thấy; xóa focus vòng khi thao tác chuột (tránh rối mắt).
   - Vẽ vòng focus `2.0 DIP` màu `sys_accent` quanh control đang focus.
3. **Nâng cấp Liquid Glass & Cửa sổ Cài đặt:**
   - Tách cấu hình blur của `DetachedSurfaceHost` sang biến thể **Regular** (`blur_sigma = 22.0`), giữ **Clear** (`blur_sigma = 7.5`) cho viên thuốc Island.
   - Phủ lớp nền nội dung (`Content Layer`) đục hơn (`alpha 0.84`) trong vùng `m.content_view` của Cửa sổ Cài đặt để phân tách rõ khỏi Sidebar kính mờ.
   - Khi `theme_bg_enabled == true`, tăng độ đục thẻ `surface_card` lên `0.68` để đảm bảo độ tương phản chữ `>= 4.5:1` ngay cả với ảnh nền sáng trắng.
   - Cập nhật tiêu đề cửa sổ Cài đặt theo tab đang mở (`"Cài đặt · <Tên Tab>"`) và lưu `last_settings_tab` vào `config.ini` để khôi phục lần mở sau.
   - Nâng cỡ chữ `body_left` / `button` trong Cửa sổ Cài đặt lên `13.0 DIP` và bổ sung slot `Heading` (`17.0 DIP`, SemiBold) cho tiêu đề đầu mỗi tab.
   - Đổi nhãn `"Ẩn tạm thời"` -> `"Ẩn Island"`, chỉ hiện chấm báo trên tiêu đề khi thực sự có bản cập nhật mới (`available_update_tag.is_some()`), và thêm xác nhận inline 2 bước (`"Bấm lại để thoát"`, tự hủy sau 3 giây hoặc khi bấm chỗ khác) cho nút `"Thoát ứng dụng"`.
4. **Công thái học Hitbox & Bo góc đồng tâm:**
   - Tăng khe hở giữa `ShelfToggleSelect` và `ShelfDragItem` từ `2 DIP` lên `8 DIP`.
   - Nâng chiều cao nút `AppNotifDismiss` (`26 x 26 DIP`), `ShelfClose` (`68 x 26 DIP`), `ShelfToggleSelectAll` (`140 x 26 DIP`).
   - Áp dụng bo góc đồng tâm (`inner_radius = outer_radius - padding`): ảnh bìa `Expanded` dùng `12.0 DIP`, icon `AppNotification` dùng `10.0 DIP`.

---

## 5. Yêu cầu phi chức năng
- Không thêm crate mới hoặc feature `Cargo.toml` mới.
- Không làm tăng CPU idle (`0%` khi đứng yên), không đánh thức GPU rời NVIDIA.
- Không phá vỡ bất kỳ unit test hoặc hành vi hiện có nào (`63/63` + `1/1` tests tiếp tục đạt và có test mới cho từng nhóm).
- Tuân thủ tuyệt đối không emoji, tiếng Việt có dấu đầy đủ.

---

## 6. Tiêu chí nghiệm thu (Acceptance Criteria)
- [ ] **AC1:** Có bộ test xác nhận trạng thái `AccessibilityPrefs` (`reduce_transparency`, `reduce_motion`, `high_contrast`) thay đổi đúng hành vi lò xo (không overshoot khi `reduce_motion`) và nền đục (không gọi backdrop khi `reduce_transparency` / `high_contrast`).
- [ ] **AC2:** Có test tích hợp xác nhận điều hướng bàn phím trong Cửa sổ Cài đặt (`Tab`, `Shift+Tab`, `Space`/`Enter`, `Left`/`Right` đổi giá trị slider, `Ctrl+1..7` đổi tab).
- [ ] **AC3:** Cửa sổ Cài đặt dùng blur `Regular` (`sigma = 22.0`), tách rõ lớp nền Content Layer, giữ độ tương phản chữ trắng `>= 4.5:1` khi bật Theme ảnh trắng `#FFFFFF` (kiểm chứng bằng unit test GPU `CPU_READ`).
- [ ] **AC4:** Tiêu đề Cài đặt hiển thị theo Tab đang mở, `last_settings_tab` lưu/đọc đúng qua `config.ini`, nút `"Thoát ứng dụng"` yêu cầu xác nhận lần 2 trước khi thoát.
- [ ] **AC5:** Khoảng cách `ShelfToggleSelect` – `ShelfDragItem` đạt `>= 8 DIP`, chiều cao các nút nhỏ đạt `>= 26 DIP`, góc bo ảnh bìa `Expanded = 12.0 DIP` và icon `AppNotification = 10.0 DIP`.
- [ ] **AC6:** `cargo clippy --locked --all-targets -- -D warnings` sạch (`0` cảnh báo), toàn bộ `cargo test --locked` đạt `100%`, kiểm chứng chạy thực tế trên bản release `.exe`.

---

## 7. Ngoài phạm vi (Out of Scope)
- Không triển khai đầy đủ UIA COM Provider (`IRawElementProviderSimple`) cho Narrator trong đợt này (sẽ tách thành đặc tả riêng nếu người dùng cần).
- Không thay đổi các nhãn kỹ thuật quen thuộc (`"HUD & Âm thanh"`, `"Gọn mép 4s"`, `"Hook Anti"`) trừ khi người dùng yêu cầu đổi.
- Không triển khai các tính năng mới trong `specs/dynamic-island/ideas.md` (Pomodoro, Privacy Pill, Mixer...).
