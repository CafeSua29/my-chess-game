# Roadmap 32 — Các việc còn lại: nhập thành Chess960, WXF, phân tích ván mấy người, bot

User yêu cầu (22/12/2026), không cần chốt:

> làm nốt các việc chưa làm đi

"Các việc chưa làm" là mục "Để lại" của [roadmap 29](29-viec-con-lai.md) và bảng "Ý tưởng chưa xếp lịch" trong [README](README.md). Phần Cờ Tư Lệnh, địa hình và bàn Tam Quốc thuộc các roadmap sau (hai phiên Claude khác nhận).

## Thiết kế

| Phần | Nội dung |
|---|---|
| A | Nhập thành Chess960 (`VariantDef.fischer_castling`): Vua và Xe tới ô cố định từ ô bất kỳ; dùng cho cách chơi `shuffle` và ván nhập từ thế Chess960 |
| B | WXF của cờ tướng khi có từ ba Tốt cùng cột (`35+1`) |
| C | Phân tích sau ván và bàn phân tích cho ván hơn hai người |
| D | Bot: lượng giá riêng cho cờ thả quân (`crazyhouse`, `shogi`), bot trong sương với hơn hai người |
| E | Fairy-Stockfish cho `marseillais`, `rifle`, `circe`, `andernach` |

Giao thức v28, file lưu phiên bản 5.

## Test bắt buộc

- `crates/core/tests/fischer.rs`: perft trùng số công bố của Chess960; trong sương danh sách nước không nói gì về ô chưa thấy.
- `crates/host/tests/review.rs`: nhập ván Chess960 và nhập thành, lưu và nạp; WXF ba Tốt; phân tích ván bốn người.
- `crates/fsf/tests/engine.rs`: tập nước với `UCI_Chess960` trùng Fairy-Stockfish.
- `crates/brain/tests/`: khai cuộc ngẫu nhiên của trận đấu bot; bot ba người trong sương không cho không quân.
- `app/e2e/smoke.mjs`: nhập thành Chess960 bằng chuột, phân tích ván bốn người trên bàn chữ thập.

Danh sách đầy đủ ở [testing.md](../dev/testing.md).

## Đã làm

- **A**: nước nhập thành viết là Vua đi vào ô của Xe mình (`e1h1`), hiện `O-O`, `O-O-O`. Luật ở [game.md](../rules/game.md), mục "Luật". FEN đọc và ghi quyền nhập thành theo `KQkq` hay chữ cột. Ván `shuffle` lưu trước đây nạp lại với luật nhập thành cũ (`legacy_castling`). Bot `fsf` bật `UCI_Chess960`.
- **B**: Tốt đánh số từ con gần nhà của người đi nhất; `+P`, `-P` là Tốt đi xa nhất và Tốt gần nhà nhất. Tham khảo cách ghi: hướng dẫn cờ tướng của [PyChess](https://www.pychess.org/variants/xiangqi).
- **C**: điểm của một người là phần hơn so với trung bình các đối thủ còn lại, cộng phần tìm kiếm paranoid thấy được; biểu đồ một đường cho mỗi người. Sửa luôn một lỗi cũ: lượt chỉ có một nước hợp lệ bị chấm 0 điểm (cả ván hai người).
- **D**: bot trong sương với hơn hai người tính cả quân nào của mình sẽ bị ăn lại (`among_many`): 37,7% điểm trước hai `greedy`, cách cũ 35,3% (6000 ván mỗi bên). `crazyhouse`, `shogi`: thử lượng giá "Vua hở trước quân trong tay địch" với sáu và bốn bộ hệ số, **không bộ nào hơn bot cũ rõ rệt** nên không đưa vào. Lần đo đầu cho 83% nhưng mọi ván bắt đầu từ cùng một thế; đo lại với khai cuộc ngẫu nhiên thì còn 41–53%. Vì vậy `chess-cli selfplay` có thêm `--opening N`. Số đo ở [bots.md](../rules/bots.md)
- **E**: không làm được. File chạy Fairy-Stockfish 14 không có khóa nào cho bốn luật này; muốn có phải sửa mã nguồn engine. Bốn biến thể vẫn chơi được với `alphabeta`.

## Để lại

- **Bot `crazyhouse`, `shogi` mạnh hơn**: hướng "Vua hở" đã thử và không hơn; hướng tìm kiếm làm ở [roadmap 35](35-luc-giac-tam-quoc-va-phong.md): nước thả chiếu ở tầng cuối thì yếu đi, tìm chiếu hết trước khi nghĩ thì mạnh lên. Muốn đối thủ mạnh thì chọn bot Fairy-Stockfish, nó chơi được cả hai.
- ~~**Các lần đoán cho từng đối thủ trong sương** (`belief.rs`)~~: xong ở [roadmap 35](35-luc-giac-tam-quoc-va-phong.md).
- ~~Phân tích trong sương khi ván còn chơi~~ (gợi ý nhiều nước, [roadmap 39](39-viec-con-lai-3.md)), **FSF trong các lần đoán của bot trong sương**, **đo Elo với người thật**, ~~quân tùy biến trên bàn lục giác~~ (xong ở roadmap 33, 35): như roadmap 29.
