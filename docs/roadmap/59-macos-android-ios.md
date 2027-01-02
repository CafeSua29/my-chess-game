# 59. Bản cho macOS, Android, iOS

**Trạng thái: XONG** 01/01/2027 (Claude Code), trừ những gì cần máy Mac hay điện thoại thật (mục "Chỉ user làm được"). Nhật ký và bảng kiểm tra: [history/59-macos-android-ios.md](../history/59-macos-android-ios.md). User yêu cầu 31/12/2026: "build hiện tại chỉ có cho linux và window, chưa có cho macs và android, ios, làm thêm cho tôi".

## Thiết kế

Giao diện chỉ nói chuyện với phần còn lại qua `window.chess` (`app/src/preload/api.d.ts`), nên mỗi nền tảng chỉ phải trả lời: ai đứng sau `window.chess`, và `chess-host` chạy ở đâu.

| | Khung | `chess-host` | Engine kèm trong gói |
|---|---|---|---|
| Windows, Linux (đã có) | Electron | process con | Fairy-Stockfish, Stockfish, Pikafish |
| macOS | Electron | process con | cả ba |
| Android | Capacitor (WebView) | process con: Android cho chạy file `lib*.so` nằm trong thư mục thư viện của app | cả ba trên chip ARM; trên x86-64 (máy ảo, giả lập) chỉ Fairy-Stockfish |
| iOS | Capacitor (WKWebView) | nằm trong app (thư viện tĩnh): iOS không cho mở process con | không có: cả ba là chương trình GPL-3 chạy riêng |

- **macOS**: hai gói `.zip`, cho Apple Silicon và Intel, build được từ Windows như bản Linux (`cargo-zigbuild`); app ký ad-hoc bằng `rcodesign`. Trên máy Mac thì electron-builder ra `.dmg`. Không ký bằng tài khoản Apple nên lần mở đầu macOS cảnh báo.
- **Mobile**: thư mục `app/src/mobile/` làm việc của main trong chính trang web: nối `window.chess` với plugin gốc `FogChess`, chạy `Online` và `LadderService`; trang mạng nằm trong một iframe ẩn, giữ CSP riêng. Android và iOS dùng chung một bản web.
- **Khóa của tài khoản** (`ladder/keys.ts`) đang dùng `node:crypto`, không có trong WebView. Đổi sang `@noble/*` cho mọi nền tảng, giữ nguyên định dạng: tài khoản, chữ ký và bản sao lưu cũ vẫn dùng được (có test so với `node:crypto`).
- **Fairy-Stockfish** không có bản phát hành cho macOS và Android: tự biên dịch từ đúng mã nguồn của phiên bản đang dùng, `SOURCE.txt` ghi rõ.
- **Màn hình điện thoại**: cửa sổ desktop tối thiểu 1000×640, điện thoại khoảng 360–430 điểm CSS bề ngang. Màn hẹp có bố cục riêng: bàn cờ ở trên, bảng điều khiển ở dưới, thanh điều hướng ở đáy.
- **iOS chỉ build được trên macOS có Xcode**: có workflow GitHub Actions cho macOS và iOS, chạy khi user push.

## Ảnh hưởng tới code

`crates/fsf`, `pikafish`, `stockfish` (`System`), `crates/host` (vòng lặp stdio thành hàm thư viện), crate mới cho iOS, `scripts/dist.mjs` và `scripts/lib/`, `app/src/main` (khóa, mạng), `app/src/mobile`, `app/android`, `app/ios`, CSS. Không đổi giao thức, luật chơi hay file lưu.

## Test bắt buộc

- `npm run check`, `host:smoke`, `e2e` như cũ.
- Khóa mới đọc được thứ `node:crypto` đã ký, đã niêm phong, và ngược lại.
- Hàm vào ra của thư viện iOS chạy được trong `cargo test`.
- `e2e/mobile.mjs`: bản web của mobile trong cửa sổ cỡ điện thoại, với `chess-host` thật.
- APK cài lên máy ảo Android, mở app, mỗi bot đi một nước.
- Gói macOS: mở lại file vừa viết, kiểm quyền file, liên kết tượng trưng, chữ ký.

## Chỉ user làm được

- Mở thử trên máy Mac thật, điện thoại Android thật, iPhone thật.
- Push để GitHub Actions build bản iOS (repo quy định agent không push).
- Tài khoản Apple Developer (ký, đưa lên App Store), khóa ký APK của riêng user.

## Để lại

- Bản iOS chưa từng được biên dịch, bản macOS chưa từng được mở: chờ user push để chạy workflow "Apple", hay một máy Mac.
- Đưa lên Google Play, App Store: chờ user có tài khoản và nói có muốn không.
- Gói Linux cho ARM: chưa ai yêu cầu.
