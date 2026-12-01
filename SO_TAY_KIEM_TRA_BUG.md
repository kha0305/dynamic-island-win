# SỔ TAY KIỂM TRA VÀ ĐỐI CHIẾU BUG (BUG CHECKLIST & VERIFICATION HANDBOOK)

> **QUY TẮC BẮT BUỘC:** Trước khi công bố hoàn thành bất kỳ tính năng, giao diện hoặc bản sửa lỗi nào trong dự án `win-dynamic-island`, bắt buộc phải mở tệp này ra đối chiếu toàn bộ bảng kiểm tra bên dưới để ngăn chặn lỗi hồi quy.

---

## PHẦN 1: BẢNG ĐỐI CHIẾU NHANH TRƯỚC KHI BÁO HOÀN THÀNH

### A. Đối Chiếu Cửa Sổ & Trải Nghiệm Windows 11 (Overlay / Win32)
- [x] **Ẩn khỏi Taskbar & Alt+Tab:** Cửa sổ Dynamic Island có gắn cờ `WS_EX_TOOLWINDOW`, `WS_EX_TOPMOST`, `WS_EX_NOREDIRECTIONBITMAP` và `WS_EX_NOACTIVATE` (`EXSTYLE=0x08200088`), không hiện trên Taskbar hay `Alt + Tab`.
- [x] **Không che mất thao tác chuột:** Khi thu gọn (`Slim`), `SetWindowRgn` cắt vùng `COMPLEXREGION` khớp sát viên thuốc (`159x17 px` quanh cạnh trên), phần trống hai bên xuyên chuột hoàn toàn xuống ứng dụng bên dưới.
- [x] **Tự ẩn khi Fullscreen:** Đã kiểm chứng qua kiểm thử tích hợp Win32 `HWND` thật (`win32_hwnd_fullscreen_integration_check`) và tích hợp thêm `SHQueryUserNotificationState` cho game/trình chiếu D3D toàn màn hình.
- [x] **Đa màn hình & DPI Scaling:** Đã kiểm chứng thuật toán căn giữa màn hình chính/phụ tọa độ âm ở DPI 100%, 125%, 150% và liệt kê màn hình thật qua `EnumDisplayMonitors`.
- [x] **Tiết kiệm năng lượng & Không đánh thức dGPU:** Đã đo kiểm thực tế trên bản release: `CPU_3S_MS=0.00` lúc đứng yên, adapter được chọn là `AMD Radeon(TM) Graphics`, không xuất hiện trong `nvidia-smi` của RTX 3050.

### B. Đối Chiếu Dữ Liệu, Đa Luồng & An Toàn Bộ Nhớ (Rust Craft)
- [x] **Không chặn luồng giao diện (Zero UI Freeze):** GSMTC Media và VSync Ticker chạy trên luồng nền riêng, giao tiếp qua `mpsc` + `PostMessageW`.
- [x] **Không panic vì dữ liệu thiếu (`unwrap` / `expect`):** Xử lý an toàn mọi trường hợp thiếu session/thumbnail/lỗi file cấu hình qua `Option`/`Result` và giá trị mặc định.
- [x] **Không rò rỉ tài nguyên (Handle / Memory Leak):** Stress test 40 chu kỳ chuyển đổi liên tục ghi nhận `PRE_HANDLES=311`, `POST_HANDLES=311`, `PrivateMemory` giữ ổn định (~27.6 MB sau warm-up font/layer; 13.95 MB lúc khởi chạy).
- [x] **Không race condition:** Dữ liệu giữa `MediaWorker`/`VSyncTicker` và UI thread đồng bộ qua `mpsc`, `Condvar`, `AtomicBool` (`tick_pending`).
- [x] **Không tràn RAM vì ảnh/tệp:** Ảnh bìa từ GSMTC giới hạn tối đa 8 MB đầu vào và thu nhỏ bằng WIC về tối đa `96x96 px` (~36 KB BGRA) trên luồng nền, chỉ giải mã lại khi đổi bài hát.

### C. Đối Chiếu Chuẩn Dự Án & Giao Diện
- [x] **Không Emoji:** Đã kiểm tra toàn bộ mã nguồn Rust, giao diện, menu Tray, tài liệu không chứa ký tự emoji.
- [x] **Tiếng Việt chuẩn xác & UTF-8:** Mọi chuỗi hiển thị trên Island và menu System Tray dùng tiếng Việt có dấu chuẩn xác, hiển thị qua DirectWrite với cắt ellipsis tự động.
- [x] **Kiểm chứng thực tế:** Đã vượt qua `cargo clippy --locked --all-targets -- -D warnings`, **63/63** (`win-dynamic-island`) + **1/1** (`win-dynamic-island-setup`) tests `cargo test --locked`, `cargo build --release --locked` (`win-dynamic-island.exe` `1,406,976 bytes`, `WinDynamicIsland-Setup.exe` `1,893,888 bytes`, `WinDynamicIsland-win64.zip` `702,045 bytes`, `VCRUNTIME_DEP=False`, `WINHTTP_DEP=True`, `EMOJI_HITS=0`).

---

## PHẦN 2: NHẬT KÝ CÁC LỖI ĐÃ XỬ LÝ

### Lỗi #001: Rò rỉ refcount tiềm ẩn trong `D2D1_LAYER_PARAMETERS1`
- **Hiện tượng lỗi:** Kiểm tra định nghĩa `D2D1_LAYER_PARAMETERS1` trong `windows 0.62.2` cho thấy trường `geometricMask` và `opacityBrush` bọc `ManuallyDrop<Option<...>>`.
- **Nguyên nhân gốc rễ:** Nếu tạo mới COM pointer đưa vào `ManuallyDrop` mà không gọi `ManuallyDrop::drop` sau `PushLayer`, refcount của `ID2D1Geometry` sẽ tăng vĩnh viễn sau mỗi khung hình.
- **Cách sửa:** Gọi `ManuallyDrop::drop(&mut layer_params.geometricMask)` và `ManuallyDrop::drop(&mut layer_params.opacityBrush)` ngay sau `PushLayer` tại `src/renderer.rs` (cả lớp cắt khung viên thuốc lẫn lớp bo góc ảnh bìa).
- **Cách phòng tránh:** Bắt buộc kiểm tra mọi struct có trường `ManuallyDrop` khi làm việc với `windows-rs` và kiểm chứng bằng bài stress test handle/memory sau nhiều chu kỳ vẽ.

### Lỗi #002: So sánh session GSMTC theo AUMID dễ bỏ sót chuyển tab trình duyệt
- **Hiện tượng lỗi:** Nếu chỉ so sánh `SourceAppUserModelId()` trong `SessionTracker::attach`, khi người dùng đổi sang tab phát nhạc khác trong cùng trình duyệt Chrome/Edge, ứng dụng có thể giữ lại handler gắn trên session cũ.
- **Nguyên nhân gốc rễ:** Nhiều tab trình duyệt chia sẻ cùng một `SourceAppUserModelId` nhưng tạo ra các đối tượng COM `GlobalSystemMediaTransportControlsSession` khác nhau.
- **Cách sửa:** Đổi điều kiện so sánh trong `SessionTracker::attach` (`src/media.rs`) sang so sánh trực tiếp đối tượng COM `a == b` trước khi quyết định tái sử dụng hay thay thế session.
- **Cách phòng tránh:** Luôn so sánh định danh đối tượng COM thay vì chuỗi tên tiến trình khi theo dõi WinRT session.

### Lỗi #003: Bấm "Hiện Dynamic Island" từ Tray không hiện khi đang bật "Tự ẩn khi rảnh"
- **Hiện tượng lỗi:** Khi bật `auto_hide_when_idle = true` và chưa có nhạc, Island đang ở trạng thái ẩn (`Hidden`). Nếu bấm chuột trái vào Tray hoặc chọn mục Hiện trong menu Tray, hàm chỉ đảo `config.visible` nên `effective_mode` vẫn trả về `Hidden`.
- **Nguyên nhân gốc rễ:** Thiếu tách biệt giữa ý định "người dùng chủ động gọi hiện từ Tray" với trạng thái nghỉ tự ẩn.
- **Cách sửa:** Bổ sung `WindowController::toggle_visibility_from_tray` trong `src/window.rs`: nếu Island đang thực sự ẩn mà được người dùng bật lại, tự động chuyển tạm sang `IslandMode::Compact` kèm timer tự thu gọn sau 3 giây khi không có nhạc.
- **Cách phòng tránh:** Kiểm thử đầy đủ ma trận tương tác giữa `visible`, `auto_hide_when_idle` và lệnh từ System Tray.

### Lỗi #004: Sóng nhạc chạy ở tần số VSync cao ngay cả khi viên thuốc đang mảnh (`Slim`) hoặc mở bảng cài đặt
- **Hiện tượng lỗi:** Nếu giữ `VSyncTicker` bật mỗi khi `media.is_playing == true`, máy sẽ render lại 60–144 FPS liên tục suốt thời gian nghe nhạc dù thanh sóng nhạc không hiển thị ở chế độ `Slim`/`Settings`.
- **Nguyên nhân gốc rễ:** Điều kiện bật ticker ban đầu chưa lọc theo `IslandMode::Compact` và chưa tách nhịp thấp cho sóng nhạc.
- **Cách sửa:** Tách `TickerMode` (`Off`, `VSync`, `VisualizerSlow` 42 ms) trong `src/vsync.rs` và chỉ bật `VisualizerSlow` khi `mode == IslandMode::Compact` trong `src/window.rs`.
- **Cách phòng tránh:** Kiểm tra mức CPU ở trạng thái idle trên từng chế độ hiển thị bằng công cụ đo thực tế.

