# WIN DYNAMIC ISLAND (WINDOWS 11 + RUST)

Thanh viên thuốc thông minh (Dynamic Island) gọn nhẹ viết thuần bằng **Rust + Win32 / Direct2D / WinRT Composition** cho Windows 11.

> **English Overview:** Win Dynamic Island is a lightweight, native open-source Dynamic Island utility for Windows 11 written in Rust (`Win32`, `Direct2D`, `DirectWrite`, `WinRT Composition`). It provides live media controls (GSMTC), volume/battery/Bluetooth HUDs, multi-channel app notifications, an OLE drag-and-drop file shelf, and a 7-tab Liquid Glass settings window with zero idle CPU usage and hybrid-GPU power efficiency.

## Tính năng chính (`v0.4.1`)
- **Hiệu ứng kính Liquid Glass thời gian thực:** Sử dụng `Windows::UI::Composition` (`HostBackdropBrush` qua chuỗi `CLSID_D2D1Saturation` + `CLSID_D2D1GaussianBlur`) kết hợp `CompositionDrawingSurface` đồng pha, lớp kính khói chống lóa và tự đồng bộ sắc màu + điểm nhấn theo ảnh bìa hoặc ảnh Theme.
- **Cửa sổ Cài đặt Liquid Glass độc lập (7 Tab):** Mở vừa đủ (`1040 x 680` DIP, phóng to `Maximize` giữ nguyên Taskbar, `Esc` / `X` / chuột phải đảo để bật-tắt nhanh) gồm 7 tab: `Hiển thị`, `HUD & Âm thanh`, `Thông báo`, `Khay tệp`, `Theme ảnh`, `Anti & Hệ thống` (kèm khu xem trước 10 trạng thái Anti) và `Cập nhật`.
- **Theme ảnh tự chọn & Cắt thu phóng trực quan:** Hỗ trợ chọn ảnh `.jpg`/`.png` (giải mã `1024px`, làm mờ `O(w * h)`, thu phóng `25%..=250%`, kéo chọn vùng cắt, độ mờ `0..=28px`, lớp phủ tối `0%..=100%`), phủ kín mép bo tròn trên đảo chính, cửa sổ Cài đặt và tùy chọn đồng bộ sang Khay tệp, kèm khung xem trước 6 dạng giao diện.
- **Điều khiển nhạc đa phiên (GSMTC) & Icon thiết bị âm thanh:** Hỗ trợ chuyển nhanh nhiều phiên phát nhạc (`Tự động theo máy` / `Chọn tay`), chế độ `Compact` (`338 x 40 DIP`) hiển thị ảnh bìa tròn, thanh tiến độ, icon thiết bị âm thanh (`Loa` / `Tai nghe` / `Bluetooth`, bấm mở nhanh danh sách chọn) và sóng nhạc; chế độ `Expanded` có thanh kéo trượt Timeline mượt (`SetCapture`).
- **Thông báo ứng dụng theo skin & Quét app trên máy:** Đọc đa kênh Windows Notification (`wpndatabase.db` + WAL snapshot qua `winsqlite3.dll`) kết hợp `SetWinEventHook(EVENT_OBJECT_SHOW)` + `IUIAutomation` (hỗ trợ banner và popup ứng dụng chat), nạp sẵn icon + tên thật (`IShellItem`), lọc từng ứng dụng và nút `Quét app trên máy` (tới `160` ứng dụng Desktop & Store).
- **Tab-Safe Notch & Chuyển động lò xo 144Hz:** Thu gọn về dải Notch mảnh `152 x 16 DIP` bám mép `y = 0` không chắn tab trình duyệt, đồng bộ nhịp `DwmFlush` và ngủ `0%` CPU khi đứng yên.
- **HUD Âm lượng, Pin / Sạc, Bluetooth (`% pin`) & Thiết bị ngoại vi:** Hiển thị HUD tức thời khi đổi âm lượng, cắm/rút sạc, kết nối/ngắt thiết bị Bluetooth (kèm `% pin`), cắm/rút tai nghe hoặc USB/ngoại vi (gộp theo `ContainerId`); cuộn chuột chỉnh loa trực tiếp trên Island và chuyển nhanh thiết bị phát qua `IPolicyConfig`.
- **Khay tệp thông minh (`336 DIP`) & Đếm đệ quy thư mục:** Khay kéo thả OLE hai chiều (`CF_HDROP`) hỗ trợ đặt bên phải/trái đảo (tự dời viên Anti phụ sang phía đối diện), đếm đệ quy số tệp + dung lượng thư mục trên luồng nền (`"Đang đếm..."` -> `"{N} tệp · {dung lượng}"`, ngưỡng `10.000+`, bỏ qua symlink/junction), tickbox chọn tệp + `Delete All`, nhấp đúp mở tệp/thư mục, tự ẩn khi trống, tự đóng/dọn sau khi kéo ra và dọn khay khi thoát app.
- **Theo dõi Anti 10 trạng thái (`agy CLI`, `Anti IDE`, `Anti App`):** Nhận diện nguồn độc lập đường dẫn cài đặt, theo dõi đồng thời Hook `--anti-hook` và `transcript.jsonl`, hiển thị đa phiên (viên chính ở giữa, viên phụ kính mờ `232 x 40 DIP` đối diện Khay), `AntiExpanded` (`Mở cửa sổ`, `Ẩn nhanh`, `Cài đặt`) và viền nhấn vàng/đỏ khi `Đang chờ duyệt` hoặc `Bị lỗi`.
- **Tối ưu Laptop Hybrid GPU & Hai gói phân phối:** Ưu tiên GPU tích hợp (`DXGI_GPU_PREFERENCE_MINIMUM_POWER`), tự ẩn khi Fullscreen, liên kết tĩnh CRT (`+crt-static`) qua cả `WinDynamicIsland-Setup.exe` lẫn bản Portable `WinDynamicIsland-win64.zip`, và tự cập nhật qua `WinHTTP` + `SHA-256`.

