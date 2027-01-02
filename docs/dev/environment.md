# Môi trường và máy build

Đọc file này khi: lỗi build hoặc lỗi công cụ, cài hay nâng phiên bản một gói, đóng gói (`npm run dist`), hoặc chuyển sang máy/hệ điều hành khác. Quy tắc viết script nằm ở `.claude/rules/scripts.md`.

## Yêu cầu

| Công cụ | Tối thiểu | Ghi chú |
|---|---|---|
| Rust (rustup, stable) | 1.85 (edition 2024) | Bản đang dùng ghim trong `rust-toolchain.toml` |
| Node.js | 22.12 | `engines` trong package.json |
| npm | đi kèm Node | |
| Git | bất kỳ | |
| **Windows**: MSVC C++ build tools | — | Bắt buộc để Rust link được (target `x86_64-pc-windows-msvc`) |
| **Linux**: `build-essential` (cc, ld) | — | Bắt buộc để Rust link được |
| Fairy-Stockfish 14.0.1 XQ (largeboard, x86-64) | — | Tùy chọn: bot `fsf` (roadmap 05). Script tự tải, xem mục dưới |

Thiếu công cụ nào thì **tự cài** bằng trình cài chính thức rồi dùng luôn (user đã cho phép, 14/12/2026), và ghi vào `docs/progress.md`. Chỉ dừng khi lệnh cài cần quyền admin mà phiên đang chạy không có.

`npm run doctor` kiểm tra tất cả các mục trên, kể cả build thử một crate rỗng để bắt lỗi linker thật.

## Phiên bản

Đang dùng (đã chạy qua `npm run check`, smoke test và đóng gói ngày 14/12/2026):

Rust 1.100.1 · Node 24.22 (máy build) · crates: `serde 1`, `serde_json 1`, `toml 1`, `ts-rs 12`, `clap 4` · npm: `electron 45.7`, `electron-vite 6.0`, `vite 8.4`, `@vitejs/plugin-react 6.3`, `react 19.3`, `react-dom 19.3`, `typescript ~5.9.3`, `vitest 5.1`, `electron-builder 26.18`, `playwright-core 1.66`, `ws 8.23` và `@types/ws 8.18` (chỉ cho broker MQTT giả của e2e, roadmap 07), `@types/node 24`, `@types/react 19`, `@types/react-dom 19`. Kiểm code (31/12/2026): `eslint 9.39`, `typescript-eslint 8.79`, `eslint-plugin-react 7.37`, `eslint-plugin-react-hooks 7.1`, `prettier 3.10`; ESLint giữ ở 9 vì `eslint-plugin-react` chưa nhận 10. Roadmap 59 (01/01/2027): `@noble/curves`, `@noble/ciphers`, `@noble/hashes` (khóa của tài khoản, thay `node:crypto`), `@capacitor/core`, `cli`, `android`, `ios`, `app` 9. Lớp online không thêm gói nào vào app: client MQTT tự viết (`app/src/renderer/net/mqtt.ts`), WebRTC và Web Crypto có sẵn trong Chromium.

Quy tắc chọn phiên bản:

- Dùng bản mới nhất **trong cùng major** với bộ trên. Muốn lên major mới thì phải chạy được toàn bộ `npm run check` và smoke test. Nếu không chạy được thì quay về bộ trên.
- **TypeScript giữ ở 5.9.x**. Tag `latest` trên npm hiện đã là TS 7 (bản viết lại bằng Go), ở giữa còn có 6.0; cả hai chưa được kiểm chứng với chuỗi build này. Vì vậy **luôn cài kèm phiên bản** (`npm install -D typescript@~5.9.3`). Không bao giờ `npm install <pkg>` trần: lệnh đó kéo về major mới nhất.
- **`@types/node` đi theo Node bên trong Electron, không theo Node của máy build.** Electron 45 tự phụ thuộc `@types/node ^24.9`; đặt major khác (ví dụ 22) thì npm cài hai bản `@types/node` song song. Khi nâng major Electron thì xem lại bằng `npm view electron@<ver> dependencies`.
- Trước khi cài, kiểm tra peer dependencies (`npm view <pkg>@<ver> peerDependencies`), nhất là giữa electron-vite, vite và plugin-react.
- Ghim phiên bản: `Cargo.lock`, `app/package-lock.json` và `rust-toolchain.toml` là file của repo, **không đưa vào `.gitignore`** (user sẽ commit). Chỉ dùng `npm ci` khi đã có lockfile.
- `npm audit` còn báo lỗ hổng ở `tar`, `glob`, `minimatch` (phụ thuộc của `electron-builder`, chỉ là công cụ build). `npm audit fix` không gỡ được; không dùng `--force` vì nó đổi major của công cụ.