### Lỗi #005: Giữ nguyên logo Chrome thay vì cập nhật ảnh bìa YouTube thật và kéo dãn ảnh bìa 16:9
- **Hiện tượng lỗi:** Khi phát video YouTube trên Google Chrome, thẻ `Expanded` hiển thị logo Chrome (trong khi Windows Flyout hiển thị ảnh bìa video thật).
- **Nguyên nhân gốc rễ:** Chrome phát sự kiện `MediaPropertiesChanged` làm 2 nhịp (nhịp đầu chỉ có tiêu đề/nghệ sĩ cùng icon trình duyệt, nhịp sau mới có thumbnail thật nhưng giữ nguyên `Title` và `Artist`). Bộ lọc cũ trong `src/media.rs` chỉ so sánh chuỗi `title|artist` nên bỏ qua nhịp 2.
- **Cách sửa:** Chuyển sang đối chiếu mã băm FNV-1a 64-bit (`fnv1a64`) của dữ liệu thumbnail qua `MediaPropertiesChanged` và `TimelinePropertiesChanged` trong `src/media.rs`, đồng thời cắt vuông tâm ảnh (`compute_center_crop_rect`) trong `src/renderer.rs` để không kéo dãn ảnh 16:9.
- **Cách phòng tránh:** Không cache thumbnail chỉ theo tiêu đề/nghệ sĩ; luôn đối chiếu nội dung/hash dữ liệu ảnh và kiểm tra tỉ lệ khung hình khi vẽ lên khung vuông.

### Lỗi #006: Thiếu Timeline phát nhạc, lệch căn lề nhãn nguồn phát, chế độ `Slim` quá nhỏ và tự thu sau 3 giây
- **Hiện tượng lỗi:** Chế độ `Expanded` chưa hiện thanh tiến độ/thời gian và nhãn `Google Chrome` bị căn giữa lệch cột; khi rảnh/phát nhạc thanh thu bé `156x14` chỉ hiện 1 chấm xanh và tự thu gọn sau 3 giây.
- **Nguyên nhân gốc rễ:** Chưa đọc `GetTimelineProperties` của GSMTC; dùng nhầm format căn giữa cho nguồn phát; đặt kích thước `Slim` quá hẹp và dùng timer 3 giây thu về `Slim` khi có nhạc.
- **Cách sửa:** Bổ sung `TimelineState` + `TryChangePlaybackPositionAsync` (bấm tua trực tiếp) và timer 1 giây chỉ chạy khi đang mở `Expanded` phát nhạc; chuyển nguồn phát sang `small_left` căn thẳng lề trái; nâng `Slim` lên `196x30 DIP` có chữ `"Dynamic Island"`, `Compact` lên `276x36 DIP`, `Expanded` lên `416x160 DIP`, bỏ timer tự thu và giữ `Compact` xuyên suốt khi đang có nhạc.
- **Cách phòng tránh:** Kiểm thử giao diện thực tế với Chrome/YouTube đang phát nhạc và kiểm tra hành vi từng chế độ sau nhiều giây chờ.

### Lỗi #007: Lớp `HostBackdropBrush` hiển thị đen đặc trên cửa sổ Win32 `DesktopWindowTarget`
- **Hiện tượng lỗi:** Dù `CreateHostBackdropBrush()` trả về thành công và vùng cửa sổ đúng kích thước, viên thuốc trên desktop vẫn đen đặc không nhìn xuyên hậu cảnh.
- **Nguyên nhân gốc rễ:** Cửa sổ Win32 (`src/renderer.rs` khi chưa gọi `DwmSetWindowAttribute(DWMWA_USE_HOSTBACKDROPBRUSH)` và `DwmExtendFrameIntoClientArea`) không được DWM lấy mẫu hậu cảnh vào `HostBackdropBrush`; đồng thời `HostBackdropBrush` thô chưa đi qua bộ lọc `CLSID_D2D1GaussianBlur` (`CompositionEffectBrush`) và lớp phủ `glass_fill` ban đầu (`alpha 0.64..0.76`) quá đục.
- **Cách sửa:** Tại `src/renderer.rs`, bật `DWMWA_USE_HOSTBACKDROPBRUSH` và `DwmExtendFrameIntoClientArea(-1)` trước `CreateDesktopWindowTarget`, triển khai `HostBackdropBlurEffect` (`IGraphicsEffectD2D1Interop` + `CLSID_D2D1GaussianBlur`, `sigma = 18.0`, `D2D1_BORDER_MODE_HARD`), và giảm alpha `glass_fill` xuống `0.36..0.54`.
- **Cách phòng tránh:** Không chỉ dựa vào giá trị trả về thành công của WinRT API hoặc vùng `HRGN`; luôn kiểm thử điểm ảnh và chụp màn hình thực tế ngay trong phiên người dùng tương tác (Session 1) trên nhiều màu nền đối lập.

### Lỗi #008: Kéo thanh timeline khó bắt và dễ tự thu nhỏ viên thuốc khi thả chuột
- **Hiện tượng lỗi:** Khi ở chế độ `Expanded`, người dùng bấm kéo trên thanh timeline thường khó nắm chính xác, không thấy nút kéo trượt theo tay và hễ chuột lệch nhẹ khỏi dải thanh hoặc bấm trượt sang mép thời gian / vùng nút bấm rồi nhả ra thì viên thuốc tự thu nhỏ ngay.
- **Nguyên nhân gốc rễ:** `src/window.rs` chỉ xử lý tua tại `WM_LBUTTONUP` (`handle_left_click`), không có `WM_LBUTTONDOWN` + `SetCapture` để giữ thao tác kéo liên tục; vùng chạm `SeekTimeline` trong `src/state.rs` chỉ cao `20 DIP` (`88..108`) không có biên đón ở hai đầu; và mọi `WM_LBUTTONUP` rơi ra ngoài hitbox trong `Expanded` đều rơi xuống nhánh `self.collapsed_rest_mode()` làm thu gọn tức thì.
- **Cách sửa:** Nâng chiều cao hitbox `SeekTimeline` lên `29 DIP` (`top + 81.0..top + 110.0`) kèm `timeline_seek_hit_bounds` (`+-14 DIP` hai đầu), thêm chế độ `dragging_timeline` với `SetCapture`/`ReleaseCapture` gọi ngoài borrow `&mut WindowController` (kèm `WM_MOUSEACTIVATE -> MA_NOACTIVATE`, `WM_CAPTURECHANGED` và `timeline_scrub_ratio` xem trước trực tiếp trên [renderer.rs](src/renderer.rs)), giữ timeline `850 ms` sau khi nhả để không bị giật ngược bởi snapshot GSMTC trễ, và dùng `should_collapse_expanded_on_blank_click` chỉ cho phép thu gọn khi nhấn gọn ở vùng tiêu đề phía trên (`y < pill.top + 80.0`).
- **Cách phòng tránh:** Với mọi thanh trượt (slider) trên cửa sổ không kích hoạt (`WS_EX_NOACTIVATE`), luôn bắt buộc xử lý trọn bộ `WM_LBUTTONDOWN -> SetCapture -> WM_MOUSEMOVE -> WM_LBUTTONUP -> ReleaseCapture` ngoài `&mut` borrow, và không bao giờ gán thao tác thu gọn/đóng cửa sổ vào click hụt ở khu vực điều khiển.

### Lỗi #009: Kính lỏng bị lóa sáng và tẩy nhạt chữ/nút khi nằm đè lên cửa sổ nền trắng
- **Hiện tượng lỗi:** Khi mở `Settings` (`Bảng điều khiển nhanh`), `Slim` hoặc ở trạng thái chờ trên cửa sổ nền trắng thuần `#FFFFFF` (như Chrome), viên thuốc bị bạc xám sáng lóa, tiêu đề trắng giảm tương phản, phần nền hai bên lệch sáng mạnh khi một nửa đè lên vùng tối và nút `Thoát ứng dụng` bị nhạt thành màu hồng phấn.
- **Nguyên nhân gốc rễ:** Trong `src/renderer.rs`, nhánh `!has_video_aura` của `draw_pill_shell` hạ `glass_fill` xuống `opacity * 0.72` trên bộ gradient vốn đã rất mỏng (`alpha 0.24..0.36`, thực tế chỉ còn `0.17..0.26`), trong khi `glass_sheen` phủ tới `0.34` trắng đục ở mép trên và `ambient_glow_brush` vẫn giữ nguyên độ sáng aura bài hát (`0.28`) ngay cả trong `Settings`; đồng thời `surface_card` (`0.36`) và `danger_bg` (`0.32` đỏ sáng) quá trong suốt trước nền `#FFFFFF`.
- **Cách sửa:** Tại `src/renderer.rs`, nâng lớp kính khói `glass_fill` lên `alpha 0.62..0.72` và bỏ hệ số giảm `0.72` ở nhánh `!has_video_aura` (giữ `0.78` khi có `artwork_aura` kèm trần sáng aura `0.64`), giảm `glass_sheen` xuống `0.11` ở đỉnh, tiết chế `ambient_glow_brush` ở nhánh không dùng aura còn `0.24`, tăng viền bóng ngoài `glass_edge_shadow` (`0.34`), làm đậm thẻ `surface_card` (`0.50` kèm viền `card_border` `0.09`), rãnh `switch_off` và `danger_bg` đỏ trầm (`0.58, 0.10, 0.13, 0.64`); bổ sung unit test GPU `smoked_glass_preserves_translucency_and_contrast_over_white`.
- **Cách phòng tránh:** Luôn kiểm thử độ tương phản và độ sáng tổng hợp trên cả hai cực nền `#000000` và `#FFFFFF` bằng đọc lại pixel D2D (`CPU_READ`) cho các bề mặt `HostBackdropBrush` trước khi phát hành.

