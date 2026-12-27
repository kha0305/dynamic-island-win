# NHẬT KÝ HOẠT ĐỘNG DỰ ÁN WIN DYNAMIC ISLAND

Tài liệu theo dõi tiến độ kỹ thuật, các quyết định thiết kế, kết quả kiểm thử và trạng thái bàn giao giữa các phiên làm việc.

---

## Mục #001: Khởi tạo thư mục dự án, bộ quy chuẩn và ngữ cảnh ban đầu

- **Thời gian thực hiện:** 2026-11-27T17:47:00+07:00
- **Phạm vi công việc:** Thiết lập thư mục dự án mới tại `C:\Users\ASUS\Desktop\New folder\win-dynamic-island` theo đầy đủ quy chuẩn toàn cục (`global_rules.md`) và lưu trữ trọn vẹn ngữ cảnh hình thành ý tưởng từ phiên trao đổi trước.
- **Các tệp đã tạo:**
  1. `GEMINI.md` — Luật riêng và ràng buộc kỹ thuật cho dự án Dynamic Island bằng Rust trên Windows 11.
  2. `NHAT_KY_HOAT_DONG.md` — Nhật ký hoạt động và thông tin bàn giao phiên.
  3. `SO_TAY_KIEM_TRA_BUG.md` — Sổ tay đối chiếu và phòng ngừa lỗi đặc thù Rust + Win32/Overlay.
  4. `TASK_MEMORY.md` — Bộ nhớ tổng hợp bối cảnh dự án, hiện trạng máy và các quyết định đang mở.
  5. `specs/dynamic-island/spec.md` — Đặc tả bài toán Phase 2 theo quy trình Spec-First & Ponytail.
  6. `README.md` — Tài liệu tổng quan và hướng dẫn tiếp quản phiên mới.
  7. `.gitignore` — Loại trừ tệp build nặng (`target/`, `node_modules/`, `dist/`, `.pdb`, `.log`).
- **Kết quả kiểm tra:** Đã kiểm tra tồn tại hệ thống công cụ Rust (`rustc 1.100.0`, `cargo 1.100.0`) và thông số máy (`Windows 11 Pro Build 26300`, AMD Radeon + NVIDIA RTX 3050 Laptop GPU); toàn bộ tài liệu khởi tạo không chứa emoji, chuẩn UTF-8 tiếng Việt có dấu.
- **Trạng thái:** ĐÃ HOÀN TẤT THIẾT LẬP KHUNG DỰ ÁN

---

## Bài học rút ra (Post-Task Learning)
- **Kiểm soát dung lượng build Rust:** Từ kinh nghiệm dọn dẹp 26.22 GB thư mục `target/` debug ở không gian làm việc trước đó, dự án này cần cấu hình `.gitignore` chuẩn ngay từ đầu và phân tách rõ tệp `.exe` release thành phẩm khi xuất bản.
- **Tránh đánh thức GPU rời trên laptop Hybrid:** Trên máy có cả AMD Radeon và NVIDIA RTX 3050 Laptop GPU, các thành phần giao diện nền Windows nếu gọi trực tiếp tài nguyên tăng tốc nặng không cần thiết có thể đánh thức GPU rời gây tốn pin hoặc trễ thao tác. Cần thiết kế lớp vẽ gọn nhẹ và ưu tiên iGPU.

---

## Mục #002: Hoàn tất Bước 1 — Khung dự án, Cửa sổ Overlay DirectComposition và System Tray

- **Thời gian thực hiện:** 2026-11-27T17:58:35+07:00
- **Phạm vi công việc:** Triển khai và kiểm chứng toàn bộ Bước 1 (T1.1 đến T1.4) theo kế hoạch đã duyệt.
- **Các tệp đã tạo/cập nhật:**
  1. `Cargo.toml` — Chỉ dùng duy nhất crate `windows = "0.62.2"` (15 gói phụ thuộc trong `Cargo.lock`).
  2. `src/state.rs` — Định nghĩa `IslandMode`, `AppConfig`, tính toán bề mặt cố định, căn giữa đa màn hình/DPI và vùng `SetWindowRgn` có phần đệm antialiasing 2 px.
  3. `src/tray.rs` — Tạo biểu tượng viên thuốc 16x16 trong bộ nhớ (`CreateIconIndirect`) và System Tray (`Shell_NotifyIconW`) với menu tiếng Việt có dấu chuẩn, dọn dẹp tài nguyên qua `Drop`.
  4. `src/renderer.rs` — Khởi tạo DXGI chọn GPU tiết kiệm điện (`DXGI_GPU_PREFERENCE_MINIMUM_POWER`), D3D11 + DirectComposition + Direct2D vẽ viên thuốc bo tròn lên SwapChain kích thước cố định.
  5. `src/window.rs` — Cửa sổ `WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP | WS_EX_NOACTIVATE`, cập nhật `SetWindowRgn` xuyên chuột vùng trống, xử lý hover/click và DPI.
  6. `src/main.rs` — Kích hoạt `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`, khởi tạo COM apartment guard và vòng lặp thông điệp Win32.
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test`: 5/5 test đạt, xác nhận adapter DXGI được chọn là `AMD Radeon(TM) Graphics` (không chọn NVIDIA RTX 3050).
  - Chạy thử `target\debug\win-dynamic-island.exe`: Cửa sổ `WinDynamicIslandWindowClass` có cờ `EXSTYLE=0x08200088`, `RECT=(740,0,1180,164)`, `RGN_BOX=(142,4,297,21)` (`COMPLEXREGION`), Working Set `23.83 MB`, nhận lệnh thoát `IDM_EXIT` với `CLEAN_EXIT=True`, `EXIT_CODE=0`.
- **Trạng thái:** ĐÃ HOÀN TẤT BƯỚC 1 — Sẵn sàng chuyển sang Bước 2 (Vật lý lò xo mượt VSync & DirectWrite).

---

## Mục #003: Hoàn tất MVP v0.1 (Bước 2–4), Menu trực quan và Stress Test không lỗi

- **Thời gian thực hiện:** 2026-11-27T18:18:00+07:00
- **Phạm vi công việc:** Triển khai hoàn chỉnh vật lý lò xo đồng bộ VSync, lớp vẽ Direct2D/DirectWrite, tích hợp Windows GSMTC + WIC thumbnail, bảng điều khiển trực quan ngay trên Island, menu System Tray phân nhóm kèm submenu màn hình, phát hiện Fullscreen, lưu/nạp cấu hình và stress test bản release.
- **Các tệp đã tạo/cập nhật:**
  1. `Cargo.toml` — Thêm `windows-numerics = "0.3.1"` và bật các feature WinRT/WIC/DWM/Accessibility/Registry/Security của `windows = "0.62.2"`.
  2. `src/state.rs` — Bổ sung `SpringScalar` sub-step cố định, `IslandAnimator` cross-fade nội dung, `MediaDisplayState` và hệ thống hitbox dùng chung (`fill_interactive_hitboxes`).
  3. `src/vsync.rs` — Luồng đồng bộ VBlank/sóng nhạc với 3 mức `TickerMode` (`Off`, `VSync`, `VisualizerSlow`) ngủ hoàn toàn khi đứng yên.
  4. `src/renderer.rs` — Vẽ Direct2D + DirectWrite hỗ trợ cắt ellipsis UTF-8, clip bo tròn `D2D1_LAYER_PARAMETERS1`, tái sử dụng buffer UTF-16 & hitbox, upload ảnh bìa bo góc và giao diện `Settings` trực quan.
  5. `src/media.rs` — Luồng nền WinRT GSMTC (`RoInitialize`), lắng nghe đổi bài/trạng thái phát, giải mã và thu nhỏ ảnh bìa về tối đa `96x96 px` bằng WIC.
  6. `src/config.rs` — Đọc/ghi cấu hình `%LOCALAPPDATA%\WinDynamicIsland\config.ini` và quản lý Autostart Registry `HKCU\...\Run` khi người dùng chọn.
  7. `src/watcher.rs` — Liệt kê đa màn hình + DPI (`EnumDisplayMonitors`), hook `EVENT_SYSTEM_FOREGROUND` (`SetWinEventHook`) và phát hiện Fullscreen kết hợp `SHQueryUserNotificationState`.
  8. `src/tray.rs` — Nâng cấp menu System Tray phân nhóm rõ ràng, hiển thị trạng thái, submenu danh sách màn hình thật và các nút điều khiển nhanh.
  9. `src/window.rs` & `src/main.rs` — Hợp nhất điều phối sự kiện, con trỏ bàn tay/mũi tên, ẩn tức thì khi Fullscreen và xử lý khôi phục từ Tray khi tự ẩn lúc rảnh.
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test`: **16/16** test đạt (bao gồm kiểm thử tích hợp Win32 `HWND` thật cho Fullscreen và kiểm chứng chọn adapter `AMD Radeon(TM) Graphics`).
  - `cargo build --release`: Tạo tệp `target\release\win-dynamic-island.exe` dung lượng **407.5 KB**.
  - Kiểm thử bản release `.exe`:
    - Khởi tạo idle 3 giây: `CPU_3S_MS=0.00`, `WS_MB=42.16`, `PRIV_MB=13.95`, `HANDLES=300`.
    - Stress test 40 chu kỳ co giãn liên tục: `PRE_HANDLES=311` -> `POST_HANDLES=311` (0 rò rỉ handle), `PRE_PRIV_MB=27.58` -> `POST_PRIV_MB=27.69`, `POST_IDLE_CPU_2S_MS=0.00`.
    - `nvidia-smi`: Không ghi nhận `win-dynamic-island.exe` chạy trên GPU rời NVIDIA RTX 3050.
    - Kiểm thử toàn bộ nút trên giao diện `Settings` (`Tự ẩn khi rảnh`, `Ẩn toàn màn hình`, `Sóng nhạc động`, `Quay lại`, `Cài đặt`, `Ẩn tạm`, `Thoát ứng dụng`), lưu `config.ini`, khôi phục từ Tray và thoát sạch (`CLEAN_EXIT=True`, `EXIT_CODE=0`).
- **Trạng thái:** ĐÃ HOÀN TẤT NGHIỆM THU MVP v0.1

---

## Mục #004: Bổ sung Timeline + Tua nhạc, sửa bắt ảnh bìa Chrome và tối ưu kích thước hiển thị

- **Thời gian thực hiện:** 2026-11-27T18:38:30+07:00
- **Phạm vi công việc:** Xử lý toàn bộ phản hồi thực tế từ ảnh chụp màn hình trên Windows 11 + Chrome YouTube.
- **Các thay đổi đã triển khai:**
  1. `src/state.rs`: Thêm `TimelineState` (tính tiến độ theo `FILETIME` ticks, format `MM:SS`/`H:MM:SS`, tính vị trí tua `seek_ticks_for_ratio`), nâng kích thước `Slim` (`196x30` DIP), `Compact` (`276x36` DIP), `Expanded` (`416x160` DIP) và hitbox `SeekTimeline`.
  2. `src/media.rs`: Lắng nghe `TimelinePropertiesChanged`, đọc `GetTimelineProperties()`, hỗ trợ `MediaCommand::Seek` (`TryChangePlaybackPositionAsync`), kiểm tra thay đổi ảnh bìa bằng mã băm `fnv1a64` để bắt được ảnh YouTube tải ở nhịp 2 của Chrome.
  3. `src/renderer.rs`: Cắt vuông tâm ảnh (`compute_center_crop_rect`) cho thumbnail 16:9, sửa nhãn nguồn phát sang `small_left` căn trái thẳng hàng, vẽ thanh Timeline có điểm chỉ báo hover và hiển thị rõ ràng hơn ở `Slim`.
  4. `src/window.rs`: Bỏ timer 3 giây tự thu về thanh mảnh; giữ `Compact` xuyên suốt khi đang có nhạc, giữ `Expanded` cho tới khi người dùng chủ động đóng, và chỉ bật timer timeline 1 giây khi đang mở `Expanded` phát nhạc.
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test`: **18/18** test đạt (bổ sung test `fnv1a` và `timeline_progress_and_formatting_work_accurately`).
  - `cargo build --release`: Tạo `target\release\win-dynamic-island.exe` dung lượng **419.0 KB**.
  - Kiểm thử chạy thật trên bản release cùng session Chrome đang phát: Tự mở `Compact` (`276x36`, `INIT_RGN=(92,4,371,43)`, `IDLE_3S_MS=15.63`, `PRIV_MB=19.58`), bung `Expanded` (`416x160`, `EXPANDED_RGN=(22,4,441,167)`) giữ nguyên sau 4 giây không tự thu, bấm Timeline và nút `Cài đặt` mở `Settings`, thoát sạch (`CLEAN_EXIT=True`, `EXIT_CODE=0`).
- **Trạng thái:** ĐÃ HOÀN TẤT SỬA LỖI VÀ NGHIỆM THU LẠI

---

## Mục #005: Nâng cấp nút điều khiển tròn trịa bằng hình học vector Direct2D

- **Thời gian thực hiện:** 2026-11-27T18:41:25+07:00
- **Phạm vi công việc:** Thay thế các ký tự ASCII `<<`, `||`, `>`, `>>` bằng biểu tượng vector Direct2D bo góc tròn mềm mại và nút tròn hoàn hảo theo phản hồi giao diện.
- **Các thay đổi đã triển khai:**
  1. `src/state.rs`: Chỉnh kích thước 3 nút thành hình tròn hoàn hảo (`34x34` cho Trước/Tiếp và `38x38` cho Phát/Tạm dừng).
  2. `src/renderer.rs`: Tạo sẵn `IconGeometries` (`ID2D1PathGeometry` + `ID2D1StrokeStyle` với `D2D1_CAP_STYLE_ROUND` và `D2D1_LINE_JOIN_ROUND`) và các thanh bo tròn `FillRoundedRectangle` cho biểu tượng Pause/Prev/Next; bo tròn capsule `height * 0.5` cho nút `Cài đặt`.
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test`: **18/18** test đạt.
  - `cargo build --release`: Tạo `target\release\win-dynamic-island.exe` (`420.5 KB`).
  - Kiểm thử chạy thật bản release: `EXPANDED_RGN=(22,4,441,167)`, `WS_MB=41.14`, `PRIV_MB=20.64`, bấm nút Phát/Tạm dừng ổn định; kiểm chứng tự thu gọn sau khi rời chuột (`WM_MOUSELEAVE`, cấu hình 10 giây), `CLEAN_EXIT=True`, `EXIT_CODE=0`.
- **Trạng thái:** ĐÃ HOÀN TẤT NÂNG CẤP GIAO DIỆN NÚT TRÒN

---

## Mục #006: Hiệu ứng nền kính mờ (Glass Backdrop) thời gian thực và chỉnh tự thu gọn 5 giây

- **Thời gian thực hiện:** 2026-11-27T19:01:00+07:00
- **Phạm vi công việc:** Triển khai nền hiệu ứng kính mờ (Glass) phía sau viên thuốc và rút ngắn thời gian tự thu gọn sau khi rời chuột từ 10 giây xuống 5 giây.
- **Các thay đổi đã triển khai:**
  1. `Cargo.toml`: Bổ sung các feature `System`, `UI_Composition`, `UI_Composition_Desktop`, `Win32_System_WinRT_Composition` của crate `windows = "0.62.2"`.
  2. `src/window.rs`: Chỉnh `AUTO_COLLAPSE_DELAY_MS` từ `10_000` xuống `5_000`; gọi `self.renderer.hide_backdrop()` khi cửa sổ chuyển về trạng thái ẩn (`should_hide_window()`) và cập nhật tooltip khay hệ thống.
  3. `src/renderer.rs`:
     - Bổ sung `CompositionHost` ưu tiên `WinRtGlass` (`CreateDispatcherQueueController` + `Windows::UI::Composition::Compositor` + `DesktopWindowTarget` + `HostBackdropBrush` cắt bo tròn bằng `CompositionRoundedRectangleGeometry`) ghép dưới `SwapChain` nội dung, kèm cơ chế fallback an toàn về `IDCompositionDevice`.
     - Thêm `BackdropState` delta-cache trong `WinRtBackdropLayer` để bỏ qua hoàn toàn các lời gọi WinRT Composition dư thừa khi kích thước/vị trí/độ mờ viên thuốc không đổi (tiết kiệm CPU khi chạy visualizer/timeline).
     - Thay lớp nền đặc bằng 3 `ID2D1LinearGradientBrush` tái sử dụng (`glass_fill` tối mờ giữ tương phản chữ, `glass_sheen` ánh kính phía trên, `glass_border` viền sáng phản quang) và bổ sung unit test `winrt_glass_backdrop_initializes_and_renders`.
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test -- --nocapture`: **19/19** test đạt (`WinRT Glass backdrop active: true | GPU: AMD Radeon(TM) Graphics`).
  - `cargo build --release`: Tạo `target\release\win-dynamic-island.exe` (**435.5 KB**).
  - Kiểm thử chạy thật bản release: `EXSTYLE=0x8200088`, `INIT_RGN=(92,4,371,43)`, `SETTLED_2S_CPU_MS=0`, `WS_MB=41.61`, `PRIV_MB=17.71`, `HANDLES=355`, `NV_DRIVER_MODULES=0`; mở rộng `EXPANDED_RGN=(22,4,441,167)` -> vẫn giữ mở tại 2,5 giây (`AT_2_5S_RGN=(22,4,441,167)`) -> tự thu gọn sau 5 giây (`AT_5_9S_RGN=(92,4,371,43)`), `CLEAN_EXIT=True`, `EXIT_CODE=0`, `LEFTOVER_PROCS=0`, `EMOJI_HITS=0`.
- **Trạng thái:** ĐÃ HOÀN TẤT HIỆU ỨNG GLASS VÀ TỰ THU GỌN 5 GIÂY

---

## Mục #007: Kích hoạt DWM HostBackdrop + bộ lọc GaussianBlur thật cho nền Glass

- **Thời gian thực hiện:** 2026-11-27T19:13:00+07:00
- **Phạm vi công việc:** Khắc phục tình trạng viên thuốc vẫn đen đặc ở lần dựng `435.5 KB` và hoàn thiện hiệu ứng kính mờ nhìn xuyên hậu cảnh rõ ràng.
- **Các thay đổi đã triển khai:**
  1. `Cargo.toml`: Bổ sung phụ thuộc `windows-core = "0.62.2"` và hai feature `Graphics_Effects`, `Win32_System_WinRT_Graphics_Direct2D`.
  2. `src/renderer.rs`:
     - Bật `DWMWA_USE_HOSTBACKDROPBRUSH` (`TRUE`) và `DwmExtendFrameIntoClientArea(-1)` cho `HWND` trước khi gắn `DesktopWindowTarget`.
     - Triển khai `HostBackdropBlurEffect` (`IGraphicsEffect` + `IGraphicsEffectSource` + `IGraphicsEffectD2D1Interop`) dùng `CLSID_D2D1GaussianBlur` (`blur_sigma = 18.0`, `D2D1_BORDER_MODE_HARD`) làm mờ `HostBackdropBrush` thông qua `CompositionEffectBrush`.
     - Giảm độ đục `glass_fill` xuống `0.36 -> 0.44 -> 0.54`, tăng độ rõ `glass_sheen` (`0.22`) và `glass_border` (`0.48`) để ánh sáng và màu hậu cảnh xuyên qua mềm mại.
     - Cập nhật kiểm thử `winrt_glass_backdrop_initializes_and_renders` kiểm tra thêm `has_blur_effect()`.
  3. `src/window.rs`: Hiển thị trạng thái `Kính mờ Acrylic` trên tooltip khay hệ thống.
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test -- --nocapture`: **19/19** test đạt (`WinRT Glass backdrop active: true | Blur effect active: true | GPU: AMD Radeon(TM) Graphics`).
  - `cargo build --release`: Tạo `target\release\win-dynamic-island.exe` (**449.5 KB**).
  - Kiểm chứng điểm ảnh và chụp màn hình thực tế trong phiên người dùng (Session 1):
    - Nền xanh lơ `CYAN_OUT=(0,230,255)` -> bên trong viên thuốc `CYAN_INSIDE=(6,123,140)`; nền hồng `MAG_OUT=(255,55,145)` -> bên trong viên thuốc `MAG_INSIDE=(135,35,84)`; chụp trực tiếp trên Windows Terminal xác nhận chữ và hình nền mờ xuyên qua rõ rệt.
    - `EXP_RGN=(22,4,441,167)`, `SETTLED_2S_CPU_MS=0`, `WS_MB=41.37`, `PRIV_MB=20.09`, `HANDLES=346`, tự thu gọn sau 5 giây, `CLEAN_EXIT=True`.
- **Trạng thái:** ĐÃ HOÀN TẤT KHẮC PHỤC VÀ NGHIỆM THU HIỆU ỨNG KÍNH MỜ THẬT

---

## Mục #008: Tinh chỉnh phong cách Liquid Glass trong suốt và ánh sáng thích ứng theo ảnh bìa

