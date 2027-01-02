# Roadmap 59 — nhật ký

Bản cho macOS, Android, iOS.

Đặc tả: [docs/roadmap/59-macos-android-ios.md](../roadmap/59-macos-android-ios.md). App trên điện thoại hoạt động thế nào: [docs/app-mobile.md](../app-mobile.md). Build, ký, cài: [docs/dev/packaging.md](../dev/packaging.md).

## Nhật ký

- **Roadmap 59** (01/01/2027, user yêu cầu 31/12/2026: "build hiện tại chỉ có cho linux và window, chưa có cho macs và android, ios, làm thêm cho tôi"; làm sau khi các phiên khác báo xong, theo lời user "đợi nó làm xong r làm tiếp"). Không đổi luật, giao thức (v47), file lưu.
  - **Engine**: `System` của ba crate engine biết `MacOs`, `Android`; `chess-host --install-… --for darwin|android`. `scripts/lib/fsf-build.mjs` biên dịch Fairy-Stockfish cho bốn hệ không có bản chính thức.
  - **Host**: vòng lặp stdio chuyển từ `main.rs` sang `chess_host::stdio`; crate mới `chess-embed` đưa nó ra thành C ABI cho iOS.
  - **App**: phần của main dùng chung với điện thoại gom vào `main/backend.ts`; mở host là một `OpenHost` (máy tính: `host-process.ts`, điện thoại: `mobile/host.ts`); khóa tài khoản dùng `@noble/*` thay `node:crypto`, cùng định dạng.
  - **Điện thoại**: `app/src/mobile/`, `app/android/`, `app/ios/` (Capacitor 9). Android chạy host và engine như process con, iOS chạy host trong app và không có ba engine.
  - **Giao diện màn hẹp**: `styles/phone.css` và phần `@media` trong CSS của từng tính năng; Cài đặt và Ván đã lưu là trang riêng; nút đổi ngôn ngữ nằm trong Cài đặt; lỗi hiện ngay trên thanh điều hướng.
  - **Đóng gói**: `npm run dist` nhận `--mac`, `--android`, `--ios`; `scripts/lib/{mac,zip,phone,android,apk,ios}.mjs`; workflow `.github/workflows/apple.yml` (bấm tay mới chạy) cho hai file `.dmg`, app iOS trong simulator và file `.ipa`.
  - **Test**: `e2e/mobile.mjs` (trong `npm run e2e`), `e2e/android.mjs` (`npm run e2e:android`), `npm run e2e:ios`, test của `chess-embed`, `keys.test.ts`.
- **Lỗi tìm ra nhờ chạy trên Android** (máy ảo Android 14), bản giả lập trong Electron không thấy:
  - App kẹt ở "Đang kết nối engine": Capacitor xóa listener của trang khi Android báo `onPageStarted`, có lần báo sau khi trang đã đăng ký. Nay lời gọi đầu tiên của trang (`environment`) chỉ được trả lời sau lúc đó.
  - Trang chủ mất phần đầu trên WebView cũ (Chromium 113): `justify-content: safe center` có từ bản 115. Nay canh giữa bằng lề tự động.
  - Thông báo lỗi nằm dưới cùng một trang dài hơn màn hình, bấm mà không thấy gì. Nay nó bám trên thanh điều hướng.
  - Trình dịch ARM của máy ảo treo tiến trình con khi host mở engine. APK nay có thêm bản `x86_64`.
- **Lời ghi nguồn của Stockfish dài thêm** (macOS, Android), nên bản trong `engines/stockfish/` cài trước ngày này bị coi là bản cũ: `check` bỏ qua test của nó, `host:smoke` hỏng. Chạy `npm run setup:stockfish` một lần trên mỗi máy phát triển.

## Kiểm tra khi xong