## Windows

- Thiếu MSVC thì `cargo build` báo `linker 'link.exe' not found`. Cài: `winget install --id Microsoft.VisualStudio.2022.BuildTools -e --override "--wait --quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"` (cần admin), sau đó mở lại terminal.
- Thiếu Rust thì cài rustup: `winget install --id Rustlang.Rustup -e` (không cần admin). `cargo` nằm ở `%USERPROFILE%\.cargo\bin`; terminal mở từ trước chưa có nó trong `PATH`, nhưng các script trong `scripts/` tự thêm.
- **`chess-host.exe` mang sẵn C runtime** (`.cargo/config.toml`: `target-feature=+crt-static` cho `x86_64-pc-windows-msvc`). Không có dòng đó thì file cần `VCRUNTIME140.dll`, thứ chỉ có khi máy đã cài Visual C++ Redistributable: trên máy Windows mới, app mở ra nhưng không có host (lỗi này có tới 26/12/2026, máy build không thấy vì có sẵn Build Tools). Đừng bỏ dòng đó.
- **File `.exe` đang chạy bị khóa**: không build lại được `chess-host.exe` khi app dev đang mở. Vì vậy ở chế độ dev, main process **copy** binary sang `app/out/.host/chess-host-<timestamp>.exe` rồi mới spawn bản copy, và dọn các bản copy cũ khi khởi động (bọc `try/catch`: bản của cửa sổ dev khác đang chạy vẫn bị khóa).
- Line ending: `.gitattributes` đặt `* text=auto eol=lf`, `*.bat text eol=crlf`, `*.ps1 text eol=crlf`. `rustfmt.toml` có `newline_style = "Unix"` để `cargo fmt --check` không fail vì CRLF.
- Windows Defender có thể làm `cargo build` chậm. Không cần xử lý, chỉ ghi chú cho user nếu build lâu bất thường.
- File cài đặt `.exe` chưa ký sẽ bị SmartScreen cảnh báo khi chạy lần đầu (đã ghi trong README). Từ 27/12/2026 Windows ra **bản cài đặt** (NSIS có các trang hỏi, `oneClick: false`: cài cho ai ("chỉ mình tôi" là mặc định, không cần admin; trang này electron-builder luôn hiện khi `perMachine: false`), thư mục cài (`allowToChangeInstallationDirectory`, mặc định `%LOCALAPPDATA%\Programs\Fog Chess`; đường dẫn không có tên app thì trình cài tự thêm `\Fog Chess`), tạo lối tắt, trang cuối có ô mở game; gỡ thì giữ `userData`), vì bản portable tự giải nén vào `%TEMP%` mỗi lần mở, khoảng 570 MB từ khi gói có Stockfish và Pikafish. **Claude không chạy file cài đặt để kiểm** (nó ghi ra ngoài thư mục project: thư mục cài, registry, lối tắt): `packaged.mjs` mở `win-unpacked`, và nội dung file cài đặt được so với thư mục đó bằng cách giải nén.
- **`npm run dist`** có thể dừng ở bước giải nén `winCodeSign` với lỗi `Cannot create symbolic link : A required privilege is not held by the client` (gói công cụ của electron-builder chứa symlink, tài khoản thường không có quyền tạo). Trên máy hiện tại lỗi này **không** xảy ra. Nếu gặp: đặt `toolsets: { winCodeSign: "1.1.0" }` trong `app/electron-builder.yml`. Nếu vẫn lỗi thì **DỪNG và báo user**: bật Developer Mode (Settings → System → For developers) hoặc chạy `npm run dist` một lần trong terminal admin. Không đặt `signAndEditExecutable: false` để né, vì exe sẽ mất icon và metadata.
- Nếu cần giao script `.ps1` cho user thì **luôn kèm file `.bat`** để chạy nó: `powershell -ExecutionPolicy Bypass -File "%~dp0<tên>.ps1" %*`.

