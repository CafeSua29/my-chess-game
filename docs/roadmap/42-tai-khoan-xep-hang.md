# Roadmap 42 — Tài khoản, xếp hạng, tự ghép trận online

User yêu cầu 24/12/2026: "làm luôn Tài khoản, xếp hạng và tự ghép trận online". Không cần chốt. Đặc tả: [ladder.md](../rules/ladder.md). Giao thức của chess-host và file lưu không đổi vì việc này.

## Việc đã làm

| Việc | Kết quả |
|---|---|
| Tài khoản | Cặp khóa Ed25519 trên máy người chơi, hệ điều hành niêm phong. Tên kèm 6 ký tự riêng. Sao lưu và lấy lại bằng mật khẩu, bỏ tài khoản, danh sách chặn |
| Xếp hạng | Glicko cho từng loại cờ. Trước ván hai app cùng ký bản thỏa thuận, sau ván cùng ký kết quả; điểm tính lại được từ chuỗi ván đã ký |
| Tự ghép trận | Trang "Xếp hạng": chọn nhiều loại cờ và thời gian, app tìm người, mở ván, tính điểm. 8 loại cờ, 3 mức thời gian |
| Bảng xếp hạng | Theo loại cờ, xem được khi chưa có tài khoản |
| Ván tính điểm | Rời ván hay đóng app là thua, tự nối lại khi mất mạng, không xin đi lại, không đấu lại, không người xem. Đối thủ 1 phút không đi nước đầu tiên thì hủy được ván, không tính điểm |

Test: `ladder.test.ts` (tính điểm, kiểm tin), `book.test.ts` (tài khoản, chuỗi ván, thẻ), `service.test.ts` (hai tới mười một app trên một broker giả: ghép trận, mất tin, mất mạng, bỏ ván, hủy ván), `bus.test.ts`, và `app/e2e/ladder.mjs` với ba app thật.

## Cách hiểu của Claude

- **Không dựng server.** Game vốn không có server và online đang chạy được qua broker công khai. Đổi lại không có trọng tài: xem [Giới hạn đã biết](../rules/ladder.md#giới-hạn-đã-biết). Tài khoản kiểu email và mật khẩu cần server, nên không làm.
- **Chơi với người lạ thì giấu địa chỉ IP**: ván đi qua relay, trừ khi cả hai cho phép nối thẳng.
- **Phòng bằng mã không tính điểm.** Hai người quen tự hẹn nhau thì dễ cho điểm nhau.
- **Chỉ những loại cờ có sẵn thế ban đầu cố định** được xếp hạng: ván bốc quân hay bản đồ theo seed thì máy mở phòng biết trước seed.
- **Máy mình mất mạng thì không tự nhận thắng**, kể cả khi đối thủ hết giờ trong lúc đó.

## Để lại

- Thử ghép trận với người ở mạng khác. Đã thử ba app trên một máy, qua broker trong máy và qua broker công khai thật (`node app/e2e/ladder.mjs --public`).
- Một người lập nhiều tài khoản, và chủ phòng sửa app để nhìn xuyên sương: cần một server làm trọng tài mới chặn được.
- ~~Thách đấu một người trên bảng xếp hạng; mùa giải.~~ Xong ở [roadmap 43](43-viec-con-lai-6.md).
