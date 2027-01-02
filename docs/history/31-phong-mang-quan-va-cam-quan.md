# Roadmap 31 — nhật ký

Khách trong phòng online mang bộ quân riêng; cấm quân theo lượt trong phòng

Đặc tả và việc để lại: [docs/roadmap/31-phong-mang-quan-va-cam-quan.md](../roadmap/31-phong-mang-quan-va-cam-quan.md).

## Nhật ký

- **Roadmap 31 — khách trong phòng online mang bộ quân riêng và cấm quân** (22/12/2026, user yêu cầu "cho khách trong phòng online mang bộ quân riêng và cấm quân", không cần chốt; làm trên bản sao trong lúc roadmap 29, 30 chạy, gộp sau), giao thức v27:
  - **Mở phòng**: chủ phòng chọn "Đội hình của khách" ("Dùng đội hình của bạn" hoặc "Mỗi người tự mang") và số lượt cấm mỗi người (0–5, không quá số quân cấm được của bàn).
  - **Trước ván**: khi đủ người, phòng cấm quân theo lượt (theo thứ tự màu của ván, Trắng trước; bot cấm thay ghế bot), rồi ai cũng dựng đội hình theo điểm và bấm "Sẵn sàng với đội hình này" (hoặc "Dùng đội hình của chủ phòng"). Đủ người sẵn sàng thì ván bắt đầu. Bộ quân phạm lệnh cấm, hay hai bộ đụng nhau lúc đầu ván, thì phòng báo lý do và mọi người chọn lại.
  - **Không rò rỉ**: trước ván, mỗi người chỉ thấy bộ quân của mình (`RoomPrepare.army`), biến thể gửi khi vào phòng là bộ thường; người rời phòng giữa chừng thì cấm và xếp lại từ đầu. Lượt về của trận hai lượt dùng lại bộ quân và lệnh cấm; trận mới thì cấm lại.
  - **Host**: `room_draft.rs`, yêu cầu `BringArmy`, `RoomBan`, `OpenRoom.own_armies` / `ban_turns`, `RoomView.prepare`, `RoomPerson.ready`. **App**: `RoomDraft.tsx`, lựa chọn mới ở bước chuẩn bị của phòng, huy hiệu "sẵn sàng".
  - → `docs/roadmap/31-phong-mang-quan-va-cam-quan.md`

## Quyết định

- **Roadmap 31, cách làm** (22/12/2026): phần chuẩn bị của phòng nằm ở `RoomDraft` (host), không phải ở core: lượt cấm là `turns[i]` của người `players[i % n]`, cấm xong mới nhận bộ quân, đủ người sẵn sàng thì `prepare::settle` rồi ghép như ván thường, lỗi lúc ghép thành `RoomPrepare.problem` và mọi người chọn lại. Phòng đang chuẩn bị gửi biến thể ghép không bộ quân trong `Joined`, vì `VariantInfo` liệt kê quân và sẽ lộ bộ của chủ phòng. Bộ quân rỗng nghĩa là "dùng bộ của chủ phòng" (ghế bot cũng vậy); chủ phòng cũng không có bộ quân thì bên đó dùng bộ thường của bàn.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 31 (22/12/2026, sau khi gộp vào repo đã có roadmap 29 và 30):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 422 giây: 892 test Rust (gồm 86 test sinh type; thêm 9 test `room_prepare.rs`, trong đó `a_board_that_keeps_its_pieces_has_no_draft` cho bàn `commander` của roadmap 30), không test nào bị bỏ qua, `tsc` sạch, 253 test vitest |
| `npm run host:smoke` | qua (giao thức 27) |
| `npm run e2e` | qua `smoke.mjs` (54 bước) và `club.mjs` (10 bước); `online.mjs` lần đầu hỏng ở bước mới vì test so hai bộ quân bằng `JSON.stringify` mà bàn của khách quay ngược nên các ô ra theo thứ tự khác (bộ quân vẫn đúng); sửa test cho so sau khi sắp xếp, chạy lại `npm run e2e -- online`: qua 19 bước. Đã xem ảnh `online-10-room-armies.png` tới `online-13-room-armies-game.png` |

## Cách hiểu của Claude (đổi được)

- **Roadmap 31, cách hiểu của Claude** (đổi được; `docs/roadmap/31-phong-mang-quan-va-cam-quan.md`):
  - Chủ phòng quyết định khách có tự xếp bộ quân không; không tự xếp thì khách vẫn cấm quân, và cả phòng dùng bộ của chủ phòng.
  - Lượt cấm theo thứ tự màu của ván, Trắng trước (chủ phòng cầm Đen thì cấm sau); bỏ lượt cấm được. Phòng có thế cờ thì không cấm quân, không mang bộ quân (bàn `commander` có từ roadmap 33, chỉ với quân Cờ Tư Lệnh; bàn `kingdoms` có từ roadmap 35).
  - Trước ván không ai thấy bộ quân của người khác; vào ván rồi thì thấy như ván thường (kể cả ván có sương, như roadmap 28).
  - Lượt về của trận hai lượt giữ bộ quân và lệnh cấm; trận mới (đấu lại, khách mới, bắt đầu sớm) thì cấm và xếp lại.
  - Không có giới hạn thời gian cho phần chuẩn bị: ai không chọn thì chủ phòng mời ra.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 31 bằng tay**: mở phòng hai máy với "Mỗi người tự mang" và 2 lượt cấm; phòng bốn người trên bàn chữ thập có bot; một người rời phòng giữa lúc cấm quân.
