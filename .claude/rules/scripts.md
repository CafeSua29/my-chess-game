---
paths:
  - "scripts/**"
  - "package.json"
  - "app/e2e/**"
---

# Quy tắc khi sửa script

User dùng cả Windows và Linux, nên:

- **Mọi script tự động viết bằng Node (`.mjs`)**, không bash, không PowerShell.
- npm scripts không dùng `rm -rf`, `cp`, `&&` nối lệnh, hay biến môi trường kiểu `FOO=1 cmd`. Lệnh nhiều bước là một file trong `scripts/`; dùng `fs.rmSync`, `fs.cpSync`, tham số dòng lệnh.
- Không có `jq`, `sed`, `grep` trên Windows: đọc và ghi JSON bằng Node.
- `package.json` gốc chỉ chứa scripts gọi `scripts/*.mjs`. Mọi lệnh chạy từ thư mục gốc.
- **Chỉ `npm`/`npx` đi qua shell** (trên Windows chúng là file `.cmd`, spawn trực tiếp lỗi `EINVAL`), và chỉ với tham số không chứa khoảng trắng. `cargo`, `node` và binary của project spawn **không** qua shell, tham số dạng mảng, để đường dẫn có khoảng trắng không bị cắt. Công cụ JS của app (tsc, vitest, electron-builder) chạy bằng `node <file js>`.
- Đường dẫn: luôn `path.join`/`path.resolve`, không ghép chuỗi. Gốc repo là `repoRoot` của `scripts/lib/proc.mjs` (đã qua `fs.realpathSync.native`): đừng tự tính lại từ `import.meta.url` hay `process.cwd()`, vì trên Windows chữ hoa/thường của ổ đĩa có thể khác đường dẫn thật và công cụ JS (Vitest) nạp hai bản của cùng một module. Binary thêm đuôi `process.platform === 'win32' ? '.exe' : ''`.
- Hàm dùng chung ở `scripts/lib/` (`proc.mjs`: `run` chạy một lệnh, `runTogether` chạy cùng lúc các bước chỉ đọc file, cả hai tự thêm `~/.cargo/bin` vào `PATH`; `electron.mjs`: tải binary Electron khi thiếu).
- **Lệnh nào có nguy cơ treo thì đặt timeout** và kill process con trong `finally`. `npm run dev`, app đã đóng gói và `chess-cli play` không tự kết thúc: không dùng để kiểm tra.
- Thử host bằng `node scripts/host-smoke.mjs` (nhận `--bin`, `--data`), không dùng `echo … | chess-host`.
- **`host:smoke` có hạn 30 giây tính theo đồng hồ cho cả script.** Khi chương trình khác chiếm hết CPU, bước `AnalyzeGame` (ba lần tìm 40 000 nút, khoảng 11 giây CPU ở bản debug) có thể làm nó quá hạn. Đừng nâng hạn: so thời gian CPU của `chess-host` với bản trước để biết code có chậm đi không, rồi chạy lại lúc máy rảnh hoặc tăng độ ưu tiên cho tiến trình của bài test.
- **Đóng gói** (`dist.mjs`): host và engine của hệ điều hành đích đi qua `target/dist-stage/<win|linux|mac>-<chip>/`, `electron-builder.yml` lấy bằng macro `${os}-${arch}` (đừng dùng `${platform}`: đó là máy đang build). Gói nào máy này chạy được thì phải qua `app/e2e/packaged.mjs`. Stockfish và Pikafish vào gói qua `stageStockfish`, `stagePikafish` (gói phát hành nằm ở `target/downloads/`, giải nén bằng `chess-host --install-… --for <hệ điều hành đích>`): đừng chép từ `engines/` của repo, đó là bản của máy đang build. Bản AppImage build trên Windows do `lib/appimage.mjs` ghép: Windows không giữ quyền file Unix, nên file mới cần chạy được trong gói phải là ELF hay script có `#!` (tự thành 0755), và nên thêm vào danh sách `must` ở đó. Gói `.deb` (`lib/deb.mjs`, roadmap 50) cũng vậy, với danh sách riêng; quyền file, biểu tượng, mục menu của hai gói nằm chung ở `lib/linux.mjs`. Nâng Electron thì xem lại `DEPENDS` trong `deb.mjs`: thiếu thư viện thì `apt` vẫn cài xong nhưng app không mở được.
- **Bản macOS, Android, iOS** (roadmap 59): `docs/dev/packaging.md`. `mac.mjs`, `apk.mjs` không mở được gói vừa làm trên máy build, nên chúng đọc lại file và kiểm danh sách phải có: thứ mới đi vào gói thì thêm vào danh sách đó. Zip cho macOS phải qua `lib/zip.mjs`: nó giữ quyền chạy và liên kết tượng trưng, công cụ nén của Windows thì làm mất cả hai và app không mở được.
- `sdkmanager.bat` cắt tham số ở dấu `;`: viết `platforms/android-37.0`, không viết `platforms;android-37.0`.
- Hai lệnh `cargo` cho hai target khác nhau vẫn đợi khóa của nhau khi dùng chung `target/debug`: đừng chạy cạnh nhau rồi tưởng là treo.
- Crate thử của `doctor` đặt trong `target/.doctor/` và `Cargo.toml` của nó phải có bảng `[workspace]` rỗng.
- Phát hiện type bị đổi bằng cách so nội dung file trước và sau khi gen, **không dùng `git diff`** (repo có thể chưa có commit).
- Nếu phải giao script `.ps1` cho user thì luôn kèm file `.bat` để chạy nó.

Chi tiết từng hệ điều hành: `docs/dev/environment.md`. Bảng script: `docs/architecture.md` (mục "Script").