## Linux

- Thiếu linker thì cài: `sudo apt install -y build-essential`. Nếu `sudo` hỏi mật khẩu thì dừng và báo user lệnh này.
- Electron có thể không khởi động vì sandbox (`The SUID sandbox helper binary was found, but is not configured correctly`). Ubuntu 23.10/24.04 trở lên dùng AppArmor chặn unprivileged user namespaces, nên lỗi này gặp ở **dev và e2e**: chạy với `--no-sandbox` (`app/e2e/launch.mjs`, `packaged.mjs` đã tự thêm trên Linux). Bản AppImage thì tự lo: script `AppRun` bên trong thử `unshare -Ur true`, không được thì mới thêm `--no-sandbox`; ở máy còn cho user namespaces thì sandbox vẫn bật. Code của app không tắt sandbox.
- AppImage dùng **runtime tĩnh** (`toolsets.appimage` trong `app/electron-builder.yml`), không cần `libfuse2` (gói đó không còn cài sẵn từ Ubuntu 22.04). Nó vẫn cần `fusermount` của hệ thống (gói `fuse3`, Ubuntu desktop có sẵn); máy không có thì chạy `./FogChess-<phiên bản>.AppImage --appimage-extract-and-run`.
- Smoke test UI không có màn hình: script tự chạy lại qua `xvfb-run -a` (gói `xvfb`). Thiếu thì bỏ qua smoke test và ghi chú, không coi là lỗi.

## Đóng gói (`npm run dist`)

macOS, Android, iOS: [packaging.md](packaging.md).

| Lệnh | Chạy trên | Kết quả trong `app/dist/` |
|---|---|---|
| `npm run dist` | Windows | `FogChess-<phiên bản>-setup.exe` (bản cài đặt) |
| `npm run dist` | Linux | `FogChess-<phiên bản>.AppImage`, `FogChess-<phiên bản>-amd64.deb` |
| `npm run dist -- --linux` | Windows | hai file trên (build chéo) |
| `npm run dist -- --win --linux` | Windows | cả ba |
| `npm run dist -- --win --linux --mac --android` | Windows | cả ba, hai file `.zip` của macOS và file `.apk` |

