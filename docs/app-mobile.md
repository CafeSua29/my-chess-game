# App cho Android và iOS

Đọc file này khi: sửa `app/src/mobile/`, `app/android/`, `app/ios/`, `crates/embed/`, hay bố cục của màn hình hẹp. Cách build, cài và ký nằm ở [dev/packaging.md](dev/packaging.md).

## Ý chính

Giao diện chỉ biết `window.chess` (`app/src/preload/api.d.ts`). Trên máy tính main process của Electron đứng sau nó. Trên điện thoại, **chính trang web đứng sau nó**: `app/src/mobile/main.ts` tạo `window.chess` rồi mới nạp `renderer/src/main.tsx`, cùng một giao diện, không sửa gì.

| | Windows, Linux, macOS | Android | iOS |
|---|---|---|---|
| Khung | Electron | Capacitor, WebView của Android | Capacitor, WKWebView |
| `chess-host` | process con | process con: file `libchess_host.so` trong gói | luồng trong app (`crates/embed`) |
| Bot | mọi bot | mọi bot (engine cũng là file `lib*.so`); máy ảo x86-64 không có Stockfish, Pikafish | bot của host; không có Fairy-Stockfish, Stockfish, Pikafish |
| Phần của main | `src/main/index.ts` | `src/mobile/main.ts` | như Android |
| Trang mạng (WebRTC, MQTT) | cửa sổ ẩn `net.html` | iframe ẩn `net.html` | như Android |
| Account, danh sách bạn | file, khóa niêm phong bằng `safeStorage` | file riêng của app, không niêm phong, không vào bản sao lưu của Google | file riêng của app |

- **Vì sao iOS không có engine**: iOS không cho app mở chương trình khác, còn ba engine là chương trình GPL-3 chạy riêng (`docs/rules/fsf.md`). Host không tìm thấy engine nào nên không chào bot của chúng; phần còn lại của giao diện đã biết xử lý từ trước.
- **Vì sao Android dùng tên `lib*.so`**: từ Android 10 app chỉ chạy được file nằm trong thư mục thư viện của gói. `useLegacyPackaging = true` để Android giải nén chúng ra lúc cài.

## `app/src/mobile/`

| File | Việc |
|---|---|
| `index.html`, `net.html` | hai trang, CSP như bản của máy tính |
| `main.ts` | tạo `Backend` (`src/main/backend.ts`) và `window.chess`, nối nút Back của Android với phím Esc, rồi nạp giao diện |
| `native.ts` | kiểu của plugin `FogChess`: mọi thứ trang nhờ hệ điều hành làm |
| `host.ts` | `OpenHost` (`src/main/host.ts`) trên plugin: mỗi lần mở có số `run`, dòng của lần cũ bị bỏ |
| `net-frame.ts`, `net-api.ts`, `net.ts` | trang mạng trong iframe, mở khi cần lần đầu |
| `store.ts` | `Store` cho `account.json`, `players.json`; file hỏng được giữ lại dưới tên `.broken` |

`src/main/backend.ts`, `host.ts`, `online.ts` và `ladder/` chạy ở cả hai nơi nên **không được import `node:*` hay `electron`**: `tsconfig.mobile.json` đặt `types: []` để TypeScript bắt được. Phần chỉ có ở máy tính nằm trong `host-process.ts`, `files.ts`, `paths.ts`, `pikafish.ts`, `window/`, `index.ts`. Vì vậy khóa của tài khoản dùng `@noble/*` chứ không dùng `node:crypto`; `keys.test.ts` kiểm hai bên đọc được của nhau.

Trang cần WebView từ Chromium 111 (Android tự cập nhật WebView qua Play Store) hay iOS 16. Lời gọi đầu tiên của trang là `native.environment()`, và chỉ sau khi nó trả lời thì mới đăng ký listener: `FogChessPlugin.onPageStarted` giữ câu trả lời tới lúc Capacitor xóa xong listener của trang trước.

Trang biết mình đang trên điện thoại nhờ `WindowState.modes` rỗng (`useWholeScreen`), và biết app có tự thoát được không nhờ `WindowState.quits` (`useQuits`; iOS thì không). Đừng hỏi thẳng Capacitor trong `renderer/`.

## Phần gốc

