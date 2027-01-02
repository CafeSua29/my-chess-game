# Đóng gói cho macOS, Android, iOS

Đọc file này khi: build, cài hay ký bản cho macOS, Android, iOS (roadmap 59). Windows và Linux ở [environment.md](environment.md), mục "Đóng gói". Cách app chạy trên điện thoại ở [../app-mobile.md](../app-mobile.md).

| Lệnh | Chạy trên | Kết quả trong `app/dist/` |
|---|---|---|
| `npm run dist -- --mac` | Windows | `FogChess-<phiên bản>-mac-arm64.zip` (Apple Silicon), `FogChess-<phiên bản>-mac-x64.zip` (Intel) |
| `npm run dist` | Mac | `FogChess-<phiên bản>-mac-<arch>.dmg` cho loại chip của máy đó, đã mở thử |
| `npm run dist -- --android` | Windows, Linux, Mac có Android SDK | `FogChess-<phiên bản>-android.apk` |
| `npm run dist -- --ios` | Mac có Xcode | `FogChess-<phiên bản>-ios.ipa`, **chưa ký** |
| `npm run dist -- --win --linux --mac --android` | Windows | mọi bản Windows làm được |

`dist` xóa `app/dist/` trước khi bắt đầu: gọi mọi cờ cần có trong cùng một lệnh.

## Fairy-Stockfish tự biên dịch

Bản phát hành chính thức chỉ có x86-64 cho Windows và Linux. `scripts/lib/fsf-build.mjs` biên dịch **đúng commit** của phiên bản đang dùng (`FSF_COMMIT`) cho `darwin-arm64`, `darwin-x64`, `android-arm64`, `android-x64`: lấy mã bằng `git fetch` vào `target/fairy-stockfish/source`, kiểm SHA-256 của hai mạng, biên dịch bằng Zig (trên Windows), `c++` (trên Mac) hay clang của NDK. Mỗi bản mất 20 tới 60 giây và được giữ lại. `SOURCE.txt` trong gói ghi rõ bản này tự biên dịch và từ mã nào. Nâng `FSF_VERSION` thì đổi cả `FSF_COMMIT`.

Stockfish và Pikafish có bản chính thức cho cả macOS và Android ARM64: `stockfish.json`, `pikafish.json` giữ địa chỉ và SHA-256 như các hệ khác.

## macOS

- **Từ Windows** (`scripts/lib/mac.mjs`): lấy bản Electron cho macOS (kiểm bằng `checksums.json` của gói `electron`), đổi tên app và bốn helper, viết các `Info.plist`, đặt `app.asar`, host, engine, dữ liệu, giấy phép; ký ad-hoc bằng `rcodesign` (tải vào `target/tools/`, kiểm SHA-256); nén zip với quyền file và liên kết tượng trưng của Unix (`scripts/lib/zip.mjs`); rồi mở lại file vừa viết để kiểm. `chess-host` biên dịch bằng `cargo-zigbuild`, chạy từ macOS 13.
- **Ký ad-hoc** nghĩa là không có tài khoản Apple Developer: Apple Silicon bắt buộc mọi chương trình phải có chữ ký, chữ ký loại này đủ để chạy, nhưng macOS vẫn chặn lần mở đầu của file tải từ Internet. README ghi cách mở.
- **Có tài khoản Apple Developer** thì build trên Mac: bỏ `identity: "-"` và đặt `hardenedRuntime: true` trong mục `mac` của `app/electron-builder.yml`, rồi khai `notarize`. Chưa ai thử.
- Biểu tượng: `app/build/icon.icns`, làm từ các PNG trong `app/build/icons/`.
- Gói Intel và Apple Silicon build trên Windows **chưa được mở trên máy Mac nào**.

## Android

Công cụ:

