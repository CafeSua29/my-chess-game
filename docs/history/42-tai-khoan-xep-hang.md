# Roadmap 42 — nhật ký

Tài khoản trên máy người chơi, xếp hạng có chữ ký hai bên, tự ghép trận với người lạ, bảng xếp hạng

Đặc tả và việc để lại: [docs/roadmap/42-tai-khoan-xep-hang.md](../roadmap/42-tai-khoan-xep-hang.md).

## Nhật ký

- **Roadmap 42 — tài khoản, xếp hạng, tự ghép trận online** (24/12/2026, user yêu cầu "làm luôn Tài khoản, xếp hạng và tự ghép trận online", không cần chốt), giao thức vẫn v35, file lưu và PGN không đổi, không sửa `crates/`, `data/`:
  - Tài khoản là một cặp khóa trên máy người chơi, có sao lưu bằng mật khẩu và danh sách chặn. Không có server, email hay mật khẩu đăng nhập.
  - Trang "Xếp hạng": chọn nhiều loại cờ (8 loại) và mức thời gian, app tự tìm người lạ đang tìm cùng lúc, mở ván và tính điểm Glicko. Bảng xếp hạng theo loại cờ.
  - Hai app cùng ký thỏa thuận trước ván và kết quả sau ván, nên không tự sửa điểm được. Rời ván hay đóng app là thua; đối thủ một phút không đi nước đầu thì hủy ván được.
  - Ván đi qua relay để hai người lạ không thấy địa chỉ IP của nhau, trừ khi cả hai cho nối thẳng.
  - Giao diện gặp lỗi khi vẽ thì hiện trang báo lỗi có nút mở lại, thay vì cửa sổ trống.
  - → `docs/roadmap/42-tai-khoan-xep-hang.md`, đặc tả `docs/rules/ladder.md`

## Quyết định

- **Roadmap 42, cách làm** (24/12/2026): không dựng server; mọi tin của người lạ được kiểm chữ ký, độ dài, độ sâu trước khi dùng, và điểm tính lại được từ chuỗi ván hai bên cùng ký. Tất cả nằm ở main (`app/src/main/ladder/`); chess-host không biết gì về xếp hạng. Đổi công thức điểm hay dạng `Contract`, `Card` là hỏng chuỗi ván của mọi người: phải tăng `v`.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 42 (24/12/2026, sau khi gộp vào repo đã có roadmap 41):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 884 giây (máy đang chạy việc khác): 1 019 test Rust, 93 test sinh type, không test nào bị bỏ qua, 351 test vitest |
| `npm run host:smoke` | qua (giao thức 35) |
| e2e | qua `smoke.mjs` (63 bước), `club.mjs` (11), `boards.mjs` (13), `online.mjs` (21), `ladder.mjs` (9). Ảnh đã xem: `00-menu`, `ladder-03-won`, `ladder-04-page` |
| `node app/e2e/ladder.mjs --public` | qua 8 bước, ba app trên một máy qua broker công khai thật |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,7 MB (chưa mở thử bản đóng gói) |

## Cách hiểu của Claude (đổi được)

- **Roadmap 42, cách hiểu và giới hạn** (đổi được; `docs/rules/ladder.md`, mục "Giới hạn đã biết"):
  - Không có server nên không có trọng tài: không chặn được một người lập nhiều tài khoản để tự cho điểm, và chủ phòng sửa app thì nhìn xuyên được sương. Muốn chặn hẳn thì phải dựng và nuôi một server.
  - Ghép trận, bảng xếp hạng dựa vào hai broker MQTT công khai (EMQX, HiveMQ); chúng ngừng thì phần này ngừng theo.
  - Phòng mở bằng mã không tính điểm; chỉ 8 loại cờ có thế đầu cố định được xếp hạng.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chỉ user làm được, từ roadmap 42**: tìm trận giữa hai máy ở hai mạng khác nhau (ví dụ wifi và 4G). Hai bên cùng mở trang "Xếp hạng", chọn cùng loại cờ và thời gian, bấm "Tìm trận".