### Lỗi #010: Animation giật lệch pha 144Hz và kẹt trạng thái hover / nút bấm / HUD
- **Hiện tượng lỗi:** Co giãn viên thuốc và kéo thanh trượt trên màn hình 144Hz không mượt (khựng khung hình đầu và sượng 64Hz), đôi khi bị kẹt ở chế độ `Expanded`/`Compact`, tự đóng `Settings` khi bấm trượt khe nút hoặc tụt bất ngờ xuống `Slim` dưới con trỏ sau khi HUD tắt.
- **Nguyên nhân gốc rễ:**
  - `src/vsync.rs` dựa vào `EnumOutputs(0)` -> `WaitForVBlank()`, khi trả về `None` rơi vào `thread::sleep(8ms)` (~15.6 ms lệch pha DWM 144Hz); `src/window.rs` bỏ qua khung hình đầu khi bắt đầu animation và dùng `SetTimer(12ms)` cho kéo thanh trượt.
  - `src/renderer.rs` chưa warm-up DirectWrite (frame đầu `Expanded` mất `58.42 ms`), tạo mới `IDWriteTextLayout` và 3 cặp `CreateRoundedRectangleGeometry` + `PushLayer/PopLayer` mỗi frame.
  - `src/state.rs` ép `content_alpha.snap(0.2)` gây nháy nội dung và dùng hệ số `top` bị vọt âm cắt phẳng tại `0.0`.
  - `src/window.rs` cập nhật `SetWindowRgn` GDI mỗi khung hình animation làm DWM cắt mép và dễ rớt `WM_MOUSELEAVE`; thiếu `pressed_action`, `sync_pointer_presence` và xử lý `reset_pointer_and_drag_state` khi ẩn/fullscreen; `src/media.rs` kiểm tra lại ảnh bìa ở mọi sự kiện `TimelinePropertiesChanged`.
- **Cách sửa:** Đồng bộ `VSyncTicker` bằng `DwmFlush()` (fallback `7ms`); vẽ ngay frame đầu và chạy kéo slider theo nhịp `VSync`; dùng `ID2D1BitmapBrush` và cache `IDWriteTextLayout` + `warm_up_text_formats` trong `src/renderer.rs`; bỏ `content_alpha.snap(0.2)` và đặt `top` tắt dần tới hạn trong `src/state.rs`; cập nhật `SetWindowRgn` bằng vùng bao khi đang mở rộng (`update_window_region`), thêm `pressed_action`, `sync_pointer_presence`, bảo vệ `Settings` không đóng khi click trượt khe nút và giữ `Compact` khi chuột vẫn ở trên viên thuốc lúc `clear_hud`.
- **Cách phòng tránh:** Không phụ thuộc `EnumOutputs` đơn lẻ cho nhịp VSync trên laptop Hybrid GPU; đo thời gian từng frame bằng bản `--release` trên phần cứng đích; luôn đồng bộ `mouse_tracked` theo vị trí con trỏ thực tế khi animation kết thúc hoặc thay đổi `SetWindowRgn`.

### Lỗi #011: Khựng HUD khi cắm/rút sạc và nhảy bố cục chữ trong lúc co giãn
- **Hiện tượng lỗi:** Khi cắm hoặc rút sạc trên laptop, HUD Pin/Sạc bị khựng nhẹ một nhịp; trong lúc viên thuốc bung từ `Slim` lên `Compact`/`Expanded`, chữ bị cắt dấu `...` và trượt cache `IDWriteTextLayout` liên tục.
- **Nguyên nhân gốc rễ:** `WM_POWERBROADCAST` gọi đồng bộ `GetSystemPowerStatus()` (truy xuất ACPI EC) trên UI thread ngay lúc hệ thống đổi nguồn và phát `WM_DISPLAYCHANGE` kéo theo `SetWindowPos` dư thừa; `set_target_mode` đặt `last_step = Some(Instant::now())` làm bước animation đầu có `dt ~ 0`; nhánh `DwmFlush()` ngủ `7ms` nếu lần flush đầu chỉ mất `< 2ms`; và `draw_compact` / `draw_compact_hud` / `draw_expanded` / `draw_settings` bám theo `pill.width` đang co giãn từng frame.
- **Cách sửa:** Đọc tức thời AC/DC từ `POWERBROADCAST_SETTING` (`evaluate_ac_hint`), đọc `GetSystemPowerStatus()` bất đồng bộ trên luồng nền (`PowerSync`), cache `last_window_rect` trước `SetWindowPos`; bỏ gán `last_step` sớm trong `set_target_mode`; chỉ fallback ngủ ở `vsync.rs` khi `< 400 us` 3 lần liên tiếp; và dùng `virtual_pill_anchored` neo kích thước nội dung cố định khi co giãn kết hợp `clip_layer`.
- **Cách phòng tránh:** Tuyệt đối không gọi API ACPI/nguồn đồng bộ trên luồng giao diện và luôn neo bố cục nội dung theo kích thước đích cố định để lớp cắt bo tròn thực hiện hiệu ứng mở màn mượt mà không làm nhảy chữ.

### Lỗi #012: Lệch pha kính nền WinRT với viền/chữ, tụt chữ theo chiều dọc, cắt góc `SetWindowRgn` và dao động hover ở 144Hz
- **Hiện tượng lỗi:** Khi co giãn nhanh trên màn hình 144Hz: lớp kính mờ bị tách nhịp khỏi viền và chữ của viên thuốc; nội dung `Compact` tụt thấp giữa khung khi thu gọn từ `Expanded`/`Settings` về `Compact`; mép bo tròn đôi lúc bị cắt góc hoặc nháy; và con trỏ ở vùng rìa ngoài lúc mở dễ làm dao động hover.
- **Nguyên nhân gốc rễ:**
  - `src/renderer.rs`: `WinRtBackdropLayer` (`SpriteVisual`) commit qua hàng đợi WinRT Composition trong khi lớp nội dung D2D dùng `IDXGISwapChain1::Present(0, 0)` tách rời nhịp trình bày, dẫn đến lệch khung giữa nền mờ và viền/chữ; `virtual_pill_anchored` chưa kẹp biên lệch dọc (`center_y`) khi khung đang thu nhỏ từ chiều cao lớn hơn nhiều so với `Compact`; và chuyển cảnh thiếu hàm ẩn/hiện mượt theo kích thước (`mode_content_reveal_alpha`).
  - `src/window.rs`: `update_window_region` cần phân biệt rành mạch `diameter == 0` cho vùng chữ nhật bao ngoài lúc đang animate; và `handle_mouse_move` kiểm tra `!pill_contains_dip(..., 2.0)` khi không phân biệt `requested_mode == IslandMode::Slim`.
- **Cách sửa:**
  - `Cargo.toml` & `src/renderer.rs`: Thêm `"Graphics_DirectX"`, chuyển nhánh `CompositionHost::WinRtGlass` sang `CompositionGraphicsDevice` + `CompositionDrawingSurface` + `ICompositionDrawingSurfaceInterop` (`BeginDraw` / `EndDraw`, giữ `IDXGISwapChain1` cho `DirectCompFallback`) dùng chung `DrawCanvas<'_>` để vẽ và commit đồng pha cùng `WinRtBackdropLayer`; thêm `mode_content_reveal_alpha` và kẹp độ lệch dọc của `virtual_pill_anchored` về `[-10.0, 0.0]`.
  - `src/window.rs`: Tách `apply_rect_region` (`diameter == 0`) cho suốt giai đoạn `is_animating()` trong `update_window_region` (chỉ áp `apply_round_region` khi dừng hẳn) và giới hạn điều kiện bỏ qua `pill_contains_dip` trong `handle_mouse_move` chỉ dành cho `IslandMode::Slim`.
- **Cách phòng tránh:** Khi kết hợp hiệu ứng nền `SpriteVisual` của `Windows::UI::Composition` với nét vẽ vector Direct2D trên cửa sổ không viền, luôn vẽ nội dung lên `CompositionDrawingSurface` thuộc cùng `Compositor` thay vì trộn `IDXGISwapChain1::Present` riêng lẻ; không áp `CreateRoundRectRgn` từng khung hình khi lò xo đang chạy.

### Lỗi #013: Điều khiển hệ thống nhuốm màu ảnh bìa bài hát, lệch trọng tâm `Expanded`, trống đáy `AudioDevices` và `mode_content_reveal_alpha` phụ thuộc chiều cao cố định
- **Hiện tượng lỗi:** Khi phát nhạc tông đỏ, công tắc bật, nút `"Quay lại"`, nhãn `"Đổi"` trong `Settings` và thẻ `"Đang dùng"` trong `AudioDevices` bị nhuốm đỏ đồng dạng nút thoát; nút `Cài đặt` ở góc trên phải `Expanded` làm cắt sớm tiêu đề và lệch đáy; `AudioDevices` chừa mảng đen lớn dưới 3 thiết bị; và nếu co chiều cao `AudioDevices` xuống `107 DIP` (1 thiết bị) thì công thức cũ `(pill.height - 175.0)/80.0` làm ẩn hoàn toàn nội dung.
- **Nguyên nhân gốc rễ:** `BrushPalette` (`src/renderer.rs`) dùng chung `brushes.accent` / `brushes.accent_soft` (vốn bị `apply_media_theme_colors` ghi đè khi đổi ảnh bìa) cho cả bảng cấu hình hệ thống; `target_dimensions_for_mode(IslandMode::AudioDevices)` cố định `284.0 DIP`; `mode_content_reveal_alpha` giả định cứng `AudioDevices` luôn cao như `Settings`.
- **Cách sửa:** Tách `sys_accent` / `sys_accent_soft` cố định trong `BrushPalette`, chuyển nút `"Quay lại"` sang `text_primary`; đưa `OpenSettings` xuống góc dưới phải `Expanded` (`424 x 160 DIP`); tính chiều cao `AudioDevices` linh hoạt theo `audio_devices_height_for_count` và chuẩn hóa `mode_content_reveal_alpha` theo `target_h` thực tế; đồng thời tách `settings_return_mode` / `audio_devices_return_mode` trong `src/window.rs`.
- **Cách phòng tránh:** Luôn tách riêng bảng màu thích ứng media với màu điều khiển hệ thống, luôn chụp ảnh thực tế tất cả các màn hình sau khi thay đổi giao diện, và trong unit test `IslandAnimator::step` phải tăng thời gian mô phỏng cố định (như `+8 ms/step`) thay vì gọi `Instant::now()` liên tục gây kéo dài thời gian test.