- `scripts/dist.mjs` đặt host và ba engine (Fairy-Stockfish, Stockfish, Pikafish) **của hệ điều hành đích** vào `target/dist-stage/<win|linux|mac>-<x64|arm64>/`; `electron-builder.yml` lấy từ đó qua macro `${os}-${arch}`. Vì vậy thư mục `engines/fairy-stockfish/` chứa được cả hai bản engine mà gói nào chỉ mang bản của nó.
- Gói vừa làm xong mà máy này chạy được thì **được mở thử** bằng `app/e2e/packaged.mjs` (Playwright mở thư mục `win-unpacked` hay `linux-unpacked`: menu hiện, host trả lời, `alphabeta`, Fairy-Stockfish, Stockfish và Pikafish mỗi bot đi một nước, hai engine sau có đủ file giấy phép trong gói, thẻ của chúng ghi "Có sẵn trong app"). Hỏng thì `dist` hỏng.
- **Bản Linux build từ Windows** (`scripts/lib/cross.mjs`, `appimage.mjs`), vì máy Windows không phải lúc nào cũng có WSL hay Docker:
  - `chess-host` biên dịch cho `x86_64-unknown-linux-gnu` bằng `cargo-zigbuild` (linker là Zig), nhắm glibc 2.17: chạy trên mọi Ubuntu còn dùng. Zig, cargo-zigbuild và squashfs-tools-ng được tải vào `target/tools/` (gitignore, kiểm SHA-256, không cài vào hệ thống); `rustup target add` thêm target vào toolchain.
  - electron-builder chỉ dựng thư mục (`--linux dir`): bước làm AppImage của nó cần `mksquashfs`, chỉ có cho Linux và macOS. `appimage.mjs` ghép phần còn lại: script `AppRun` lấy từ chính code của electron-builder, runtime lấy từ bộ công cụ electron-builder tải về (cùng bản với build trên Linux), ảnh squashfs do `gensquashfs` viết.
  - **Windows không giữ quyền file kiểu Unix**, nên quyền được đặt trong file liệt kê của `gensquashfs`: file ELF và script (`#!`) là 0755, còn lại 0644. Sau khi viết, ảnh được đọc lại bằng `rdsquashfs` để kiểm các file phải chạy được.
  - Bản build chéo **không được mở thử trên Windows**. Cách đã dùng để thử (26 và 30/12/2026): QEMU không cần quyền admin, ảnh Ubuntu 24.04 cloud, xem `docs/history/dong-goi-va-engine.md`.
- **Gói `.deb`** (roadmap 50, `scripts/lib/deb.mjs`): electron-builder làm `.deb` bằng fpm (Ruby), không chạy trên Windows, nên script tự ghép từ thư mục `linux-unpacked`: file `ar` gồm phiên bản, `control.tar.gz` và `data.tar.gz`, rồi đọc lại file vừa viết để kiểm. App nằm ở `/opt/fog-chess`, lệnh `fog-chess` trong `/usr/bin`, mục trong menu và biểu tượng các cỡ trong `/usr/share`. Quyền file lấy như AppImage (`modeOf` trong `lib/linux.mjs`), riêng `chrome-sandbox` là 4755 của root. `DEPENDS` ở đầu file là tên gói của các thư viện Electron cần; nâng Electron thì xem lại. Gói không có script chạy lúc cài.
- **Biểu tượng** (`app/build/`): `icon.ico` cho file `.exe` và trình cài, `icons/NxN.png` (16 tới 512) cho hai gói Linux và cửa sổ trên Linux. Đổi biểu tượng thì thay đủ mọi cỡ.
- **Ký số**: chưa có. Cần chứng chỉ ký mã; có rồi thì khai trong `win` của `app/electron-builder.yml`.
- Nâng phiên bản Zig, cargo-zigbuild, squashfs-tools-ng: sửa hằng số và SHA-256 ở đầu `scripts/lib/cross.mjs`. Nâng electron-builder thì chạy lại `npm run dist -- --linux`: `appimage.mjs` gọi hai hàm nội bộ của nó (`getAppImageTools`, `generateAppRunScript`) và sẽ báo lỗi rõ nếu chúng đổi chỗ.

## Fairy-Stockfish

