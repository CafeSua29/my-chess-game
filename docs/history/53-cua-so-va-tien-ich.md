# Roadmap 53 — nhật ký

Cửa sổ và tiện ích của app: không viền, toàn màn hình, thanh tiêu đề tự vẽ, nhớ chỗ cửa sổ, menu Esc, nút Thoát, cỡ giao diện, báo tới lượt.

Đặc tả: [docs/roadmap/53-cua-so-va-tien-ich.md](../roadmap/53-cua-so-va-tien-ich.md).

## Nhật ký

- **Roadmap 53** (27–31/12/2026, user yêu cầu, không cần chốt). Giao thức v43 và file lưu `version` 15 không đổi; không sửa Rust:
  - **main**: thư mục mới `app/src/main/window/` (`modes.ts`, `place.ts`, `game-window.ts`), kênh `window:command`, chỗ đứng ở `userData/window.json`, bỏ menu của Electron ở bản đóng gói.
  - **Giao diện**: `WindowBar`, `GameMenu`, `QuitDialog`, thẻ "Màn hình" trong Cài đặt, nút ở cuối thanh trái, nút Thoát ở menu chính; cài đặt mới `windowMode`, `coverMode`, `zoom`, `attention`, `muteAway`.
  - **Sửa luôn** hai lỗi có sẵn khi cửa sổ thấp: đầu trang menu chính bị cắt và không cuộn tới được; các nút cuối thanh trái tràn khỏi cửa sổ.
  - → `docs/architecture.md`, `docs/dev/testing.md`, `.claude/rules/app.md`

## Quyết định

- **Cửa sổ luôn không viền trên Windows, trang tự vẽ thanh tiêu đề**: Electron không gắn hay gỡ được viền của một cửa sổ đang mở, còn tạo lại cửa sổ thì mất ván đang vẽ và phòng online.
- **Linux, macOS giữ viền của hệ thống**, chỉ có cửa sổ và toàn màn hình.
- **Mặc định là cửa sổ.** Cài đặt cũ của người chơi không có field này nên cũng mở như trước.
- **Chế độ là cài đặt của giao diện, chỗ đứng là của main**: hai bên không ghi đè nhau. main chỉ báo ngược chế độ khi chính hệ thống đổi nó.
- **Chỉ hỏi trước khi thoát khi có người khác trong ván.** Ván ở máy này và lượt chơi Phiêu lưu host đã tự lưu. Thoát từ hộp hỏi thì báo rời phòng trước, chờ tối đa 2 giây.
- **Chặn đóng đúng một lần**: đóng lần nữa khi hộp đang mở, hay `app.quit()`, luôn đóng được.
- **Menu Esc dùng request `Pause` có sẵn**, không thêm gì vào giao thức; ván không có đồng hồ thì không cần dừng.

## Lỗi tìm ra khi làm

- **`window.close()` gọi từ trang bỏ qua sự kiện `close` của `BrowserWindow`**: nút × tự vẽ lúc đầu không hỏi khi đang chơi online và không lưu chỗ cửa sổ. `window.mjs` không thấy vì test đóng app bằng đường khác; bước mới trong `online.mjs` mới bắt được. Nay × gửi lệnh `close` cho main, và cả hai file e2e đều đóng bằng chính nút đó.
- `maximize()` trên cửa sổ đang ẩn làm nó hiện ra: phóng to để tới lúc hiện (`opened()`).
- Phóng to giao diện thì `capturePage` lấy sai chỗ, vì khung tính bằng điểm CSS: nay đổi qua `scaleRect`.

## Kiểm tra khi xong

| Lệnh | Kết quả (31/12/2026, Windows 10) |
|---|---|
| `npm run check` | qua cả 7 bước trong 997 giây: 1 417 test Rust, không test nào bị bỏ qua; 547 test vitest (42 file) |
| `npm run host:smoke` | qua (giao thức 43) |
| 10 file e2e | qua cả 175 bước, chạy hai file cùng lúc, `window.mjs` chạy riêng (nó cần giữ tiêu điểm); đã xem ảnh trong `app/e2e/out/window/` và `online-04b-quit.png` |
| Test mới | `window.test.ts` 17, 1 test trong `settings.test.ts`, `window.mjs` 8 bước, 1 bước trong `online.mjs` |

- **Chưa chạy**: Linux, macOS; hai màn hình và tỉ lệ khác 100% trên máy thật; đóng gói (`app/dist/` là của ngày 30/12/2026, và `packaged.mjs` chưa chạy lại với cửa sổ mới).

## Chơi thử bằng tay và việc chỉ user làm được

- F11 qua lại vài lần, nhất là khi có **hai màn hình** hay màn hình đặt tỉ lệ 125%, 150%: hai trường hợp này mới có test đơn vị, chưa thử trên máy thật.
- Trong ván bấm Esc: menu, đồng hồ dừng, rồi "Tiếp tục".
- Đấu với bot nghĩ lâu, chuyển sang app khác: nút ở thanh tác vụ nháy khi tới lượt.
- Trên Ubuntu thật: chỉ có hai chế độ, viền của hệ thống. Claude chưa chạy thử phần này trên Linux.

## Để lại

- Giao diện sáng/tối (mục "Ý tưởng chưa xếp lịch" của `docs/roadmap/README.md`).
- Bảng chọn bố cục của Windows 11 (hiện khi rê chuột lên nút phóng to) không có, vì nút do trang vẽ.