- **Android** (`app/android/app/src/main/java/com/fogchess/app/`): `MainActivity`, `FogChessPlugin` (các lời gọi của `native.ts`), `ChessHost` (chạy process, giải nén `data.zip` vào thư mục của app một lần cho mỗi bản cài, bày mạng của Pikafish đúng chỗ). Ảnh bàn cờ chụp bằng `PixelCopy`; chia sẻ file qua `FileProvider`.
- **iOS** (`app/ios/App/App/`): `App.swift`, `CapacitorView.swift`, `FogChessPlugin.swift` (plugin và lớp `ChessHost` gọi C ABI).
- **`crates/embed`** (crate `chess-embed`): C ABI của host cho iOS. `chess_host_open(count, arguments, say, context)` mở host trên một luồng, `chess_host_send` gửi một dòng, `chess_host_close` đợi nó dừng; `say(context, NULL)` đúng một lần khi host đã dừng. Header ở `include/chess_embed.h`, ở đó có luật về luồng. Vòng lặp là `chess_host::stdio::run`, cùng một hàm với bản chạy riêng.
- `capacitor sync` (do `scripts/lib/phone.mjs` gọi) ghi các file sinh ra (`capacitor.settings.gradle`, `CapApp-SPM/Package.swift`, `assets/public`): không sửa tay.
- **`FOG_CHESS_SIGNAL_URLS`, `FOG_CHESS_ICE`** trên điện thoại đi qua `native.environment()`: Android chỉ nhận chúng trong bản debug, từ `adb shell am start --es <tên> <giá trị>`; iOS lấy từ biến môi trường mà Xcode hay `simctl` đặt.

## Màn hình hẹp

- `app/src/renderer/src/styles/phone.css`, nạp sau cùng, giữ khung chung; thứ chỉ một tính năng cần thì nằm trong file CSS của nó với **cùng câu `@media`**:
  - đứng: `(max-width: 600px), (max-width: 900px) and (orientation: portrait)`: thanh điều hướng thành dải cuộn ngang ở đáy, bàn cờ rộng hết màn hình, bảng điều khiển ở dưới, cả hai cuộn cùng nhau;
  - nằm ngang: `(max-height: 500px)`: giữ bố cục của máy tính, bớt lề và chiều cao thanh người chơi.
- **Mép màn hình** (đồng hồ, tai thỏ, vạch về nhà): mép trên cộng vào `--window-bar`, nên chỗ nào đã tính `calc(100vh - var(--window-bar))` thì đúng sẵn; ba mép còn lại là `--edge-bottom`, `--edge-left`, `--edge-right`. `--foot` là chiều cao của thanh ở đáy kèm mép dưới.
- Cài đặt và Ván đã lưu là trang riêng trên điện thoại kể cả khi đang có ván (`wide` trong `App.tsx`); ván giữ nguyên, bấm "Chơi với máy" để quay lại.
- Cột số tối thiểu trong `grid` viết `minmax(min(330px, 100%), 1fr)`, không viết `minmax(330px, 1fr)`: màn 360 điểm sẽ tràn.
- Chạm: bàn cờ nghe sự kiện con trỏ nên chạm, kéo, nhấn giữ (thẻ của quân) chạy như chuột. Thứ chỉ có khi rê chuột thì phải có đường khác, hoặc ẩn trong `@media (hover: none)`.

## Test

- `app/e2e/mobile.mjs` (trong `npm run e2e`): trang `out/mobile` trong một cửa sổ Electron với màn hình, ngón tay và mép của điện thoại; `e2e/phone/preload.cjs` đóng vai plugin `FogChess` và chạy `chess-host` thật. Xem 14 trang trên 4 cỡ màn hình không có gì tràn ra ngoài, năm bàn khó nằm trọn, chặng cờ thế và chặng thử thách của Phiêu lưu trên màn hình nhỏ nhất (roadmap 63), một ván bằng ngón tay, nút Back, tài khoản còn sau khi mở lại, và chơi cùng phòng với bản máy tính.
- `npm run e2e:android` (`app/e2e/android.mjs`): build bản debug, cài lên điện thoại hay máy ảo đang nối và chơi thật. Không nằm trong `npm run check` vì cần thiết bị.
- `npm run e2e:ios`: chỉ trên Mac, mở app trong simulator và chụp ảnh. Workflow `.github/workflows/apple.yml` chạy nó.
- `cargo test -p chess-embed`: mở, hỏi, đóng host qua C ABI.