### Lỗi #014: Tắt `Gọn mép 4s` vẫn bị thu gọn về `Slim` khi khởi động, rời chuột lúc không nhạc hoặc quay lại từ `Settings`
- **Hiện tượng lỗi:** Dù người dùng đã tắt `Gọn mép 4s` (`notch_collapse_after_4s = false`) và tắt `Tự ẩn khi rảnh` (`auto_hide_when_idle = false`), viên thuốc vẫn khởi động ở dạng `Slim` (`152 x 16`) hoặc tự co về `Slim` khi không có nhạc/rời chuột/tắt timer 4s/bấm `"Quay lại"` từ `Settings`.
- **Nguyên nhân gốc rễ:** Trong `src/window.rs`, `IslandWindow::create` luôn gán `requested_mode = IslandMode::Slim`; hàm `collapsed_rest_mode()` và các điểm chuyển cảnh (`handle_media_update`, `clear_hud`, `handle_mouse_leave`, `handle_compact_to_notch_timer`, `handle_auto_collapse_timer`, `ToggleNotchCollapse`, `IDM_TOGGLE_EXPANDED`) ép về `Slim` mỗi khi `!self.media_state.has_session` mà không kiểm tra `!self.config.notch_collapse_after_4s`; riêng `ToggleNotchCollapse` khi tắt từ `Slim` không cập nhật `settings_return_mode`.
- **Cách sửa:** Hợp nhất chính sách vào `WindowController::should_collapse_to_slim()` (`notch_collapse_after_4s || (auto_hide_when_idle && !media_state.has_session)`), cập nhật `collapsed_rest_mode()`, `IslandWindow::create`, toàn bộ nhánh chuyển đổi trong `src/window.rs`, thêm `sync_mode_after_collapse_policy_change()` cho `ToggleNotchCollapse` và `ToggleAutoHideIdle`, đồng thời bổ sung kịch bản kiểm thử bước #13.
- **Cách phòng tránh:** Gom mọi điều kiện chuyển về chế độ thu gọn (`Slim`) vào một hàm chính sách duy nhất (`should_collapse_to_slim`) và viết test tích hợp cho cả hai cực cấu hình (`notch_collapse_after_4s = true` và `false`) khi không có session media.

### Lỗi #015: Kéo thả tệp từ Explorer vào Dynamic Island / Khay tệp không hoạt động và lỗi reentrancy `DoDragDrop`
- **Hiện tượng lỗi:** Khi kéo tệp từ File Explorer đưa qua Dynamic Island lẫn nút `Khay tệp` đều không nhận thả tệp; chiều kéo ra gọi `ReleaseCapture()` và `DoDragDrop` ngay bên trong `WM_MOUSEMOVE`.
- **Nguyên nhân gốc rễ:**
  - Cửa sổ `WS_EX_NOREDIRECTIONBITMAP` gắn `CreateDesktopWindowTarget` chưa xử lý `WM_NCHITTEST` tường minh (`HTCLIENT` / `HTTRANSPARENT`), chưa mở `ChangeWindowMessageFilterEx` / `DragAcceptFiles` fallback, không tự mở `Khay tệp` khi `DragEnter` đi qua nút nhỏ `88 x 28 DIP`, và `IslandDropTarget` chưa giao bitmask `DROPEFFECT` từ nguồn kéo.
  - Ở chiều kéo ra, `src/window/input.rs` gọi `ReleaseCapture()` và `start_shelf_drag_out()` (`DoDragDrop`) ngay khi `window_proc` (`WM_MOUSEMOVE`) đang giữ `&mut WindowController`, gây reentrancy mượn `&mut` chồng chéo; `DoDragDrop` còn truyền `DROPEFFECT_MOVE` và `ShelfDataObject::EnumFormatEtc` bỏ qua `DATADIR_GET`.
- **Cách sửa:** Bổ sung `handle_nchittest` (`HTCLIENT`/`HTTRANSPARENT`) và `WM_DROPFILES` + `ChangeWindowMessageFilterEx` tại `src/window/mod.rs` và `src/window/input.rs`; tự mở/thu `Khay tệp` khi `DragEnter`/`DragLeave` tại `src/window/workers.rs`; giao đúng `DROPEFFECT` trong `IslandDropTarget`, lọc `DATADIR_GET` và chỉ truyền `DROPEFFECT_COPY` trong `src/shelf.rs`; và đưa `ReleaseCapture()` + `start_shelf_drag_out()` ra ngoài scope `&mut WindowController` trong `WM_MOUSEMOVE`.
- **Cách phòng tránh:** Với mọi cửa sổ `WS_EX_NOREDIRECTIONBITMAP` dùng `RegisterDragDrop`, luôn xử lý `WM_NCHITTEST` tường minh (`HTCLIENT`/`HTTRANSPARENT`), không bao giờ gọi `ReleaseCapture()` hoặc vòng lặp modal `DoDragDrop` khi đang giữ `&mut` tới `WindowController`, và không dùng `DROPEFFECT_MOVE` cho khay tệp tạm.

### Lỗi #016: Đọc toàn bộ `transcript.jsonl`, mở ngầm `Khay tệp` dưới lớp phủ và bỏ lỡ lịch thu gọn sau drag-out (`v0.3.2`)
- **Hiện tượng lỗi:** Rà soát sâu `v0.3.1` phát hiện 3 vấn đề biên: (1) `infer_state_from_transcript_tail` đọc toàn bộ `transcript.jsonl` vào RAM ở mỗi lượt `--anti-hook`; (2) `handle_shelf_drag_hover` / `handle_shelf_drop_paths` bật ngầm `shelf.open` ngay cả khi đang mở `Settings`, `AudioDevices`, `Notice` hoặc `Hidden`; (3) `finish_shelf_drag_out` đặt `mouse_tracked = false` trước khi gọi `sync_pointer_presence()`, khiến `handle_mouse_leave()` bị bỏ qua và không hẹn giờ thu gọn khi kết thúc kéo tệp ra ngoài đảo.
- **Nguyên nhân gốc rễ:** Thiếu `Seek` đọc phần đuôi tệp ở `src/anti.rs`; thiếu kiểm tra chế độ cho phép Khay tệp ở `src/window/workers.rs`; và thứ tự xóa `mouse_tracked = false` trước `sync_pointer_presence()` ở `src/window/input.rs`.
- **Cách sửa:** Giới hạn đọc tối đa `128 KiB` cuối tệp trong `src/anti.rs` (`infer_state_from_transcript_tail`); thêm `shelf_allowed_in_current_mode()` tại `src/window/modes.rs` và giữ đồng bộ trạng thái `shelf.open` tại `src/window/workers.rs`; tách `finish_shelf_drag_out_with_presence` để gọi `handle_mouse_leave()` trực tiếp khi con trỏ kết thúc ngoài đảo/khay tại `src/window/input.rs`. Bổ sung unit test ở `src/anti.rs` và bước #17 ở `src/window/tests.rs`.
- **Cách phòng tránh:** Luôn dùng đọc phần đuôi (`SeekFrom::Start`) cho log JSONL tăng dần theo thời gian, chặn cập nhật trạng thái UI phụ theo chế độ hiện hành (`shelf_allowed_in_current_mode`), và kiểm tra con trỏ thực tế trước khi đặt lại cờ `mouse_tracked`.

### Lỗi #017: Đứt `DragLeave` qua khe `10 DIP`, tụt mép `Slim`, timer co đảo giữa lúc kéo và test ghi đè `shelf-items.txt` (`v0.3.3`)
- **Hiện tượng lỗi:** Khi kéo tệp từ Explorer qua Dynamic Island rồi chuyển hướng sang `"Kéo thả tệp vào đây"` lúc `Khay tệp` vừa mở, con trỏ vừa qua khe hở `10 px` lập tức đóng khay giữa chừng; bật `Gọn mép` (`Slim`) có lúc tụt vùng mép `4 DIP` (`top = 2 -> 6`) hoặc timer `4s`/`5s` tự thu nhỏ đảo trong khi Explorer giữ mouse capture; kéo đè qua `Settings`/`Notice` không bung `Khay tệp`; và `cargo test` ghi đè dữ liệu tạm vào `%LOCALAPPDATA%\WinDynamicIsland\shelf-items.txt`.
- **Nguyên nhân gốc rễ:**
  - `SetWindowRgn` + `handle_nchittest` để trống khe `10 DIP` giữa đảo và `Khay tệp` ngay cả trong lúc đang kéo tệp, và `WM_APP_SHELF_HOVER(0)` đóng `shelf_auto_opened_by_drag` tức thời không có độ trễ.
  - `shelf_pill_rect` dùng `top = pill.top.max(6.0)` khiến `Slim` (dock `top = 2.0`) bị hụt mép trên khi mở.
  - `handle_compact_to_notch_timer` / `handle_auto_collapse_timer` / `handle_anti_expire_timer` chỉ kiểm tra `mouse_tracked` (vốn bằng `false` suốt phiên OLE `DoDragDrop`).
  - `handle_shelf_drag_hover` / `handle_shelf_drop_paths` bỏ qua khi đang mở `Settings`/`AudioDevices`/`Notice`; và `config_file_path()` dùng `%LOCALAPPDATA%` cả khi chạy test.
