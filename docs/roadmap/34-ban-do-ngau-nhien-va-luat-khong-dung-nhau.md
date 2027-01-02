# Roadmap 34 — Bản đồ ngẫu nhiên, luật không đụng nhau, giải thích ô, số hàng quân, hàng Tốt ngẫu nhiên

User chơi thử rồi yêu cầu (22/12/2026), không cần chốt:

> tôi test thử game thì thấy có các vấn đề sau cần thêm/sửa:
> portal, địa hình, ... các thứ đang đặt đối xứng thì ko cần đối xứng cho hai bên, cũng đừng đặt giữa bàn, đặt random
> các luật có thể bị conflict (tôi test thì thấy có luật chọn cờ random chess piece cả 2 bên, nhưng đến lúc chọn luật vẫn chọn đc luật random 2 bên giống nhau, có thể sẽ còn conflict ở các chỗ khác nữa, rà lại và sửa luôn)
> chưa có giải thích các ô địa hình, các vật thể/entity trên bàn cờ, user sẽ ko hiểu nó dùng làm j
> thêm luật cho tùy chỉnh số hàng quân, hàng đầu vẫn là tốt
> thêm luật random cả hàng tốt đầu

## Thiết kế

| Việc | Cách làm | Luật |
|---|---|---|
| 1. Bản đồ ngẫu nhiên | Mỗi ô địa hình, vật thể, đầu cổng một chỗ riêng, bốc trên cả bàn, không có ảnh gương (`crates/core/src/lay.rs`). Áp dụng cho ván ghép trên mọi bàn (vuông, chữ thập, lục giác, Tam Quốc, bàn của cờ khác), biến thể `[scatter]`, và chỗ của sông | [game.md](../rules/modes.md#cách-ghép), [map.md](../rules/map.md#cổng-của-ván-ghép) |
| 2. Luật không đụng nhau | `ModeDef::clash` rà lại mọi cặp, mỗi cặp có lý do; hai phần triệt tiêu nhau thì ván mới bị từ chối và thẻ bị khóa; phần đã có sẵn trong phần khác thì tự đánh dấu; phần không có việc gì để làm thì bị khóa | [game.md](../rules/modes.md#chế-độ-datamodesidtoml) |
| 3. Giải thích ô và vật thể | Rê chuột hay chạm giữ một ô: tên, tác dụng, cổng dẫn đi đâu. Khung "Trên bàn có gì" cạnh bàn. Chú giải đưa bản đồ lên đầu, kèm mẹo. Thẻ cách chơi kể từng loại ô nó đặt | [architecture.md](../architecture.md) |
| 4. Số hàng quân | Cách chơi `ranks3` … `ranks7`, một thẻ có nút chọn số | [game.md](../rules/modes.md#cách-ghép) |
| 5. Hàng Tốt ngẫu nhiên | Cách chơi `front`: mỗi chỗ ở hàng đầu bốc một quân yếu | [game.md](../rules/modes.md#cách-ghép) |
| Giao thức | v30: `ModeInfo` nói thêm `tiles`, `portals`, `ranks`, `front`, `arranges`, `includes`; `clashes` kèm lý do; ván lưu `version` 7; PGN có `Edition` | [protocol.md](../protocol.md) |

## Các chỗ đụng nhau tìm ra khi rà

| Cặp | Trước | Bây giờ |
|---|---|---|
| Hai bên khác quân + Xáo hàng sau (chỗ user gặp) | chọn được cả hai | khóa kèm lý do |
| Nguyên tử + Đổi phe khi ăn | quân ăn nổ tung nên không bao giờ đổi phe | khóa |
| Benedict + Quân huyền thuật, Quân đoàn | bộ quân sống nhờ cách ăn riêng, mà không có nước ăn | khóa |
| Hai bên khác quân + chỉ quân cổ điển | host từ chối lúc bấm chơi | khóa từ đầu, kể cần chọn gì thêm |
| Tự xếp bộ quân, thế cờ + cách chơi bốc hay xáo quân | host từ chối lúc bấm chơi | khóa ở cả hai phía |
| Rừng + Sương mù, Ăn hết để thắng + Bắt buộc ăn | chọn cả hai không thêm gì | tự đánh dấu "đã có sẵn" |
| Hết nước là thua trên bàn cờ tướng, shogi… | cờ đó vốn đã có luật này | bàn đó không mời luật này |
| Tháp canh khi không có sương | nằm trên bàn mà không làm gì | không đặt |
| Lựa chọn nhớ từ lần trước có hai luật đụng nhau | form mở ra với cặp sai | tự bỏ phần đụng nhau (`repairCombo`) |

## Tiến độ

Xong 22/12/2026.

### Cách hiểu của Claude

- **"Đừng đặt giữa bàn"** hiểu là "đừng chỉ đặt giữa bàn": ô nào của bàn cũng có thể nhận, kể cả ở giữa và cả dưới chân quân. Thứ chặn, giữ hay giết quân (đá, nước, bùn, bom, bẫy, cửa) chỉ nằm trên ô trống và không kề Vua, vì nằm dưới quân thì quân đó kẹt ngay từ đầu.
- **Không đối xứng nhưng vẫn công bằng về số lượng**: mỗi bên một ô của mỗi vật thể và phần địa hình bằng nhau ở nửa bàn của mình; chỗ thì khác nhau. Không bên nào ăn được quân qua cổng ở nước đầu.
- **Hàng của Vua để trống**: để nhập thành không bị vướng.
- **Bản đồ vẽ tay** của biến thể có sẵn (`rocks-fog`, `labyrinth-12`…) giữ nguyên: đó là thiết kế của từng bản đồ.
- **Ván lưu và PGN cũ** giữ bản đồ đối xứng lúc lưu.
- **Số hàng quân**: hàng thêm vào có đủ quân như hàng sau, Hậu ở chỗ của Vua. Luôn còn ít nhất hai hàng trống giữa hai đội quân, nên bàn 8×8 tối đa 3 hàng, 16×16 tối đa 7.
- **Hàng Tốt ngẫu nhiên**: quân yếu (60 tới 260 điểm, Tốt = 100), hai bên cùng một hàng; muốn mỗi bên một hàng riêng thì bật thêm "Hai bên khác quân".

## Để lại

Cả ba mục đã xong ở [roadmap 36](36-so-hang-quan-moi-ban-va-luong-dia-hinh.md):

- ~~Số hàng quân trên bàn chữ thập, lục giác và bàn của cờ khác.~~
- ~~Hàng Tốt ngẫu nhiên trên bàn lục giác và bàn của cờ khác.~~
- ~~Tắt riêng từng loại địa hình hay chỉnh số lượng.~~
