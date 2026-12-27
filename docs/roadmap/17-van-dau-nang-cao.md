# Roadmap 17 — Đi lại online, phân tích sau ván, hòa nhiều người, nhập PGN/FEN

User yêu cầu (17/12/2026), không cần chốt:

> làm luôn đi lại online và phân tích sau ván, Đề nghị hòa khi có hơn hai người chơi, Nhập PGN/FEN để mở ván.

Đây là phần "Để lại" của roadmap 16. Làm cùng roadmap 18 (chọn ván nhiều lớp, menu chính, thông tin quân trong trận) và 19 (Cờ Tam Quốc), chung **giao thức v14**.

## Thiết kế

### Đi lại trong phòng online

- `Takeback` trong phòng là **xin đi lại**: lời xin đứng tới khi người kia trả lời (`Takeback` của người kia là đồng ý, `DeclineTakeback` là từ chối) hoặc tới khi có ai đi một nước (đi nước là từ chối ngầm). Mỗi lượt của mình xin một lần.
- Đồng ý thì host dựng lại ván phòng từ đầu tới trước lượt cuối của người xin (cùng `Match::takeback_point` như khi đánh với bot), bot của phòng (ván hơn hai người) được tạo lại với cùng seed nên nhớ lại ván như cũ; đồng hồ giữ thời gian đang hiện.
- `Snapshot.takeback_offer?: Color` như `draw_offer`.

### Đề nghị hòa khi hơn hai người

- Lời đề nghị cần **mọi người còn trong ván** đồng ý. Bot trả lời ngay từ view của nó (`chess_brain::draw`); một bot từ chối là lời đề nghị mất. Trong phòng, người còn lại (chủ phòng hoặc khách) đồng ý bằng `OfferDraw`, từ chối bằng `DeclineDraw`.
- `Snapshot.draw_offer` đổi từ `Color` thành `{ by, agreed }`: ai đề nghị, ai đã đồng ý.

### Phân tích sau ván

- `AnalyzeGame { from, count }`: host chấm từng lượt của ván **đã kết thúc** (hoặc ván không có gì bị che, ván với bot) bằng tìm kiếm alpha-beta trên thế thật (ván đã hết thì không còn bí mật), số nút cố định nên cùng ván cùng kết quả. Mỗi lượt: điểm trước và sau nước đi theo góc của người đi, nước tốt nhất, và nhận xét (tốt nhất, tốt, thiếu chính xác, sai lầm, nước hớ). Chỉ ván hai người.
- **Bàn phân tích**: `AnalysisStart { turn }` mở một bàn thử từ thế sau lượt `turn`; `AnalysisMove`, `AnalysisUndo`, `AnalysisBest` (bot chấm thế đang thử), `AnalysisStop`. Bàn thử lộ hết (`revealed_view`) nên chỉ mở được khi ván đã kết thúc, hoặc ván với bot không có gì bị che.

### Nhập PGN/FEN

- `ImportGame { text, … }` (cùng các field chọn bot của `NewGame`): host nhận FEN (một dòng) hoặc PGN (header `Variant`, `FEN`, các nước SAN). Nước SAN được so với danh sách nước hợp lệ (bỏ `+ # ! ?`, chấp nhận `0-0`, `e8Q`…). Nước "?" (bị che) không nhập được.
- Ván nhập thành ván với bot, tiếp tục từ thế cuối; người chơi cầm bên tới lượt (hoặc màu đã chọn). Xem lại, phân tích dùng như ván thường. File lưu thêm field `fen` (tùy chọn).

## Tiến độ

**XONG** 18/12/2026 (giao thức v14, cùng roadmap 18 và 19).

### Đã làm