- **Cách sửa:** Bổ sung `active_drag_bridge_rect` nối liền khe `10 DIP` trong `handle_nchittest`, `is_cursor_actually_over_pill` và `update_window_region` suốt lúc kéo; thêm `TIMER_SHELF_DRAG_LEAVE_ID` (`180 ms`); đặt `top = pill.top.max(2.0)` cho `Slim` tại [src/state/hitboxes.rs](src/state/hitboxes.rs); hoãn các timer thu gọn khi `is_shelf_drag_active()`; tự thoát `Settings`/`AudioDevices`/`Notice` về `Compact` khi kéo/thả tệp vào đảo; cô lập `config_file_path()` vào thư mục tạm khi `cfg!(test)` tại [src/config.rs](src/config.rs).
- **Cách phòng tránh:** Với vùng mục tiêu kéo thả đa phần rời nhau trên một `HWND`, luôn cấp cầu nối region tạm thời + trễ `DragLeave` đủ mượt trong phiên OLE drag, giữ mép vùng mở bao trùm vùng đóng, và luôn cô lập đường dẫn lưu trữ khi `cfg!(test)`.

### Lỗi #018: Windows UIPI chặn kéo thả OLE từ Explorer khi `win-dynamic-island.exe` chạy ở `High IL (0x3000)`
- **Hiện tượng lỗi:** Cửa sổ đã hiển thị đúng `Khay tệp`, `WindowFromPoint` trúng `HWND`, `WM_NCHITTEST` trả về `HTCLIENT` (`1`) và `OleDropTargetInterface` đã đăng ký hợp lệ, nhưng khi kéo tệp từ File Explorer vào `Khay tệp`, Explorer vẫn hiện con trỏ cấm (`DROPEFFECT_NONE`) và `IDropTarget::DragEnter` không bao giờ được gọi.
- **Nguyên nhân gốc rễ:** Khi khởi chạy `dist\win-dynamic-island.exe` bằng `Start-Process` từ shell/agent có quyền Administrator, tiến trình kế thừa mức `High Mandatory Level` (`0x3000`), trong khi `explorer.exe` chạy ở `Medium Mandatory Level` (`0x2000`). Windows UIPI chặn hoàn toàn OLE `DoDragDrop` giữa hai mức Integrity Level này.
- **Cách sửa:** Khởi chạy lại [dist/win-dynamic-island.exe](dist/win-dynamic-island.exe) thông qua `explorer.exe` để mang đúng mức `Medium IL` (`0x2000`, xác minh `PID 10512`) và bổ sung quy chuẩn bắt buộc vào [GEMINI.md](GEMINI.md).
- **Cách phòng tránh:** Luôn khởi chạy tiến trình thử nghiệm/phát hành GUI qua `explorer.exe` và kiểm tra mức Integrity Level (`0x2000`) đồng nhất với `explorer.exe` mỗi khi khởi động lại ứng dụng nhận kéo thả OLE.

### Lỗi #019: Startup chập chờn khi vừa đăng nhập Windows, mất khay hệ thống lúc Taskbar khởi tạo chậm và lỗi tự xóa `--uninstall` (`v0.3.4`)
- **Hiện tượng lỗi:** Ứng dụng đã bật `Khởi động cùng Windows` nhưng lúc mở máy đôi khi chạy, đôi khi không chạy hoặc không thấy biểu tượng khay hệ thống; trong lúc thử nghiệm `--uninstall`, lệnh `cmd.exe /C timeout ...` thất bại do `Input redirection is not supported` và sai cú pháp dấu ngoặc kép.
- **Nguyên nhân gốc rễ:**
  - `src/main.rs` thoát im lặng nếu `IslandWindow::create()` (DWM/DXGI/DesktopWindowTarget) gặp lỗi thoáng qua ở giây đầu Windows logon (`windows_subsystem = "windows"` bỏ qua `eprintln!`).
  - `src/window/mod.rs` chỉ gọi `TrayIcon::new` một lần khi tạo cửa sổ mà không lắng nghe `TaskbarCreated` và không thử lại nếu `Shell_TrayWnd` chưa sẵn sàng.
  - `src/config.rs` không kiểm tra đường dẫn `.exe` còn tồn tại hay trạng thái chặn trong `Explorer\StartupApproved\Run`.
  - Lệnh tự xóa trong `src/install.rs` dùng `timeout /t 1` (không chạy khi không có console stdin) và `.args(["/C", ...])` gây xung đột ngoặc kép `cmd.exe`.
- **Cách sửa:** Thêm vòng lặp thử lại khởi tạo + ghi `startup.log` khi lỗi ở [src/main.rs](src/main.rs); thêm `RegisterWindowMessageW("TaskbarCreated")` + `TIMER_TRAY_RETRY_ID` ở [src/window/mod.rs](src/window/mod.rs) và `TrayIcon::re_add` ở [src/tray.rs](src/tray.rs); đối chiếu `StartupApproved\Run` + tồn tại tệp ở [src/config.rs](src/config.rs); chuyển lệnh tự xóa trong [src/install.rs](src/install.rs) sang `.raw_arg("/S /C \"ping -n 2 127.0.0.1 >nul & del ...\"")` và luôn khởi chạy qua `explorer.exe` để giữ `Medium IL` (`0x2000`).
- **Cách phòng tránh:** Không thoát im lặng tại điểm khởi động ứng dụng nền GUI, luôn xử lý `TaskbarCreated` cho `Shell_NotifyIconW`, dùng `ping` + `cmd.exe /S /C` khi tự xóa tệp `.exe` đang chạy và kiểm chứng chu trình cài đặt -> gỡ cài đặt -> cài đặt lại trên bản release thật.

### Lỗi #020: Nhận diện nhầm `Anti IDE` thành `Anti App` khi dùng chung thư mục `.gemini/antigravity/` (`v0.3.5`)
- **Hiện tượng lỗi:** Khi sử dụng `Anti IDE` (`Antigravity IDE.exe`), Dynamic Island hiển thị `"Anti App · ..."` thay vì `"Anti IDE · ..."`.
- **Nguyên nhân gốc rễ:** Sau `.ide_migration`, `Antigravity IDE.exe` lưu dữ liệu phiên trong `.gemini/antigravity/` giống `Antigravity` App. Hàm `detect_source_from_paths` trong `src/anti.rs` chỉ dựa vào chuỗi đường dẫn thư mục (`antigravity-ide/` vs `antigravity/`) nên rơi vào nhánh `AntiSource::AntiApp`.
- **Cách sửa:** Triển khai nhận diện 3 tầng độc lập ổ đĩa/thư mục cài đặt trong [src/anti.rs](src/anti.rs): (1) biến môi trường phiên (`ANTIGRAVITY_LS_VERSION`, `JETSKI_APP_DATA_DIR`, tên tệp `ANTIGRAVITY_AGENTAPI_EXE`, `VSCODE_PID`); (2) lần ngược cây tiến trình cha tối đa 10 cấp qua `CreateToolhelp32Snapshot` chỉ đối chiếu tên tệp `.exe` (`agy.exe`, `Antigravity IDE.exe`, `Antigravity.exe`); (3) fallback đường dẫn kết hợp danh sách `.exe` đang chạy khi rơi vào thư mục dùng chung `.gemini/antigravity/`.
- **Cách phòng tránh:** Không phân loại ứng dụng nguồn bằng đường dẫn thư mục cài đặt hay thư mục dữ liệu dùng chung; luôn ưu tiên định danh tên tệp thực thi `.exe` trên cây tiến trình cha và viết unit test kiểm chứng với đường dẫn cài đặt ở nhiều ổ đĩa khác nhau.

### Lỗi #021: Mở song song `agy CLI` và `Antigravity IDE` chỉ thấy CLI, bên `Anti IDE` không hiện (`dual-anti-left-pill`)
- **Hiện tượng lỗi:** Khi chạy đồng thời `agy CLI` và `Antigravity IDE`, Dynamic Island chỉ hiện tiến độ phía CLI và hoàn toàn không hiện trạng thái phía `Antigravity IDE`; khi focus vào cửa sổ `Antigravity IDE`, thẻ Anti biến mất sạch.
- **Nguyên nhân gốc rễ:** `Antigravity IDE` (`lsVersion 2.36.0`) không nạp `hooks_manager.go` / `~/.gemini/config/hooks.json` nên không bao giờ gọi `--anti-hook`; đồng thời `WindowController` chỉ giữ 1 `anti_snapshot` duy nhất và `is_foreground_anti_app` (`src/watcher.rs`) chặn hiển thị toàn bộ thẻ Anti mỗi khi foreground là `Antigravity IDE.exe`.
- **Cách sửa:** Thêm `parse_ide_transcript_tail` và theo dõi đệ quy `.gemini/antigravity/brain/**/transcript.jsonl` bằng `ReadDirectoryChangesW` kết hợp `anti-sessions/` trong [src/anti.rs](src/anti.rs); tách đa slot (`anti_slots` + `left_anti_backdrop` + `draw_left_anti_surface`) để hiển thị cái chính ở giữa và cái phụ ở viên thuốc `232 x 40 DIP` bên trái, gỡ chặn `foreground_is_anti` và bổ sung test tích hợp bước #19 tại [src/window/tests.rs](src/window/tests.rs).
- **Cách phòng tránh:** Kiểm tra log vận hành thực tế của từng client (`agy CLI` vs `Antigravity IDE`) để xác minh kênh phát sự kiện có chạy thật không; hỗ trợ đa phiên theo `slot_key` thay vì 1 tệp/1 snapshot ghi đè nhau.

