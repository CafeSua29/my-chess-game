# Roadmap 29 — Các việc còn lại: cờ ăn hết để thắng, Fairy-Stockfish cho janggi, nhập ván của chương trình khác

User yêu cầu (22/12/2026), không cần chốt:

> làm nốt các việc còn lại/chưa làm đi

"Các việc còn lại" là mục "Để lại" của các roadmap trước và bảng "Ý tưởng chưa xếp lịch" trong [README](README.md). Hai phiên Claude khác làm cùng lúc và chia việc như sau: mọi việc của Cờ Tư Lệnh là roadmap 30; khách trong phòng online mang bộ quân riêng và cấm quân trong phòng là roadmap 31. Roadmap này không đụng tới hai phần đó.

## Thiết kế

| Phần | Việc |
|---|---|
| A | Cờ ăn hết để thắng: luật thắng `lose_all` (mất hết quân hay hết nước thì thắng), biến thể `antichess`, cách chơi `giveaway` ghép với mọi loại cờ; bot hiểu luật này |
| B | Fairy-Stockfish chơi `janggi` bằng janggi có sẵn của nó (cả bỏ lượt, hai Tướng đối mặt, tính điểm), và dịch được `antichess`, `extinction` |
| C | Bot đấu bot (`selfplay`, `arena::play_match`) cho ván hơn hai người; đo lại `alphabeta` trong sương với hơn hai người |
| D | Nhập PGN/FEN của chương trình khác: tên biến thể của họ, chữ quân và quyền nhập thành kiểu Shredder trong FEN, nước viết bằng ô, ký hiệu WXF của cờ tướng |
| E | Giao diện: thanh âm lượng, bỏ khe 1 pixel giữa các hàng ô ở bàn 9×10, chạm giữ quân trên màn hình cảm ứng để xem thông tin quân |

Luật ở [game.md](../rules/game.md), bot và số đo ở [bots.md](../rules/bots.md), Fairy-Stockfish ở [fsf.md](../rules/fsf.md), giao thức ở [protocol.md](../protocol.md) (v25).

## Test bắt buộc

- `crates/core/tests/antichess.rs`: perft của `antichess` bằng số đã công bố (20, 400, 8 067, 153 299); bắt buộc ăn; Vua là quân thường; mất hết quân, hết nước là thắng; tổ hợp không hợp lệ bị từ chối kèm lý do.
- `crates/core/tests/compose.rs`: `giveaway` ghép với các loại cờ, xung đột hai chiều với cách chơi che quân hay làm quân sống lại.
- `crates/fsf/tests/engine.rs`: tập nước của FSF trùng với core trên ván ngẫu nhiên của `janggi`, `antichess`, `extinction`; thế hai Tướng đối mặt; bỏ lượt hai lần liền; bot `fsf` thắng `random` ở ba biến thể này.
- `crates/brain/tests/`: ván ba người của `selfplay`; bot ở `antichess` đưa quân cho đối thủ ăn.
- `crates/host/tests/review.rs`: ván WXF, ván viết bằng ô, FEN Chess960, tên biến thể của chương trình khác.
- `app/e2e/smoke.mjs`: không có khe giữa các hàng ô ở `xiangqi`; chạm giữ Xe mở thẻ quân.

Danh sách đầy đủ ở [testing.md](../dev/testing.md).

## Đã làm

