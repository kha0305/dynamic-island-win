<h1 align="center">Win Dynamic Island</h1>

<p align="center">
  Thanh viên thuốc <code>Dynamic Island</code> gọn nhẹ cho <code>Windows 11</code> viết thuần bằng <code>Rust</code><br/>
  với kính mờ <code>WinRT Liquid Glass</code>, <code>Direct2D</code>, điều khiển nhạc, HUD hệ thống và khay kéo thả tệp OLE.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Nền%20tảng-Windows%2011%20x64-0078D4" alt="Windows 11 x64" />
  <img src="https://img.shields.io/badge/Rust-Thuần%20Native-DEA584" alt="Thuần Rust" />
  <a href="https://github.com/kha0305/dynamic-island-win/releases/latest"><img src="https://img.shields.io/github/v/release/kha0305/dynamic-island-win?label=Phiên%20bản&color=2563EB" alt="Phiên bản mới nhất" /></a>
  <img src="https://img.shields.io/badge/CPU%20khi%20rảnh-0%25-22C55E" alt="0% CPU khi rảnh" />
  <a href="#chính-sách-ký-mã-nguồn"><img src="https://img.shields.io/badge/Ký%20số-SignPath-6366F1" alt="SignPath Foundation" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Giấy%20phép-MIT-EAB308" alt="Giấy phép MIT" /></a>
</p>

<p align="center">
  <a href="README.md">English</a> •
  <a href="#tính-năng">Tính năng</a> •
  <a href="#tải-về-và-cài-đặt">Tải về và Cài đặt</a> •
  <a href="#tự-biên-dịch-từ-mã-nguồn">Tự biên dịch</a> •
  <a href="#chính-sách-ký-mã-nguồn">Chính sách ký mã nguồn</a> •
  <a href="SECURITY.md">Bảo mật</a>
</p>

---

## Tổng quan nhanh

| Hạng mục | Chi tiết |
| :--- | :--- |
| **Hệ điều hành** | Windows 11 x64 (`v0.4.1`) |
| **Công nghệ** | Thuần Rust + crate `windows` (`+crt-static`, không cần Visual C++ Redistributable) |
| **Hiệu năng** | `0%` CPU khi rảnh, đồng bộ nhịp `DwmFlush` 144Hz, ưu tiên iGPU (`DXGI_GPU_PREFERENCE_MINIMUM_POWER`) |
| **Đóng gói** | Bản cài đặt chuẩn (`WinDynamicIsland-Setup.exe`) và bản Portable (`WinDynamicIsland-win64.zip`) |
| **Giấy phép** | [MIT License](LICENSE) |

---

## Tính năng

### Giao diện và Chuyển động
- **Hiệu ứng kính Liquid Glass thời gian thực:** Dùng `HostBackdropBrush` (`CLSID_D2D1Saturation` + `CLSID_D2D1GaussianBlur`) đồng bộ nguyên tử với `CompositionDrawingSurface`, lớp kính khói chống lóa trên nền trắng và tự phối sắc màu theo ảnh bìa hoặc ảnh Theme.
- **Tab-Safe Notch & Lò xo 144Hz:** Thu gọn về dải mảnh `152 x 16` DIP sát mép trên không chắn thanh tab trình duyệt, tự ẩn khi chơi game/xem video toàn màn hình và ngủ `0%` CPU khi đứng yên.
- **Cửa sổ Cài đặt Liquid Glass độc lập (7 Tab):** Mở gọn ở `1040 x 680` DIP (`Hiển thị`, `HUD & Âm thanh`, `Thông báo`, `Khay tệp`, `Theme ảnh`, `Anti & Hệ thống`, `Cập nhật`), hỗ trợ chọn ảnh nền `.jpg`/`.png`, cắt thu phóng (`25%..=250%`), chỉnh độ mờ (`0..=28px`) và lớp phủ tối (`0%..=100%`).

### Nhạc, HUD và Tiện ích
- **Điều khiển nhạc đa phiên (GSMTC):** Chuyển nhanh giữa nhiều nguồn phát (`Tự động theo máy` / `Chọn tay`), hiển thị ảnh bìa tròn, kéo tua Timeline mượt (`SetCapture`), nút chọn nhanh thiết bị phát (`Loa` / `Tai nghe` / `Bluetooth`) và sóng nhạc động.
- **HUD Hệ thống:** Cuộn chuột chỉnh âm lượng trực tiếp trên Island, hiển thị HUD cắm/rút sạc, pin yếu, kết nối Bluetooth (kèm `% pin`), tai nghe và thiết bị USB (gộp theo `ContainerId`), đổi nhanh thiết bị phát qua `IPolicyConfig`.
- **Thông báo ứng dụng đa kênh:** Kết hợp đọc `wpndatabase.db` + WAL (`winsqlite3.dll`) với `SetWinEventHook` + `IUIAutomation`, nạp sẵn icon ứng dụng thật (`IShellItem`), lọc từng app và quét tới `160` ứng dụng đã cài.
- **Khay tệp thông minh (`336` DIP):** Kéo thả OLE hai chiều (`CF_HDROP`), tùy chọn đặt bên trái hoặc phải đảo, đếm đệ quy số tệp và dung lượng thư mục trên luồng nền (bỏ qua symlink/junction), chọn nhiều tệp, nhấp đúp mở nhanh và không bao giờ xóa tệp gốc trên đĩa.
- **Theo dõi phiên làm việc Anti (10 trạng thái):** Theo dõi `agy CLI`, `Anti IDE`, `Anti App` qua `--anti-hook` và `transcript.jsonl`, hỗ trợ hiển thị song song hai phiên và chuyển nhanh cửa sổ.