### Lỗi #022: Bấm `Mở cửa sổ` trên `AntiExpanded` không mở được Terminal của `agy CLI`
- **Hiện tượng lỗi:** Mở thẻ `AntiExpanded` cho `agy CLI` và bấm nút `Mở cửa sổ`, cửa sổ Terminal đang chạy `agy` không bật lên phía trước.
- **Nguyên nhân gốc rễ:** Trên Windows 11, `agy.exe` là tiến trình con của `powershell.exe` -> `WindowsTerminal.exe`, mà tiêu đề cửa sổ Terminal thường là tên shell hoặc thư mục (không chứa `"agy"`/`"antigravity"`), khiến `window_matches_anti_source` bỏ sót; ngoài ra `find_anti_window_proc` chưa lọc cửa sổ helper rỗng tiêu đề/nhỏ hơn `80x80` và `SetForegroundWindow` từ cửa sổ nền `WS_EX_NOACTIVATE` dễ bị Foreground Lock chặn.
- **Cách sửa:** Bổ sung `collect_ancestor_pids_from_entries` / `collect_target_pids_for_source` trong [src/anti.rs](src/anti.rs) để gom PID của cả tiến trình nguồn lẫn cây cha tới trước `explorer.exe`; lọc cửa sổ hợp lệ, ưu tiên `target_pids` và kết hợp `AllowSetForegroundWindow` -> `SetForegroundWindow` -> `AttachThreadInput` + `BringWindowToTop` -> `SwitchToThisWindow` tại [src/watcher.rs](src/watcher.rs).
- **Cách phòng tránh:** Luôn đối chiếu theo cây PID cha của tiến trình nguồn thay vì chỉ dựa vào tiêu đề cửa sổ, lọc bỏ `HWND` ẩn/helper không tiêu đề và xử lý vượt Foreground Lock chuẩn Win32 khi kích hoạt từ cửa sổ `WS_EX_NOACTIVATE`.

### Lỗi #023: Tiến trình kẹt ở Desktop ẩn giữ Mutex làm người dùng mở app trên Desktop `Default` không lên
- **Hiện tượng lỗi:** Tiến trình `win-dynamic-island.exe` hiển thị trong Task Manager nhưng không có viên thuốc lẫn biểu tượng khay hệ thống trên màn hình chính, và bấm đúp mở lại app cũng không có phản hồi.
- **Nguyên nhân gốc rễ:** Khi tiến trình cũ được khởi chạy từ một Desktop ẩn (`exebox-*`), nó giữ `Local\WinDynamicIslandSingleInstanceMutex` nhưng `FindWindowW` trên Desktop `Default` trả về `0`; hàm `wake_existing_instance` cũ không kiểm tra trường hợp `FindWindowW` thất bại nên bản mới tự thoát im lặng.
- **Cách sửa:** Đổi `wake_existing_instance` trả về `bool` và bổ sung `acquire_or_recover_instance` trong [src/main.rs](src/main.rs) để chờ ngắn (`6 x 150 ms`) nếu bản khác đang khởi tạo, sau đó gọi `install::stop_running_instance_and_wait()` thu hồi tiến trình kẹt mất cửa sổ trên Desktop hiện tại.
- **Cách phòng tránh:** Không để phần chống mở trùng thoát im lặng khi `FindWindowW` không tìm thấy `HWND` trên Desktop hiện hành; đồng thời không khởi chạy GUI thử nghiệm trực tiếp từ shell sandbox có Desktop cô lập.

### Lỗi #024: Bấm `Mở cửa sổ` của `agy CLI` lại nhảy sang `Antigravity IDE`
- **Hiện tượng lỗi:** Khi mở cả `agy CLI` và `Antigravity IDE`, nhấn nút `Mở cửa sổ` trên thẻ `agy CLI` lại đưa cửa sổ `Antigravity IDE` lên trước.
- **Nguyên nhân gốc rễ:** `Antigravity IDE.exe` sinh tiến trình language-server `agy.exe --hub` ở thư mục `.gemini\bin\agy.exe`; hàm `collect_ancestor_pids_from_entries` trong `src/anti.rs` gom mọi tiến trình tên `agy.exe` rồi lần ngược cây cha của nó, nên đưa luôn PID của `Antigravity IDE.exe` vào danh sách đích của `AntiSource::AgyCli`.
- **Cách sửa:** Trong `collect_ancestor_pids_from_entries` tại [src/anti.rs](src/anti.rs), loại bỏ toàn bộ chuỗi nếu gặp tiến trình cha thuộc một `AntiSource` khác (`owned_by_other_anti`); đồng thời lọc bỏ các `HWND` thuộc `AntiIde`/`AntiApp` trong `find_anti_window_proc` tại [src/watcher.rs](src/watcher.rs) khi tìm cửa sổ `AgyCli`.
- **Cách phòng tránh:** Khi lần ngược cây tiến trình cha từ một tên `.exe` dùng chung (`agy.exe`), luôn kiểm tra xem tiến trình cha có thuộc sản phẩm Anti khác hay không trước khi gom PID vào danh sách cửa sổ đích.

### Lỗi #025: Bỏ sót thông báo Windows trong WAL chưa checkpoint hoặc khi `Order` co lại (`v0.3.6`)
- **Hiện tượng lỗi:** Người dùng bật ứng dụng `v0.3.6` nhưng thông báo Windows không tự bung lên Dynamic Island (lưu ý: các ứng dụng tự vẽ cửa sổ popup riêng không đi qua Windows Toast API như `Zalo Desktop` cũng không ghi vào `wpndatabase.db`).
- **Nguyên nhân gốc rễ:**
  - `src/notifications.rs` theo dõi cột `n.[Order] > ?1` thay vì `n.Id > ?1`; khi Action Center xóa thông báo cũ, giá trị `[Order]` mới có thể nhỏ hơn ngưỡng cũ nên truy vấn bỏ sót.
  - Hàm `TempWpnCopy::create_from` sao chép cả `-shm` đang hoạt động và mở `wpn_snapshot_tmp.db` với `SQLITE_OPEN_READONLY`, dễ bỏ qua frame mới nằm trong `wpndatabase.db-wal` chưa checkpoint; đồng thời `notification_worker_loop` không đặt lại `ReadDirectoryChangesW` trước khi ngủ/đọc nên dễ lọt sự kiện commit WAL nối tiếp.
- **Cách sửa:** Trong [src/notifications.rs](src/notifications.rs), chuyển con trỏ sang `n.Id > ?1` (`LOWER(n.Type) = 'toast'`), dùng tệp bản sao tạm riêng theo `PID`/`SNAPSHOT_SEQ` chỉ copy `db` + `-wal` (xóa `-shm` cũ) và mở bằng `SQLITE_OPEN_READWRITE` để `winsqlite3.dll` phục hồi WAL sạch sẽ, đặt lại `watcher.arm()` ngay trước khi đọc (kèm thử lại 1 nhịp sau `120 ms` nếu `rows` trống), mở rộng `query_known_apps` lấy thêm `app:desktop` có `s:toast = 1`, và thêm unit test `wal_snapshot_tracks_monotonic_id_when_order_shrinks`.
- **Cách phòng tránh:** Không dùng cột có thể đặt lại thứ tự (`[Order]`) làm con trỏ nối tiếp; khi đọc bản sao snapshot SQLite WAL luôn loại bỏ `-shm` cũ và cho phép phục hồi WAL trên bản sao cô lập, đồng thời tái kích hoạt `ReadDirectoryChangesW` trước nhịp xử lý để tránh hụt sự kiện.

### Lỗi #026: Thanh trượt `Độ mờ nền` / `Lớp phủ tối` vẽ phình to `30 DIP` chiếm cả chiều cao hàng (`v0.3.6`)
- **Hiện tượng lỗi:** Khi kéo thanh trượt `Lớp phủ tối` (hoặc `Độ mờ nền` > `0px`) trong `Settings`, phần nền màu xanh của thanh trượt phình cao bằng cả chiều cao thẻ (`30 DIP`) như viên thuốc to thay vì thanh trượt mảnh `5 DIP`.
- **Nguyên nhân gốc rễ:** `settings_slider_track_rect(card)` trong [src/state/hitboxes.rs](src/state/hitboxes.rs) trả về nguyên `top: card.top, bottom: card.bottom` (`height = 30.0 DIP`), còn `draw_settings_slider_row` trong [src/renderer/settings_views.rs](src/renderer/settings_views.rs) dùng trực tiếp `track.top..track.bottom` để tô nền và phần đã kéo.
- **Cách sửa:** Chỉnh `settings_slider_track_rect` căn giữa theo chiều dọc với chiều cao chuẩn `5.0 DIP` (`cy - 2.5 .. cy + 2.5`) trong [src/state/hitboxes.rs](src/state/hitboxes.rs) (vùng bấm chuột vẫn rộng qua `timeline_seek_hit_bounds`) và bổ sung kiểm tra `height() == 5.0` tại [src/state/tests.rs](src/state/tests.rs).
- **Cách phòng tránh:** Tách rõ kích thước vùng bấm (`card` / `hit_bounds`) với kích thước thanh vẽ (`track` mảnh `4–6 DIP`) khi dùng chung helper hình học.