- **A**: `WinCondition::LoseAll`, `WinReason::GaveAway` (giao thức v25). Biến thể `antichess` (72 biến thể), cách chơi `giveaway` (27 phần chế độ, 22 cách chơi). `Variant::build` bỏ quân royal và nhập thành, từ chối sương, thả quân, Circe, tuyệt chủng, chiếu n lần. Bot: lượng giá `giveaway` (ít quân hơn là hơn), `greedy` chọn nước đưa quân cho đối thủ ăn, đề nghị hòa đếm quân. `alphabeta` thắng `greedy` 40/40 ván, `greedy` thắng `random` 95%.
- **B**: `FsfVariant.builtin`; `janggi` chỉ đi đường có sẵn khi biến thể trùng hẳn janggi của FSF, biến thể khác vẫn bị từ chối kèm lý do. Nước bỏ lượt vừa đi được gửi cho FSF như lịch sử (`before_the_pass`, `Engine::best_move_after`). `extinction` thành `extinctionPieceTypes` gồm mọi loại quân lúc đầu; `antichess` thành antichess của FSF (`mustCapture`). Bot `fsf` chơi 17 biến thể (trước là 14).
- **C**: `play_match` cho A ngồi lần lượt từng ghế. Đo `alphabeta` trong sương với ba người: hai bản tìm kiếm trên bàn nhìn thấy (paranoid; chỉ người đi kế tiếp) **thắng ít hơn** cách chấm như `greedy` (64 và 75 so với 83 ván trong 300), nên giữ cách cũ. Số đo ở [bots.md](../rules/bots.md#nhiều-người-chơi).
- **D**: `import::other_name` (14 tên), `import::plain_fen`, nước viết bằng ô và WXF. Nhập thành Chess960 từ ô khác ô thường thì báo lỗi rõ ràng.
- **E**: `Settings.volume` (0..100, mặc định 100) và `GainNode` chung trong `sound.ts`; lưới bàn cờ đặt cả số hàng, ô giãn hết phần lưới; chạm giữ 550 ms mở thẻ quân.

## Khác với luật gốc

- **Antichess**: bắt buộc ăn, mất hết quân hay hết nước là thắng, như lichess. Khác lichess: Tốt chỉ phong thành Hậu, Xe, Tượng, Mã (lichess cho phong cả Vua); mục ini gửi cho Fairy-Stockfish dùng đúng danh sách này, không dùng antichess có sẵn của nó. Ván hòa vì lặp thế, 50 nước, `max_plies` như cờ vua; không có luật "hai bên còn quân khác màu ô thì hòa" của một số luật thi đấu.

## Để lại

- ~~Nhập thành Chess960 khi nhập ván~~: xong ở [roadmap 32](32-viec-con-lai-2.md).
- ~~WXF khi có ba Tốt trở lên trên một cột~~: xong ở [roadmap 32](32-viec-con-lai-2.md).
- **FSF cho `atomic`**: FSF 14 cho Tốt sống sót trong vụ nổ, điều này viết cứng trong engine; core thì Tốt chết. Không dịch được mà không đổi luật.
- ~~FSF cho `marseillais`, `rifle`, `circe`, `andernach`~~: không làm được, FSF 14 không có bốn luật này ([roadmap 32](32-viec-con-lai-2.md)).
- **Cách chơi địa hình có dòng chảy, sông, cần gạt**: làm xong ở [roadmap 33](33-ban-do-va-ban-cua-co-khac.md) (cách chơi `river`, `gates`).
- **Bot trong sương với hơn hai người mạnh hơn `greedy`**: cần các lần đoán cho từng đối thủ (`belief.rs`); hai cách tìm kiếm thử ở đây đều yếu hơn. [Roadmap 32](32-viec-con-lai-2.md) tính quân bị ăn lại, hơn cách cũ một ít (37,7% so với 35,3%). Các lần đoán: xong ở [roadmap 35](35-luc-giac-tam-quoc-va-phong.md).
- ~~Phân tích ván hơn hai người~~: xong ở [roadmap 32](32-viec-con-lai-2.md).
- **Bot chơi `crazyhouse`, `shogi` mạnh hơn**: lượng giá "Vua hở" không hơn ([roadmap 32](32-viec-con-lai-2.md)); tìm chiếu hết bằng nước thả thì hơn ([roadmap 35](35-luc-giac-tam-quoc-va-phong.md)).
- **Mai phục, sương với `janggi`**, **địa hình ngẫu nhiên trong biến thể viết tay**, **cách chơi trên bàn Tam Quốc**, **quân tùy biến trên bàn lục giác**: làm xong ở [roadmap 33](33-ban-do-va-ban-cua-co-khac.md).
- **FSF trong các lần đoán của bot trong sương**, **đo Elo với người thật**: việc lớn, mỗi việc cần một roadmap riêng.
