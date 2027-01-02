# App Electron

Bản cho Android và iOS dùng cùng giao diện và cùng `backend.ts`: [app-mobile.md](app-mobile.md).

## App Electron

Thư mục `app/`:

```
electron.vite.config.ts   cấu hình build (main; preload index + net, isolatedEntries; renderer index.html + net.html)
electron-builder.yml      cấu hình đóng gói
tsconfig.node.json        main, preload, shared, file config   (types: ["node"])
tsconfig.web.json         renderer, shared, preload/api.d.ts   (types: [], lib có DOM)
tsconfig.mobile.json, vite.mobile.config.ts, capacitor.config.ts   bản điện thoại (docs/app-mobile.md)
vitest.config.mts
src/main/index.ts         cửa sổ game, cửa sổ net ẩn, IPC
src/main/backend.ts       `Backend`: nối host, online, ladder; phần của main mà máy tính và điện thoại dùng chung, không import `node:*` hay `electron`
src/main/window/          cửa sổ game (roadmap 53): modes.ts (ba chế độ, hỏi trước khi đóng), place.ts (chỗ đứng còn dùng được không), game-window.ts (`GameWindow`: nối hai file trên với `BrowserWindow`, cỡ giao diện, nhấp nháy thanh tác vụ)
src/main/host.ts          HostClient (id → Promise, chuyển dòng có peer) trên một `OpenHost`; cũng dùng chung với điện thoại
src/main/host-process.ts  `OpenHost` của máy tính: spawn chess-host
src/main/online.ts        lớp online phía main: chủ phòng (đặt peer) và khách (request tới phòng)
src/main/ladder/          tài khoản, xếp hạng, ghép trận (roadmap 42, docs/rules/ladder.md): keys.ts (khóa, chữ ký, niêm phong, sao lưu), proof.ts (ván nào tính, thẻ nào đúng), book.ts (sổ của tài khoản và những người đã gặp), matchmaker.ts (tìm và hẹn đối thủ, hay mở ván đã hẹn bằng thách đấu), challenge.ts (ai đang nhận thách đấu, gửi và nhận lời thách; roadmap 43), friends.ts (danh sách bạn, lời mời vào phòng; roadmap 46), rated.ts (một ván tính điểm), board.ts (bảng xếp hạng theo mùa hay mọi lúc), files.ts (file JSON, safeStorage), service.ts (gom lại: lệnh vào, sự kiện ra), testing.ts và testing-world.ts (chỉ cho test: người chơi trên giấy, broker và phòng giả)
src/main/pikafish.ts      `EngineInstaller`: biết bản engine kèm trong gói (`bundled`: không tải, không gỡ); bản không có sẵn thì tải, kiểm, cài và gỡ khi người chơi yêu cầu; main tạo một cái cho Pikafish (roadmap 47), một cái cho Stockfish
src/main/paths.ts         tìm binary, data, Fairy-Stockfish, Stockfish và Pikafish kèm trong gói (`bundledStockfish`, `bundledPikafish`), thư mục lưu ván; copy binary khi dev
src/preload/index.ts      expose window.chess cho cửa sổ game
src/preload/net.ts        expose window.net cho cửa sổ net
src/preload/api.d.ts      kiểu của window.chess, window.net
src/shared/protocol/      type SINH TỰ ĐỘNG từ Rust (đừng sửa tay)
src/shared/protocol-version.ts   hằng PROTOCOL_VERSION phía TS (viết tay)
src/shared/ipc.ts         tên các kênh IPC
src/shared/window.ts      chế độ, cỡ giao diện, lệnh và sự kiện của cửa sổ (roadmap 53)
src/shared/online.ts      type của lớp online (lệnh, sự kiện, NetCommand/NetMessage)
src/shared/ladder.ts      loại cờ, thời gian, công thức điểm, mùa giải, kiểu và phép kiểm tin của người lạ, lệnh và sự kiện của trang Xếp hạng
src/shared/engine.ts      lệnh và trạng thái của việc cài engine (`EngineId`: `pikafish`, `stockfish`); pikafish.json, stockfish.json: phiên bản, địa chỉ, SHA-256 (script cũng đọc)
src/shared/room-code.ts   bảng chữ của mã phòng, chuẩn hóa, định dạng
src/shared/turn.ts        máy chủ TURN của người chơi: đọc địa chỉ, kiểm đủ tài khoản chưa (roadmap 24)
src/renderer/index.html   trang game, có CSP
src/renderer/net.html     trang mạng ẩn, CSP chỉ cho connect-src wss: và ws://127.0.0.1/localhost
src/renderer/net/         mqtt.ts (client MQTT 3.1.1 tự viết), signal.ts (khóa từ mã phòng, AES-GCM, topic của phòng), peer.ts (WebRTC, khung dòng), relay.ts (khóa ECDH, dòng của ván qua broker khi không nối thẳng được), bus.ts (đường tới broker cho ghép trận và bảng xếp hạng), main.ts
src/renderer/src/main.tsx nạp CSS (thứ tự nạp là thứ tự ưu tiên) và khung app
src/renderer/src/app/     khung app: App.tsx (điều hướng, trạng thái ván), MainMenu.tsx, Boundary.tsx
src/renderer/src/features/<tên>/   một màn hay một tính năng, kèm hàm, test và CSS của nó: setup (chuẩn bị ván), match (quanh ván đang chơi), online (phòng), ladder (xếp hạng), club (câu đố, luyện tập, bài học, thống kê), study (phòng học), quest (Phiêu lưu), library (thư viện quân, hướng dẫn), window (thanh tiêu đề, menu Esc), settings
src/renderer/src/shared/  board/ (bàn cờ, quân, hình), lib/ (logic.ts, settings.ts, sound.ts, transport.ts…), i18n/ (chữ hai ngôn ngữ)
src/renderer/src/styles/  styles.css: biến màu và kiểu chung
eslint.config.mjs         luật lint của app, scripts/ và hook; ranh giới giữa các thư mục trên cũng kiểm ở đây
e2e/smoke.mjs             e2e giao diện một máy (Playwright)
e2e/club.mjs              e2e bộ quân, cấm quân, thế cờ, bàn của cờ khác, câu đố, luyện tập, thống kê (roadmap 28)
e2e/boards.mjs            e2e thế cờ, bộ quân trên bàn lục giác và Tam Quốc, sông, con nước, gợi ý nhiều nước (roadmap 39), bàn hình khác (40), bàn tròn (41)
e2e/study.mjs             e2e phòng học cờ tướng, tàn cuộc theo chủ đề, câu giành ưu thế, soi gương, Pikafish (roadmap 47)
e2e/learn.mjs             e2e phòng học cờ vua, ôn theo lịch, vì sao sai, chấp nước, máy giúp, đường dài, cách nhìn bàn (roadmap 49)
e2e/online.mjs            e2e hai app chơi qua WebRTC, qua TURN rồi qua relay, tín hiệu qua broker giả
e2e/ladder.mjs            e2e hai tài khoản tự ghép, chơi tới chiếu hết, bỏ ván, mất broker giữa ván, đóng app giữa ván, bảng xếp hạng, sao lưu (roadmap 42), thách đấu, mùa giải (43)
e2e/quest.mjs             e2e một hành trình: chọn chế độ và đội quân, tuyển quân, đường đi, kho báu, trận đánh có thuốc, thua trận, bỏ hành trình, kỷ lục (roadmap 51); thuốc uống, cờ thế, dấu ấn, thử thách (roadmap 63)
e2e/quest-way.mjs         viết lại các chặng đầu của một hành trình trong quest.json, để quest.mjs và mobile.mjs đứng được ở chặng cờ thế, thử thách (roadmap 63)
e2e/window.mjs            e2e cửa sổ thật: ba chế độ, phím, cỡ giao diện, menu Esc, đóng rồi mở lại, thoát (roadmap 53)
e2e/mobile.mjs, e2e/phone/   e2e trang của điện thoại trong cửa sổ Electron giả màn hình điện thoại (roadmap 59, docs/app-mobile.md)
e2e/android.mjs           e2e trên điện thoại hay máy ảo thật; `npm run e2e:android` gọi, không nằm trong `npm run e2e`
e2e/broker.mjs            broker MQTT tối thiểu trên ws (`+`, retained tùy chọn), chỉ cho e2e
e2e/turn.mjs              máy chủ TURN tối thiểu qua TCP (cấp phát, quyền, kênh), chỉ cho e2e
e2e/launch.mjs            mở app với hồ sơ riêng (userData, thư mục lưu) dưới e2e/out/<tên>
e2e/packaged.mjs          mở bản đã đóng gói (thư mục *-unpacked): menu, host, alphabeta, Fairy-Stockfish, Stockfish và Pikafish mỗi bot đi một nước, file giấy phép của hai engine sau có đủ, thẻ của chúng ghi "Có sẵn trong app"; `npm run dist` gọi
```

