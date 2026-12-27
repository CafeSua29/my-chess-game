# Roadmap 26 — Luật thi đấu: đuổi mãi, xếp quân và tính điểm của janggi, luật lặp trong sương

User yêu cầu (21/12/2026), không cần chốt:

> làm nốt các việc trong mục còn thiếu đi

"Mục còn thiếu" là phần cuối báo cáo của [roadmap 24](24-nhieu-nguoi-va-viec-de-lai.md):

1. Đuổi mãi mới xử trường hợp một quân đuổi một quân; phức tạp hơn thì hòa.
2. `janggi` chưa tính điểm khi hòa và chưa cho chọn cách xếp Mã, Tượng.
3. Chiếu mãi, đuổi mãi và luật đổi Lion chỉ có ở ván hai người, không sương, không mai phục: trong sương, các luật này sẽ làm lộ chuyện ngoài tầm nhìn.

## Thiết kế

| Phần | Việc |
|---|---|
| A | Luật đuổi mãi theo chương 4 luật Liên đoàn Cờ tướng châu Á (AXF), kiểm bằng chính các hình trong sách |
| B | Janggi: `[points] counts = "kept"` (ván đáng lẽ hòa thì tính điểm quân còn lại, bên đi sau cộng 1,5) và `[[lineups]]` (mỗi bên chọn một trong bốn cách xếp Mã, Tượng, bên đi sau chọn trước) |
| C | Chiếu mãi, đuổi mãi cho ván có gì bị che và ván hơn hai người; luật đổi Lion, phong cấp khi vào vùng trong sương |

Nguyên tắc của phần C: mỗi người chỉ bị xét theo **những gì chính người đó thấy**. Khi cảnh mình thấy trở lại lần thứ ba mà nước nào của mình ở giữa cũng là chiếu (hay cùng dọa một quân), thì mình thua. Người đó luôn tự tính ra được điều này, nên lúc ván kết thúc và danh sách nước không nói gì họ chưa biết. Hòa vì thế cờ thật lặp lại thì không có trong sương: nó sẽ nói rằng ngoài tầm nhìn không có gì đổi.

## Test bắt buộc

- `asian_rules.rs`: mọi hình của chương 4 đi được đều phải ra đúng phán quyết của sách.
- Luật nào xét trong sương cũng có test chứng minh view và danh sách nước giống hệt dù ngoài tầm nhìn có gì.
- Janggi: perft không đổi; lưu, nạp, PGN, đi lại, phòng online giữ đúng cách xếp quân.
- e2e: chọn cách xếp, đi, hai bên bỏ lượt, thắng điểm.

## Đã làm

Xong 22/12/2026, giao thức v22.

- **A**: `repetition.rs` xét theo từng quân có tên: một quân địch bị đuổi suốt vòng lặp, bằng một hay nhiều quân thay nhau, thì bên đuổi thua. Quân bị ghim không bảo vệ được; mời đổi quân cùng loại không phải đuổi trừ khi quân kia bị ghim; quân bị dọa sẵn mà được quân khác che rồi thôi che thì không tính là đuổi. Đi lại 97 hình, đúng cả 97. Bản đầu (roadmap 24) coi hai quân cùng đuổi một quân là hòa: sai với luật AXF, đã sửa.
- **B**: hai bên chọn cách xếp quân trước nước đầu tiên (hành động `*arrange`, không phải nước đi, không tốn giờ, có trong file lưu và PGN). Ván đáng lẽ hòa thì tính điểm; `PlayerView.passed` cho hai bên biết đối thủ vừa bỏ lượt.
- **C**: `xiangqi-fog`, `three-kingdoms`, `three-kingdoms-fog` có chiếu mãi và đuổi mãi; ván ba người thì người phạm lỗi bị loại, người khác chơi tiếp, và thế lặp ba lần thì hòa. Biến thể mới `chu-shogi-fog` với luật đổi Lion và phong cấp theo những gì mình thấy.
- **Bot**: `alphabeta` chọn cách xếp quân, thấy thắng điểm trong cây tìm kiếm, và trong sương tránh nước làm nó thua vì lặp; `greedy` biết bỏ lượt khi việc đó thắng điểm. Cách nghĩ dự phòng trong sương (`sight.rs`) nhanh hơn nhiều mà không đổi nước nào, xem mục "Tốc độ" ở [bots.md](../rules/bots.md).
- **Giao diện**: bốn nút xếp quân có hình từng quân, điểm trên thanh người chơi, chữ của mọi luật bằng hai ngôn ngữ.

Chi tiết luật ở [game.md](../rules/game.md), phần chống lộ ở [fog.md](../rules/fog.md), giao thức ở [protocol.md](../protocol.md).

## Khác với luật gốc

- **AXF**: hình 61 bỏ ra vì nước in trong sách không đi được từ thế in trong hình. Vòng lặp được xử ở lần thứ ba, không có trọng tài cảnh cáo trước.
- **Janggi**: không có luật "chênh 30 điểm thì xử thắng" và không có đuổi mãi, vì Claude không tìm được bản luật chính thức nào nói rõ. Hòa thỏa thuận vẫn là hòa.
- **Lion trong sương**: ăn Lion ở xa mà trong sương có quân canh thì được phép, và mất Lion.

## Để lại

- ~~Fairy-Stockfish chơi `janggi` bằng biến thể có sẵn của nó~~: đã làm ở roadmap 29 (gửi thế đã xếp quân; FSF tính điểm giống core).
- `alphabeta` trong sương với hơn hai người vẫn chấm nước như `greedy` (từ roadmap 15; roadmap 29 đo hai cách tìm kiếm, đều yếu hơn). Từ [roadmap 35](35-luc-giac-tam-quoc-va-phong.md) nó đoán quân của từng đối thủ và mạnh hơn hẳn `greedy`.
- Mai phục với janggi: `[[lineups]]` và `counts = "kept"` bị từ chối khi có gì bị che.