## Cấu trúc thư mục
- `assets/app.ico` & `build.rs` — Biểu tượng đa kích thước Liquid Glass và trình nhúng tài nguyên PE thuần Rust (Icon, Version, Manifest).
- `src/main.rs` — Điểm khởi chạy, cổng `--anti-hook`, `--uninstall`, retry khởi tạo lúc logon, khóa đơn tiến trình (`Local\WinDynamicIslandSingleInstanceMutex`) và `OleInitialize`.
- `src/install.rs` & `src/bin/setup.rs` — Trình cài đặt `WinDynamicIsland-Setup.exe`, tạo Shortcut COM và gỡ cài đặt sạch sẽ.
- `src/anti.rs` — Miền dữ liệu 10 trạng thái Anti, quản lý Global Hook an toàn và luồng `ReadDirectoryChangesW`.
- `src/notifications.rs` — Theo dõi thông báo đa kênh (`wpndatabase.db` + UIA banner), trích xuất icon/skin và quét `shell:AppsFolder`.
- `src/theme_image.rs` — Nạp ảnh Theme `1024px`, làm mờ tuyến tính `O(w * h)` và nạp icon ứng dụng nhúng.
- `src/shelf.rs` — Trạng thái Khay tệp, `ShelfCountWorker` đếm thư mục nền và OLE Drag-Drop hai chiều (`CF_HDROP`).
- `src/json_mini.rs` — Bộ phân tích JSON gọn không phụ thuộc và `sha256_hex`.
- `src/window/` — Cửa sổ chính, cửa sổ Cài đặt độc lập (`settings_win.rs`), xử lý `CombineRgn`, `WM_NCHITTEST` và sự kiện (`mod`, `modes`, `input`, `workers`, `settings_win`, `tests`).
- `src/state/` — Trạng thái Island, mô hình lò xo, hình học Dynamic + Shelf + Settings và hitbox (`mod`, `animator`, `hitboxes`, `tests`).
- `src/renderer/` — Tầng vẽ Direct2D / DirectWrite / WinRT `CompositionDrawingSurface` (`mod`, `compositor`, `theme`, `theme_preview`, `media_views`, `expanded_view`, `hud_views`, `notification_view`, `settings_views`, `anti_view`, `shelf_view`, `tests`).
- `src/hud/` — Giám sát âm lượng WASAPI, trạng thái nguồn điện/pin, thiết bị Bluetooth (`% pin`) / USB / ngoại vi (`device.rs`) và chuyển thiết bị phát qua `IPolicyConfig` (`mod`, `device`, `policy_config`, `power`, `tests`).
- `src/media.rs` — Lắng nghe GSMTC bất đồng bộ, giải mã ảnh bìa WIC và tua nhạc.
- `src/updater.rs` — Kiểm tra và tự cập nhật qua HTTPS `WinHTTP` + kiểm tra SHA-256.
- `src/vsync.rs` — Bộ phát nhịp `DwmFlush` tiết kiệm CPU.
- `src/watcher.rs` — Phát hiện ứng dụng toàn màn hình, cửa sổ Anti foreground và đa màn hình DPI v2.
- `src/tray.rs` & `src/config.rs` — Khay hệ thống, lưu cấu hình (`%LOCALAPPDATA%\WinDynamicIsland\config.ini`) và Autostart.
- `.github/workflows/release.yml` — Quy trình GitHub Actions tự động biên dịch bản phát hành khi đẩy tag `v*`.

## Tự biên dịch từ mã nguồn
Yêu cầu công cụ Rust MSVC (`x86_64-pc-windows-msvc`):

```powershell
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked --bin win-dynamic-island
$env:WDI_SETUP_PAYLOAD = (Resolve-Path target\release\win-dynamic-island.exe).Path
cargo build --release --locked --bin win-dynamic-island-setup
```

Thành phẩm bản phát hành nằm tại `target\release\win-dynamic-island.exe` và `target\release\win-dynamic-island-setup.exe`.

## Giấy phép (License)
Dự án được phát hành theo giấy phép mã nguồn mở **MIT** (xem chi tiết tại [LICENSE](LICENSE)).

## Code Signing Policy
Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- **Scope (Phạm vi ký số):** Only official Windows release binaries built directly from source code via GitHub Actions (`.github/workflows/release.yml`) are signed: `win-dynamic-island.exe` and `WinDynamicIsland-Setup.exe`. Local developer builds and unmerged pull-request builds are never signed.
- **Team Roles & Responsibilities (Vai trò và trách nhiệm):**
  - **Committers & Reviewers:** `@kha0305` (maintains source code and reviews changes before merging to `main`).
  - **Approvers:** `@kha0305` (manually reviews and approves release signing requests on SignPath with MFA enabled).
- **Verification & Reporting (Kiểm tra chữ ký và báo lỗi):** Verify official signed binaries via PowerShell:
  ```powershell
  Get-AuthenticodeSignature .\WinDynamicIsland-Setup.exe | Format-List Status, SignerCertificate
  ```
  See [SECURITY.md](SECURITY.md) or open an issue at [GitHub Issues](https://github.com/kha0305/dynamic-island-win/issues) to report suspicious or tampered binaries.

## Privacy Policy
Win Dynamic Island runs locally on Windows, collects zero telemetry, and does not transmit private user data to external servers. The only network activity is an optional user-initiated HTTPS request to GitHub Releases (`WinHTTP`) to check for and download updates verified by `SHA-256` checksums.