- **Thời gian thực hiện:** 2026-11-27T19:22:00+07:00
- **Phạm vi công việc:** Nâng độ trong suốt của lớp nền kính lên chuẩn Liquid Glass giống mẫu tham chiếu người dùng gửi, giữ đọc rõ cả trên thanh Chrome sáng lẫn nền tối.
- **Các thay đổi đã triển khai:**
  1. `src/renderer.rs`:
     - Nối chuỗi hiệu ứng WinRT Composition `HostBackdropBrush -> CLSID_D2D1Saturation (1.32) -> CLSID_D2D1GaussianBlur (sigma = 7.5, D2D1_BORDER_MODE_HARD)` để hậu cảnh xuyên qua giữ được sắc màu và hình khối khúc xạ mềm mại thay vì xám đục.
     - Giảm alpha `glass_fill` xuống `0.17 -> 0.22 -> 0.28`, thêm vòng khúc xạ bên trong `glass_inner_rim` và viền sáng Fresnel 2 chiều `glass_border` (`0.86` đỉnh -> `0.58` đáy).
     - Bổ sung `extract_vibrant_accent_rgb` và `ID2D1RadialGradientBrush` (`ambient_glow_brush`) tỏa sáng nhẹ theo màu chủ đạo ảnh bìa bài hát; thêm `text_shadow` nhẹ (`alpha 0.36`, lệch `0.6 DIP`) và nút điều khiển kính tối mờ (`surface_card alpha 0.30`).
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test -- --nocapture`: **19/19** test đạt (`WinRT Glass backdrop active: true | Blur effect active: true | GPU: AMD Radeon(TM) Graphics`).
  - `cargo build --release`: Tạo `target\release\win-dynamic-island.exe` (**459.5 KB**).
  - Kiểm chứng chụp màn hình thật trong Session 1 (trên nền Chrome sáng lẫn Windows Terminal): Chữ, đường viền tab Chrome và nền phía sau xuyên qua trong trẻo; `SETTLED_2S_CPU_MS=0`, `WS_MB=42.28`, `PRIV_MB=20.5`, `HANDLES=368`, tự thu gọn sau 5 giây (`EXP_RGN=(22,4,441,167)` -> `AT_2_5S=(22,4,441,167)` -> `AT_5_9S=(92,4,371,43)`), `CLEAN_EXIT=True`, `LEFTOVER_PROCS=0`, `EMOJI_HITS=0`.
- **Trạng thái:** ĐÃ HOÀN TẤT NÂNG CẤP LIQUID GLASS

---

## Mục #009: Đồng bộ bảng màu Liquid Glass và điểm nhấn giao diện theo nền video/ảnh bìa

- **Thời gian thực hiện:** 2026-11-27T19:28:30+07:00
- **Phạm vi công việc:** Phối màu kính mờ và các thành phần nhấn (`timeline`, nút `Play/Pause`, sóng nhạc, nguồn phát) tự động đồng bộ theo sắc màu thực tế của video/bài hát đang phát.
- **Các thay đổi đã triển khai:**
  1. `src/renderer.rs`:
     - Bổ sung `build_ambient_aura_bgra` (tạo lưới màu làm mờ 16x10 từ ảnh bìa trên stack chỉ 640 byte khi đổi bài, không cấp phát heap trong vòng lặp vẽ) và `artwork_aura_bitmap`, vẽ hòa trộn bên dưới lớp bóng `glass_sheen` trong `draw_pill_shell` cho chế độ `Compact` và `Expanded`.
     - Bổ sung `boost_accent_for_readability` và `apply_media_theme_colors` cập nhật màu `brushes.accent` / `brushes.accent_soft` bằng `SetColor` mỗi khi đổi thumbnail hoặc khôi phục về mặc định khi dừng phát.
     - Thêm kiểm thử `artwork_aura_and_accent_match_video_colors` cùng kịch bản cập nhật/xóa `artwork_aura_bitmap` trong `winrt_glass_backdrop_initializes_and_renders`.
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test -- --nocapture`: **20/20** test đạt.
  - `cargo build --release`: Tạo `target\release\win-dynamic-island.exe` (**463.5 KB**).
  - Kiểm chứng chạy thật và chụp màn hình trong Session 1: Nền kính mang sắc xanh dịu khớp hoàn toàn với thumbnail video, `timeline` và nút trung tâm đổi màu đồng bộ, nền terminal/hình nền vẫn khúc xạ xuyên qua rõ nét; `EXP_RGN=(22,4,441,167)` -> tự thu sau 5 giây `AFTER_5S_RGN=(92,4,371,43)`, `SETTLED_2S_CPU_MS=0`, `WS_MB=50.05`, `PRIV_MB=25.88`, `HANDLES=369`, `CLEAN_EXIT=True`, `LEFTOVER_PROCS=0`.
- **Trạng thái:** ĐÃ HOÀN TẤT ĐỒNG BỘ MÀU NỀN THEO VIDEO

---

## Mục #010: Nâng độ sâu màu, độ bão hòa và tương phản điều khiển trên nền sáng

- **Thời gian thực hiện:** 2026-11-27T19:36:00+07:00
- **Phạm vi công việc:** Khắc phục tình trạng màu kính video bị dìm nhạt khi hiển thị đè lên nền trắng (Chrome/YouTube Light).
- **Các thay đổi đã triển khai:**
  1. `src/renderer.rs`:
     - Tăng độ sâu lớp nền tối mờ `glass_fill` (`alpha 0.24 -> 0.30 -> 0.36`, vẽ ở `opacity 1.0` khi có `artwork_aura_bitmap`) để nền trắng phía dưới không làm nhạt sắc màu video.
     - Nâng hệ số bão hòa lưới màu `build_ambient_aura_bgra` lên `1.68` và độ phủ aura lên `0.62`.
     - Trong `boost_accent_for_readability`, pha thêm ánh sáng trắng dịu (`~34%`) sau khi đẩy sáng màu rực để thanh timeline và nhãn nguồn phát luôn nổi bật trên nền màu đậm; thêm nét viền tương phản mảnh `glass_edge_shadow` (`alpha 0.16`) và tối nhẹ nền nút `surface_card` / `switch_off` / `accent_soft`.
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test -- --nocapture`: **20/20** test đạt (`WinRT Glass backdrop active: true | Blur effect active: true | GPU: AMD Radeon(TM) Graphics`).
  - `cargo build --release`: Tạo `target\release\win-dynamic-island.exe` (**464.0 KB**).
  - Kiểm chứng chạy thật trong Session 1: Viên thuốc giữ sắc màu đậm và nút điều khiển nổi rõ, `EXP_RGN=(22,4,441,167)` -> tự thu gọn sau 5 giây `AFTER_5S=(92,4,371,43)`, `SETTLED_2S_CPU_MS=0`, `WS_MB=42.66`, `PRIV_MB=22.62`, `HANDLES=368`, `CLEAN_EXIT=True`, `LEFTOVER_PROCS=0`.
- **Trạng thái:** ĐÃ HOÀN TẤT TỐI ƯU HIỂN THỊ NỀN SÁNG

---

## Mục #011: Đóng gói Portable không phụ thuộc `VCRUNTIME140.dll`, chống mở trùng và WARP fallback

- **Thời gian thực hiện:** 2026-11-27T19:55:30+07:00
- **Phạm vi công việc:** Đóng gói bản phân phối độc lập dễ chia sẻ qua mạng (`dist\WinDynamicIsland-win64.zip`) chạy ngay trên máy Windows 11 sạch không cần Visual C++ Redistributable.
- **Các thay đổi đã triển khai:**
  1. `.cargo/config.toml`: Bật `rustflags = ["-C", "target-feature=+crt-static"]` cho `x86_64-pc-windows-msvc`.
  2. `src/main.rs` & `src/window.rs`: Bổ sung `SingleInstanceGuard` (`CreateMutexW` `Local\WinDynamicIslandSingleInstanceMutex`) và `WM_APP_WAKE_INSTANCE` (`wake_from_duplicate_launch`) để bản mở thứ hai tự đánh thức bản đang chạy rồi thoát êm với mã `0`; thêm unit test `single_instance_mutex_blocks_duplicate_process`.
  3. `src/renderer.rs`: Bổ sung fallback cuối `D3D_DRIVER_TYPE_WARP` trong `create_low_power_d3d11_device` cho môi trường máy ảo/RDP/thiếu driver GPU.
  4. `dist\WinDynamicIsland-win64.zip`: Đóng gói `win-dynamic-island.exe` kèm `HUONG_DAN_SU_DUNG.txt`.
- **Kết quả kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt (0 cảnh báo).
  - `cargo test -- --nocapture`: **21/21** test đạt.
  - `cargo build --release`: Tạo `target\release\win-dynamic-island.exe` (**566.5 KB**) và `dist\WinDynamicIsland-win64.zip` (**259.4 KB**).
  - Kiểm tra bảng PE import của `.exe`: `VCRUNTIME_DEP=False` (chỉ còn các DLL gốc có sẵn của hệ điều hành Windows).
  - Kiểm thử chạy thật 2 tiến trình cùng lúc: `DUP_EXITED=True`, `DUP_CODE=0`, `PROCS_DURING_DUP=1`, `SETTLED_2S_CPU_MS=0`, `WS_MB=42.48`, `PRIV_MB=21.82`, `HANDLES=364`, `CLEAN_EXIT=True`, `LEFTOVER=0`.
- **Trạng thái:** ĐÃ HOÀN TẤT ĐÓNG GÓI PORTABLE SẴN SÀNG CHIA SẺ

### Mục #012 — Tự động cập nhật qua GitHub Releases (WinHTTP + SHA-256), CI/CD Release Workflow & Đẩy mã nguồn
- **Phạm vi thực hiện:**
  - Viết đặc tả kỹ thuật [specs/auto-update/spec.md](specs/auto-update/spec.md) cho luồng tự cập nhật an toàn trên Windows bằng Win32 `WinHTTP` thuần không kéo crate HTTP/TLS ngoài (`Win32_Networking_WinHttp` trong `Cargo.toml`).
  - Tạo [src/updater.rs](src/updater.rs): kiểm tra `releases/latest` của `kha0305/dynamic-island-win` trên nền (sau 10 giây kể từ lúc khởi động hoặc khi chọn từ khay hệ thống), xác thực URL HTTPS thuộc `github.com` / `objects.githubusercontent.com` / `release-assets.githubusercontent.com`, cài đặt hàm băm SHA-256 thuần Rust kiểm tra khớp `.exe.sha256`, đổi tên hoán đổi an toàn (`.old` / `.new`), khởi chạy lại với cờ `--post-update` và dọn tệp cũ sau khi tiến trình cũ thoát.
  - Cập nhật [src/tray.rs](src/tray.rs) (`IDM_CHECK_UPDATE`), [src/window.rs](src/window.rs) (`TIMER_STARTUP_UPDATE_ID`, `WM_APP_UPDATE_EVENT`, tách `show_deferred_update_modal` ra ngoài borrow `&mut WindowController` để tránh reentrancy `MessageBoxW`), và [src/main.rs](src/main.rs) (vòng chờ mutex `--post-update` 40x100ms + dọn `.old`).
  - Tạo [.github/workflows/release.yml](.github/workflows/release.yml) tự động biên dịch bản Static CRT, kiểm tra Clippy + test (`--locked`), tạo tệp `.sha256` và gói `WinDynamicIsland-win64.zip` lên GitHub Releases mỗi khi đẩy thẻ `v*`, đồng thời cập nhật [README.md](README.md).
- **Kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: 0 cảnh báo, 0 lỗi (sau khi rút gọn `UpdaterEvent::DownloadReadyToRestart` và chuyển vòng lặp SHA-256 sang `as_chunks`).
  - `cargo test -- --nocapture`: 25/25 test đạt (`0.21s`), gồm 4 unit test mới cho `updater` (semver, parser JSON release, SHA-256 vector chuẩn NIST, lọc host HTTPS tin cậy).
  - Bản phát hành `target\release\win-dynamic-island.exe`: `741,888 bytes` (`724.5 KB`), kiểm tra PE Imports xác nhận `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`.
  - Chạy thực tế `.exe` qua 12 giây: mở rộng khi nhấn (`419x163`), tự thu gọn sau 5 giây về `279x39`, tiến trình thứ 2 tự thoát với `DUP_CODE=0`, hoàn tất kiểm tra cập nhật nền không treo modal, `SETTLED_2S_CPU_MS=0`, `WS_MB=47.7`, `PRIV_MB=23.71`, `HANDLES=506`, `NV_MODULES=0`, thoát sạch `CLEAN_EXIT=True` (`EXIT_CODE=0`), `LEFTOVER_PROCS=0`, `EMOJI_HITS=0`.
- **Trạng thái:** HOÀN TẤT TỰ ĐỘNG CẬP NHẬT & ĐÓNG GÓI MỚI NHẤT

### Mục #013 — Cải tiến kéo trượt Timeline mượt và chống thu nhỏ nhầm (Lỗi #008)
- **Nguyên nhân:** Chỉ bắt sự kiện `WM_LBUTTONUP` không có `SetCapture`, vùng chạm timeline hẹp (`20 DIP`), và nhấn/nhả hụt bất kỳ khoảng trống nào trong `Expanded` đều tự chuyển về `Compact/Slim`.
- **Thay đổi:** Mở rộng vùng chạm lên `29 DIP` + `+-14 DIP` hai đầu (`src/state.rs`), cập nhật thanh tua + thời gian tức thời + halo nút kéo khi kéo (`src/renderer.rs`), triển khai `WM_LBUTTONDOWN -> SetCapture -> WM_MOUSEMOVE -> WM_LBUTTONUP -> ReleaseCapture` cùng `WM_MOUSEACTIVATE (MA_NOACTIVATE)` và `should_collapse_expanded_on_blank_click` (`src/window.rs`).
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch, `cargo test --locked` đạt `25/25` (`0.14s`), `cargo build --release --locked` tạo `.exe` `747,008 bytes` / `ZIP` `335,459 bytes`; chạy thử `.exe` xác nhận giữ nguyên `419` khi kéo vượt biên hoặc bấm trượt quanh vùng nút/thời gian, thu gọn về `279` khi bấm vùng tiêu đề, `NV_MODULES=0`, `CLEAN_EXIT=True`. Nâng phiên bản lên `v0.1.1` để đẩy GitHub Release tự động cập nhật.

### Mục #014 — Chế độ Notch bám mép trên `y = 0` không vướng tab (`tab-safe-notch`)
- **Đặc tả & Kế hoạch:** [specs/tab-safe-notch/spec.md](specs/tab-safe-notch/spec.md), [specs/tab-safe-notch/plan.md](specs/tab-safe-notch/plan.md), [specs/tab-safe-notch/tasks.md](specs/tab-safe-notch/tasks.md).
- **Thay đổi:**
  - `src/state.rs`: Bổ sung `top: SpringScalar` vào `IslandAnimator`, đặt `Slim` thành `152 x 16 DIP` ở `top = 0.0` (và `Compact` ở `top = 2.0` để giữ vùng chạm `y = 0`), thêm `AppConfig::notch_collapse_after_4s` (mặc định `true`), `UiAction::ToggleNotchCollapse`, và chia đôi hàng 3 `Settings` (`Gọn mép 4s` | `Màn hình`).
  - `src/config.rs` & `src/tray.rs`: Lưu/đọc khóa `notch_collapse_after_4s` và thêm `IDM_TOGGLE_NOTCH_COLLAPSE` (`Thu gọn mép trên sau 4 giây`) vào menu System Tray.
  - `src/renderer.rs`: Thiết kế lại `draw_slim` (chấm ảnh bìa `10x10` + vạch tiến độ mảnh `2.4 DIP` + 3 vạch sóng nhạc thu gọn) qua `draw_visualizer_bars_sized` dùng chung và vẽ tile `Gọn mép 4s` trong `Settings`.
  - `src/window.rs`: Thêm `TIMER_COMPACT_TO_NOTCH_ID` (4 giây) bung `Compact` 4s khi có bài mới rồi thu về `Slim` Notch, hủy timer khi rê chuột chạm dải Notch và tiếp tục giữ `0%` CPU khi tạm dừng.
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch, `cargo test --locked` đạt `26/26` (`0.13s`), `cargo build --release --locked` biên dịch [target/release/win-dynamic-island.exe](target/release/win-dynamic-island.exe) (`753,152 bytes` trước khi nâng tag `0.1.2`), `EMOJI_HITS=0`; nâng phiên bản `v0.1.2` và đẩy GitHub Releases (giữ nguyên `dist\win-dynamic-island.exe` `v0.1.1` theo yêu cầu người dùng để thử tự cập nhật).

### Mục #015 — Cân bằng kính khói tối chống lóa trên nền cửa sổ trắng sáng (Lỗi #009)
- **Nguyên nhân:** Khi mở `Settings` hoặc ở chế độ không dùng aura video (`Slim`/chờ), `draw_pill_shell` hạ `glass_fill` xuống `0.17..0.26` trong khi `glass_sheen` phủ `0.34` trắng và `ambient_glow_brush` giữ mức phát sáng media trên nền trắng `#FFFFFF`, khiến kính bị bạc lóa và làm nhạt chữ/thẻ cài đặt/`Thoát ứng dụng`.
- **Thay đổi trong [src/renderer.rs](src/renderer.rs):**
  - Cân chỉnh `glass_fill` thành kính khói tối `0.62..0.72` (giữ đầy đủ `opacity` khi `!has_video_aura`, `opacity * 0.78` khi có aura kết hợp hạ trần sáng aura `0.78 -> 0.64`).
  - Giảm lớp phủ trắng `glass_sheen` (`0.34 -> 0.11`), dịu viền `glass_border`/`glass_inner_rim`, tăng `glass_edge_shadow` (`0.34`, dày `2.0 DIP`) để tạo ranh giới rõ trên nền trắng, và giảm `ambient_glow_brush` còn `0.24` khi không hiện aura video.
  - Làm đầm thẻ `surface_card` (`0.50` kèm viền `card_border`), rãnh `switch_off` (`0.54`) và nút `danger_bg` đỏ trầm (`0.58, 0.10, 0.13, 0.64`).
  - Bổ sung unit test `smoked_glass_preserves_translucency_and_contrast_over_white` đọc lại pixel trực tiếp từ GPU D2D (`CPU_READ`).
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch, `cargo test --locked` đạt `27/27` (`0.19s`, đọc pixel giả lập trên `#FFFFFF` cho `glass a=0.651` với độ tương phản chữ trắng `5.85:1`, `card=0.239..0.271`, `exit red=0.486 vs green=0.176`), `cargo build --release --locked` biên dịch `target/release/win-dynamic-island.exe` (`753,152 bytes`, nâng phiên bản lên `v0.1.3`), đồng bộ `dist\WinDynamicIsland-win64.zip` (`336,814 bytes`), `EMOJI_HITS=0`.

### Mục #016 — HUD Âm lượng (WASAPI + Kéo/Cuộn chuột) và HUD Pin / Sạc (`system-hud`)
- **Đặc tả & Kế hoạch:** [specs/system-hud/spec.md](specs/system-hud/spec.md), [specs/system-hud/plan.md](specs/system-hud/plan.md), [specs/system-hud/tasks.md](specs/system-hud/tasks.md).
- **Thay đổi:**
  - `Cargo.toml`: Bổ sung các feature Win32 gốc `Win32_Media_Audio`, `Win32_Media_Audio_Endpoints`, `Win32_System_Power`, `Win32_System_Com_StructuredStorage`, `Win32_System_Variant` (không thêm crate ngoài).
  - `src/hud.rs` *(tạo mới)*: Luồng COM MTA `AudioMonitor` đăng ký `IAudioEndpointVolumeCallback` + `IMMNotificationClient` (tự chuyển khi đổi thiết bị phát mặc định, gắn `APP_VOLUME_EVENT_CONTEXT` chống dội lặp echo), `PowerStateTracker` đọc `GetSystemPowerStatus` không spam từng %, và `WheelVolumeAccumulator` hỗ trợ cả chuột nấc `120` lẫn touchpad mịn.
  - `src/state.rs`, `src/config.rs`, `src/tray.rs`: Bổ sung `HudContent`, `effective_mode` ưu tiên bung HUD `Compact` `2.0s` khi ở `Slim`/`Tự ẩn khi rảnh` (giữ yên `Expanded`/`Settings`/`Fullscreen`), 3 công tắc cấu hình độc lập `HUD Âm lượng` (`hud_volume_enabled`), `Cuộn chỉnh loa` (`hud_wheel_enabled`), `HUD Pin / Sạc` (`hud_power_enabled`), hitbox `ToggleVolumeMute` + `SeekVolume`, và lưới `Settings` 5 hàng `424 x 298 DIP` (`MAX_SURFACE_HEIGHT_DIP = 336.0`).
  - `src/renderer.rs`: Vẽ icon Loa/Pin vector bằng Direct2D sắc nét, thanh kéo âm lượng, trạng thái sạc/pin yếu và 3 công tắc mới trong `Settings`.
  - `src/window.rs` & `src/main.rs`: Xử lý `WM_APP_HUD_EVENT` (`WM_APP + 7`), `RegisterPowerSettingNotification`/`WM_POWERBROADCAST`, `WM_MOUSEWHEEL` (`ScreenToClient` + bỏ qua khi giữ `Ctrl`/`Shift`), kéo thanh âm lượng qua `SetCapture`/`ReleaseCapture` ngoài `&mut WindowController`, và `TIMER_HUD_EXPIRE_ID` (`2000 ms`).
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch, `cargo test --locked` đạt `33/33` (`0.27s`, gồm unit test tích lũy touchpad/pin và test Win32 HWND thật với `SPI_GETMOUSEWHEELROUTING=2`), `cargo build --release --locked` biên dịch xong; chạy kiểm thử thực tế trên `.exe` ghi nhận `WHEEL_VOL_BEFORE=0.40 -> AFTER=0.44` (`FG_NOACTIVATE=True`), `AFTER_EXPIRE=155x17`, `SETTINGS_RGN=427x301`, sau khi tắt `Cuộn chỉnh loa` trong UI `WHEEL_DISABLED_BEFORE=0.44 AFTER=0.44`, đổi loa ngoài tự bật `EXTERNAL_VOL_HUD=279x39`, `VCRUNTIME_DEP=False`, `NV_MODULES=0`, `CLEAN_EXIT=True`.