- **Đi lại trong phòng**: `Takeback` là lời xin (`Snapshot.takeback_offer`), người kia `Takeback` là đồng ý, `DeclineTakeback` là từ chối, đi một nước là từ chối ngầm; mỗi lượt của mình xin một lần; ván đã kết thúc thì không xin. Giao diện: nút "Xin đi lại", dải Đồng ý/Từ chối ở người kia. Test `in_a_room_a_move_is_taken_back_when_the_other_player_agrees`, e2e online (`online-03a-takeback-asked.png`).
- **Hòa với hơn hai người**: `Snapshot.draw_offer = { by, agreed }`; hòa khi mọi người còn trong ván đồng ý; bot trả lời ngay; người đã đồng ý đi nước thì lời đề nghị vẫn đứng. Core: `agree_draw` nhận mọi số người.
- **Phân tích sau ván** (`crates/host/src/analysis.rs`): `AnalyzeGame { from, count }` chấm từng lượt bằng alpha-beta 40 000 nút trên bàn thật, 5 mức nhận xét; giao diện hỏi 4 lượt một lần, tô màu danh sách nước, tổng kết theo người chơi, hiện nước nên đi.
- **Bàn phân tích**: `AnalysisStart`, `AnalysisMove`, `AnalysisUndo`, `AnalysisBest`, `AnalysisStop`; giao diện vẽ bàn thử thay ván, ← lùi, mũi tên nước hay nhất, Esc đóng.
- **Nhập PGN/FEN** (`crates/host/src/import.rs`, `ImportGame`): FEN hoặc PGN (header của Fog Chess `VariantId`, `Mode`, `Board`, `Seed`, và `Variant`, `FEN`); thành ván đấu bot; file lưu có `fen`. PGN chép ra có thêm các header đó, nên ván của chế độ ghép cũng nhập lại đúng.

### Cách hiểu của Claude

- **Phân tích khi nào**: tìm kiếm thấy cả bàn, nên chỉ mở khi ván đã kết thúc, **hoặc** khi đấu bot ở máy này mà biến thể không có sương và không có mai phục (người chơi vốn thấy cả bàn; bot chỉ nhận `PlayerView` nên không lộ gì cho bot). Phòng online chỉ phân tích sau ván (người kia là người thật). Ván hơn hai người không phân tích (điểm số hai phía không định nghĩa được).
- **Ngưỡng nhận xét** (mất bao nhiêu centipawn so với trước nước đi): 0–50 tốt, 51–100 thiếu chính xác, 101–300 sai lầm, hơn 300 sai lầm nghiêm trọng; đúng nước tìm kiếm chọn là "hay nhất". Đây là ngưỡng thường gặp ở các trang cờ, chưa đo trên bot của game.
- **Giới hạn nút, không giới hạn giờ**: chậm hơn trên máy yếu nhưng cùng ván luôn cùng kết quả.
- **Nhập ván**: không nói biến thể thì là cờ vua `standard` (chiếu hết); người cầm bên tới lượt trừ khi chọn bên; bot, mức là bot, mức đang chọn trong cài đặt; seed ngẫu nhiên.

### Để lại

- ~~Phân tích ván hơn hai người~~: xong ở [roadmap 32](32-viec-con-lai-2.md). ~~Phân tích ván trong sương khi còn đang chơi: cần một cách chấm chỉ dùng view của người chơi.~~ [roadmap 39](39-viec-con-lai-3.md): gợi ý nêu tới ba nước kèm khả năng thắng, chấm chỉ từ view; bàn phân tích thì vẫn chỉ mở khi ván xong.
- ~~Biểu đồ điểm theo nước (thanh đánh giá)~~: xong ở [roadmap 28](28-chuan-bi-van-va-cau-lac-bo.md). ~~Fairy-Stockfish làm máy phân tích cho các biến thể nó chơi được~~: xong ở [roadmap 40](40-viec-con-lai-4.md).
- ~~Đọc PGN của các biến thể chương trình khác ghi (`Variant "Chess960"`, `Xiangqi` dạng WXF…)~~: đã làm ở roadmap 29, nhập thành Chess960 ở [roadmap 32](32-viec-con-lai-2.md).