### Lỗi #027: Thiếu thông báo từ một số ứng dụng (`bannerOnly`, Store `app:immersive`, popup riêng như Zalo/Telegram) (`v0.3.6`)
- **Hiện tượng lỗi:** Một số thông báo hệ thống `<toast bannerOnly="true">`, ứng dụng Microsoft Store (`app:immersive`) hoặc ứng dụng nhắn tin tự vẽ popup góc màn hình (`Zalo`, `Telegram`...) không hiện lên Dynamic Island hoặc không có trong menu `"Thông báo ứng dụng"`.
- **Nguyên nhân gốc rễ:**
  - `wpndatabase.db` chỉ giữ lại các toast ghi bền vững vào bảng `Notification`; các banner thoáng qua `bannerOnly="true"`, thông báo xóa nhanh khỏi bảng hoặc popup tự vẽ của ứng dụng chat không lưu vào `Notification`, đồng thời `ReadDirectoryChangesW` có thể trễ khi `WpnUserService` giữ file handle mở và ghi tái sử dụng WAL.
  - `query_known_apps` trước đó chỉ liệt kê `app:desktop`, bỏ sót các ứng dụng `app:immersive` đã bật `s:toast = 1` (như `Unigram` / Store apps).
  - Nếu thông báo đến khi đang mở `Settings`, hàng đợi giữ nguyên mà không tự bật lại khi bấm `Quay lại`.
- **Cách sửa:** Bổ sung `SetWinEventHook(EVENT_OBJECT_SHOW)` + `wake_event` + `IUIAutomation::ElementFromHandle` (`TextControlTypeId`) kết hợp khử trùng lặp 6 giây tại [src/notifications.rs](src/notifications.rs), hỗ trợ kích hoạt cửa sổ ứng dụng theo đường dẫn `.exe` qua `focus_running_app_window_by_exe` tại [src/watcher.rs](src/watcher.rs), mở rộng `query_known_apps` lấy thêm `app:immersive` không phải tiến trình vỏ hệ thống, và tự hiển thị hàng đợi chưa đọc khi đóng `Settings` ở [src/window/input.rs](src/window/input.rs).
- **Cách phòng tránh:** Kết hợp kênh đọc `wpndatabase.db` + kênh bắt banner `EVENT_OBJECT_SHOW` / UIAutomation và khử trùng lặp theo khóa chuẩn hóa; luôn kiểm tra cả `app:desktop` lẫn `app:immersive` khi lấy danh sách ứng dụng nhận thông báo.

### Lỗi #028: Lọt ký tự icon font / nút thừa `"b"` vào dòng cuối thông báo UIA popup Zalo (`v0.3.6`)
- **Hiện tượng lỗi:** Khi Zalo Desktop hiện popup tin nhắn (`宝卡` / `Ghh`), Dynamic Island hiển thị thừa dòng chữ `"b"` ở bên dưới nội dung chính (`"Ghh\nb"`).
- **Nguyên nhân gốc rễ:** `read_uia_banner_texts` trong [src/notifications.rs](src/notifications.rs) thu thập mọi node `UIA_TextControlTypeId` trong popup (kể cả phần tử ẩn, ký tự icon font của nút đóng/điều khiển nằm trong `UIA_ButtonControlTypeId` hoặc ở góc nút nhỏ), sau đó `parse_uia_toast_lines` ghép toàn bộ các chuỗi sau `title` vào `body`.
- **Cách sửa:** Tại [src/notifications.rs](src/notifications.rs), lọc bỏ node UIA offscreen, kích thước rỗng, nằm trong nút nhỏ (`has_compact_button_ancestor`), ký tự PUA (`is_pua_or_symbol_only`) hoặc glyph 1 ký tự ở vùng góc trên-phải/thuộc tính icon (`is_uia_icon_or_hidden_text`); đồng thời trong `parse_uia_toast_lines` loại bỏ các glyph ASCII đơn lẻ ở cuối khi đã có nội dung chính trên popup chat (`allow_chat_generic_fallback`), vẫn giữ nguyên tin nhắn thật chỉ có 1 ký tự; bổ sung ca kiểm thử trong `parse_uia_toast_lines_handles_corewindow_and_chat_popups`.
- **Cách phòng tránh:** Khi đọc cây UIA từ cửa sổ Electron/Chromium tự vẽ popup, luôn lọc theo cây cha (`ControlViewWalker`) để loại nút/icon nhỏ và không ghép mù quáng các ký tự glyph đơn lẻ ở cuối vào nội dung tin nhắn.

### Lỗi #029: Theme ảnh bị mờ trên Preview, Dynamic Island và nền cửa sổ Cài đặt (`v0.4.0`)
- **Hiện tượng lỗi:** Ngay cả khi kéo `Độ mờ nền` xuống `0px`, ảnh Theme vẫn mờ nhòe trong ô Preview, trên Dynamic Island (đặc biệt khi phóng to vùng cắt) và nền cửa sổ Cài đặt.
- **Nguyên nhân gốc rễ:**
  - `THEME_BG_MAX_DIM_PX` trong [src/theme_image.rs](src/theme_image.rs) chỉ giữ ở mức `240px`, khiến ảnh bị nén quá thấp trước khi phóng ra `424–1040 DIP` (hoặc nhỏ hơn nữa khi zoom `2.5x`).
  - Mặc định `theme_blur_px = 14` quá mờ ngay khi bật ảnh mới, đồng thời trong `draw_pill_shell` ([src/renderer/mod.rs](src/renderer/mod.rs)), nền `bg` bị bỏ qua khi `has_backdrop == true` làm `10%` Acrylic mờ lọt qua ảnh `0.90`, cộng thêm `ambient_glow_brush` (`0.92`) và `glass_sheen` (`1.0`) phủ sương trắng lên ảnh.
- **Cách sửa:** Nâng `THEME_BG_MAX_DIM_PX` lên `1024px`, viết lại `box_blur_bgra` bằng cửa sổ trượt `O(w * h)` để kéo độ mờ mượt ở ảnh lớn, đặt mặc định `theme_blur_px = 0`, vẽ nền `bg` kín dưới ảnh Theme và giảm `glow_scale` xuống `0.24` / `glass_sheen` xuống `0.36`, đồng thời giữ lớp đọc chữ `glass_fill * 0.28` + tăng `text_shadow` alpha từ `0.56` lên `0.78` ([src/renderer/theme.rs](src/renderer/theme.rs)).
- **Cách phòng tránh:** Ảnh nền dùng cho bề mặt lớn/cắt zoom phải giải mã ít nhất `1024px` (dùng thuật toán lọc tuyến tính `O(w * h)` nếu có xử lý CPU), không để Acrylic mờ phía dưới hay radial glow đục phủ đè lên ảnh nền sắc nét.

### Lỗi #030: Ảnh nền Theme hở viền 0.5 DIP ở các cạnh và góc bo tròn trên Island, Preview và Cài đặt (`v0.4.0`)
- **Hiện tượng lỗi:** Khi bật ảnh nền Theme, phần ảnh không chạm sát hết mép bo tròn của viên thuốc Dynamic Island, các ô xem trước và viền ngoài cửa sổ Cài đặt, để lộ khe viền tối ở góc bo tròn.
- **Nguyên nhân gốc rễ:**
  - `draw_pill_shell` ([src/renderer/mod.rs](src/renderer/mod.rs)) dùng chung hình chữ nhật bo tròn `rounded` đã thụt vào `+0.5 DIP` cả 4 cạnh (nhưng vẫn giữ nguyên bán kính `corner_radius`) để vừa tô nền/ảnh vừa kẻ viền; đồng thời `glass_edge_shadow` kẻ nét dày `2.0 DIP` đè tối lên mép bo tròn của ảnh. Tương tự, `draw_detached_settings` ([src/renderer/settings_views.rs](src/renderer/settings_views.rs)) cũng tô `shell` thụt `+0.5 DIP`.
  - Ngoài ra, `compute_cover_crop_rect_with_focus` và `config.rs` trước đó kẹp `theme_zoom_pct` từ `100..=250`, chưa hỗ trợ thu nhỏ `< 100%` kèm mask bo tròn khi ảnh nhỏ hơn khung.
- **Cách sửa:** Tách riêng `fill_rounded` / `fill_shell` phủ trọn biên ngoài (`0..width`, `0..height`, đúng `corner_radius`) cho mọi lớp tô nền/ảnh Theme và giữ `rounded` / `shell` thụt `+0.55` / `+0.5` chỉ để kẻ nét viền ngoài; bỏ `glass_edge_shadow` dày `2.0 DIP` khi dùng ảnh Theme. Mở rộng dải zoom xuống `25%..=250%` trong [src/config.rs](src/config.rs), [src/renderer/theme.rs](src/renderer/theme.rs), [src/renderer/mod.rs](src/renderer/mod.rs) (`fill_rounded_custom_theme` dùng `CreateRoundedRectangleGeometry` + `PushLayer` khi zoom `< 100%`), [src/window/input.rs](src/window/input.rs) và [src/window/settings_win.rs](src/window/settings_win.rs).
- **Cách phòng tránh:** Luôn tách hình học tô nền (`fill_rounded`, full bounds) khỏi hình học kẻ viền (`stroke_rounded`, inset `0.5 DIP` với `radius - 0.5`), không dùng chung 1 rect thụt lùi cho tô ảnh tràn viền.