- `scripts/lib/fsf.mjs` tải bản chính thức `fairy_sf_14_0_1_xq` (largeboard x86-64; Windows `.exe`, Linux; mỗi file khoảng 24 MB vì kèm mạng NNUE của cờ tướng và janggi) từ GitHub release, kiểm SHA-256 ghim trong script, rồi ghi `engines/fairy-stockfish/fairy-stockfish[.exe]`, `Copying.txt` (GPL-3, cũng kiểm SHA-256) và `SOURCE.txt` (tác giả, giấy phép, link mã nguồn và link, SHA-256 của cả hai bản binary, nên cùng một file đi vào gói của cả hai hệ điều hành). `ensureFsf('linux')` trên Windows tải thêm bản Linux cho gói build chéo. Thư mục `engines/` nằm trong `.gitignore`. File sai hash thì tải lại. Mỗi lần tải có giới hạn 120 giây.
- `setup`, `check` và `e2e` tự tải khi thiếu; mất mạng thì chỉ cảnh báo (test FSF tự bỏ qua). `dist` thì **dừng** khi không có, vì bản đóng gói phải có đủ binary và giấy phép.
- macOS và Android cũng không có bản chính thức: `scripts/lib/fsf-build.mjs` tự biên dịch ([packaging.md](packaging.md), mục "Fairy-Stockfish tự biên dịch").
- Linux ARM, Windows ARM: không có bản nào. Script báo lỗi rõ ràng; app chạy bình thường, chỉ không có bot `fsf`.
- Dùng binary khác: đặt biến môi trường `FOG_CHESS_FSF=<file>` (host, CLI, app khi dev và test Rust đều đọc). `FOG_CHESS_FSF_REQUIRED=1` làm test FSF fail thay vì bỏ qua khi không có binary (`check` tự đặt khi đã tải được).
- Nâng phiên bản: đổi `FSF_VERSION` và các SHA-256 trong `scripts/lib/fsf.mjs`, rồi chạy `npm run check` (test so tập nước với core trên khoảng 3 500 thế) và `npm run e2e`. Trước khi đổi bản ghim có thể thử bản mới bằng `FOG_CHESS_FSF=<file> FOG_CHESS_FSF_REQUIRED=1 cargo test -p chess-fsf -p chess-pikafish`. Lần nâng 14 → 14.0.1 XQ (27/12/2026) phải đổi cách viết Vua (`kingType` → `king = k:W`) và một thế của test janggi. Các lỗi của bản 14 mà code đang né: `docs/rules/fsf.md`, mục "Lỗi của FSF 14 đã gặp".
- Giấy phép GPL-3: FSF chạy là chương trình riêng; bản đóng gói kèm `Copying.txt` và `SOURCE.txt` cạnh binary. Xem `docs/rules/fsf.md`.

## Pikafish

- `npm run setup:pikafish` tải bản phát hành ghi trong `app/src/shared/pikafish.json` (khoảng 54 MB, kiểm SHA-256) rồi nhờ `chess-host --install-pikafish` giải nén vào `engines/pikafish/` (gitignore). Đã có file `.7z` thì thêm `-- --archive <file>`.
- `setup`, `check`, `e2e` không tự tải nó và chạy bình thường khi thiếu. Có nó thì `check` đặt `FOG_CHESS_PIKAFISH_REQUIRED=1`, nên test của `chess-pikafish` không được tự bỏ qua.
- **`dist` đưa nó vào bản đóng gói** (từ 27/12/2026, user yêu cầu): gói `.7z` được tải một lần vào `target/downloads/` (kiểm SHA-256 mỗi lần), chương trình của hệ điều hành đích vào `target/dist-stage/<hệ>-<chip>/pikafish/` cùng mạng và giấy phép. Không tải được thì `dist` **dừng**. Mạng nơ-ron cấm dùng thương mại: bán hay thu phí game thì phải bỏ nó khỏi gói; xem `docs/rules/pikafish.md`.
- Biến môi trường: `FOG_CHESS_PIKAFISH=<file>` (binary khác), `FOG_CHESS_PIKAFISH_DIR=<thư mục>` (chỗ app cài).
- Nâng phiên bản: sửa `pikafish.json` (địa chỉ, dung lượng, SHA-256, dòng ghi nguồn), chạy `npm run setup:pikafish` rồi `npm run check`. Tên file trong gói có thể đổi giữa các bản: danh sách ở `crates/pikafish/src/install.rs`.

## Stockfish