### Mục #017 — Tối ưu độ mượt 144Hz theo `DwmFlush` và khắc phục kẹt trạng thái tương tác (Lỗi #010)
- **Nguyên nhân gốc rễ đã đo đạc:**
  - `VSyncTicker::find_output_for_monitor` trả về `None` khi `EnumOutputs(0)` trên iGPU không có output trực tiếp, khiến `TickerMode::VSync` rơi xuống `thread::sleep(8ms)` (làm tròn ~15.6 ms lệch pha màn hình 144Hz); kết hợp `apply_target_and_render` bỏ qua frame 1 và `SetTimer(12ms)` khi kéo slider gây sượng khung hình.
  - Khung đầu vẽ `Expanded` mất `58.42 ms` do khởi tạo DirectWrite lần đầu và dựng lại `CreateRoundedRectangleGeometry` + `PushLayer/PopLayer` + `CreateTextLayout` mỗi khung hình.
  - Gọi `SetWindowRgn` GDI mỗi khung hình đang animation làm cắt mép và dễ làm rớt `WM_MOUSELEAVE`, dẫn tới `mouse_tracked` kẹt `true`; đồng thời thiếu `pressed_action`, `Settings` dễ đóng nhầm khi bấm trượt khe nút, và `TimelinePropertiesChanged` trong `src/media.rs` đặt `check_artwork: true` làm đọc/băm lại ảnh bìa liên tục.
- **Thay đổi:**
  - `src/vsync.rs`: Thay `WaitForVBlank` + `sleep(8ms)` bằng `DwmFlush()` (đo thực tế trên máy `~6.4–7.9 ms`, khớp 144Hz) kèm fallback `7ms` nếu DWM không chặn; xóa `tick_pending` khi chuyển sang `VSync` và tăng `VisualizerSlow` lên `50 ms`.
  - `src/state.rs`: Bỏ `content_alpha.snap(0.2)`, chỉnh lò xo `top` tắt dần tới hạn (`380.0 / 39.0`) không vọt âm đập mép trên, tinh chỉnh độ nảy kích thước (`380.0 / 34.0`) và ngưỡng `is_settled` (`0.12 / 0.45`).
  - `src/renderer.rs`: Thay `PushLayer` của aura/artwork bằng `ID2D1BitmapBrush` (`create_clamped_bitmap_brush`), cache `IDWriteTextLayout` (32 mục) + `warm_up_text_formats()`, và bỏ `PushLayer` tổng khi nội dung đã ổn định đúng kích thước.
  - `src/window.rs`: Vẽ ngay khung hình đầu khi bắt đầu animation; chạy kéo slider theo `TickerMode::VSync` (bỏ `TIMER_DEFER_RENDER_ID`); đặt `SetWindowRgn` vùng bao khi đang mở rộng và đặt khít khi settle (`update_window_region`); thêm `pressed_action`, `sync_pointer_presence` chống kẹt `mouse_tracked`, `reset_pointer_and_drag_state` khi ẩn/fullscreen, chặn bung nhầm vùng đệm ngoài `pill`, không đóng `Settings` khi bấm trượt khe nút và giữ `Compact` nếu chuột đang nằm trên viên thuốc lúc HUD tắt.
  - `src/media.rs` & `src/hud.rs`: Đổi `TimelinePropertiesChanged` sang `check_artwork: false`; sửa lỗi borrow `E0503` ở `run_audio_worker` và cho phép đồng bộ sự kiện âm lượng bên ngoài (`!is_self_event`) kể cả khi trùng batch.
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch (0 cảnh báo), `cargo test --locked` đạt `33/33` (`0.19s`, gồm kịch bản bấm trượt nút trong `Settings`, di chuột vùng đệm `Slim` và `clear_hud`), `cargo build --release --locked` tạo `target/release/win-dynamic-island.exe` (`838,144 bytes`); chạy kiểm thử `.exe` release ghi nhận `VCRUNTIME_DEP=False`, `EMOJI_HITS=0`, `CPU_2S_MS=0`, `WS_MB=44.55`, `PRIV_MB=24.15`, `HANDLES=408`, 0 module GPU NVIDIA (chỉ có `USERENV.dll` hệ thống khớp chuỗi `nv`), `LEFTOVER_PROCS=0`.

### Mục #018 — Xử lý khựng khi cắm/rút sạc (ACPI async + `POWERBROADCAST_SETTING`) và cố định bố cục khi co giãn (Lỗi #011)
- **Nguyên nhân:** `WM_POWERBROADCAST` gọi đồng bộ `GetSystemPowerStatus()` trên UI thread (lần đọc ACPI EC đầu đo được `6.93 ms`, dễ khựng lúc laptop đổi nguồn AC/DC và phát `WM_DISPLAYCHANGE`); `IslandAnimator::set_target_mode` đặt `last_step = Some(Instant::now())` làm frame đầu có `dt ~ 0`; `DwmFlush()` dưới `2 ms` khi mới thức dậy nhảy vào `sleep(7ms)`; và các layout `Compact`/`Expanded`/`Settings` tính chiều rộng theo `pill.width` đang co giãn khiến chữ nhảy cắt `...` và trượt cache `IDWriteTextLayout` ở mọi khung hình.
- **Thay đổi:**
  - `src/hud.rs` & `src/window.rs`: Đọc trạng thái AC/DC tức thì từ `POWERBROADCAST_SETTING` (`PBT_POWERSETTINGCHANGE`) qua `evaluate_ac_hint`, đẩy đọc `GetSystemPowerStatus()` sang luồng nền (`PowerSync` / `AudioCommand::RefreshPower`), và lưu `last_window_rect` để không gọi `SetWindowPos` thừa khi `WM_DISPLAYCHANGE` không đổi kích thước/vị trí.
  - `src/state.rs`: Bỏ `self.last_step = Some(Instant::now())` trong `set_target_mode` để frame đầu bước ngay `1/144s`; nâng giới hạn `clamped_dt` lên `0.08s`.
  - `src/vsync.rs`: Chỉ fallback `sleep(7ms)` khi `!flushed` hoặc `DwmFlush()` trả về `< 400 us` 3 lần liên tiếp (`fast_flush_streak`).
  - `src/renderer.rs`: Thêm `virtual_pill_anchored` neo cố định kích thước nội dung trong `draw_compact`, `draw_compact_hud`, `draw_expanded`, `draw_settings` (kết hợp `need_clip` của `draw_clipped_contents`) và pre-warm các chuỗi `"Đang cắm sạc"`, `"Đang dùng pin"`, `"Pin yếu"`, `"100%"` trong `warm_up_text_formats`.
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch, `cargo test --locked` đạt `33/33` (`0.23s`, bổ sung kiểm tra `evaluate_ac_hint` và `PowerSync` trong `wasapi_audio_monitor_connects_and_shuts_down_cleanly`), `cargo build --release --locked` tạo `target/release/win-dynamic-island.exe` (`841,216 bytes`), chạy thử bản release ghi nhận `VCRUNTIME_DEP=False`, `EMOJI_HITS=0`, `CPU_2S_MS=0`, `WS_MB=43.9`, `PRIV_MB=19.34`, `HANDLES=404`, `LEFTOVER_PROCS=0`.

### Mục #019 — Đồng bộ nguyên tử WinRT Glass Surface và sửa 4 lỗi hoạt ảnh 144Hz (Lỗi #012)
- **Nguyên nhân:**
  - `WinRtBackdropLayer` (`SpriteVisual`) được DWM commit qua cây `Windows::UI::Composition` trong khi nội dung Direct2D trước đây vẽ lên `IDXGISwapChain1::Present(0, 0)` độc lập, gây lệch nhịp khiến lớp kính mờ tách khỏi viền/chữ khi co giãn nhanh ở 144Hz.
  - `virtual_pill_anchored(..., center_y = true)` đẩy nội dung `Compact` tụt xuống giữa khung lớn khi đang thu từ `Expanded`/`Settings` về `Compact`.
  - `update_window_region` có thể giữ vùng bo tròn cũ hoặc đặt ranh giới thiếu `diam == 0` lúc đang animate làm cắt góc bo tròn; đồng thời `handle_mouse_move` kiểm tra `!pill_contains_dip` trên cả chế độ đã bung dễ gây dao động/kẹt hover ở mép ranh giới.
- **Thay đổi:**
  - `Cargo.toml`: Bổ sung feature `"Graphics_DirectX"` cho crate `windows` (`0.62.2`).
  - `src/renderer.rs`: Thay `IDXGISwapChain1` ở nhánh `CompositionHost::WinRtGlass` bằng `CompositionGraphicsDevice` + `CompositionDrawingSurface` + `ICompositionDrawingSurfaceInterop` (`BeginDraw` / `EndDraw`, giữ `IDXGISwapChain1` cho `DirectCompFallback`) và truyền `DrawCanvas<'_>` suốt toàn bộ hàm vẽ để nội dung D2D và `WinRtBackdropLayer` commit cùng một nhịp nguyên tử trong cây Composition; bổ sung `mode_content_reveal_alpha`, kẹp độ lệch dọc `virtual_pill_anchored` về `[-10.0, 0.0]`, và gỡ tham số thừa `dpi_scale` ở `CompositionHost::new` (`clippy::too_many_arguments`).
  - `src/window.rs`: Tách `apply_rect_region` (`diameter == 0`) và `apply_round_region` trong `update_window_region` để giữ vùng chữ nhật bao trùm suốt lúc `is_animating()`, chỉ cắt `CreateRoundRectRgn` khít khi lò xo dừng hẳn; giới hạn nhánh chặn biên `pill_contains_dip(..., 2.0)` trong `handle_mouse_move` chỉ áp dụng khi `requested_mode == IslandMode::Slim`.
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch (0 cảnh báo), `cargo test --locked -- --nocapture` đạt `33/33` (`0.27s`, `WinRT Glass backdrop active: true | Blur effect active: true | GPU: AMD Radeon(TM) Graphics`), `cargo build --release --locked` tạo `target/release/win-dynamic-island.exe` (`842,240 bytes`), đo kiểm bản release ghi nhận `VCRUNTIME_DEP=False`, `EMOJI_HITS=0`, `CPU_2S_MS=0`, `WS_MB=47.02`, `PRIV_MB=19.09`, `HANDLES=397`, `NV_MODULES=0`, `AMD_MODULES=4`, `LEFTOVER_PROCS=0`.