### Lỗi #031: Thanh trượt Cài đặt khó bấm kéo vì vùng nhận chuột chỉ cao `5 DIP` (`v0.4.0`)
- **Hiện tượng lỗi:** Các thanh trượt trong tab Theme ảnh (`Độ mờ nền`, `Lớp phủ tối`, `Căn ngang`, `Căn dọc`, `Thu phóng`) rất khó bấm trúng và kéo; bấm lệch vài pixel trên/dưới thanh mảnh hoặc ngay trên viền núm tròn thì không kéo được.
- **Nguyên nhân gốc rễ:** `settings_slider_track_rect` ([src/state/hitboxes.rs](src/state/hitboxes.rs)) trả về rãnh vẽ mảnh cao `5.0 DIP`, và `handle_settings_lbutton_down` ([src/window/settings_win.rs](src/window/settings_win.rs)) kiểm tra va chạm bằng `timeline_seek_hit_bounds(track)` — hàm này chỉ nới chiều ngang (`±14 DIP`) chứ không nới chiều dọc (`top..bottom` vẫn là `5 DIP`).
- **Cách sửa:** Bổ sung `settings_slider_hit_bounds(card)` trải dọc toàn bộ chiều cao thẻ (`32–34 DIP`) và nới ngang `±18 DIP` hai đầu track tại [src/state/hitboxes.rs](src/state/hitboxes.rs); tăng bán kính núm kéo (`5.8`/`7.2 DIP`) ở [src/renderer/settings_views.rs](src/renderer/settings_views.rs); hỗ trợ lăn chuột chỉnh tinh trên thanh trượt đang trỏ chuột ở [src/window/settings_win.rs](src/window/settings_win.rs); kiểm thử bấm lệch `5 DIP` lên trên rãnh tại [src/window/tests.rs](src/window/tests.rs).
- **Cách phòng tránh:** Không bao giờ dùng trực tiếp bounding box vẽ đường rãnh mảnh (`5 DIP`) làm vùng nhận chuột kéo thanh trượt; luôn mở rộng vùng hit-test dọc bằng toàn bộ chiều cao hàng điều khiển.

### Lỗi #032: Thanh tiêu đề cửa sổ Cài đặt vẽ ô vuông màu thay cho icon app (`v0.4.0`)
- **Hiện tượng lỗi:** Góc trên bên trái cửa sổ Cài đặt chỉ hiện một ô vuông bo góc màu nhấn (`sys_accent`) thay vì icon ứng dụng (`assets/app.ico`), đồng thời tab `Cập nhật` lặp số phiên bản 3 lần và hiện nút `"Cập nhật ngay"` ngay cả khi đã là bản mới nhất.
- **Nguyên nhân gốc rễ:** `draw_settings_titlebar_and_sidebar` ([src/renderer/settings_views.rs](src/renderer/settings_views.rs)) vẽ placeholder `FillRoundedRectangle(&badge, &sys_accent)` khi khởi tạo cửa sổ Cài đặt mà chưa nạp resource icon nhúng vào Direct2D; `fill_settings_update_tab` và `draw_tab_update` chưa ẩn `InstallAvailableUpdate` theo `available_update.is_some()`.
- **Cách sửa:** Nạp trực tiếp `IDI_APP_ICON` (`48x48`) bằng `LoadImageW` + `IWICImagingFactory::CreateBitmapFromHICON` trong `load_embedded_app_icon()` ([src/theme_image.rs](src/theme_image.rs)) lên `app_icon_brush` ([src/renderer/mod.rs](src/renderer/mod.rs)) để vẽ đúng icon thật (0 KB dung lượng thêm); thêm `has_available_update` vào `DetachedSettingsState` ([src/state/mod.rs](src/state/mod.rs)) để ẩn `InstallAvailableUpdate` khi chưa có bản mới, giữ `v0.4.0` xuất hiện đúng 1 lần trên thanh tiêu đề và `"Đã mới nhất"` đúng 1 lần trong thẻ trạng thái.
- **Cách phòng tránh:** Với icon nhúng sẵn trong PE resource (`IDI_APP_ICON`), nạp qua `CreateBitmapFromHICON` vào Direct2D khi tạo renderer để đồng bộ tuyệt đối với Taskbar/Tray mà không phình tệp thực thi.

### Lỗi #033: Tab `Thông báo` thiếu icon ứng dụng và nhiều app UWP/MSIX bị hiển thị tên `"App"` (`v0.4.0`)
- **Hiện tượng lỗi:** Khi mở tab `Thông báo` trong cửa sổ Cài đặt, toàn bộ cột icon bên trái danh sách ứng dụng chỉ hiện ô vuông xám trống; nhiều ứng dụng UWP/MSIX hiện tên `"App"` thay vì tên ứng dụng thật.
- **Nguyên nhân gốc rễ:**
  - `KnownNotifyApp` ([src/notifications.rs](src/notifications.rs)) chỉ giữ `aumid` và `display_name`, chưa truy vấn `HandlerAssets('IconUri')` và chưa gọi `extract_app_icon` khi đọc danh sách từ `wpndatabase.db`; icon chỉ được nạp lúc có thông báo bay tới, và giới hạn `notif_icons` ở [src/renderer/mod.rs](src/renderer/mod.rs) chỉ là `16` (nhỏ hơn danh sách `28–32` app).
  - Các gói Store có AUMID dạng `<PackageFamilyName>!App` không có `DisplayName` trong `HandlerAssets` bị `friendly_source_name` tách lấy hậu tố `"App"`.
- **Cách sửa:** Bổ sung `icon: Option<DecodedArtwork>` vào `KnownNotifyApp`, đọc thêm `IconUri` (hỗ trợ cả `file:///...`), nạp sẵn icon qua `extract_app_icon` và tra tên hiển thị chuẩn qua `IShellItem::GetDisplayName(SIGDN_NORMALDISPLAY)` trên `shell:AppsFolder\<aumid>` khi `display_name` còn là `"App"` hoặc ID dạng dấu chấm; tăng `MAX_APP_ICON_CACHE` và `notif_icons` lên `36`; vẽ chữ cái đầu có khung nhấn làm fallback nếu ứng dụng hệ thống không cấp icon tại [src/renderer/settings_views.rs](src/renderer/settings_views.rs).
- **Cách phòng tránh:** Nạp sẵn icon và tên hiển thị chuẩn từ Shell ngay trong bước `query_known_apps` trên luồng nền, và đặt sức chứa cache icon renderer lớn hơn hoặc bằng số app tối đa trong danh sách Cài đặt.

### Lỗi #034: Crash `0xc0000005` do thứ tự giải phóng COM `wic` sau `CoUninitialize` khi chạy đơn lẻ test `theme_image`
- **Hiện tượng lỗi:** Khi chạy riêng kiểm thử `cargo test --locked install_and_clear_theme_copies_to_app_data_without_keeping_original_path`, tiến trình thoát bất thường với mã `0xc0000005` (`STATUS_ACCESS_VIOLATION`).
- **Nguyên nhân gốc rễ:** Trong [src/theme_image.rs](src/theme_image.rs), biến `wic: IWICImagingFactory` được khai báo cùng phạm vi ngoài với `CoInitializeEx`/`CoUninitialize`; khi hàm kết thúc, `CoUninitialize()` chạy trước rồi `wic` mới `Drop`, gọi `IUnknown::Release()` lên COM apartment/DLL đã giải phóng.
- **Cách sửa:** Dùng `ComTestGuard` (`Drop`) khai báo ở đầu hàm và bọc `wic` trong block con `{ ... }` tại [src/theme_image.rs](src/theme_image.rs) để mọi đối tượng COM được giải phóng trước `CoUninitialize()`.
- **Cách phòng tránh:** Luôn dùng RAII guard (`Drop`) khai báo đầu tiên cho `CoInitializeEx`/`OleInitialize` và đóng phạm vi mọi con trỏ COM trước khi giải phóng apartment; kiểm thử riêng lẻ từng module test sau khi chỉnh sửa.

### Lỗi #035: Nguy cơ Use-After-Free khi gọi `DestroyWindow(self.hwnd)` đồng bộ trong lúc giữ `&mut WindowController` lúc thoát ứng dụng
- **Hiện tượng lỗi:** Rà soát luồng thoát `UiAction::ExitApp` (nhất là từ nút `"Thoát ứng dụng"` trên cửa sổ Cài đặt độc lập) và `IDM_EXIT`: `shutdown_and_destroy(&mut self)` gọi trực tiếp `DestroyWindow(self.hwnd)` trong khi `settings_window_proc` / `window_proc` đang giữ `&mut WindowController` (và `execute_settings_action` còn gọi tiếp `render_settings_window_if_open()` sau nhánh `other`), khiến `WM_DESTROY` chạy `Box::from_raw(ptr)` giải phóng `WindowController` trước khi khung gọi kết thúc.
- **Nguyên nhân gốc rễ:** Gọi `DestroyWindow(self.hwnd)` đồng bộ bên trong phương thức `&mut self` thay vì hoãn việc hủy cửa sổ chính qua hàng đợi thông điệp Win32 (`WM_CLOSE`).
- **Cách sửa:** Thêm cờ `resources_released: bool` tại [src/window/mod.rs](src/window/mod.rs) để `release_resources()` chạy đúng 1 lần; đổi `shutdown_and_destroy` thành giải phóng tài nguyên rồi gửi `PostMessageW(self.hwnd, WM_CLOSE, ...)` và thêm nhánh `WM_CLOSE` trong `window_proc` gọi `DestroyWindow(hwnd)` ngoài borrow `&mut WindowController`; thoát sớm nhánh `UiAction::ExitApp` trong `execute_settings_action` tại [src/window/settings_win.rs](src/window/settings_win.rs) và bổ sung kiểm thử bước #24 tại [src/window/tests.rs](src/window/tests.rs).
- **Cách phòng tránh:** Không bao giờ gọi `DestroyWindow` cho `HWND` sở hữu `Box<Controller>` ngay trong lúc giữ `&mut Controller`; luôn dùng `PostMessageW(..., WM_CLOSE, ...)` để việc `drop(Box::from_raw)` diễn ra ở lượt thông điệp độc lập.