- **electron-vite**. `package.json` **không** có `"type": "module"`, để main và preload build ra CommonJS. Preload dùng với `sandbox: true` bắt buộc phải là CJS, và **mỗi preload phải là một file đứng riêng** (`build.isolatedEntries: true`): preload trong sandbox không `require` được chunk dùng chung.
- `BrowserWindow`: `contextIsolation: true`, `nodeIntegration: false`, `sandbox: true`. Có CSP trong cả hai trang. Cửa sổ không mở được cửa sổ con và không điều hướng ra khỏi trang của app. Cửa sổ game 1320×860 (tối thiểu 1000×640). Bản đóng gói không có menu của Electron (`setMenu` trong `index.ts`); khi dev có menu tải lại trang và DevTools.
- **Cửa sổ game** (roadmap 53, `main/window/`):
  - **Ba chế độ** (`WindowModes`): `windowed`, `borderless` (đặt bounds bằng cả màn hình đang đứng, khóa đổi cỡ), `fullscreen`. Viền của hệ thống không gắn hay gỡ được khi cửa sổ đang mở, nên trên Windows cửa sổ luôn `frame: false` và trang tự vẽ thanh tiêu đề (`WindowBar.tsx`). Linux, macOS giữ viền của hệ thống và chỉ có hai chế độ (`modesOn`); `borderless` đã lưu thì thành `fullscreen`.
  - **Mở không chớp**: cửa sổ ẩn tới khi trang vẽ xong **và** đã gửi lệnh `mode` đầu tiên; trang không gửi thì 5 giây sau vẫn hiện.
  - **Ai giữ gì**: chế độ và cỡ giao diện là cài đặt của giao diện (`localStorage`); chỗ đứng là của main (`userData/window.json`, ghi khi đóng, là chỗ của cửa sổ thường kể cả khi đang phủ màn hình). `fitPlace` bỏ chỗ không còn nằm trên màn hình nào.
  - **Hỏi trước khi đóng** (`CloseGuard`): trang gửi `hold` khi đang có ván với người khác; đóng cửa sổ thì main báo `closing`, trang hiện hộp hỏi. Đóng lần nữa khi hộp đang mở, hay `app.quit()`, thì luôn đóng được, nên trang treo không giữ được cửa sổ.
  - **Cỡ giao diện** là `setZoomFactor`, `fitZoom` giữ cho trang còn ít nhất 1000×640 điểm CSS. `capturePage` tính bằng điểm của cửa sổ, nên khung mà trang gửi đi qua `scaleRect`.