| Công cụ | Phiên bản | Cài |
|---|---|---|
| JDK | 21 | Temurin; `JAVA_HOME` trỏ tới nó |
| Android SDK | command-line tools | https://developer.android.com/studio#command-line-tools-only, giải nén vào `<SDK>/cmdline-tools/latest` |
| Gói của SDK | `platforms/android-37.0`, `build-tools/37.0.0`, `ndk/29.0.14206865`, `platform-tools` | `sdkmanager --install "<tên>"`. Trên Windows `sdkmanager.bat` cắt tên ở dấu `;`: viết tên với `/` |
| Gradle | theo `gradle-wrapper.properties` | wrapper tự tải |

- SDK được tìm ở `ANDROID_HOME`, `ANDROID_SDK_ROOT`, rồi chỗ mặc định của Android Studio (`scripts/lib/android.mjs`). Nâng NDK thì sửa hằng số ở đó. `minSdk` 26 (Android 8), nằm trong `app/android/variables.gradle` và `ANDROID_API`.
- `scripts/lib/apk.mjs`: biên dịch host, đặt host, engine (`lib/<chip>/lib*.so`), `data.zip` và giấy phép vào `target/dist-stage/android/`, dựng trang, `capacitor sync android`, chạy Gradle, rồi mở file `.apk` kiểm đủ thứ phải có. Một file chạy trên hai loại chip: `arm64-v8a` (điện thoại) đủ ba engine; `x86_64` (máy ảo, giả lập trên PC, Chromebook) chỉ có Fairy-Stockfish, vì Stockfish và Pikafish không có bản Android cho chip đó.
- **Khóa ký**: không có gì thì bản release được ký bằng khóa debug của máy build, cài tay được. Android chỉ cho cài đè lên bản cũ khi **cùng khóa**, nên muốn phát hành lâu dài phải có khóa riêng và giữ kỹ:
  1. `keytool -genkeypair -v -keystore fogchess.jks -alias fogchess -keyalg RSA -keysize 4096 -validity 10000`
  2. Tạo `app/android/keystore.properties` (đã gitignore) với `storeFile`, `storePassword`, `keyAlias`, `keyPassword`.
- **Cài lên điện thoại**: chép `.apk` sang máy rồi mở nó (Android hỏi cho phép cài từ nguồn không xác định), hoặc `adb install -r <file>.apk`.
- **Vì sao có bản x86_64**: máy ảo trên PC dịch được chương trình ARM64, nhưng trình dịch đó sập với mọi chương trình liên kết tĩnh (Stockfish, Pikafish, cả một chương trình "hello" biên dịch `-static`), và làm treo tiến trình con ngay khi host mở engine: 4 trên 4 lần mở app không có bot Fairy-Stockfish (đo ngày 01/01/2027). Bản x86_64 chạy thẳng, không qua dịch.
- **Stockfish và Pikafish trên Android** chỉ thử được trên điện thoại thật.
- Điện thoại dùng trang bộ nhớ 16 KB: hai engine chính thức căn 4 KB nên có thể không chạy; khi đó bot của chúng không hiện, phần còn lại không sao.

## iOS

- Chỉ build được trên Mac có Xcode 26 trở lên. `scripts/lib/ios.mjs` biên dịch `chess-embed` thành thư viện tĩnh, dựng trang, `capacitor sync ios`, rồi gọi `xcodebuild`. iOS 16 trở lên.
- Không có Mac thì dùng **GitHub Actions**: push repo lên, vào tab Actions, chọn "Apple", bấm "Run workflow" (`.github/workflows/apple.yml`). Nó làm hai file `.dmg` (và mở thử trên máy Mac thật của GitHub), mở app iOS trong simulator rồi chụp ảnh, và file `.ipa`. Repo riêng tư thì phút chạy máy Mac bị tính gấp 10.
- File `.ipa` **chưa ký, iPhone không nhận**. Hai cách: có tài khoản Apple Developer thì mở `app/ios/App/App.xcodeproj` trong Xcode, chọn Team, rồi Archive; hoặc ký lại bằng Apple ID thường qua Sideloadly hay AltStore (hết hạn sau 7 ngày, phải ký lại).
- **App Store**: dữ liệu và giao diện không có gì cấm, nhưng cần tài khoản Developer (99 USD một năm) và Apple duyệt.