---

## Tải về và Cài đặt

Tải bản phát hành mới nhất tại [GitHub Releases](https://github.com/kha0305/dynamic-island-win/releases):

1. **Bản cài đặt chuẩn (Khuyên dùng):** Chạy `WinDynamicIsland-Setup.exe` để cài vào `%LOCALAPPDATA%\Programs\WinDynamicIsland`, tạo lối tắt và hỗ trợ gỡ cài đặt chuẩn trong Windows Settings.
2. **Bản Portable:** Giải nén `WinDynamicIsland-win64.zip` vào thư mục cố định và chạy `win-dynamic-island.exe`.
3. **Cập nhật tự động:** Nhấp chuột phải vào biểu tượng khay hệ thống chọn **Kiểm tra cập nhật** (hoặc mở tab **Cập nhật**) để tải bản mới qua HTTPS có xác thực `SHA-256`.

---

## Cấu trúc mã nguồn

| Đường dẫn | Nhiệm vụ chính |
| :--- | :--- |
| `src/main.rs` | Điểm khởi chạy, `--anti-hook`, `--uninstall`, khóa đơn tiến trình, `OleInitialize` |
| `src/window/` | Cửa sổ chính, cửa sổ Cài đặt độc lập (`settings_win.rs`), `CombineRgn`, định tuyến sự kiện |
| `src/state/` | Máy trạng thái, vật lý lò xo (`animator.rs`), hình học và vùng chạm (hitbox) |
| `src/renderer/` | Lớp vẽ Direct2D / DirectWrite / WinRT `CompositionDrawingSurface` |
| `src/hud/` | Giám sát âm lượng WASAPI, nguồn điện/pin, thiết bị Bluetooth/USB, `IPolicyConfig` |
| `src/media.rs` | Luồng nền GSMTC, giải mã ảnh bìa WIC và tua nhạc |
| `src/notifications.rs` | Giám sát thông báo đa kênh (`wpndatabase.db` + UIA) và quét ứng dụng |
| `src/shelf.rs` | Trạng thái Khay tệp, `ShelfCountWorker` đếm thư mục nền, kéo thả OLE `CF_HDROP` |
| `src/anti.rs` | Tích hợp Hook Anti, đọc đuôi `transcript.jsonl`, theo dõi thư mục nền |
| `src/theme_image.rs` | Xử lý ảnh Theme `1024px`, làm mờ tuyến tính, nạp icon ứng dụng nhúng |
| `src/install.rs`, `src/bin/setup.rs` | Trình cài đặt, tạo lối tắt COM và gỡ cài đặt |
| `src/updater.rs`, `src/json_mini.rs` | Cập nhật `WinHTTP`, phân tích JSON không phụ thuộc, băm `SHA-256` thuần Rust |
| `src/vsync.rs`, `src/watcher.rs`, `src/tray.rs`, `src/config.rs` | Nhịp `DwmFlush`, phát hiện Fullscreen/đa màn hình, khay hệ thống, `config.ini` |

---

## Tự biên dịch từ mã nguồn

Yêu cầu bộ công cụ Rust MSVC (`x86_64-pc-windows-msvc`):

```powershell
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked --bin win-dynamic-island
$env:WDI_SETUP_PAYLOAD = (Resolve-Path target\release\win-dynamic-island.exe).Path
cargo build --release --locked --bin win-dynamic-island-setup
```

Tệp thành phẩm nằm tại `target\release\win-dynamic-island.exe` và `target\release\win-dynamic-island-setup.exe`.

---

## Chính sách ký mã nguồn

Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

- **Phạm vi ký số:** Chỉ ký các bản phát hành Windows chính thức biên dịch trực tiếp từ mã nguồn qua GitHub Actions (`.github/workflows/release.yml`), gồm `win-dynamic-island.exe` và `WinDynamicIsland-Setup.exe`. Không ký bản dựng cục bộ hoặc pull request chưa hợp nhất.
- **Vai trò:**
  - **Committers & Reviewers:** `@kha0305` (duy trì mã nguồn và kiểm duyệt thay đổi vào nhánh `main`).
  - **Approvers:** `@kha0305` (phê duyệt thủ công từng yêu cầu ký phát hành trên SignPath với xác thực MFA).
- **Kiểm tra chữ ký:**
  ```powershell
  Get-AuthenticodeSignature .\WinDynamicIsland-Setup.exe | Format-List Status, SignerCertificate
  ```
  Báo lỗi sai lệch chữ ký hoặc tệp bất thường qua [SECURITY.md](SECURITY.md) hoặc [GitHub Issues](https://github.com/kha0305/dynamic-island-win/issues).

---

## Quyền riêng tư

Win Dynamic Island chạy hoàn toàn cục bộ trên Windows, không thu thập dữ liệu đo từ xa (telemetry) và không gửi dữ liệu cá nhân ra máy chủ ngoài. Kết nối mạng duy nhất là yêu cầu HTTPS tùy chọn do người dùng kích hoạt tới GitHub Releases (`WinHTTP`) để kiểm tra và tải bản cập nhật có xác thực `SHA-256`.

---

## Giấy phép

Phát hành theo [MIT License](LICENSE).