- **Cửa sổ net** (roadmap 07): một `BrowserWindow` ẩn, tạo khi cần lần đầu, đóng theo cửa sổ game. Nó chạy WebRTC và MQTT (chỉ Chromium có WebRTC). main xếp hàng lệnh cho nó tới khi trang nạp xong. Electron tắt `WebRtcHideLocalIpsWithMdns` để hai máy cùng LAN (kể cả LAN ảo như Radmin VPN) thấy địa chỉ của nhau. Mỗi khách là một `PeerChannel` (`peer.ts`): `LineChannel` (WebRTC) hoặc `RelayChannel` (`relay.ts`, qua broker); `main.ts` thử nối thẳng 15 giây rồi mới chuyển sang relay, và báo đường đi trong `joined { via }`.
- **`HostClient`** (`main/host.ts`) nhận một `OpenHost` (mở host, gửi dòng, đóng). Trên máy tính đó là `host-process.ts`: spawn binary với `--data`, `--saves` (và `--fsf` nếu có), `windowsHide: true`, không qua shell, đọc từng dòng stdout bằng `readline`, chuyển stderr sang console. Mỗi dòng: dòng có `peer` → `onPeerLine(peer, dòng bỏ peer)`; dòng có `event` → `onEvent`; còn lại khớp `id` với Promise đang chờ. `forward(peer, id, req)` ghi request của khách kèm `peer`. Khi host dừng thì reject mọi request đang chờ và gọi `onGone` (phòng đang mở thì mất). Có `dispose()`. Sau khi host thoát, request kế tiếp spawn lại host.
- **`Online`** (`main/online.ts`, có vitest): chủ phòng sinh mã phòng bằng `crypto.getRandomValues`, gửi lệnh `host` cho cửa sổ net, đợi `listening` (20 giây). Dòng của khách được kiểm (`parseGuestLine`) rồi `forward` với `peer` do main cấp; dòng hỏng trả `Error` id 0 cho khách. Khách: lệnh `join`, đợi `joined` (75 giây; trả `via: "direct" | "relay"` cho giao diện), rồi `remoteRequest` gửi `{id, req}` qua kênh và đợi response tối đa 30 giây. `netConfig(env)` đọc `FOG_CHESS_SIGNAL_URLS`, `FOG_CHESS_ICE`.
- **Đường dẫn** (`main/paths.ts`):
  - Khi đóng gói: `process.resourcesPath/bin/chess-host[.exe]`, `process.resourcesPath/data` và `process.resourcesPath/engines/fairy-stockfish/fairy-stockfish[.exe]` (truyền cho host bằng `--fsf` nếu file có). Từ 27/12/2026 gói còn có `engines/stockfish/stockfish[.exe]` và `engines/pikafish/pikafish[.exe]` (cùng mạng và giấy phép): chúng đứng đầu danh sách `--stockfish`, `--pikafish`, trước bản người chơi tự tải ở `userData/engines/`.
  - Khi dev: thư mục gốc repo = `path.resolve(app.getAppPath(), '..')`. Binary ở `target/<debug|release>/…` (chọn theo env `CHESS_HOST_PROFILE`), có thể ghi đè bằng `CHESS_HOST_BIN` và `CHESS_DATA_DIR`. Fairy-Stockfish: `FOG_CHESS_FSF`, rồi `<repo>/engines/fairy-stockfish/`.
  - Thư mục lưu ván: `FOG_CHESS_SAVES_DIR`, không có thì `<userData>/saves`. `FOG_CHESS_USER_DATA` đổi chính `userData` (e2e mở hai app cùng lúc với hai hồ sơ).
  - Dev **copy binary trước khi spawn** sang `app/out/.host/chess-host-<pid>-<timestamp>.exe`, vì Windows khóa file `.exe` đang chạy và sẽ không build lại được host khi app đang mở. Khi khởi động, bản copy cũ được dọn, trừ bản của một process Electron khác còn sống (pid trong tên file): hai app dev chạy cùng lúc (e2e online) không xóa host của nhau.