| Lệnh | Kết quả (01/01/2027, Windows 10) |
|---|---|
| `npm run check` | qua cả 8 bước trong 919 giây: 1 486 test Rust, 577 test vitest (45 file). Test Stockfish bị bỏ qua ở lần này (dòng về lời ghi nguồn ở trên); cài lại rồi chạy bù với `FOG_CHESS_STOCKFISH_REQUIRED=1`: `chess-stockfish` 19 test, `chess-host --test stockfish` 6 test, đều qua |
| `npm run host:smoke` | qua trong 10 giây (giao thức 47) |
| e2e | cả 11 file qua: `mobile` bằng `npm run e2e -- mobile`, 10 file kia chạy hai luồng cạnh nhau trên cùng bản build |
| `app/e2e/android.mjs` (bản debug, máy ảo Android 14 x86_64) | 6 bước qua, khoảng 50 giây; hai lần liền sau lần sửa cuối |
| `npm run dist -- --win --linux --mac --android` | qua, khoảng 13 phút: `-setup.exe` 236,1 MB, `.AppImage` 249,0 MB, `-amd64.deb` 260,3 MB, `-mac-arm64.zip` 259,3 MB, `-mac-x64.zip` 264,0 MB, `-android.apk` 150,0 MB. `packaged.mjs` mở bản Windows và chơi với bốn bot |
| APK phát hành (mã đã thu gọn) trên máy ảo, bấm bằng `adb shell input` | mở được, đi một nước với `alphabeta`, nút Back mở menu, log không có lỗi |
| `cargo clippy --target aarch64-apple-ios -p chess-embed` | qua: phần Rust của bản iOS biên dịch được |

Một lần chạy `android.mjs` hỏng vì cú chạm của bài test bị coi là giữ lâu (nó đợi trang trả lời rồi mới nhấc ngón); đã sửa `tap` ở `e2e/phone/launch.mjs`.

**Chưa kiểm**: hai gói macOS trên máy Mac (chỉ đọc lại file zip); phần Swift và dự án Xcode của iOS (chưa từng biên dịch), workflow "Apple" (chưa từng chạy); Stockfish, Pikafish và bản ARM của host trên điện thoại thật (máy ảo chỉ chạy bản `x86_64`; bản ARM mới chạy qua trình dịch của nó); hai gói Linux của lần này chưa mở lại trong máy ảo Ubuntu.

## Quyết định

- **Android và iOS dùng Capacitor, chung một giao diện với máy tính** (Claude chọn). Viết lại giao diện bằng ngôn ngữ của từng hệ thì phải giữ ba bản cho hơn 30 trang. Tauri cũng chạy được trên điện thoại, nhưng bản máy tính đang là Electron; đổi khung của cả app là một việc khác.
- **iOS không có Fairy-Stockfish, Stockfish, Pikafish.** iOS không cho mở chương trình khác; nhúng chúng vào app thì cả app phải theo GPL-3 và Pikafish cấm dùng thương mại. `alphabeta` vẫn đủ 6 mức.
- **Khóa tài khoản trên điện thoại không niêm phong** bằng khóa của hệ điều hành: file nằm trong vùng riêng của app, app khác không đọc được, và không vào bản sao lưu của Google.
- **Không có Mac thì build bằng GitHub Actions**, bấm tay mới chạy: repo quy định agent không push, và phút chạy máy Mac của repo riêng tư bị tính tiền gấp 10.
- **Một file APK cho cả hai loại chip**, thay vì hai file: người chơi không phải biết máy mình dùng chip gì.
- **Bản macOS ký ad-hoc**, vì chưa có tài khoản Apple Developer: chạy được, nhưng lần mở đầu macOS chặn.

## Cách hiểu của Claude (đổi được)

1. "macs" là cả Mac chip Apple lẫn Intel, từ macOS 13; mỗi loại một file.
2. Android từ bản 8, iOS từ bản 16.
3. Bản điện thoại có đủ mọi phần của bản máy tính (Phiêu lưu, phòng học, xếp hạng, online), không cắt bớt.
4. Chưa đưa lên App Store hay Google Play: user mới yêu cầu bản build.

## Chơi thử bằng tay và việc chỉ user làm được

- **Điện thoại Android thật**: cài `FogChess-<phiên bản>-android.apk`, chơi một ván với `stockfish` và một ván cờ tướng với `pikafish` (hai bot này chưa chạy thử được, máy ảo không chạy nổi chúng), vào phòng với máy tính qua 4G.
- **Máy Mac thật**: giải nén file `.zip`, mở theo README, đi một nước với mỗi bot.
- **iOS**: push repo, chạy workflow "Apple"; xem ảnh `started.png`. Code Swift chưa từng được biên dịch, nên lần đầu có thể phải sửa: gửi log cho Claude.
- **Ký**: tài khoản Apple Developer (99 USD một năm) cho macOS và iOS; khóa ký APK riêng, giữ kỹ, nếu muốn phát hành lâu dài.