### Mục #020 — Tính năng Chuyển nhanh thiết bị âm thanh (`audio-switcher`) và cập nhật quy tắc `GEMINI.md`
- **Đặc tả & Kế hoạch:** [specs/audio-switcher/spec.md](specs/audio-switcher/spec.md), [specs/audio-switcher/plan.md](specs/audio-switcher/plan.md), [specs/audio-switcher/tasks.md](specs/audio-switcher/tasks.md).
- **Thay đổi:**
  - `GEMINI.md`: Bổ sung quy tắc đồng bộ `CompositionDrawingSurface` + `CreateRoundRectRgn` vào mục 5 theo xác nhận của người dùng.
  - `Cargo.toml`: Thêm 2 feature Win32 gốc `"Win32_Devices_FunctionDiscovery"` và `"Win32_UI_Shell_PropertiesSystem"` (không thêm crate ngoài).
  - `src/hud.rs`: Thêm `AudioOutputDevice`, liệt kê thiết bị `eRender` đang hoạt động qua `IMMDeviceEnumerator::EnumAudioEndpoints` + `PKEY_Device_FriendlyName` kèm RAII `CoTaskMemPwstr` / `PropVarGuard`, lắng nghe `OnDeviceAdded`/`OnDeviceRemoved`/`OnDeviceStateChanged`/`OnPropertyValueChanged`, và triển khai COM `policy_com::IPolicyConfig::SetDefaultEndpoint` chuyển đồng bộ cả 3 vai trò `eConsole`, `eMultimedia`, `eCommunications`.
  - `src/state.rs` & `src/renderer.rs`: Thêm `IslandMode::AudioDevices` (`424 x 284 DIP`, `MAX_AUDIO_DEVICES_VISIBLE = 5`), nút mở nhanh ở góc dưới-trái `Expanded` (`pill.left + 16.0 .. center_x - 76.0`), danh sách chọn `draw_audio_devices` kèm nhãn `"Đang dùng"` và hỗ trợ cuộn chuột nếu `> 5` thiết bị, đồng thời hiển thị tên thiết bị + % âm lượng trong `2.0s` Compact HUD (`show_device_name: true`) khi đổi thiết bị từ ngoài hoặc Tray.
  - `src/tray.rs` & `src/window.rs`: Thêm menu con `"Thiết bị phát âm thanh"` (`IDM_AUDIO_DEVICE_BASE..=IDM_AUDIO_DEVICE_MAX`), xử lý cuộn/chọn thiết bị trên `AudioDevices` và Tray, giữ `AudioDevices` cập nhật tại chỗ không tự đóng khi click khoảng trống.
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch (0 cảnh báo), `cargo test --locked -- --nocapture` đạt `35/35` (`0.22s`, phát hiện `3` thiết bị phát thực tế trên máy và gọi thành công `IPolicyConfig::SetDefaultEndpoint`, kèm `mouse_wheel_screen_coords_delta_settings_and_drag_integration` bước #11 và `audio_devices_hitboxes_stay_inside_pill_and_do_not_overlap`), `cargo build --release --locked` tạo `target/release/win-dynamic-island.exe` (`892,928 bytes`), đo kiểm bản release ghi nhận `VCRUNTIME_DEP=False`, `EMOJI_HITS=0`, `CPU_2S_MS=0`, `WS_MB=44.38`, `PRIV_MB=19.09`, `HANDLES=401`, `NV_MODULES=0`, `AMD_MODULES=4`, `LEFTOVER_PROCS=0`.

### Mục #021 — Thay thế toàn bộ hộp thoại `MessageBoxW` bằng thẻ thông báo `Liquid Glass` (`island-notifications`)
- **Đặc tả & Kế hoạch:** [specs/island-notifications/spec.md](specs/island-notifications/spec.md), [specs/island-notifications/plan.md](specs/island-notifications/plan.md), [specs/island-notifications/tasks.md](specs/island-notifications/tasks.md).
- **Thay đổi:**
  - `src/state.rs`: Bổ sung `IslandMode::Notice` (`416 x 136 DIP`, `corner_radius = 26.0`, `TOP_MARGIN_DIP = 6.0`), `NoticeKind` (`Checking`, `UpToDate`, `UpdateAvailable`, `Downloading`, `Error`), `IslandNoticeView`, `UiAction::NoticePrimary` / `NoticeSecondary` và `fill_notice_hitboxes` kèm test chống chồng lấn.
  - `src/renderer.rs`: Thêm `TextFormatSlot::BodyLeft` bật `DWRITE_WORD_WRAPPING_WRAP` cho mô tả nhiều dòng không bị cắt chữ; triển khai `draw_notice` và `draw_notice_glyph` vẽ huy hiệu tròn `17.5 DIP` với icon vector Direct2D và màu phân biệt theo trạng thái (`power_ok`, `accent`, `danger_border`), nút tương tác bo tròn và mở rộng test `winrt_glass_backdrop_initializes_and_renders`.
  - `src/window.rs`: Xóa sạch toàn bộ `MessageBoxW` / `DeferredUpdateModal` / `show_deferred_update_modal`; bổ sung `ActiveNotice`, `TIMER_NOTICE_EXPIRE_ID` (`4000 ms` tự ẩn cho `UpToDate` khi không hover), tự bung nhẹ khi phát hiện bản mới lúc khởi động (nếu không fullscreen/không mở bảng cấu hình), hỗ trợ thử lại tải/kiểm tra khi lỗi và test tích hợp bước #12.
- **Kiểm chứng:** Xác nhận 0 còn lời gọi `MessageBoxW` thực thi trong `src/*.rs`, `cargo clippy --all-targets -- -D warnings` sạch (0 cảnh báo), `cargo test --locked -- --nocapture` đạt `36/36` (`0.25s`), `cargo build --release --locked` tạo `target/release/win-dynamic-island.exe` (`904,704 bytes`), đo kiểm bản release ghi nhận `VCRUNTIME_DEP=False`, `EMOJI_HITS=0`, `CPU_2S_MS=0`, `WS_MB=44.39`, `PRIV_MB=19.52`, `HANDLES=401`, `NV_MODULES=0`, `AMD_MODULES=4`, `LEFTOVER_PROCS=0`.

### Mục #022 — Nâng cấp bố cục thanh thu gọn `Compact` (`compact-pill-polish`)
- **Đặc tả & Kế hoạch:** [specs/compact-pill-polish/spec.md](specs/compact-pill-polish/spec.md), [specs/compact-pill-polish/plan.md](specs/compact-pill-polish/plan.md), [specs/compact-pill-polish/tasks.md](specs/compact-pill-polish/tasks.md).
- **Thay đổi:**
  - `src/state.rs`: Nâng `IslandMode::Compact` từ `(276.0, 36.0, 18.0)` lên `(316.0, 40.0, 20.0, 1.0)` (giữ `top = 2.0 DIP`, `compact_rgn.top == 0`).
  - `src/renderer.rs`: Thêm `TextFormatSlot::CompactSub`, nâng `Compact` thành `11.8pt SemiBold`, nâng viền sáng `draw_artwork_with_rim(..., soft_rim = true)` và `draw_visualizer_bars_count(..., 5)` 5 vạch sóng hình chuông cân tâm cung tròn đầu phải `width - 20.0`, đối xứng hoàn toàn với đĩa ảnh bìa tròn đồng tâm `26 x 26` (`radius = 13.0`, tâm `left + 20.0`); bố trí 2 tầng Tiêu đề + Nghệ sĩ/Nguồn phát kèm thanh tiến độ mảnh `2.0 DIP` ở đáy; hiện biểu tượng Tạm dừng `||` hoặc chấm trạng thái khi nghỉ để không còn mảng trống bên phải, đồng thời giữ nguyên cơ chế kính hòa màu background.
  - `src/window.rs`: Bổ sung `IslandMode::Compact` vào `sync_timeline_timer` và `WM_TIMER` (`TIMER_TIMELINE_TICK_ID`) khi tắt visualizer lúc đang phát nhạc.
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch (0 cảnh báo), `cargo test --locked -- --nocapture` đạt `36/36` (`0.25s`, gồm test render `Compact` đang phát lẫn tạm dừng trong `winrt_glass_backdrop_initializes_and_renders`), `cargo build --release --locked` tạo `target/release/win-dynamic-island.exe` (`907,264 bytes`), đo kiểm bản release ghi nhận `VCRUNTIME_DEP=False`, `EMOJI_HITS=0`, `CPU_2S_MS=0`, `WS_MB=44.96`, `PRIV_MB=23.48`, `HANDLES=405`, `NV_MODULES=0`, `AMD_MODULES=4`, `LEFTOVER_PROCS=0`.

### Mục #023 — Dọn mã thừa, hoàn thiện tài liệu và phát hành `v0.2.0`
- **Phạm vi thực hiện:**
  - Gỡ phương thức `IslandRenderer::dpi_scale` không sử dụng tại [src/renderer.rs](src/renderer.rs) để vượt qua `cargo clippy --all-targets -- -D warnings`.
  - Nâng phiên bản `Cargo.toml` và `Cargo.lock` từ `0.1.3` lên `0.2.0`; cập nhật [README.md](README.md), [TASK_MEMORY.md](TASK_MEMORY.md) và [NHAT_KY_HOAT_DONG.md](NHAT_KY_HOAT_DONG.md) đồng bộ với toàn bộ tính năng của `v0.2.0` (Mục #016–#022).
- **Kiểm chứng:** `cargo clippy --all-targets -- -D warnings` sạch (0 cảnh báo), `cargo test --locked -- --nocapture` đạt `36/36` (`0.40s`), `cargo build --release --locked` biên dịch `target/release/win-dynamic-island.exe` (`907,776 bytes`), giữ nguyên thư mục `dist/` cục bộ theo yêu cầu người dùng để CI `.github/workflows/release.yml` tự build và phát hành tag `v0.2.0` trên GitHub Releases.

### Mục #024 — Đẩy GitHub `v0.2.0`, đồng bộ `dist/` và dọn sạch thư mục `target/`
- **Thời gian thực hiện:** 2026-11-28T00:27:00+07:00
- **Phạm vi công việc:** Đẩy toàn bộ mã nguồn + tag phát hành `v0.2.0` lên GitHub, sau đó dọn rác build (~6.02 GB) nhưng vẫn duy trì ứng dụng đang chạy liên tục từ bản Portable trong `dist/`.
- **Kết quả thực hiện & kiểm chứng:**
  - **Git & GitHub (`origin`):** Đã commit `9097ee3` (`29` tệp thay đổi) và đẩy nhánh `main` (`48b3b9b..9097ee3`) cùng tag `v0.2.0` (`ef5fc30d605af5e45f6c1af28525229f874d40ea`) lên `https://github.com/kha0305/dynamic-island-win.git`.
  - **Đồng bộ `dist/` cục bộ:** Sao chép bản thực thi `v0.2.0` (`908,288 bytes`) sang `dist\win-dynamic-island.exe`, tái tạo `dist\win-dynamic-island.exe.sha256` và `dist\WinDynamicIsland-win64.zip` (`393,165 bytes`).
  - **Dọn sạch `target/`:** Thoát êm tiến trình đang chạy từ `target\release` (`PID 18608` thay cho `PID 8156` sau tự cập nhật), xóa toàn bộ thư mục `target/` (`6,165.97 MB`, gồm `target\debug` `4,335.05 MB` và `target\release` `1,830.92 MB`).
  - **Khởi chạy lại & dung lượng hiện tại:** Khởi chạy lại thành công từ `dist\win-dynamic-island.exe` (`PID 22228`); tổng dung lượng toàn dự án giảm xuống còn **2.33 MB** (`dist` `1.24 MB`, `.git` `0.49 MB`, `src` `0.44 MB`, `specs` `0.07 MB`).

### Mục #025 — Bản vá tinh chỉnh giao diện `v0.2.1` (`ui-polish-v021`)
- **Thời gian thực hiện:** 2026-11-28T09:46:40+07:00
- **Đặc tả & Kế hoạch:** [specs/ui-polish-v021/spec.md](specs/ui-polish-v021/spec.md), [specs/ui-polish-v021/plan.md](specs/ui-polish-v021/plan.md), [specs/ui-polish-v021/tasks.md](specs/ui-polish-v021/tasks.md).
- **Phạm vi thay đổi:**
  - `Cargo.toml` & `Cargo.lock`: Nâng phiên bản gói lên `0.2.1`.
  - [src/state.rs](src/state.rs): Nâng `MAX_SURFACE_HEIGHT_DIP = 396.0`, đồng bộ bề rộng `Expanded` (`424 x 160 DIP`) và mở rộng `Settings` (`424 x 360 DIP`), thêm `audio_devices_height_for_count` + `target_dimensions_for_state`, thêm `UiAction::CheckUpdate`, đưa `OpenSettings` xuống góc dưới phải đối xứng `OpenAudioDevices` và sắp xếp lại `fill_settings_hitboxes` theo 3 nhóm (`14` hitboxes).
  - [src/renderer.rs](src/renderer.rs): Tách `sys_accent` / `sys_accent_soft` cố định khỏi màu ảnh bìa bài hát; vẽ icon bánh răng vector (`draw_gear_icon`) và mở rộng vùng tiêu đề `Expanded` sang hết lề phải (`+70 DIP`); phân 3 nhóm rõ ràng (`Hiển thị`, `HUD & Âm thanh`, `Hệ thống`), hiển thị `v0.2.1`, thêm mục `Thiết bị phát` và `Kiểm tra cập nhật` cùng thẳng hàng cột phải cho `Settings`; co chiều cao `AudioDevices` linh hoạt theo số thiết bị (`107..293 DIP`, 3 thiết bị = `193 DIP`); tối giản `Slim` khi rảnh và đồng bộ hover knob + halo cho `Volume HUD` khi hiển thị tên thiết bị; chuẩn hóa `mode_content_reveal_alpha` theo `target_h`.
  - [src/window.rs](src/window.rs): Lưu `settings_return_mode` & `audio_devices_return_mode` để `"Quay lại"` trở về đúng màn hình nguồn, đồng bộ chiều cao động khi `DevicesChanged`, nối `UiAction::CheckUpdate` và bổ sung test tích hợp.
- **Kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked -- --nocapture`: **37/37** tests đạt trong `0.27s` (`WinRT Glass backdrop active: true | Blur effect active: true | GPU: AMD Radeon(TM) Graphics`, tương phản kính trên `#FFFFFF` đạt `5.58:1`).
  - `cargo build --release --locked`: Tạo `target\release\win-dynamic-island.exe` (`916,992 bytes`), đồng bộ sang `dist\win-dynamic-island.exe`, `dist\win-dynamic-island.exe.sha256` (`b730574494563e12998859635b3f2102b0a80cad482b331c98f7342840cae1bb`) và `dist\WinDynamicIsland-win64.zip` (`396,576 bytes`).
  - Đo kiểm runtime thực tế bản `dist\win-dynamic-island.exe` (`PID 18972`): `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`, `IDLE_CPU_2S_MS=0`, `WS_MB=49.34`, `PRIV_MB=26.31`, `HANDLES=527`, `NV_MODULES=0`.
  - Đã chụp ảnh kiểm chứng trực tiếp trên màn hình `1920x1080` các chế độ `Compact`, `Expanded`, `Settings` và `AudioDevices` của bản `v0.2.1`: đáy `Expanded` đối xứng, `Settings` phân 3 nhóm sắc nét không bị nhuốm đỏ theo bài hát, `AudioDevices` ôm gọn 3 thiết bị không dư khoảng trống đáy.

### Mục #026 — Sửa lỗi nút `Cài đặt` rộng và sửa lỗi `Gọn mép 4s` tắt vẫn thu về `Slim` (`v0.2.2`)
- **Thời gian thực hiện:** 2026-11-28T09:56:16+07:00
- **Phạm vi thay đổi:**
  - `Cargo.toml` & `Cargo.lock`: Nâng phiên bản lên `0.2.2`.
  - [src/state.rs](src/state.rs) & [src/renderer.rs](src/renderer.rs): Thu gọn nút `OpenSettings` ở góc dưới phải `Expanded` từ `128 DIP` xuống `94.0 DIP` (`pill.left + pill.width - 110.0 .. pill.left + pill.width - 16.0`) với lề icon/chữ cân xứng (`21.0 DIP` / `32.0..right-10.0`); cập nhật test hitbox `Expanded`.
  - [src/window.rs](src/window.rs): Thêm `should_collapse_to_slim()` và `sync_mode_after_collapse_policy_change()`, chuẩn hóa `IslandWindow::create`, `collapsed_rest_mode()`, `handle_media_update`, `clear_hud`, `handle_mouse_leave`, `handle_compact_to_notch_timer`, `handle_auto_collapse_timer`, `ToggleNotchCollapse`, `ToggleAutoHideIdle` và `IDM_TOGGLE_EXPANDED` để khi tắt `Gọn mép 4s` (và tắt `Tự ẩn khi rảnh`), viên thuốc giữ ổn định dáng `Compact` không bao giờ tự co về `Slim` kể cả khi không có nhạc; bổ sung kiểm thử bước #13.
  - [src/tray.rs](src/tray.rs): Điều chỉnh nhãn thu gọn trong menu ngữ cảnh phù hợp theo trạng thái `notch_collapse_after_4s`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked -- --nocapture`: **37/37** tests đạt trong `0.26s`.
  - `cargo build --release --locked`: Tạo `target\release\win-dynamic-island.exe` (`917,504 bytes`), đồng bộ sang `dist\win-dynamic-island.exe`, `dist\win-dynamic-island.exe.sha256` (`abd34e81355d0aab0115206cd019b5e8d9ba4a08bf0ccd8a4854dd264d9460ed`) và `dist\WinDynamicIsland-win64.zip` (`396,828 bytes`).
  - Đo kiểm runtime bản `dist\win-dynamic-island.exe` (`PID 7372`): `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`, `IDLE_CPU_2S_MS=0`, `WS_MB=48.48`, `PRIV_MB=19.34`, `HANDLES=548`, `NV_MODULES=0`.
  - Đã chụp ảnh trực tiếp kiểm chứng nút `Cài đặt` thu gọn cân đối trên `Expanded` và kiểm tra giữ nguyên `Compact` sau 6 giây rời chuột khi tắt `Gọn mép 4s`.

### Mục #027 — Lọc bỏ feature dư thừa, tối ưu Full LTO/abort, tăng cỡ chữ và thêm chấm `live` cạnh phiên bản (`v0.2.3`)
- **Thời gian thực hiện:** 2026-11-28T10:21:00+07:00
- **Phạm vi thay đổi:**
  - [Cargo.toml](Cargo.toml) & [Cargo.lock](Cargo.lock): Nâng phiên bản lên `0.2.3`; lọc và gỡ bỏ 2 feature của crate `windows` không sử dụng (`Foundation_Collections` và `Foundation_Numerics`), giữ đúng các feature thực dùng qua kiểm chứng compiler (`windows-core`, `Win32_Security`, `Win32_System_Variant`, `Win32_UI_Shell_PropertiesSystem` đều được sử dụng trực tiếp/gián tiếp); nâng `[profile.release]` lên `lto = true` (Full LTO) và `panic = "abort"`.
  - [src/renderer.rs](src/renderer.rs): Gỡ nhãn phiên bản khỏi thanh tiêu đề `Settings`, đưa `v{APP_VERSION}` vào ngay thẻ `Kiểm tra cập nhật` (`UiAction::CheckUpdate`, khi có bản mới hiện `"Có bản mới"` + tag màu `sys_accent`); tách helper `get_or_create_text_layout` và `measure_text_width` (qua `DWRITE_TEXT_METRICS`, dùng chung cache `IDWriteTextLayout`) để vẽ chấm trạng thái `live` hai lớp tĩnh (`power_ok` xanh lục, hoặc `sys_accent` khi có bản cập nhật; `0% CPU` chờ) sát cạnh chuỗi phiên bản; nâng cỡ chữ toàn hệ thống `TextFormats` (`title 14.2`, `subtitle/body_left 12.0`, `compact/button/button_center 12.2`, `small* 11.2`, `compact_sub 10.8`) và bổ sung kiểm tra điểm ảnh chấm `live` trong test Direct2D offscreen `smoked_glass_preserves_translucency_and_contrast_over_white`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked -- --nocapture`: **37/37** tests đạt trong `0.24s` (`WinRT Glass backdrop active: true | Blur effect active: true | GPU: AMD Radeon(TM) Graphics`, tương phản kính trên `#FFFFFF` đạt `5.58:1`, chấm `live` đo được `rgb=(0.36, 0.90, 0.56)` với `ver_w=29.7 DIP`).
  - `cargo build --release --locked`: Dung lượng [target\release\win-dynamic-island.exe](target/release/win-dynamic-island.exe) giảm từ `917,504 bytes` (`v0.2.2`) xuống còn **`714,240 bytes`** (`697.5 KB`, giảm **`203,264 bytes` / `198.5 KB` / `22.2%`**), đồng bộ sang `dist\win-dynamic-island.exe`, `dist\win-dynamic-island.exe.sha256` (`d4e7335b1f0e9750c6374a946c49950f4810ed4abf34a4ec7d28396415d0c232`) và `dist\WinDynamicIsland-win64.zip` (`345,120 bytes`).
  - Kiểm tra PE Imports & ký tự: `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`, không có DLL thừa.
  - Đo kiểm runtime bản `dist\win-dynamic-island.exe` (`PID 5944` chạy nền trên Desktop): sau khi ổn định qua nhịp co giãn khởi động, `SETTLED_IDLE_CPU_2S_MS=0`, `WS_MB=43.69`, `PRIV_MB=18.48`, `HANDLES=400`, `0` module NVIDIA (`USERENV.dll` trùng chuỗi con `nv`), `AMD_MODULES=4`; ảnh chụp thật `1920x1080` xác nhận chấm `live` xanh lục hiển thị sắc nét cạnh `v0.2.3` không cắt chữ.

### Mục #028 — Hoàn tất 3 chặng `v0.3.0`: Tối ưu tách module, Theo dõi Anti (10 trạng thái) & File Shelf cạnh Dynamic trên FHD
- **Thời gian thực hiện:** 2026-11-28T11:12:00+07:00
- **Đặc tả & Kế hoạch:** [specs/v03-shelf-anti-refactor/spec.md](specs/v03-shelf-anti-refactor/spec.md), [specs/v03-shelf-anti-refactor/plan.md](specs/v03-shelf-anti-refactor/plan.md), [specs/v03-shelf-anti-refactor/tasks.md](specs/v03-shelf-anti-refactor/tasks.md).
- **Chặng 1 — Tối ưu và tách nhỏ toàn bộ module:**
  - Tách các tệp đơn khối thành cấu trúc theo vai trò: [src/json_mini.rs](src/json_mini.rs) (trích xuất bộ parser JSON không phụ thuộc + `sha256_hex` khỏi [src/updater.rs](src/updater.rs)), `src/hud/{mod,policy_config,power,tests}.rs`, `src/state/{mod,animator,hitboxes,tests}.rs`, `src/renderer/{mod,compositor,theme,media_views,expanded_view,hud_views,settings_views,anti_view,shelf_view,tests}.rs`, và `src/window/{mod,modes,input,workers,tests}.rs`; gỡ 8 feature bắc cầu dư thừa trong [Cargo.toml](Cargo.toml).
- **Chặng 2 — Theo dõi Anti (`agy CLI`, `Anti IDE`, `Anti app`):**
  - [src/anti.rs](src/anti.rs) & [src/main.rs](src/main.rs): Định nghĩa đầy đủ 10 trạng thái (`Đang đọc dự án`, `Đang phân tích`, `Đang code`, `Đang test`, `Đang build`, `Đang chờ duyệt`, `Đang sửa lỗi`, `Bị lỗi`, `Đã hủy`, `Đã xong`) dùng chung 1 tệp JSON cục bộ `%LOCALAPPDATA%\WinDynamicIsland\anti-progress.json` ghi atomic; tích hợp cổng `--anti-hook <EVENT>`, bộ cài/gỡ an toàn vào `~/.gemini/config/hooks.json` (khóa `"win-dynamic-island-status"` + backup `.json.bak`, không dùng `PreToolUse` để không can thiệp quyền duyệt lệnh), suy luận tool đang chạy qua đuôi `transcript.jsonl`, và theo dõi sự kiện Win32 `ReadDirectoryChangesW` (0% CPU khi rảnh).
  - [src/watcher.rs](src/watcher.rs), [src/renderer/anti_view.rs](src/renderer/anti_view.rs) & `Settings`: Phát hiện foreground là `agy` / `Antigravity` để chỉ hiện tiến độ Anti khi người dùng chuyển sang app khác; ưu tiên Anti khi đang chạy song song media; vòng xoay 6 chấm mượt, tự giữ trạng thái kết thúc 4 giây; thêm nút bật/tắt `Theo dõi Anti` và `Cài/Gỡ Hook Anti` trong `Settings` (`424 x 398 DIP`).
- **Chặng 3 — File Shelf cạnh Dynamic trên màn hình FHD (`1920x1080`):**
  - [src/state/mod.rs](src/state/mod.rs), [src/state/hitboxes.rs](src/state/hitboxes.rs), [src/renderer/compositor.rs](src/renderer/compositor.rs) & [src/window/modes.rs](src/window/modes.rs): Mở rộng `MAX_SURFACE_WIDTH_DIP = 1040.0` giữ Dynamic căn giữa tâm FHD và đặt khay tệp ngay bên phải cách `10 DIP`; đồng bộ 2 lớp kính mờ `WinRtBackdropLayer` trên cùng `Compositor` + `CompositionDrawingSurface`, hợp vùng xuyên chuột qua GDI `CombineRgn(..., RGN_OR)`.
  - [src/shelf.rs](src/shelf.rs), [src/main.rs](src/main.rs), [src/renderer/shelf_view.rs](src/renderer/shelf_view.rs) & [src/window/input.rs](src/window/input.rs): Chuyển COM apartment sang `OleInitialize`/`OleUninitialize`, cài `IDropTarget` nhận kéo thả `CF_HDROP`, `IDropSource` + `IDataObject` (`DROPFILES` đa thư mục) + `DoDragDrop` kéo thả hai chiều ra ứng dụng khác, tickbox từng dòng + `"Chọn tất cả"`, ẩn hoàn toàn nút xóa khi `selected == 0` và chỉ hiện `Delete All` khi `selected >= 1` (dọn danh sách khay, giữ nguyên tuyệt đối tệp gốc trên đĩa).
- **Kiểm chứng thực tế `v0.3.0`:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test -- --nocapture`: **44/44** tests đạt (`0.57s`), bao gồm GPU offscreen contrast (`5.34:1`), `AntiProgressSnapshot` & hook merge, `CF_HDROP` đa thư mục roundtrip, `ShelfState` tickbox/Delete All, và tương tác Win32 `HWND`.
  - `cargo build --release`: Tạo bản thực thi Portable `target\release\win-dynamic-island.exe` (**`841,728 bytes`**), đồng bộ sang `dist\win-dynamic-island.exe`, `dist\win-dynamic-island.exe.sha256` (`ffccb1d82a71111f4479575e09415ab6593154f991ff46cb84a06d1f92321646`) và `dist\WinDynamicIsland-win64.zip` (`401,766 bytes`).
  - Kiểm tra PE & runtime `dist\win-dynamic-island.exe` (`PID 2576`): `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`, `IDLE_CPU_2S_MS=0`, `WS_MB=50.34`, `PRIV_MB=20.64`, `HANDLES=549`, `NV_MODULES=0`, `AMD_MODULES=3`; ảnh chụp thực tế FHD xác nhận hiển thị sắc nét `Antigravity · Đang phân tích` kèm vòng chấm xoay và `Khay tệp` ở cạnh phải.

---

### Mục #029 — Sửa lỗi kéo thả tệp hai chiều `File Shelf` trên Windows 11 (Lỗi #015)
- **Thời gian thực hiện:** 2026-11-28T13:20:00+07:00
- **Phạm vi thay đổi:**
  - [src/shelf.rs](src/shelf.rs): Cải tiến `IslandDropTarget` chọn `DROPEFFECT` theo đúng bitmask đầu vào (`pick_drop_effect`), sửa `ShelfDataObject::EnumFormatEtc` chỉ trả format cho `DATADIR_GET` (chấp nhận `lindex == 0 | -1`), đổi `start_shelf_drag_out` sang chỉ dùng `DROPEFFECT_COPY` (tránh Explorer di chuyển mất tệp gốc) và bổ sung kiểm thử `IDropTarget::DragEnter` / `Drop` + `DATADIR_GET`/`SET`.
  - [src/window/mod.rs](src/window/mod.rs), [src/window/input.rs](src/window/input.rs), [src/window/workers.rs](src/window/workers.rs), [src/window/modes.rs](src/window/modes.rs): Bổ sung `WM_NCHITTEST` (`handle_nchittest` trả `HTCLIENT`/`HTTRANSPARENT`), mở bộ lọc thông điệp `ChangeWindowMessageFilterEx` (`WM_DROPFILES`, `WM_COPYGLOBALDATA`, `WM_COPYDATA`) kèm `DragAcceptFiles` + `WM_DROPFILES` fallback, tự bung `Khay tệp` khi kéo tệp tới (`shelf_auto_opened_by_drag`) và tách `ReleaseCapture()` + `start_shelf_drag_out()` ra ngoài borrow `&mut WindowController` trong `WM_MOUSEMOVE`; ghi nhận trạng thái fallback trên tooltip Tray nếu `RegisterDragDrop` lỗi.
  - [src/window/tests.rs](src/window/tests.rs): Bổ sung kịch bản bước #15 kiểm tra `WM_NCHITTEST`, tự mở/đóng `Khay tệp` khi `WM_APP_SHELF_HOVER`, và kiểm tra `handle_mouse_move` trả đường dẫn kéo ra ngoài borrow.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked`: **44/44** tests đạt (`0.34s`).
  - `cargo build --release --locked`: Tạo `target\release\win-dynamic-island.exe` (**`843,264 bytes`**, `SHA256=df17da6fa2f053060ead0348bdb8db7784d12da00641ea4ea01abc1aa77bc5df`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`, `NV_MODULES=0`, `WS_MB=54.11`, `PRIV_MB=24.45`, `HANDLES=563`).
  - Người dùng đã kiểm thử thực tế trên màn hình Desktop FHD với File Explorer (`PID 22488`): kéo thả thành công 2 tệp (`README.md`, `NHAT_KY_HOAT_DONG.md`) vào `Khay tệp (2)`.

---

### Mục #030 — Bấm thanh tiêu đề thu gọn nhanh `Khay tệp` & `Cài đặt`, nâng cấp và phát hành `v0.3.1`
- **Thời gian thực hiện:** 2026-11-28T13:30:00+07:00
- **Phạm vi thay đổi:**
  - [Cargo.toml](Cargo.toml) & [Cargo.lock](Cargo.lock): Nâng phiên bản gói lên **`0.3.1`**.
  - [src/state/hitboxes.rs](src/state/hitboxes.rs) & [src/state/mod.rs](src/state/mod.rs): Tách `is_compact_click` dùng chung; thêm `should_collapse_shelf_on_header_click` (`y < rect.top + 34.0`) cho `Khay tệp` và `should_close_subview_on_header_click` (`y < pill.top + 38.0`) cho bảng `Cài đặt` (`Settings`) / `Thiết bị phát âm thanh` (`AudioDevices`), vẫn giữ nguyên nút `"Thu gọn"` và `"Quay lại"` cùng cơ chế chặn đóng nhầm khi bấm khe nút bên dưới.
  - [src/window/input.rs](src/window/input.rs) & [src/window/mod.rs](src/window/mod.rs): Thêm `hovered_header` và `is_pointer_over_collapsible_header` đổi con trỏ bàn tay (`IDC_HAND`) khi rê lên thanh tiêu đề; xử lý bấm gọn thanh tiêu đề trong `handle_left_button_up` để thu gọn `Khay tệp` hoặc quay lại ngay từ `Settings` / `AudioDevices`.
  - [src/window/tests.rs](src/window/tests.rs): Bổ sung kịch bản bước #16 kiểm chứng bấm thanh tiêu đề `Khay tệp` và `Cài đặt` thu gọn/quay lại nhanh.
  - [GEMINI.md](GEMINI.md): Bổ sung quy tắc kéo thả OLE trên cửa sổ `WS_EX_NOREDIRECTIONBITMAP` vào Mục 5 theo duyệt của người dùng.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked`: **44/44** tests đạt (`0.34s`).
  - `cargo build --release --locked`: Tạo `target\release\win-dynamic-island.exe` (**`845,312 bytes`**, `SHA256=d48de192027bf8cfd915a7f79a53e0e98e471a451267297683164763eed331e1`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`), đồng bộ sang `dist\win-dynamic-island.exe`, `dist\win-dynamic-island.exe.sha256` và `dist\WinDynamicIsland-win64.zip` (`404,852 bytes`), chạy nền ổn định (`PID 3376`).
  - Đẩy commit bản vá và tag `v0.3.1` lên `origin` để CI tự động phát hành GitHub Release `v0.3.1`.

---

### Mục #031 — Tự kiểm tra bug hậu phát hành, vá 3 lỗi biên và phát hành `v0.3.2`
- **Thời gian thực hiện:** 2026-11-28T13:44:00+07:00
- **Phạm vi thay đổi:**
  - [Cargo.toml](Cargo.toml) & [Cargo.lock](Cargo.lock): Nâng phiên bản gói lên **`0.3.2`**.
  - [src/anti.rs](src/anti.rs): Sửa `infer_state_from_transcript_tail` dùng `SeekFrom::Start` đọc tối đa `128 KiB` cuối `transcript.jsonl` thay vì `fs::read_to_string` toàn tệp, đồng thời bổ sung unit test cho tệp vượt ngưỡng `128 KiB`.
  - [src/window/modes.rs](src/window/modes.rs) & [src/window/workers.rs](src/window/workers.rs): Thêm `shelf_allowed_in_current_mode()`, chặn `handle_shelf_drag_hover(true)` và tránh bật ngầm `shelf.open` dưới các lớp phủ `Settings`, `AudioDevices`, `Notice` hoặc `Hidden` trong `handle_shelf_drop_paths`.
  - [src/window/input.rs](src/window/input.rs): Sửa `finish_shelf_drag_out` (qua `finish_shelf_drag_out_with_presence`) để gọi `handle_mouse_leave()` hẹn giờ thu gọn lại nếu con trỏ kết thúc ngoài đảo/khay sau `DoDragDrop`.
  - [src/window/tests.rs](src/window/tests.rs): Bổ sung kịch bản bước #17 kiểm chứng chặn mở ngầm Khay tệp khi đang mở `Settings` và hẹn giờ thu gọn `TIMER_AUTO_COLLAPSE_ID` sau drag-out ra ngoài.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked`: **45/45** tests đạt (`0.37s`).
  - `cargo build --release --locked`: Tạo `target\release\win-dynamic-island.exe` (**`849,920 bytes`**, `SHA256=3d492c97009fd7e9b52994e4e1e07911e7594a4a4ce323092a0d6b47c26cd0a1`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`), đồng bộ sang `dist\win-dynamic-island.exe`, `dist\win-dynamic-island.exe.sha256` và `dist\WinDynamicIsland-win64.zip` (`406,940 bytes`).

---

### Mục #032 — Khắc phục triệt để lỗi kéo thả OLE (vùng cầu nối, trễ DragLeave, Slim alignment, timer drag & cô lập test) và phát hành `v0.3.3`
- **Thời gian thực hiện:** 2026-11-28T14:02:00+07:00
- **Phạm vi thay đổi:**
  - [Cargo.toml](Cargo.toml) & [Cargo.lock](Cargo.lock): Nâng phiên bản gói lên **`0.3.3`**.
  - [src/window/modes.rs](src/window/modes.rs), [src/window/input.rs](src/window/input.rs) & [src/window/mod.rs](src/window/mod.rs): Thêm `active_drag_bridge_rect` nối liền khe `10 DIP` giữa đảo và `Khay tệp` chỉ trong lúc kéo thả (cả `handle_nchittest` lẫn `update_window_region`), đồng thời thêm `TIMER_SHELF_DRAG_LEAVE_ID` (`180 ms`) tránh đứt `DragLeave` giữa đường.
  - [src/state/hitboxes.rs](src/state/hitboxes.rs): Khớp mép trên `top = pill.top.max(2.0)` khi mở `Khay tệp` từ `Slim` để không hụt vùng dưới con trỏ.
  - [src/window/workers.rs](src/window/workers.rs) & [src/window/modes.rs](src/window/modes.rs): Chặn `handle_compact_to_notch_timer`, `handle_auto_collapse_timer`, `handle_anti_expire_timer` và `handle_media_update` thu gọn đảo trong khi `is_shelf_drag_active()`; tự thoát `Settings`/`AudioDevices`/`Notice` về `Compact` khi kéo hoặc thả tệp vào đảo (giữ chặn khi đang ẩn hoặc fullscreen).
  - [src/config.rs](src/config.rs): Cô lập `config_file_path()` sang `temp_dir/wdi_test_profile` khi `cfg!(test)` để chạy test không bao giờ ghi đè `config.ini` và `shelf-items.txt` thật của người dùng.
  - [src/window/tests.rs](src/window/tests.rs): Mở rộng bước #15 và #17 kiểm chứng khe cầu nối `10 DIP` trả về `HTCLIENT` khi kéo và `HTTRANSPARENT` khi xong, trễ `TIMER_SHELF_DRAG_LEAVE_ID`, `Slim` alignment, chặn co timer khi kéo và kịch bản bật/tắt `Gọn mép` + `Settings`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked`: **45/45** tests đạt (`0.34s`).
  - `cargo build --release --locked`: Tạo `target\release\win-dynamic-island.exe` (**`854,016 bytes`**, `SHA256=6fc14d2360b60743415b633d493baf63b36577cca0aa96ab472c3466ea25ad9f`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`), đồng bộ sang `dist\win-dynamic-island.exe`, `dist\win-dynamic-island.exe.sha256` và `dist\WinDynamicIsland-win64.zip` (`408,976 bytes`).

---

### Mục #033 — Xử lý lỗi UIPI `High IL` chặn kéo thả Explorer và bổ sung quy chuẩn `Medium IL`
- **Thời gian thực hiện:** 2026-11-28T14:38:30+07:00
- **Phạm vi thay đổi:**
  - [GEMINI.md](GEMINI.md) & [SO_TAY_KIEM_TRA_BUG.md](SO_TAY_KIEM_TRA_BUG.md) (`Lỗi #018`): Bổ sung quy chuẩn bắt buộc khởi chạy ứng dụng nền nhận OLE Drag-Drop ở mức `Medium IL` (`0x2000` qua `explorer.exe`), tránh thừa hưởng quyền Administrator (`0x3000`) khiến Windows UIPI chặn `IDropTarget::DragEnter` từ File Explorer.
- **Kiểm chứng thực tế:**
  - Khởi chạy lại `dist\win-dynamic-island.exe` (`v0.3.3`) qua `explorer.exe`: xác nhận `PID 10512` chạy ở `0x2000` (`Medium Mandatory Level`), trùng khớp `explorer.exe` (`0x2000`); người dùng đã thử thực tế và xác nhận hoạt động ổn định.

---

### Mục #034 — Bộ Icon chính thức, sửa triệt để lỗi Startup và đóng gói song song Setup + Portable (`v0.3.4`)
- **Thời gian thực hiện:** 2026-11-28T15:28:00+07:00
- **Đặc tả & Kế hoạch:** [specs/setup-startup-icon/spec.md](specs/setup-startup-icon/spec.md), [specs/setup-startup-icon/plan.md](specs/setup-startup-icon/plan.md), [specs/setup-startup-icon/tasks.md](specs/setup-startup-icon/tasks.md).
- **Phạm vi thay đổi:**
  - [assets/app.ico](assets/app.ico) & [build.rs](build.rs) *(tạo mới)*: Tạo bộ biểu tượng đa kích thước (`16, 20, 24, 32, 48, 256` px) phong cách Liquid Glass squircle + Dynamic Island; viết trình sinh tài nguyên `.res` thuần Rust (`RT_GROUP_ICON`, `RT_ICON`, `RT_VERSION` `0.3.4`, `RT_MANIFEST` `asInvoker` + `Common-Controls 6.0` + `PerMonitorV2`) nhúng cho cả `win-dynamic-island` và `win-dynamic-island-setup`.
  - [src/tray.rs](src/tray.rs) & [src/window/mod.rs](src/window/mod.rs): Gắn icon chính thức vào `WNDCLASSEXW` (`hIcon`/`hIconSm`) và `TrayIcon` (`LoadImageW` theo DPI); thu gọn menu ngữ cảnh khay hệ thống từ 16 mục phẳng xuống 7 mục chính (gom toàn bộ công tắc và `Màn hình hiển thị` vào menu con `Tùy chỉnh`); lắng nghe `RegisterWindowMessageW("TaskbarCreated")` + thêm `TIMER_TRAY_RETRY_ID` (`1500 ms` x 20 lượt) tự phục hồi biểu tượng khay khi Taskbar lên chậm hoặc Explorer restart; xử lý `WM_ENDSESSION`.
  - [src/main.rs](src/main.rs) & [src/config.rs](src/config.rs): Bổ sung vòng lặp thử lại khởi tạo `create_window_with_startup_retry` (tối đa 8 lần, ghi `%LOCALAPPDATA%\WinDynamicIsland\startup.log` nếu có lỗi); nâng cấp `is_autostart_enabled()` kiểm tra tồn tại tệp `.exe` + trạng thái `Explorer\StartupApproved\Run` + `sync_autostart_path_if_needed()`.
  - [src/install.rs](src/install.rs) & [src/bin/setup.rs](src/bin/setup.rs) *(tạo mới)*: Xây dựng trình cài đặt Win32 tiếng Việt `WinDynamicIsland-Setup.exe` (hỗ trợ cả GUI và `/S` / `--silent`, đổi thư mục cài qua `IFileOpenDialog`) cài vào `%LOCALAPPDATA%\Programs\WinDynamicIsland\win-dynamic-island.exe`, tự đóng êm rồi cưỡng bức kết thúc tiến trình `win-dynamic-island.exe` còn kẹt bằng `CreateToolhelp32Snapshot` + `TerminateProcess` để cài đè không báo lỗi, tạo lối tắt Start Menu + Desktop (`IShellLinkW`), đăng ký `Uninstall` trong Windows Settings (`--uninstall` / `--quiet`), khởi chạy app qua `explorer.exe` để giữ `Medium IL` (`0x2000`), và hỗ trợ tự xóa sạch khi gỡ cài đặt.
  - [Cargo.toml](Cargo.toml), [Cargo.lock](Cargo.lock), [.github/workflows/release.yml](.github/workflows/release.yml), [README.md](README.md): Nâng phiên bản `0.3.4`, thêm binary `win-dynamic-island-setup`, bật `Win32_System_Com` & `Win32_System_Diagnostics_ToolHelp` và cập nhật CI phát hành song song cả bản Setup lẫn bản Portable.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked`: **48/48** (`win-dynamic-island`) + **1/1** (`win-dynamic-island-setup`) tests đạt (`0.38s`).
  - `cargo build --release --locked` & đóng gói `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `971,776 bytes` (`SHA256=c9874e2272b899ee210de963573f0d7c53f506d5942c544fa9780a6a23bf7073`), `FileVersion=0.3.4.0`, `APP_ICON=32x32`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`.
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,458,688 bytes` (`SHA256=687433c1107ee4e8271810eaa1fac18f415655f2464f331e880e0204f7e2f7c3`), `FileVersion=0.3.4.0`, `SETUP_ICON=32x32`, hỗ trợ chọn/đổi thư mục cài đặt qua `IFileOpenDialog` (`FOS_PICKFOLDERS`) và bố cục `AdjustWindowRectExForDpi` (`536x397`) hiển thị đầy đủ không cắt chữ.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `500,868 bytes`.
  - Kiểm thử vòng lặp thật **Cài đặt -> Gỡ cài đặt (`--uninstall --quiet`) -> Cài đặt đè khi app đang chạy**: Gỡ cài đặt xóa sạch `EXE=False`, `DIR=False`, `SM_LNK=False`, `DK_LNK=False`, `ARP=False`, `RUN=False`, `PROCS=0`; cài đè lên tiến trình `PID 18296` đang kẹt không cửa sổ thành công với `SETUP_EXIT=0`, `OLD_18296_ALIVE=False`, khởi chạy lại `PID 21528` tại `%LOCALAPPDATA%\Programs\WinDynamicIsland\win-dynamic-island.exe` ở `Medium IL` (`0x2000`), `EMOJI_HITS=0`.

---

### Mục #035 — Sửa nhận diện Anti độc lập đường dẫn, nâng cấp Anti HUD (`AntiExpanded`), icon âm thanh & HUD Bluetooth (`% pin`) / ngoại vi (`v0.3.5`)
- **Thời gian thực hiện:** 2026-11-28T18:48:00+07:00
- **Đặc tả & Kế hoạch:** [specs/device-hud-and-anti-fix/spec.md](specs/device-hud-and-anti-fix/spec.md), [specs/device-hud-and-anti-fix/plan.md](specs/device-hud-and-anti-fix/plan.md), [specs/device-hud-and-anti-fix/tasks.md](specs/device-hud-and-anti-fix/tasks.md).
- **Phạm vi thay đổi:**
  - [Cargo.toml](Cargo.toml) & [Cargo.lock](Cargo.lock): Nâng phiên bản lên `0.3.5`; bật thêm 3 feature Win32 gốc `Win32_Devices_Bluetooth`, `Win32_Devices_DeviceAndDriverInstallation`, `Win32_Devices_Properties` (0 crate ngoài).
  - [src/anti.rs](src/anti.rs) & [src/watcher.rs](src/watcher.rs): Sửa lỗi nhận diện `Anti IDE` bị nhầm thành `Anti App` bằng phân loại 3 tầng độc lập đường dẫn cài đặt (biến môi trường phiên -> tên `.exe` cây tiến trình cha -> fallback + `.exe` đang chạy); ưu tiên đọc `toolSummary` + `summarize_command_hint` thay câu lệnh thô dài; lưu `recent_steps` (tối đa 3 bước); bổ sung `focus_anti_window` mở nhanh cửa sổ nguồn Anti tương ứng.
  - [src/hud/device.rs](src/hud/device.rs) *(tạo mới)*, [src/hud/policy_config.rs](src/hud/policy_config.rs) & [src/hud/mod.rs](src/hud/mod.rs): Dùng `CM_Register_Notification` theo dõi PnP Bluetooth (`DEVPKEY_Device_IsConnected` + `DEVPKEY_Device_BatteryLevel` trên cùng `ContainerId`, kèm 1 nhịp đọc bù ~850ms khi kết nối mới), USB/lưu trữ/ngoại vi gộp theo `ContainerId` (debounce `950ms`) và kết hợp `IMMNotificationClient` cho tai nghe 3.5mm; phân loại `AudioOutputKind` (`Speaker`, `Headphones`, `Bluetooth`) qua `PKEY_AudioEndpoint_FormFactor` + `DEVPKEY_Device_EnumeratorName`.
  - [src/state/](src/state/mod.rs), [src/config.rs](src/config.rs), [src/tray.rs](src/tray.rs), [src/renderer/](src/renderer/mod.rs) & [src/window/](src/window/mod.rs):
    - Nới `Compact` lên `338 x 40 DIP` và gắn icon thiết bị âm thanh nhỏ ngay bên trái sóng nhạc (bấm mở nhanh `AudioDevices`), đồng bộ icon `Loa`/`Tai nghe`/`Bluetooth` trên `Volume HUD`, `Expanded` và `AudioDevices`.
    - Bổ sung `HudContent::Device` (`2.6s`) hiển thị Bluetooth (`% pin` + viên pin mini), tai nghe, USB/ngoại vi khi kết nối hoặc ngắt kết nối; thêm công tắc `HUD Thiết bị` trong `Settings` (`424 x 436 DIP`, `MAX_SURFACE_HEIGHT_DIP = 460.0`) và menu Tray `Tùy chỉnh`.
    - Bổ sung `IslandMode::AntiExpanded` (`424 x 154 DIP`) với nút `Mở cửa sổ`, `Ẩn nhanh`, `Cài đặt`, màu phân biệt nguồn Anti, thanh ánh sáng chạy nhịp ở đáy và viền nhấn vàng (`Đang chờ duyệt`) / đỏ + giữ `10 giây` (`Bị lỗi`).
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked`: **52/52** (`win-dynamic-island`) + **1/1** (`win-dynamic-island-setup`) tests đạt (`0.45s` + `0.01s`).
  - `cargo build --release --locked` & đóng gói `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,072,640 bytes` (`VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,559,552 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `548,851 bytes`.
  - Kiểm thử cài đặt đè trực tiếp `dist\WinDynamicIsland-Setup.exe /S` lên tiến trình cũ (`PID 6220`): `SETUP_EXIT=0`, khởi chạy tiến trình mới `PID 22368` tại `%LOCALAPPDATA%\Programs\WinDynamicIsland\win-dynamic-island.exe` (`VER=0.3.5.0`, `IL=0x2000` `Medium IL`, `WS_MB=48.8`, `PRIV_MB=19`, `HANDLES=426`, `NV_MODULES=0`, `EMOJI_HITS=0`), xác nhận `%LOCALAPPDATA%\WinDynamicIsland\anti-progress.json` cập nhật chuẩn `recent_steps` và `detail` từ `toolSummary`.

## Bài học rút ra (`v0.3.5`)
- **Nhận diện ứng dụng nguồn đa môi trường:** Đường dẫn thư mục cài đặt và thư mục dữ liệu chung (`.gemini/antigravity/`) có thể thay đổi theo máy và bản cập nhật migration; dùng chuỗi tiến trình cha đối chiếu tên `.exe` + biến môi trường phiên mới bảo đảm chính xác trên mọi máy.
- **Theo dõi PnP và pin Bluetooth trên Windows 11:** `DEVPKEY_Device_BatteryLevel` thường nằm trên devnode con (`BTHHFENUM` hoặc `BTHLEDevice`) chứ không luôn nằm ở node chính, và có độ trễ ngắn sau khi kết nối; cần gom theo `ContainerId` và đọc bù 1 nhịp ~850ms sau `IsConnected = true` thay vì poll liên tục.

---

### Mục #036 — Theo dõi đồng thời `agy CLI` + `Antigravity IDE` và thêm UI viên phụ bên trái (`dual-anti-left-pill`)
- **Thời gian thực hiện:** 2026-11-28T19:12:00+07:00
- **Đặc tả & Kế hoạch:** [specs/dual-anti-left-pill/spec.md](specs/dual-anti-left-pill/spec.md), [specs/dual-anti-left-pill/plan.md](specs/dual-anti-left-pill/plan.md), [specs/dual-anti-left-pill/tasks.md](specs/dual-anti-left-pill/tasks.md).
- **Nguyên nhân đã xác định:** `Antigravity IDE` (`lsVersion 2.36.0`) không nạp `hooks_manager.go` / `~/.gemini/config/hooks.json` như `agy CLI`; đồng thời `is_foreground_anti_app` ẩn sạch mọi thẻ Anti mỗi khi đứng trong cửa sổ `Antigravity IDE.exe` và bộ nhớ chỉ lưu 1 snapshot duy nhất.
- **Phạm vi thay đổi:**
  - [src/anti.rs](src/anti.rs): Bổ sung `read_transcript_tail_text` dùng chung (`128 KiB` cuối tệp), `parse_ide_transcript_tail` đọc trực tiếp `.gemini/antigravity/brain/<conv_id>/.system_generated/logs/transcript.jsonl`, lưu thêm tệp phiên `%LOCALAPPDATA%\WinDynamicIsland\anti-sessions\`, dùng `DirWatch` + `WaitForMultipleObjects` nghe song song Hook (`anti-progress.json` / `anti-sessions`) và IDE `transcript.jsonl` với `0% CPU` lúc chờ, quản lý đa slot xếp hạng `is_running -> updated_unix_ms`.
  - [src/state/mod.rs](src/state/mod.rs) & [src/state/hitboxes.rs](src/state/hitboxes.rs): Thêm `UiAction::SelectSecondaryAnti` và `left_anti_pill_rect` (`232 x 40 DIP`, cách mép trái viên giữa `10 DIP`).
  - [src/renderer/compositor.rs](src/renderer/compositor.rs), [src/renderer/mod.rs](src/renderer/mod.rs), [src/renderer/anti_view.rs](src/renderer/anti_view.rs) & [src/renderer/tests.rs](src/renderer/tests.rs): Thêm `left_anti_backdrop: Option<WinRtBackdropLayer>`, tách `draw_anti_compact_body` dùng chung, vẽ `draw_left_anti_surface` đồng pha trên `CompositionDrawingSurface`.
  - [src/window/mod.rs](src/window/mod.rs), [src/window/modes.rs](src/window/modes.rs), [src/window/workers.rs](src/window/workers.rs), [src/window/input.rs](src/window/input.rs), [src/watcher.rs](src/watcher.rs) & [src/window/tests.rs](src/window/tests.rs): Gỡ chặn ẩn theo cửa sổ Anti foreground; quản lý `anti_slots`, `dismissed_anti_keys`, `anti_expanded_key`; hiển thị viên chính ở giữa và viên phụ bên trái; hợp vùng `left_anti_rgn` trong `SetWindowRgn` + `WM_NCHITTEST`; bấm viên trái bung `AntiExpanded` đúng phiên phụ đó và bổ sung kiểm thử bước #19.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked -- --nocapture`: **53/53** (`win-dynamic-island`) + **1/1** (`win-dynamic-island-setup`) tests đạt (`0.43s` + `0.01s`).
  - `cargo build --release --locked` (App + Setup kèm `WDI_SETUP_PAYLOAD`):
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,117,696 bytes` (`SHA256=813a839a988a95b4b97f1883bf31642dd9e042fd5abc7febbcfd46d6ace1d4c9`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,604,608 bytes` (`SHA256=218b3e9874ac1e1f9c86b7ade0b8a9f8222718f972d4b3dd084a670d378c6a43`).
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `571,738 bytes`.
  - Cài đè trực tiếp `dist\WinDynamicIsland-Setup.exe /S`: `SETUP_EXIT=0`, tiến trình `PID 14376` chạy tại `%LOCALAPPDATA%\Programs\WinDynamicIsland\win-dynamic-island.exe` ở `Medium IL` (`0x2000`), `IDLE_CPU_2S_MS=0`, `WS_MB=48.59`, `PRIV_MB=19.35`, `HANDLES=428`, `NV_MODULES=0`, `EMOJI_HITS=0`, xác nhận tệp `anti-sessions\agy-cli-a4f2f26d-88a2-4fdf-8f6b-6392b9cd8f43.json` được tạo mới.

### Mục #037 — Sửa lỗi bấm `Mở cửa sổ` trên `AntiExpanded` không bật được Terminal / IDE (`Lỗi #022`)
- **Thời gian thực hiện:** 2026-11-28T19:15:30+07:00
- **Nguyên nhân:** `agy.exe` chạy dưới cây cha `WindowsTerminal.exe -> powershell.exe -> agy.exe` có tiêu đề cửa sổ không chứa `"agy"`/`"antigravity"` nên `window_matches_anti_source` trả về `false`; đồng thời `find_anti_window_proc` chưa lọc cửa sổ helper nhỏ/rỗng tiêu đề và `focus_anti_window` chỉ gọi `SetForegroundWindow` dễ bị Foreground Lock chặn từ cửa sổ `WS_EX_NOACTIVATE`.
- **Thay đổi:**
  - [src/anti.rs](src/anti.rs): Thêm `collect_ancestor_pids_from_entries` và `collect_target_pids_for_source` lần ngược tối đa 6 cấp tiến trình cha (dừng tại tiến trình vỏ hệ thống như `explorer.exe`) kèm unit test cho chuỗi `WindowsTerminal.exe -> powershell.exe -> agy.exe`.
  - [src/watcher.rs](src/watcher.rs): Lọc bỏ cửa sổ không tiêu đề hoặc kích thước `< 80x80` (khi chưa thu nhỏ), ưu tiên khớp thẳng PID trong `target_pids`, và gọi kết hợp `AllowSetForegroundWindow` -> `SetForegroundWindow` -> `AttachThreadInput` + `BringWindowToTop` -> `SwitchToThisWindow`.
- **Kiểm chứng thực tế:** `cargo clippy --locked --all-targets -- -D warnings` sạch, `cargo test --locked` đạt **53/53** + **1/1** (`0.32s`), build lại bản release (`win-dynamic-island.exe` `1,122,816 bytes`, `WinDynamicIsland-Setup.exe` `1,609,728 bytes`), cài đè `WinDynamicIsland-Setup.exe /S` (`SETUP_EXIT=0`, `PID 7828`, `WS_MB=48.45`, `PRIV_MB=19.17`, `HANDLES=428`, `NV_MODULES=0`).

### Mục #038 — Tự phục hồi tiến trình kẹt mất cửa sổ giữ Mutex (`Lỗi #023`)
- **Thời gian thực hiện:** 2026-11-28T19:23:30+07:00
- **Nguyên nhân:** Tiến trình `PID 7828` khởi chạy từ `WinDynamicIsland-Setup.exe /S` bên trong sandbox `exebox-*` tạo `HWND` trên Desktop ẩn nên không hiện trên Desktop `Default`, nhưng vẫn giữ `Local\WinDynamicIslandSingleInstanceMutex` khiến người dùng mở lại app từ Desktop thật bị thoát im lặng khi `FindWindowW` trả `0`.
- **Thay đổi:**
  - [src/main.rs](src/main.rs): Chuyển `wake_existing_instance()` trả về `bool`; bổ sung `acquire_or_recover_instance()` chờ ngắn (`6 x 150 ms`) khi không thấy `HWND` trên Desktop hiện tại rồi gọi `install::stop_running_instance_and_wait()` để thu hồi tiến trình kẹt mất cửa sổ và ghi `startup.log`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt (`0` cảnh báo).
  - `cargo test --locked`: **53/53** + **1/1** tests đạt (`0.32s` + `0.01s`).
  - `cargo build --release --locked` & đóng gói `dist/`: `win-dynamic-island.exe` (`1,123,328 bytes`), `WinDynamicIsland-Setup.exe` (`1,610,240 bytes`), `WinDynamicIsland-win64.zip` (`573,846 bytes`).
  - Tiến trình `PID 14080` của người dùng đang chạy trên Desktop `Default` với `DEFAULT_DESK_WND_COUNT=2`, `ANY_VISIBLE=True`.

### Mục #039 — Chặn nhận nhầm `agy.exe --hub` của `Antigravity IDE` khi bấm `Mở cửa sổ` của `agy CLI` (`Lỗi #024`)
- **Thời gian thực hiện:** 2026-11-28T19:26:00+07:00
- **Nguyên nhân:** `Antigravity IDE.exe` (`PID 21204 -> 3444`) sinh tiến trình language-server `C:\Users\ASUS\.gemini\bin\agy.exe --hub` (`PID 8008`). Hàm `collect_ancestor_pids_from_entries` trước đó quét mọi tiến trình tên `agy.exe` rồi lần ngược cây cha của nó, nên gom nhầm luôn `PID 21204` (`Antigravity IDE.exe`) vào `target_pids` của `AntiSource::AgyCli`.
- **Thay đổi:**
  - [src/anti.rs](src/anti.rs): Trong `collect_ancestor_pids_from_entries`, loại bỏ toàn bộ nhánh cây cha nếu gặp tiến trình cha thuộc `AntiSource` khác (`owned_by_other_anti`), và bổ sung test cho cây `Antigravity IDE.exe (21204) -> Antigravity IDE.exe (3444) -> agy.exe (8008)`.
  - [src/watcher.rs](src/watcher.rs): Bỏ qua tường minh mọi `HWND` thuộc `AntiIde` / `AntiApp` trong `find_anti_window_proc` khi đang tìm cửa sổ cho `AntiSource::AgyCli`.
- **Kiểm chứng thực tế:** `cargo clippy --locked --all-targets -- -D warnings` sạch, `cargo test --locked` đạt **53/53** + **1/1** (`0.33s` + `0.01s`), đóng gói `dist/` (`win-dynamic-island.exe` `1,123,328 bytes`, `WinDynamicIsland-Setup.exe` `1,610,240 bytes`, `WinDynamicIsland-win64.zip` `573,958 bytes`).

## Bài học rút ra (`dual-anti-left-pill`)
- **Không phụ thuộc một kênh hook duy nhất cho mọi client:** Cùng hệ sinh thái nhưng `agy CLI` kích hoạt `hooks.json` còn `Antigravity IDE` ghi `transcript.jsonl` trực tiếp không gọi `hooks_manager`; `ReadDirectoryChangesW` đa handle (`WaitForMultipleObjects`) giải quyết triệt để mà vẫn giữ `0% CPU` lúc chờ.
- **Khớp cửa sổ theo cây PID cha thay vì đoán tiêu đề:** Terminal chứa `agy CLI` thường giữ tiêu đề PowerShell/tên thư mục; tra cây tiến trình cha + lọc `HWND` có kích thước/tiêu đề hợp lệ và kết hợp `AttachThreadInput`/`SwitchToThisWindow` bảo đảm đưa đúng cửa sổ lên trước.
- **Không khởi chạy GUI đích từ trong sandbox desktop `exebox-*` và luôn có cơ chế tự thu hồi Mutex kẹt:** Không chạy `Setup.exe /S` tự mở GUI từ môi trường sandbox desktop ẩn để giữ nguyên phiên Desktop `Default` của người dùng; đồng thời kiểm tra `FindWindowW` trong `main.rs` để tự thu hồi tiến trình bị kẹt không có cửa sổ.

---

### Mục #040 — Triển khai `v0.3.6`: Multi-session media GSMTC, Thông báo app theo skin & Theme ảnh tự chọn
- **Thời gian thực hiện:** 2026-12-01T15:54:00+07:00
- **Đặc tả & Kế hoạch:** [specs/v036-multi-media-notif-theme/spec.md](specs/v036-multi-media-notif-theme/spec.md), [specs/v036-multi-media-notif-theme/plan.md](specs/v036-multi-media-notif-theme/plan.md), [specs/v036-multi-media-notif-theme/tasks.md](specs/v036-multi-media-notif-theme/tasks.md).
- **Phạm vi thay đổi:**
  - [Cargo.toml](Cargo.toml) & [Cargo.lock](Cargo.lock): Nâng phiên bản lên `0.3.6`; bổ sung duy nhất feature Win32 gốc `Win32_UI_Shell_Common` (0 crate ngoài).
  - [src/state/](src/state/mod.rs) & [src/config.rs](src/config.rs): Thêm `MediaSwitchMode` (`AutoFollow` mặc định, `Manual`), `MediaSessionSummary`, `AppNotificationItem`, `IslandMode::AppNotification` (`424 x 108 DIP`), chiều cao `Expanded` động (`160 -> 194 DIP` khi `>= 2` sessions), bố cục `Settings` `424 x 506 DIP` (`MAX_SURFACE_HEIGHT_DIP = 530.0`), `app_data_dir()` dùng chung và lưu/đọc `media_switch_mode`, `notifications_enabled`, `disabled_notify_apps`, `custom_theme_file` (chỉ lưu tên tệp cục bộ, không lưu đường dẫn gốc).
  - [src/media.rs](src/media.rs): Thay `SessionTracker` đơn lẻ bằng `MultiSessionManager` liệt kê qua `GetSessions()` + `SessionsChanged` + gắn sự kiện lên từng phiên (thuần GSMTC, không đọc tiêu đề cửa sổ hay WASAPI); chỉ đọc thumbnail cho phiên đang kích hoạt; giữ nguyên hành vi khi `<= 1` session.
  - [src/notifications.rs](src/notifications.rs) *(tạo mới)*: Luồng nền dùng `ReadDirectoryChangesW` (`0% CPU` lúc chờ) theo dõi `%LOCALAPPDATA%\Microsoft\Windows\Notifications`, đọc read-only `wpndatabase.db` qua `winsqlite3.dll` (`System32`, giải phóng `HMODULE` qua `Drop`), parse XML `<toast>`, lấy icon qua `IShellItemImageFactory` + màu nhấn skin từng app (cache tối đa 16 app `48x48 px`), kích hoạt mở app qua `IApplicationActivationManager` (fallback `ShellExecuteW`).
  - [src/theme_image.rs](src/theme_image.rs) *(tạo mới)*: Mở `IFileOpenDialog` (`*.jpg;*.jpeg;*.png`) ngoài borrow `&mut WindowController`, copy ảnh vào `%LOCALAPPDATA%\WinDynamicIsland\theme-bg.<ext>`, thu nhỏ qua WIC (`<= 240 px` nền mờ + `<= 112 px` xem trước) giữ RAM nhẹ, không giữ đường dẫn gốc.
  - [src/renderer/](src/renderer/mod.rs) & [src/tray.rs](src/tray.rs): Tạo [src/renderer/notification_view.rs](src/renderer/notification_view.rs), vẽ chip chọn session ở đáy `Expanded` khi `>= 2` sessions, mục `Chuyển nhạc` + khung xem trước/`Chọn ảnh`/`Xóa` Theme trong `Settings`, áp dụng nền mờ + màu chủ đạo Theme ảnh cho viên chính ở mọi trạng thái mở (trừ `Slim`, không phủ sang `Khay tệp` hay viên trái) và ưu tiên hơn ảnh bìa nhạc; bổ sung menu con `"Phiên phát nhạc"` và `"Thông báo ứng dụng"` (bật/tắt từng app) trong System Tray.
  - [src/window/](src/window/mod.rs): Nối `NotificationWorker` (`WM_APP_NOTIFICATION`), hàng đợi xếp chồng tối đa 15 thông báo, tự bung 4 giây (`TIMER_APP_NOTIF_EXPIRE_ID`), bấm thân mở app, bấm `X` bỏ qua/trượt cái kế tiếp, bấm `1/N` xem cái sau, và tự ẩn khi Fullscreen.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked -- --nocapture`: **58/58** (`win-dynamic-island`) + **1/1** (`win-dynamic-island-setup`) tests đạt (`0.47s` + `0.01s`), gồm `multi_session_selection_supports_autofollow_and_manual`, `parse_toast_xml_extracts_title_body_and_entities`, `app_skin_and_filter_match_expected_defaults`, `install_and_clear_theme_copies_to_app_data_without_keeping_original_path`, `smoked_glass_preserves_translucency_and_contrast_over_white` (`5.19:1`), `winrt_glass_backdrop_initializes_and_renders` (`AMD Radeon(TM) Graphics`, `Blur=true`), và bước #20 `app_notification` trong `mouse_wheel_screen_coords_delta_settings_and_drag_integration`.
  - `cargo build --release --locked`: Tạo [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe) (`1,217,536 bytes`), [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe) (`1,704,448 bytes`), [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip) (`618,197 bytes`); kiểm tra `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`.

### Mục #041 — Bổ sung 4 tùy chọn Theme ảnh nâng cao & Sửa bắt thông báo Windows WAL (`Lỗi #025`, phát hành `v0.3.6`)
- **Thời gian thực hiện:** 2026-12-01T16:20:00+07:00
- **Phạm vi thay đổi:**
  - [src/state/mod.rs](src/state/mod.rs), [src/state/animator.rs](src/state/animator.rs), [src/state/hitboxes.rs](src/state/hitboxes.rs) & [src/state/tests.rs](src/state/tests.rs): Bổ sung `UiAction` (`ToggleThemeBg`, `ToggleThemeAccent`, `SeekThemeBlur`, `SeekThemeDarkOverlay`), 4 trường `AppConfig` (`theme_bg_enabled=true`, `theme_accent_enabled=true`, `theme_blur_px=14`, `theme_dark_overlay_pct=45`), chiều cao `Settings` `424 x 650 DIP` (`MAX_SURFACE_HEIGHT_DIP = 676.0`), `settings_slider_track_rect`, nâng cấp kiểm thử hitbox (24 mục).
  - [src/config.rs](src/config.rs): Lưu/đọc và chặn biên `theme_bg_enabled`, `theme_accent_enabled`, `theme_blur_px` (`<= 28`), `theme_dark_overlay_pct` (`<= 100`).
  - [src/theme_image.rs](src/theme_image.rs), [src/renderer/mod.rs](src/renderer/mod.rs), [src/renderer/settings_views.rs](src/renderer/settings_views.rs), [src/renderer/anti_view.rs](src/renderer/anti_view.rs), [src/renderer/shelf_view.rs](src/renderer/shelf_view.rs) & [src/renderer/tests.rs](src/renderer/tests.rs): Tách `blur_theme_artwork`, hỗ trợ chỉnh trực tiếp độ mờ (`0..=28px`) và lớp phủ tối (`0%..=100%`) theo thời gian thực trên lớp nền Theme, vẽ 2 công tắc + 2 thanh trượt mới trong `Settings`.
  - [src/window/mod.rs](src/window/mod.rs), [src/window/modes.rs](src/window/modes.rs), [src/window/workers.rs](src/window/workers.rs), [src/window/input.rs](src/window/input.rs) & [src/window/tests.rs](src/window/tests.rs): Gắn kéo mượt thanh trượt (`ThemeSliderDrag` + `SetCapture`/`ReleaseCapture` + VSync lúc kéo), chỉ lưu `config.ini` khi thả chuột, bổ sung kiểm thử tích hợp bước #21.
  - [src/notifications.rs](src/notifications.rs): Sửa `Lỗi #025` — theo dõi `n.Id > last_id` (`LOWER(n.Type) = 'toast'`) thay cho `n.[Order]`, cô lập bản sao `wpn_snapshot_<pid>_<seq>.db` + `-wal` không copy `-shm` sống và mở với `SQLITE_OPEN_READWRITE` để phục hồi trọn vẹn WAL chưa checkpoint, đặt lại `watcher.arm()` ngay trước khi đọc (kèm thử lại sau `120 ms` nếu `rows` trống), mở rộng `query_known_apps` cho `app:desktop` có `s:toast = 1`, và thêm unit test `wal_snapshot_tracks_monotonic_id_when_order_shrinks`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (0 cảnh báo).
  - `cargo test --locked -- --nocapture`: **59/59** (`win-dynamic-island`) + **1/1** (`win-dynamic-island-setup`) tests đạt (`0.44s` + `0.01s`).
  - `cargo build --release --locked` & đóng gói `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,224,192 bytes` (`VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,711,104 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `620,765 bytes`.
  - Quét `EMOJI_HITS=0`.

### Mục #042 — Sửa thanh trượt `Settings` phình to (`Lỗi #026`) & Bắt thêm thông báo đa kênh UIA/banner (`Lỗi #027`)
- **Thời gian thực hiện:** 2026-12-01T16:36:00+07:00
- **Phạm vi thay đổi:**
  - [src/state/hitboxes.rs](src/state/hitboxes.rs) & [src/state/tests.rs](src/state/tests.rs): Sửa `settings_slider_track_rect` trả về thanh mảnh cao `5.0 DIP` căn giữa theo chiều dọc (`cy - 2.5 .. cy + 2.5`) thay vì `30.0 DIP` (khắc phục thanh `Lớp phủ tối` / `Độ mờ nền` vẽ phình to); bổ sung kiểm tra `height() == 5.0` trong test.
  - [src/notifications.rs](src/notifications.rs) & [src/watcher.rs](src/watcher.rs): Thêm `SetWinEventHook(EVENT_OBJECT_SHOW)` + `wake_event` + đọc `IUIAutomation::ElementFromHandle` (`TextControlTypeId`) cho banner Windows 11 (`ShellExperienceHost.exe` `CoreWindow`, gồm `<toast bannerOnly="true">` và toast xóa nhanh khỏi bảng `Notification`) lẫn popup góc màn hình của các ứng dụng nhắn tin/trình duyệt (`Zalo.exe`, `Telegram.exe`, `Unigram.exe`, `Messenger.exe`, `Discord.exe`, `WhatsApp.exe`, `Viber.exe`, `Chrome.exe`, `msedge.exe`...) kèm khử trùng lặp 6 giây; mở rộng `query_known_apps` lấy thêm ứng dụng Store `app:immersive` có `s:toast = 1`; hỗ trợ kích hoạt lại cửa sổ ứng dụng theo `.exe` qua `focus_running_app_window_by_exe` và lấy icon trực tiếp từ đường dẫn `.exe`; thêm test `parse_uia_toast_lines_handles_corewindow_and_chat_popups`.
  - [src/window/input.rs](src/window/input.rs): Khi bấm `Quay lại` đóng `Settings`/`AudioDevices` mà đang có thông báo chờ trong hàng đợi, tự chuyển ngay sang `AppNotification` để hiển thị không bị trôi mất.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked -- --nocapture`: **60/60** (`win-dynamic-island`) + **1/1** (`win-dynamic-island-setup`) đạt (`0.39s` + `0.01s`).
  - `cargo build --release --locked` & đóng gói `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,259,520 bytes` (`VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,746,432 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `636,142 bytes`.
  - Quét `EMOJI_HITS=0`.

### Mục #043 — Lọc ký tự icon thừa ở popup Zalo (`Lỗi #028`), đổi nhãn `Thu gọn sau 4s` và phát hành `v0.3.7`
- **Thời gian thực hiện:** 2026-12-01T16:54:00+07:00
- **Phạm vi thay đổi:**
  - [Cargo.toml](Cargo.toml) & [Cargo.lock](Cargo.lock): Nâng phiên bản phát hành lên **`0.3.7`**.
  - [src/notifications.rs](src/notifications.rs): Bổ sung lọc phần tử UIA ở `read_uia_banner_texts` (loại bỏ text offscreen, kích thước rỗng, nằm trong `UIA_ButtonControlTypeId` nhỏ qua `ControlViewWalker`, ký tự icon PUA/ký hiệu đóng, hoặc glyph 1 ký tự ở góc trên phải / có thuộc tính `icon`/`close`/`btn`); đồng thời trong `parse_uia_toast_lines` cắt bỏ glyph 1 ký tự ASCII thừa ở cuối trên popup chat khi đã có nội dung chính (vẫn bảo toàn tin nhắn thật 1 ký tự) và bổ sung test tái hiện trong `parse_uia_toast_lines_handles_corewindow_and_chat_popups`.
  - [src/renderer/settings_views.rs](src/renderer/settings_views.rs): Đổi nhãn công tắc `ToggleNotchCollapse` trong `Settings` từ `"Gọn mép 4s"` sang `"Thu gọn sau 4s"`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **60/60** (`win-dynamic-island`, `0.45s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked` & đóng gói `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,265,664 bytes` (`VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,752,576 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `639,438 bytes`.
  - Quét `EMOJI_HITS=0`.

## Bài học rút ra (`v0.3.6`)
- **Đọc thông báo Windows 11 ở ứng dụng Win32 unpackaged:** `UserNotificationListener` từ chối hoạt động khi thiếu Package Identity (Sparse MSIX + chứng chỉ tin cậy); dùng `ReadDirectoryChangesW` kết hợp `winsqlite3.dll` trên bản sao snapshot giữ 100% Portable và `0% CPU` lúc chờ. Tuy nhiên cần kết hợp thêm `SetWinEventHook(EVENT_OBJECT_SHOW)` + `IUIAutomation` (khử trùng lặp theo nội dung) để bắt cả `<toast bannerOnly="true">`, các banner không lưu vào bảng `Notification`, và popup tự vẽ của các ứng dụng chat như Zalo/Telegram; đồng thời phải lọc bỏ `UIA_TextControlTypeId` nằm trong nút đóng/icon font của popup Electron để tránh lọt ký tự thừa (như `"b"`).
- **Tách kích thước hitbox và track thanh trượt:** Không trả chiều cao cả hàng (`30 DIP`) làm `track_rect` cho thanh trượt vì hàm vẽ sẽ tô đặc thanh ở chiều cao đó; giữ `track` mảnh `5 DIP` căn giữa theo trục Y và để `timeline_seek_hit_bounds` nới rộng vùng bắt chuột.

---

### Mục #044 — Tách Cài đặt thành cửa sổ Liquid Glass độc lập mặc định `Maximize`, 5 Tab & Preview Theme đa dạng (`v0.4.0` local)
- **Thời gian thực hiện:** 2026-12-01T17:37:00+07:00
- **Đặc tả & Kế hoạch:** [specs/detached-settings-window/spec.md](specs/detached-settings-window/spec.md), [specs/detached-settings-window/plan.md](specs/detached-settings-window/plan.md), [specs/detached-settings-window/tasks.md](specs/detached-settings-window/tasks.md).
- **Phạm vi thay đổi:**
  - [Cargo.toml](Cargo.toml) & [Cargo.lock](Cargo.lock): Nâng phiên bản lên `0.4.0` (đóng gói local chờ người dùng test trước khi đẩy Git).
  - [src/state/mod.rs](src/state/mod.rs), [src/state/animator.rs](src/state/animator.rs), [src/state/hitboxes.rs](src/state/hitboxes.rs) & [src/state/tests.rs](src/state/tests.rs): Gỡ `IslandMode::Settings` và `UiAction::CycleMonitor`; giảm `MAX_SURFACE_HEIGHT_DIP` của đảo chính xuống `320.0`; bổ sung `SettingsTab` (5 tab), `ThemePreviewMode` (`Tất cả | Thu gọn | Mở rộng | Thông báo | Anti | HUD | Thiết bị`), `DetachedSettingsState`, `SETTINGS_RESTORE_W_DIP = 720.0` / `SETTINGS_RESTORE_H_DIP = 520.0` và hitbox co giãn responsive theo kích thước cửa sổ + cuộn cột phải.
  - [src/renderer/compositor.rs](src/renderer/compositor.rs) & [src/renderer/mod.rs](src/renderer/mod.rs): Tách `DetachedSurfaceHost` dùng chung `Compositor`, `CompositionGraphicsDevice`, `ID3D11Device`, `ID2D1Device`, `ID2D1DeviceContext` (tạo lười khi mở, giải phóng sạch khi đóng qua `attach_settings_host` / `detach_settings_host` / `resize_settings_host`); gỡ `monitor_label` / `available_update_tag` / `anti_hooks_installed` thừa khỏi `RenderFrameInput` và thêm `SettingsRenderInput`.
  - [src/renderer/theme_preview.rs](src/renderer/theme_preview.rs) *(tạo mới)* & [src/renderer/settings_views.rs](src/renderer/settings_views.rs): Vẽ cửa sổ Liquid Glass 2 cột co giãn với 5 tab (`Hiển thị` gồm chọn màn hình trực tiếp, `HUD & Âm thanh` gồm chọn thiết bị phát, `Thông báo` kèm icon & công tắc bật/tắt từng app, `Theme ảnh` có vùng Preview cố định `Tất cả` 6 dạng hoặc phóng `1:1` từng dạng trên nền sáng/tối + 2 công tắc + 2 thanh trượt, `Anti & Hệ thống`) và chân cột trái `Thoát ứng dụng` + thanh tiêu đề (`Ẩn tạm đảo`, `Maximize/Restore`, `Đóng X`).
  - [src/window/settings_win.rs](src/window/settings_win.rs) *(tạo mới)*, [src/window/mod.rs](src/window/mod.rs), [modes.rs](src/window/modes.rs), [input.rs](src/window/input.rs), [workers.rs](src/window/workers.rs), [tests.rs](src/window/tests.rs) & [src/tray.rs](src/tray.rs): Mở mặc định `SW_SHOWMAXIMIZED` theo `rcWork` (`WM_GETMINMAXINFO` không đè Taskbar, đảo `WS_EX_TOPMOST` vẫn nổi trên cùng), hỗ trợ thu nhỏ `720x520` kéo qua `HTCAPTION`, `Esc` / `X` / chuột phải đảo để bật-tắt nhanh, cuộn chuột, `SetCapture` kéo slider mượt và hộp thoại `IFileOpenDialog` gắn `settings_hwnd`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **60/60** (`win-dynamic-island`, `0.53s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt (`contrast=6.90:1` trên `#FFFFFF`, GPU `AMD Radeon(TM) Graphics`, Win32 `HWND` tích hợp bước #21 kiểm chứng mở Maximize -> Preview -> kéo 2 slider -> chuột phải đóng giải phóng sạch `settings_host`).
  - `cargo build --release --locked` & đóng gói local `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,304,576 bytes` (`VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,791,488 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `659,204 bytes`.
  - Quét `EMOJI_HITS=0`.

## Bài học rút ra (`v0.4.0`)
- **Chia sẻ `Compositor` cho cửa sổ phụ trên cùng UI thread:** Không bao giờ gọi `CreateDispatcherQueueController` lần 2 trên cùng thread; tái sử dụng chung `Compositor` + `CompositionGraphicsDevice` + `ID2D1DeviceContext` của `IslandRenderer` chỉ cấp thêm `DesktopWindowTarget` + `CompositionDrawingSurface` khi cửa sổ mở giúp giữ `0 KB` tài nguyên thừa khi đóng.
- **Cửa sổ `WS_POPUP | WS_MAXIMIZEBOX | WS_THICKFRAME` không viền (`borderless`) khi Maximize:** Bắt buộc xử lý `WM_GETMINMAXINFO` theo `MONITORINFO::rcWork` và `WM_NCCALCSIZE` trả `0` để cửa sổ phóng to vừa khít vùng làm việc mà không đè lên Taskbar Windows 11.

---

### Mục #045 — Bổ sung cắt/căn ảnh Theme, đồng bộ nền & màu nhấn cho cửa sổ Cài đặt, mở vừa đủ & thêm tab Cập nhật (`v0.4.0` local)
- **Thời gian thực hiện:** 2026-12-01T17:53:00+07:00
- **Phạm vi thay đổi:**
  - [src/state/mod.rs](src/state/mod.rs), [src/config.rs](src/config.rs), [src/state/hitboxes.rs](src/state/hitboxes.rs) & [src/state/tests.rs](src/state/tests.rs):
    - Lưu và đọc 3 khóa cắt ảnh trong `config.ini`: `theme_focus_x` (`0..=100`, mặc định `50`), `theme_focus_y` (`0..=100`, mặc định `50`), `theme_zoom_pct` (`100..=250`, mặc định `100`).
    - Chuyển kích thước mặc định cửa sổ Cài đặt từ phóng to (`maximized: true`, `720 x 520`) sang mở vừa đủ (`maximized: false`, `SETTINGS_RESTORE_W_DIP = 1040.0`, `SETTINGS_RESTORE_H_DIP = 680.0`) đủ hiển thị lưới Preview 3 cột x 2 hàng, toàn bộ khối cắt ảnh không cần cuộn ở `1080p`, không bị trải trống ở các tab ngắn.
    - Thêm tab thứ 6 `SettingsTab::Update` (`"Cập nhật"`) và các hành động `InstallAvailableUpdate`, `OpenReleasesPage`, `DragThemeCropBox`, `SeekThemeFocusX`, `SeekThemeFocusY`, `SeekThemeZoom`, `ResetThemeCrop`; bổ sung `ThemePreviewMode::crop_target_size()`.
  - [src/theme_image.rs](src/theme_image.rs), [src/renderer/theme.rs](src/renderer/theme.rs), [src/renderer/mod.rs](src/renderer/mod.rs), [src/renderer/theme_preview.rs](src/renderer/theme_preview.rs), [src/renderer/settings_views.rs](src/renderer/settings_views.rs), [src/renderer/anti_view.rs](src/renderer/anti_view.rs), [src/renderer/shelf_view.rs](src/renderer/shelf_view.rs) & [src/renderer/tests.rs](src/renderer/tests.rs):
    - Dùng chung một ảnh gốc `preview` giữ nguyên tỉ lệ gốc (`<= 240px`) thay vì giải mã lần 2 ở `112px`.
    - Bổ sung `compute_cover_crop_rect_with_focus`, `compute_fit_rect`, `map_crop_rect_to_fit`, `focus_from_crop_box_pointer` và `apply_sys_theme_accent`.
    - Vẽ đồng bộ ảnh nền Theme + lớp phủ tối tối thiểu `36%` + màu nhấn `sys_accent` lên vỏ cửa sổ Cài đặt (`draw_detached_settings`); vẽ khối `Cắt & Căn vùng ảnh` bên dưới phần chỉnh độ mờ/phủ tối; tách `CheckUpdate` khỏi tab `Anti & Hệ thống` sang tab `Cập nhật` (`draw_tab_update`).
  - [src/window/settings_win.rs](src/window/settings_win.rs), [src/window/mod.rs](src/window/mod.rs), [src/window/input.rs](src/window/input.rs), [src/window/workers.rs](src/window/workers.rs) & [src/window/tests.rs](src/window/tests.rs):
    - Mở cửa sổ Cài đặt bằng `SW_SHOWNORMAL`, co theo vùng làm việc (`rcWork`) tránh đè đảo phía trên; hỗ trợ kéo trực tiếp trên khung cắt ảnh, lăn chuột phóng to `1.00x..2.50x`, kéo 3 thanh trượt Căn ngang/Căn dọc/Phóng to và nút `Đặt lại vùng cắt`; nối `update_status_text`, nút tải cập nhật trực tiếp và mở GitHub Releases trong tab `Cập nhật`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **61/61** (`win-dynamic-island`, `0.64s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked` & đóng gói local `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,320,960 bytes` (`VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,807,872 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `666,776 bytes`.
  - Quét mã Unicode trong `src/`: `0` emoji thuộc dải `U+1F300..U+1FAFF` (chỉ có 2 ký tự lọc nút đóng `U+2715`/`U+2716` trong danh sách lọc popup của `notifications.rs`).

## Bài học rút ra (`v0.4.0` bổ sung)
- **Kích thước mở mặc định cửa sổ Cài đặt (`1040 x 680` DIP):** Trên màn hình Desktop `1920x1080`, mở phóng to toàn màn hình làm các tab ít mục như `Hiển thị` hoặc `Cập nhật` bị khoảng trống quá lớn; chọn cỡ vừa đủ `1040 x 680` DIP (giới hạn trong `rcWork` trừ lề đảo) vừa khớp lưới Preview 3x2 + khung cắt ảnh mà không dãn loãng giao diện, vẫn giữ nút phóng to thủ công khi người dùng cần.
- **Độ đọc chữ khi phủ ảnh nền Theme lên toàn cửa sổ Cài đặt:** Khi phủ `custom_theme_brush` lên nền cửa sổ rộng thay vì lớp kính mờ đục, cần giữ sàn lớp phủ tối tối thiểu `0.36` và đồng bộ làm mới `hitbox_scratch` trước khi đọc tọa độ `DragThemeCropBox` trong `WM_LBUTTONDOWN` để tránh trượt vùng kéo ngay lần bấm đầu tiên sau khi đổi tab.

---

### Mục #046 — Tăng độ nét Theme ảnh trên Preview, Island & Cài đặt nhưng vẫn giữ chữ rõ (`v0.4.0` local)
- **Thời gian thực hiện:** 2026-12-01T17:59:00+07:00
- **Phạm vi thay đổi:**
  - [src/theme_image.rs](src/theme_image.rs): Nâng `THEME_BG_MAX_DIM_PX` từ `240` lên `1024`; thay `box_blur_bgra` `O(w * h * r)` bằng thuật toán tổng trượt `O(w * h)` giữ thanh trượt `Độ mờ nền` mượt ở `1024px`; bổ sung test `high_res_scale_and_sliding_blur_preserve_sharpness_at_zero`.
  - [src/state/mod.rs](src/state/mod.rs) & [src/renderer/mod.rs](src/renderer/mod.rs): Đặt mặc định `theme_blur_px = 0`; trong `draw_pill_shell` vẽ nền `bg` dưới `theme_brush` (`opacity * 0.96`) để không lọt sương Acrylic, hạ `ambient_glow_brush` xuống `0.24` và `glass_sheen` xuống `0.36` khi dùng Theme ảnh, giữ lớp phủ tối theo cấu hình kèm `glass_fill * 0.28` để chữ không chìm trên nền ảnh chi tiết.
  - [src/renderer/theme.rs](src/renderer/theme.rs) & [src/renderer/settings_views.rs](src/renderer/settings_views.rs): Tăng độ đậm `text_shadow` lên `0.78`, vẽ nền Theme cửa sổ Cài đặt ở `0.96` opacity (`dark_alpha` sàn `0.32`, `glass_sheen` `0.24`).
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **62/62** (`win-dynamic-island`, `0.58s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked` & đóng gói local `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,323,520 bytes` (`VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,810,432 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `667,649 bytes`.

---

### Mục #047 — Thu nhỏ ảnh Theme `< 100%`, phủ kín mép & góc bo tròn, đổi nút `"Ẩn tạm thời"` (`v0.4.0` local)
- **Thời gian thực hiện:** 2026-12-01T18:08:00+07:00
- **Phạm vi thay đổi:**
  - [src/renderer/mod.rs](src/renderer/mod.rs) & [src/renderer/settings_views.rs](src/renderer/settings_views.rs): Tách `fill_rounded` / `fill_shell` phủ sát toàn bộ biên ngoài (`0..width x 0..height`) khỏi hình học kẻ viền (`rounded` / `shell`), bỏ `glass_edge_shadow` dày `2.0 DIP` khi dùng ảnh Theme để lấp kín mọi góc bo tròn trên Island, ô Preview và cửa sổ Cài đặt; bổ sung `fill_rounded_custom_theme` giữ viền bo tròn khi zoom `< 100%`.
  - [src/renderer/theme.rs](src/renderer/theme.rs), [src/config.rs](src/config.rs), [src/window/input.rs](src/window/input.rs) & [src/window/settings_win.rs](src/window/settings_win.rs): Mở rộng `theme_zoom_pct` xuống `25%..=250%` (thanh trượt `"Thu phóng"`, cuộn chuột và kéo khung `DragThemeCropBox` theo `compute_crop_box_layout` với cả phóng to lẫn thu nhỏ).
  - [src/renderer/settings_views.rs](src/renderer/settings_views.rs) & [src/state/hitboxes.rs](src/state/hitboxes.rs): Đổi nhãn nút trên thanh tiêu đề từ `"Ẩn tạm đảo"` sang `"Ẩn tạm thời"` và nới chiều rộng nút lên `96 DIP`.
  - [src/renderer/tests.rs](src/renderer/tests.rs) & [src/config.rs](src/config.rs): Cập nhật test `theme_crop_focus_and_zoom_math_respects_bounds` (kiểm tra zoom `50%` < `100%`) và `config_roundtrip_and_invalid_input_resilience` (`theme_zoom_pct: 55`).
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **62/62** (`win-dynamic-island`, `0.46s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked` & đóng gói local `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,324,544 bytes` (`HASH_MATCH=True`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,811,456 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `668,189 bytes`.

---

### Mục #048 — Nới vùng kéo thanh trượt, hiển thị icon app thật & tinh giản tab Cập nhật (`v0.4.0` local)
- **Thời gian thực hiện:** 2026-12-01T18:22:00+07:00
- **Phạm vi thay đổi:**
  - [src/state/hitboxes.rs](src/state/hitboxes.rs), [src/state/mod.rs](src/state/mod.rs), [src/window/settings_win.rs](src/window/settings_win.rs), [src/renderer/settings_views.rs](src/renderer/settings_views.rs) & [src/window/tests.rs](src/window/tests.rs): Bổ sung `settings_slider_hit_bounds` phủ toàn chiều cao thẻ (`32–34 DIP`, nới `±18 DIP` hai đầu rãnh), tăng kích thước núm kéo (`5.8`/`7.2 DIP`), hỗ trợ lăn chuột chỉnh tinh trên thanh trượt đang trỏ chuột; bổ sung ca kiểm thử bấm lệch lên trên rãnh `5 DIP`.
  - [src/theme_image.rs](src/theme_image.rs), [src/renderer/mod.rs](src/renderer/mod.rs) & [src/renderer/settings_views.rs](src/renderer/settings_views.rs): Bổ sung `load_embedded_app_icon()` nạp `IDI_APP_ICON` (`48x48`) qua WIC `CreateBitmapFromHICON` lên `app_icon_brush` và vẽ vào góc trên trái thanh tiêu đề Cài đặt (`22 x 22` DIP).
  - [src/state/mod.rs](src/state/mod.rs), [src/state/hitboxes.rs](src/state/hitboxes.rs), [src/renderer/settings_views.rs](src/renderer/settings_views.rs), [src/window/workers.rs](src/window/workers.rs), [src/renderer/tests.rs](src/renderer/tests.rs) & [src/state/tests.rs](src/state/tests.rs): Thêm `DetachedSettingsState::has_available_update`; ẩn nút `Cập nhật ngay` khi chưa có bản mới, bỏ số phiên bản và nhãn `"Đã mới nhất"` lặp lại trong tab `Cập nhật`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **62/62** (`win-dynamic-island`, `0.49s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked` & đóng gói local `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,328,128 bytes` (`HASH_MATCH=True`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,815,040 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `669,267 bytes`.

---

### Mục #049 — Nạp icon & tên thật danh sách app tab Thông báo + Xem trước 10 trạng thái Anti (`v0.4.0` local)
- **Thời gian thực hiện:** 2026-12-01T18:30:00+07:00
- **Phạm vi thay đổi:**
  - [src/notifications.rs](src/notifications.rs), [src/renderer/mod.rs](src/renderer/mod.rs), [src/window/workers.rs](src/window/workers.rs) & [src/renderer/settings_views.rs](src/renderer/settings_views.rs):
    - Thêm `icon: Option<DecodedArtwork>` vào `KnownNotifyApp`; mở rộng `query_known_apps` lấy thêm `IconUri` (chuẩn hóa `file:///...`), nạp icon trên luồng nền qua `extract_app_icon`, tra tên thật qua `IShellItem::GetDisplayName(SIGDN_NORMALDISPLAY)` cho các app UWP có tên `"App"` / ID nội bộ, tăng giới hạn cache icon lên `36`, và vẽ monogram fallback cho app hệ thống không có icon.
  - [src/anti.rs](src/anti.rs), [src/state/mod.rs](src/state/mod.rs), [src/state/hitboxes.rs](src/state/hitboxes.rs), [src/renderer/settings_views.rs](src/renderer/settings_views.rs), [src/window/settings_win.rs](src/window/settings_win.rs), [src/window/input.rs](src/window/input.rs) & [src/state/tests.rs](src/state/tests.rs):
    - Bổ sung khối `"Xem trước các trạng thái Anti"` trong tab `Anti & Hệ thống`: chọn 3 nguồn (`agy CLI`, `Anti IDE`, `Anti App`) và toàn bộ 10 trạng thái (`ReadingProject`..`Done`), hiển thị song song dạng `Thu gọn (Compact)` và `Mở rộng (Expanded)` kèm màu viền nhấn (`WaitingApproval` / `Error`) và Theme nền hiện hành.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **62/62** (`win-dynamic-island`, `0.67s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked` & đóng gói local `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,347,584 bytes` (`HASH_MATCH=True`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,834,496 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `678,910 bytes`.

---

### Mục #050 — Thêm nút `"Quét app trên máy"` lấy toàn bộ app Desktop & Store trong tab Thông báo (`v0.4.0` local)
- **Thời gian thực hiện:** 2026-12-01T18:37:00+07:00
- **Phạm vi thay đổi:**
  - [src/state/mod.rs](src/state/mod.rs), [src/state/hitboxes.rs](src/state/hitboxes.rs) & [src/state/tests.rs](src/state/tests.rs): Thêm `UiAction::ScanInstalledApps`, chia hàng đầu tab `Thông báo` thành 2 cột (`ToggleNotifications` + `ScanInstalledApps`).
  - [src/notifications.rs](src/notifications.rs): Thêm cờ `scan_requested` + `NotificationWorker::request_app_scan()` đánh thức luồng nền `wpn-notification-worker`; triển khai `scan_all_installed_apps` gộp `query_known_apps` (`LIMIT 120`) và duyệt toàn bộ `shell:AppsFolder` (`BHID_EnumItems` / `IEnumShellItems`, tối đa `160` ứng dụng, lọc gói nội bộ hệ thống & `ms-resource:`, khử trùng lặp theo AUMID/tên hiển thị, nạp icon `32px` và sắp xếp A–Z).
  - [src/renderer/mod.rs](src/renderer/mod.rs), [src/renderer/settings_views.rs](src/renderer/settings_views.rs), [src/window/mod.rs](src/window/mod.rs), [src/window/input.rs](src/window/input.rs), [src/window/workers.rs](src/window/workers.rs), [src/window/settings_win.rs](src/window/settings_win.rs), [src/renderer/tests.rs](src/renderer/tests.rs) & [src/window/tests.rs](src/window/tests.rs): Nối trạng thái `scanning_apps`, hiển thị `"Đang quét..."` hoặc `"{N} app"`, nâng giới hạn `notif_icons` và `known_notify_apps` lên `160`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **62/62** (`win-dynamic-island`, `0.43s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked` & đóng gói local `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,360,384 bytes` (`HASH_MATCH=True`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,847,296 bytes`.
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `685,365 bytes`.

---

### Mục #051 — Đợt tối ưu hiệu năng app (Theme GPU bitmap, LRU `text_cache`, cache geometry & trì hoãn icon)
- **Thời gian thực hiện:** 2026-12-01T18:52:00+07:00
- **Phạm vi thay đổi:**
  - [src/theme_image.rs](src/theme_image.rs): Thêm `THEME_PREVIEW_MAX_DIM_PX = 320` giảm kích thước bản `preview`; sửa `ComTestGuard` (`Lỗi #034`) trong unit test `install_and_clear_theme_copies_to_app_data_without_keeping_original_path`.
  - [src/renderer/mod.rs](src/renderer/mod.rs): Chia sẻ chung GPU bitmap + brush giữa `custom_theme_*` và `custom_theme_preview_*` khi `theme_blur_px == 0` (chỉ tách bản `preview <= 320px` khi `blur > 0`); nâng `text_cache` từ `32` FIFO lên `128` LRU; thêm `geom_cache` (`8` mục LRU) cho `ID2D1RoundedRectangleGeometry` tại `fill_rounded_custom_theme` và `draw_clipped_contents`.
  - [src/notifications.rs](src/notifications.rs), [src/window/workers.rs](src/window/workers.rs) & [src/window/settings_win.rs](src/window/settings_win.rs): Trì hoãn giải mã WIC icon và tra `shell:AppsFolder` hàng loạt lúc khởi động (`query_known_apps(..., false)`), nạp lười trên luồng nền qua `request_known_apps_icons()` khi mở Cài đặt; tái sử dụng `hitbox_scratch` trong `handle_settings_lbutton_down` (bỏ 5 lần tính lặp); bỏ vẽ lại đảo chính khi kéo thanh trượt/khung cắt lúc `theme_bg_enabled == false`.
- **Kiểm chứng thực tế:** `cargo clippy --locked --all-targets -- -D warnings` sạch (`0` cảnh báo), `cargo test --locked` đạt **62/62** (`win-dynamic-island`) + **1/1** (`win-dynamic-island-setup`).

---

### Mục #052 — Đếm đệ quy thư mục nền và thêm Tab riêng `"Khay tệp"` 8 tùy chọn (`file-shelf-settings`)
- **Thời gian thực hiện:** 2026-12-01T19:02:00+07:00
- **Đặc tả & Kế hoạch:** [specs/file-shelf-settings/spec.md](specs/file-shelf-settings/spec.md), [specs/file-shelf-settings/plan.md](specs/file-shelf-settings/plan.md).
- **Phạm vi thay đổi:**
  - [src/state/mod.rs](src/state/mod.rs), [src/state/hitboxes.rs](src/state/hitboxes.rs), [src/state/tests.rs](src/state/tests.rs) & [src/config.rs](src/config.rs): Thêm `ShelfPosition` (`Right`/`Left`), `SettingsTab::Shelf` (`"Khay tệp"`), 8 `UiAction` và 8 trường `AppConfig` lưu/đọc trong `config.ini` (`shelf_enabled`, `shelf_auto_hide_empty`, `shelf_position`, `shelf_theme_bg_enabled`, `shelf_auto_close_after_drag`, `shelf_auto_clear_after_drag`, `shelf_clear_on_exit`, `shelf_double_click_open`); cập nhật `shelf_pill_rect_with_position` (nới `Khay tệp` mở rộng lên `336 x 36 DIP/hàng`, `MAX_SURFACE_WIDTH_DIP = 1160.0`, `MAX_SURFACE_HEIGHT_DIP = 340.0`), `secondary_anti_pill_rect` (dời viên Anti phụ sang phía đối diện khi Khay ở bên trái) và `fill_settings_shelf_tab`.
  - [src/shelf.rs](src/shelf.rs): Đặt `"Đang đếm..."` khi thả thư mục; triển khai `ShelfCountWorker` (`WM_APP_SHELF_COUNT = WM_APP + 12`, ngủ `INFINITE` khi rảnh, có cờ hủy `AtomicBool`) + `count_directory_stats` (DFS lặp, bỏ qua symlink và reparse point `0x0400`, ngưỡng `10.000` tệp / `20.000` thư mục, hiển thị `"{N} tệp · {dung lượng}"` hoặc `"10.000+ tệp · {dung lượng}+"`); thêm `remove_paths`, `clear_all_from_shelf`, `open_shelf_item_path` (`ShellExecuteW`) và kiểm tra `effect != DROPEFFECT_NONE` trong `start_shelf_drag_out`.
  - [src/renderer/mod.rs](src/renderer/mod.rs), [src/renderer/shelf_view.rs](src/renderer/shelf_view.rs) & [src/renderer/settings_views.rs](src/renderer/settings_views.rs): Đồng bộ vị trí Trái/Phải cho Khay & Anti phụ, hỗ trợ nền Theme + lớp phủ tối cho vỏ Khay tệp, tự đo bề rộng `size_label` qua `measure_text_width` (tránh cắt `"..."`) kèm tên tệp `Button` (`12.2pt`) trên hàng `36 DIP`, và vẽ tab `Khay tệp` (`draw_tab_shelf`).
  - [src/window/mod.rs](src/window/mod.rs), [src/window/modes.rs](src/window/modes.rs), [src/window/input.rs](src/window/input.rs), [src/window/workers.rs](src/window/workers.rs) & [src/window/tests.rs](src/window/tests.rs): Bật `CS_DBLCLKS` + `WM_LBUTTONDBLCLK` mở nhanh tệp/thư mục ngoài `&mut WindowController`, nối `ShelfCountWorker`, áp dụng `should_show_shelf()` (ẩn khi tắt hoặc trống), cầu nối drag bên Trái/Phải, tự đóng/dọn sau drag-out thành công, dọn khi thoát nếu bật, và bổ sung test tích hợp bước #23.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **63/63** (`win-dynamic-island`, `0.48s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked` & đóng gói local `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,406,976 bytes` (`SHA256=ee147706a94e6898ca1f8cbb67aae6bd7df6f9c979e160943a2f0a18b12025a7`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,893,888 bytes` (`SHA256=c4349b81a3e5b3abb258903a4f3b49571f7b1bb9ccfebabd68fbd87d989405e3`).
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `702,034 bytes`.
  - Quét `EMOJI_HITS=0`.

## Bài học rút ra (`file-shelf-settings` & tối ưu hiệu năng)
- **Thứ tự giải phóng COM trong kiểm thử và đa luồng:** Biến giữ giao diện COM (`IWICImagingFactory`, v.v.) phải rơi khỏi phạm vi trước khi `CoUninitialize()` chạy; luôn dùng RAII guard (`Drop`) khai báo ở đầu hàm cho `CoInitializeEx`.
- **Tránh trùng mã `WM_APP + N`:** Tập trung kiểm tra không trùng giữa các module mỗi khi thêm thông điệp nội bộ (`WM_APP + 12` cho `WM_APP_SHELF_COUNT`).
- **Đếm cây thư mục an toàn trên Windows:** Luôn dùng DFS stack lặp kết hợp `fs::symlink_metadata` lọc `FILE_ATTRIBUTE_REPARSE_POINT` (`0x0400`) và ngưỡng giới hạn tệp/thư mục cùng cờ hủy `AtomicBool` để không bao giờ treo luồng hoặc thoát chậm.

---

### Mục #053 — Rà soát bug toàn dự án, sửa lỗi Use-After-Free khi thoát (`Lỗi #035`), cập nhật tài liệu & phát hành `v0.4.0`
- **Thời gian thực hiện:** 2026-12-01T19:14:30+07:00
- **Phạm vi thay đổi:**
  - [src/window/mod.rs](src/window/mod.rs), [src/window/settings_win.rs](src/window/settings_win.rs) & [src/window/tests.rs](src/window/tests.rs): Sửa `Lỗi #035` — thêm cờ `resources_released: bool` bảo vệ `release_resources()`, đổi `shutdown_and_destroy` sang hoãn `DestroyWindow(self.hwnd)` qua `PostMessageW(self.hwnd, WM_CLOSE, ...)` ngoài borrow `&mut WindowController`, xử lý `WM_CLOSE` trong `window_proc`, thoát sớm nhánh `UiAction::ExitApp` ở `execute_settings_action` và bổ sung test tích hợp bước #24.
  - [README.md](README.md), [SO_TAY_KIEM_TRA_BUG.md](SO_TAY_KIEM_TRA_BUG.md), [TASK_MEMORY.md](TASK_MEMORY.md) & [NHAT_KY_HOAT_DONG.md](NHAT_KY_HOAT_DONG.md): Cập nhật đầy đủ tài liệu tính năng `v0.4.0` (Cài đặt Liquid Glass 7 tab, Theme ảnh `1024px` + cắt/zoom, Thông báo đa kênh + quét `160` app, xem trước 10 trạng thái Anti, Khay tệp `336 DIP` đếm đệ quy thư mục + 8 tùy chọn và đợt tối ưu hiệu năng).
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **63/63** (`win-dynamic-island`, `0.46s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked` & đóng gói `dist/`:
    - [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe): `1,406,976 bytes` (`SHA256=ec17396983239bbc7aedcde69fa39d27accb1df3e42a0617d80fbbd2860fd6db`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`).
    - [dist/WinDynamicIsland-Setup.exe](dist/WinDynamicIsland-Setup.exe): `1,893,888 bytes` (`SHA256=b42277659bc1dda5aa351fd487949b87beb6bfd15f26829b41ccdf4344927817`).
    - [dist/WinDynamicIsland-win64.zip](dist/WinDynamicIsland-win64.zip): `702,045 bytes`.
  - Quét `EMOJI_HITS=0` trên toàn bộ `src/`, `specs/` và tài liệu `.md`.

---

### Mục #054 — Sửa lỗi kẹt trạng thái `agy CLI` khi đường dẫn Hook Anti lệch/mất (`Lỗi #036`) & phát hành hotfix `v0.4.1`
- **Thời gian thực hiện:** 2026-12-07T07:24:00+07:00
- **Phạm vi thay đổi:**
  - [Cargo.toml](Cargo.toml), [Cargo.lock](Cargo.lock) & [TASK_MEMORY.md](TASK_MEMORY.md): Nâng phiên bản lên `0.4.1`.
  - [src/json_mini.rs](src/json_mini.rs): Bổ sung `extract_all_string_fields` thu thập toàn bộ giá trị chuỗi theo khóa ở mọi độ sâu JSON.
  - [src/anti.rs](src/anti.rs): Tách `stale_limit_ms()` trên `AntiProgressSnapshot`, xác thực tồn tại `.exe` trong `are_anti_hooks_installed_in_json` / `are_anti_hooks_installed`, bổ sung `anti_hooks_need_exe_sync_in_json` + `sync_anti_hooks_path_if_needed()` và unit test kiểm chứng đường dẫn hook thiếu/lệch.
  - [src/window/mod.rs](src/window/mod.rs), [src/window/workers.rs](src/window/workers.rs) & [src/window/tests.rs](src/window/tests.rs): Đồng bộ `hooks.json` theo `current_exe()` khi khởi động (`!cfg!(test)`), mở rộng `next_anti_expire_delay_ms()` / `reschedule_next_anti_expire()` đặt `TIMER_ANTI_EXPIRE_ID` cho cả slot `is_running()` theo `stale_limit_ms()` và bổ sung kiểm thử dọn slot đang chạy quá hạn.
  - [SO_TAY_KIEM_TRA_BUG.md](SO_TAY_KIEM_TRA_BUG.md): Ghi nhận `Lỗi #036`.
- **Kiểm chứng thực tế:**
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **63/63** (`win-dynamic-island`, `0.55s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt.
  - `cargo build --release --locked`: `win-dynamic-island.exe` (`1,411,072 bytes`), `win-dynamic-island-setup.exe` (`1,897,984 bytes`).
  - Cài đặt thực tế trên máy qua `win-dynamic-island-setup.exe --quiet`: `SETUP_EXIT=0`, `HASH_MATCH=True`, tiến trình `PID 7124` chạy ổn định; dọn sạch `target/` sau khi hoàn tất.

---

### Mục #055 — Lưu danh sách ý tưởng mở rộng chờ duyệt (`specs/dynamic-island/ideas.md`)
- **Thời gian thực hiện:** 2026-12-07T07:33:00+07:00
- **Phạm vi thay đổi:**
  - [specs/dynamic-island/ideas.md](specs/dynamic-island/ideas.md): Tạo tài liệu backlog tổng hợp 13 ý tưởng cho các phiên bản `v0.4.2+` (Pomodoro, Quick Actions, Theo dõi phần cứng an toàn iGPU, Clipboard -> Khay tệp, Theo dõi Downloads, Per-App Volume Mixer, Thumbnail/nén ảnh trong Khay, Keep Awake, Privacy Mic/Cam + Share Screen, Win11 Native OCR, Hotkey + Brightness HUD + Virtual Desktop, Tùy biến Slim + Scratchpad, Đếm giờ & âm báo Anti) kèm ghi chú ràng buộc kỹ thuật Win32/Hybrid GPU.
  - [TASK_MEMORY.md](TASK_MEMORY.md) & [NHAT_KY_HOAT_DONG.md](NHAT_KY_HOAT_DONG.md): Bổ sung tham chiếu tới `specs/dynamic-island/ideas.md`.
- **Kiểm chứng thực tế:** Chỉ cập nhật tài liệu, không thay đổi mã nguồn Rust (`src/`) hay cấu hình dựng.

---

### Mục #056 — Rà soát toàn bộ UI/UX theo Apple HIG (`apple-design`) & lập kế hoạch `apple-hig-polish` (`v0.4.2`)
- **Thời gian thực hiện:** 2026-12-11T00:41:00+07:00
- **Phạm vi công việc:** Rà soát toàn bộ giao diện hiện tại (`src/renderer/`, `src/state/`, `src/window/settings_win.rs`) theo 5 lăng kính của skill `apple-design` (Accessibility, Platform conventions, Visual design & Craft, Interaction, Content & writing) và lập đặc tả + kế hoạch nâng cấp cho phiên bản `v0.4.2` (chưa viết mã nguồn, tạm dừng theo yêu cầu người dùng để làm vào ngày mai).
- **Các tệp đã tạo/cập nhật:**
  - [specs/apple-hig-polish/spec.md](specs/apple-hig-polish/spec.md): Đặc tả Phase 1 & 2 gồm 4 nhóm yêu cầu (Trợ năng hệ thống Windows `EnableTransparency`/`SPI_GETCLIENTAREAANIMATION`/`SPI_GETHIGHCONTRAST`, Điều hướng bàn phím đầy đủ + vòng focus trong Cửa sổ Cài đặt, Tách lớp Liquid Glass `Regular sigma=22.0` vs `Clear sigma=7.5` + Content Layer + nâng tương phản Theme sáng + tiêu đề theo Tab + nhớ `last_settings_tab` + xác nhận thoát 2 bước, và Công thái học Hitbox Khay tệp/Thông báo + bo góc đồng tâm).
  - [specs/apple-hig-polish/plan.md](specs/apple-hig-polish/plan.md): Kế hoạch kỹ thuật Phase 4 liệt kê 11 nhóm tệp sẽ sửa (0 crate mới, 0 feature `Cargo.toml` mới), thứ tự triển khai cuốn chiếu 5 bước và biện pháp phòng ngừa rủi ro.
  - [NHAT_KY_HOAT_DONG.md](NHAT_KY_HOAT_DONG.md) & [TASK_MEMORY.md](TASK_MEMORY.md): Ghi chú bàn giao để tiếp tục triển khai vào phiên tiếp theo.
- **Kiểm chứng thực tế:** Chỉ rà soát mã nguồn và lập tài liệu spec/plan, chưa chỉnh sửa bất kỳ tệp nào trong `src/` hay `Cargo.toml`.

---

### Mục #057 — Bổ sung tệp `LICENSE` (MIT) và `Code Signing Policy` trong `README.md` cho hồ sơ SignPath Foundation
- **Thời gian thực hiện:** 2026-12-28T00:48:30+07:00
- **Phạm vi công việc:** Hoàn thiện 2 điều kiện hồ sơ bắt buộc để đăng ký chứng chỉ ký số mã nguồn mở miễn phí của SignPath Foundation cho kho lưu trữ `kha0305/dynamic-island-win`.
- **Các tệp đã tạo/cập nhật:**
  - [LICENSE](LICENSE): Tạo giấy phép mã nguồn mở chuẩn OSI **MIT License** (`Copyright (c) 2026 kha0305`).
  - [README.md](README.md): Bổ sung mục **Giấy phép (License)** và **Chính sách ký mã nguồn (Code Signing Policy)** theo đúng mẫu SignPath Foundation (phạm vi `win-dynamic-island.exe` và `WinDynamicIsland-Setup.exe`, phân vai `@kha0305`, chính sách quyền riêng tư cục bộ, lệnh PowerShell kiểm tra chữ ký).
- **Kiểm chứng thực tế:** Chỉ bổ sung tài liệu pháp lý/chính sách, không sửa mã nguồn Rust (`src/`) hay `Cargo.toml`; đã kiểm tra UTF-8 và 0 emoji.

---

### Mục #058 — Sửa lỗi `0xc0000374` `DirWatch` (`Lỗi #037`), chuẩn hóa 100% chú thích mã nguồn sang tiếng Anh & thiết kế lại README song ngữ (`README.md` / `README.vi.md`)
- **Thời gian thực hiện:** 2026-12-28T01:38:00+07:00
- **Phạm vi công việc:** Vá lỗi `STATUS_HEAP_CORRUPTION` (`0xc0000374`) phát hiện từ Windows Event Viewer ngày `08/12/2026`, chuyển toàn bộ `141` dòng chú thích tiếng Việt trong `32` tệp Rust sang tiếng Anh, dọn cảnh báo `homepage` trùng `repository` trong `Cargo.toml`, và thiết kế lại cặp `README.md` (English) <-> `README.vi.md` (Tiếng Việt) gọn gàng có nút chuyển ngôn ngữ ở đầu trang.
- **Các tệp đã tạo/cập nhật:**
  - [src/anti.rs](src/anti.rs) & [src/notifications.rs](src/notifications.rs): Đưa `buf` và `OVERLAPPED` của `DirWatch` vào `Box<DirWatchIo>` cố định địa chỉ trên heap, thêm `impl Drop for DirWatch` gọi `CancelIoEx(self.dir_handle, None)` + `GetOverlappedResult(..., true)`, reset `OVERLAPPED` trong `arm()`, kẹp kiểm tra biên `FileNameLength` bằng `offset_of!`, và bổ sung unit test `dir_watch_drop_cancels_pending_io_and_clamps_filename_bounds`.
  - Toàn bộ `32` tệp trong `src/`: Chuyển `141/141` chú thích tiếng Việt sang tiếng Anh (`RemainingViComments = 0`).
  - [Cargo.toml](Cargo.toml): Xóa trường `homepage` trùng `repository` để hết cảnh báo manifest.
  - [README.md](README.md) & [README.vi.md](README.vi.md): Thiết kế lại gọn gàng, dạng bảng dễ đọc, có liên kết chuyển đổi qua lại giữa tiếng Anh và tiếng Việt ở đầu trang.
  - [SO_TAY_KIEM_TRA_BUG.md](SO_TAY_KIEM_TRA_BUG.md): Ghi nhận `Lỗi #037`.
- **Kiểm chứng thực tế:**
  - `RemainingViComments = 0`, `EMOJI_HITS = 0`.
  - `cargo clippy --locked --all-targets -- -D warnings`: Đạt sạch (`0` cảnh báo).
  - `cargo test --locked`: **64/64** (`win-dynamic-island`, `0.86s`) + **1/1** (`win-dynamic-island-setup`, `0.01s`) đạt `100%`.

---

## Chốt bàn giao cuối phiên (Session Handoff)
- **Trạng thái hiện tại:** Bản phát hành ổn định trên máy và GitHub vẫn là **`v0.4.1`**. Đã hoàn tất rà soát UI/UX theo skill `apple-design` và soạn xong [specs/apple-hig-polish/spec.md](specs/apple-hig-polish/spec.md) cùng [specs/apple-hig-polish/plan.md](specs/apple-hig-polish/plan.md) ở **Phase 4 (chờ duyệt để triển khai)**.
- **Việc tiếp theo (phiên mai):** Xác nhận duyệt (hoặc chỉnh sửa) [specs/apple-hig-polish/plan.md](specs/apple-hig-polish/plan.md) -> tách `specs/apple-hig-polish/tasks.md` (Phase 5) -> triển khai cuốn chiếu 5 bước (Phase 6) và kiểm chứng phát hành `v0.4.2`.