- **IPC** (`shared/ipc.ts`). Cửa sổ game: `host:request` (request tới host của máy này), `remote:request` (request tới phòng đã vào), `online:command` (`host`, `join`, `leave`), `ladder:command` (tài khoản, tìm trận, thách đấu, bạn bè, bảng xếp hạng: `LadderCommand`), `window:copy-image` (roadmap 45: chép ảnh một khung của cửa sổ vào clipboard; khung kiểm bằng `readRect`), `window:take-image` (roadmap 47: cũng khung đó, trả PNG cho cửa sổ để làm video), `engine:command` (roadmap 47: `status`, `install`, `cancel`, `remove` cho Pikafish; địa chỉ tải nằm trong main, giao diện không chọn được), `window:command` (roadmap 53: `WindowCommand`, trả `WindowState`), và `app:event` (main → giao diện: sự kiện của host, sự kiện của phòng, của cửa sổ, mất kết nối, broker không còn). Cửa sổ net: `net:command` (main → net) và `net:message` (net → main). main kiểm tra **người gửi** (`event.sender`) của mỗi kênh, kiểm request là object có `type` dạng string, chặn `PeerLeft` từ giao diện, và trả mọi lỗi dưới dạng `{ type: "Error", message }`. Preload game expose `window.chess.request`, `remote`, `online`, `engine`, `takeImage`, `window`, `onEvent(listener) → hủy`; preload net expose `window.net.onCommand`, `send`.
- **Renderer** (giao diện kiểu chess.com): [app-renderer.md](app-renderer.md).
- **Đóng gói** (`electron-builder.yml`): `extraResources` đưa `../target/release/chess-host[.exe]` vào `bin/`, `../data` vào `data`, và `../engines/fairy-stockfish` (binary, `Copying.txt`, `SOURCE.txt`) vào `engines/fairy-stockfish`; từ 27/12/2026 thêm `target/dist-stage/${os}-${arch}/stockfish` và `…/pikafish` (do `scripts/dist.mjs` đặt vào: chương trình của hệ điều hành đích, mạng, giấy phép, `SOURCE.txt`) vào `engines/stockfish`, `engines/pikafish`. Windows ra bản cài đặt `nsis` (hỏi cài cho ai và thư mục cài; trước 27/12/2026 là `portable`), Linux ra `AppImage` và `.deb` (gói sau do `scripts/lib/deb.mjs` ghép), macOS ra `dmg` khi build trên Mac và `.zip` khi build từ Windows ([dev/packaging.md](dev/packaging.md)). Biểu tượng ở `app/build/`. `files` gồm `out/**/*` (trừ `out/.host`) và `package.json`.
- **Mọi package của app (kể cả `react`, `react-dom`) nằm trong `devDependencies`.** Vite đã bundle hết vào `out/`; còn electron-builder chép các gói trong `dependencies` vào bản đóng gói, làm file ra nặng thêm vô ích. `ws` chỉ dùng cho broker giả của e2e.
- Nếu Electron chưa tải được binary của nó thì chạy `node app/node_modules/electron/install.js` từ thư mục gốc (`npm run setup`, `dev` và `e2e` tự làm việc này). Typecheck và build không cần binary đó.