- `npm run setup:stockfish` tải bản phát hành ghi trong `app/src/shared/stockfish.json` (Stockfish 19, gói `x86-64-universal` của hệ điều hành đang chạy, khoảng 81 MB, kiểm SHA-256) rồi nhờ `chess-host --install-stockfish` giải nén vào `engines/stockfish/` (gitignore; file chạy 103 MB). Đã có file `.zip` (Windows) hay `.tar.gz` (Linux) thì thêm `-- --archive <file>`.
- `setup`, `check`, `e2e` không tự tải nó và chạy bình thường khi thiếu. Có nó thì `check` đặt `FOG_CHESS_STOCKFISH_REQUIRED=1`, nên test của `chess-stockfish` và `crates/host/tests/stockfish.rs` không được tự bỏ qua.
- **`dist` đưa nó vào bản đóng gói** (từ 27/12/2026, user yêu cầu): gói của hệ điều hành đích được tải một lần vào `target/downloads/` (81 MB mỗi gói, kiểm SHA-256 mỗi lần), giải nén vào `target/dist-stage/<hệ>-<chip>/stockfish/` cùng giấy phép. Không tải được thì `dist` **dừng**. Hai engine làm mỗi bản đóng gói nặng thêm khoảng 120–126 MB (27/12/2026: bản Windows 235,2 MB, cài xong chiếm 570 MB; bản AppImage 248,0 MB; trước khi có hai engine là 114,0 và 121,6 MB). Bản Linux của hai engine là bản chính thức, liên kết động với glibc: Stockfish cần glibc 2.35 trở lên, Pikafish 2.38 trở lên (Ubuntu 24.04); máy cũ hơn thì bot đó không có và thẻ trong Cài đặt nói rõ. Muốn bỏ ra: `docs/rules/stockfish.md`.
- Biến môi trường: `FOG_CHESS_STOCKFISH=<file>` (binary khác), `FOG_CHESS_STOCKFISH_DIR=<thư mục>` (chỗ app cài).
- Nâng phiên bản: sửa `stockfish.json` (tag, hai địa chỉ, dung lượng, SHA-256, dòng ghi nguồn), chạy `npm run setup:stockfish` rồi `npm run check`. Tên file trong gói nằm ở `WANTED` của `crates/stockfish/src/install.rs`; bản mới thêm luật gì cho FEN thì test so tập nước bắt được.
- Giải nén dùng crate `flate2` (thuần Rust, backend `miniz_oxide`); bộ đọc zip và tar viết tay trong `install.rs`. Bản debug của ba crate đó được tối ưu (`[profile.dev.package.*]` trong `Cargo.toml`) để test cài không mất hàng chục giây.

## `npm run doctor`

`scripts/doctor.mjs` in bảng ✓/✗ và trả exit code khác 0 nếu thiếu thứ bắt buộc. Nó kiểm:

- phiên bản Node, npm, git, rustc, cargo, và `rustup show active-toolchain`;
- Windows: tìm `vswhere.exe` ở `%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\` và chạy `-products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`;
- Linux: `cc --version`;
- `cargo build` một crate rỗng (bắt lỗi linker thật). Crate đặt ở `target/.doctor/` **trong project** (đã gitignore, xóa sau khi xong) để đường dẫn có khoảng trắng hay Unicode của project cũng được thử. `Cargo.toml` của nó phải có bảng `[workspace]` rỗng; thiếu thì cargo báo `current package believes it's in a workspace when it's not`;
- thư mục project ghi được;
- Fairy-Stockfish đã tải và đúng hash (thiếu thì ⚠, không tính là ✗: bot `fsf` là tùy chọn);
- Pikafish, Stockfish có hay không (chỉ để biết, thiếu vẫn ✓).

Linker đạt hay không do bước `cargo build` quyết định. `vswhere` và `cc --version` chỉ để viết cách sửa cho đúng: nếu chúng không thấy gì mà `cargo build` vẫn qua thì in ⚠, không tính là ✗. Mỗi dòng ✗ phải kèm cách sửa cụ thể theo hệ điều hành.
