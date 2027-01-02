# Roadmap 39 — Các việc còn lại (đợt 3)

User yêu cầu 23/12/2026: "làm nốt các việc còn thiếu/còn lại/chưa làm đi". Không cần chốt. Việc lấy từ mục "Để lại" của các roadmap cũ. Giao thức v33, file lưu `version` 10, PGN `Edition` 39.

## Việc đã làm

| Việc | Kết quả | Từ |
|---|---|---|
| Thế cờ xếp tay | Mọi bàn, mọi số người: chữ thập, lục giác, Tam Quốc, bàn của cờ khác ([prepare.md](../rules/prepare.md#thế-cờ-xếp-tay)) | 35, 36 |
| Bộ quân riêng, cấm quân trên bàn lục giác | Hai tới sáu người, cả trong phòng online | 36 |
| Người xem phòng online | Tối đa 8 người, vào lúc nào cũng được; ván có gì bị che thì chỉ thấy những gì mọi người chơi đều tự biết, trừ khi một người chơi cho xem ([fog.md](../rules/fog.md#người-xem-phòng-online), [protocol.md](../protocol-types.md#người-xem-v33)) | 35 |
| Bàn Tam Quốc | Cách chơi Sông, dòng chảy, sự kiện địa hình; biến thể mới `red-cliffs` (Trận Xích Bích) ([map.md](../rules/map-boards.md#bàn-tam-quốc)) | 19, 33, 35 |
| Gợi ý | Nêu tới ba nước, mỗi nước kèm khả năng thắng, kể cả trong sương ([bots.md](../rules/bots.md#gợi-ý)) | 17, 29, 32 |
| Elo ở loại cờ khác | `alphabeta` mức 2 và 4 đo ở cờ tướng, shogi, crazyhouse, makruk: cờ tướng ngang cờ vua, shogi và crazyhouse thấp hơn ở mức 4 ([bots.md](../rules/bots.md#elo-của-các-mức)) | 24, 35 |
| Bot và mai phục | `alphabeta` nhớ quân biến mất trước mắt nó và tránh chỗ quân đó có thể đang ẩn ([bots.md](../rules/bots-fog.md#quân-mai-phục-tại-chỗ-roadmap-39)) | 03, 09 |

## Cách hiểu của Claude

- **Người xem thấy gì trong sương**: roadmap 35 ghi "cần quyết định". Claude chọn cách an toàn: mặc định không thấy gì hơn người chơi nào, vì người xem có thể mách nước. Người chơi nào muốn thì tự bật cho xem góc nhìn của mình. Vì cùng lý do, câu người xem nói lúc ván đang chơi không tới người chơi.
- **Hướng nước trên bàn Tam Quốc** theo chủ của mỗi nửa bàn, nên ba nước như nhau. Ở ngã ba, nơi bước tới rẽ sang hai ô, quân đứng yên thay vì bốc thăm.
- **Sông nằm sau lưng Tốt**, không ở bờ: Tốt đứng ngay trên bờ. `red-cliffs` thì cố ý ngập bờ. Đội quân 5 hàng không chừa hàng nào trống, nên khi đó nước chảy dưới chân hàng tốt.
- **"Phân tích khi ván còn chơi trong sương"** (roadmap 17) làm thành gợi ý nhiều nước, không mở bàn phân tích giữa ván: bàn phân tích cần đi thử trên một bàn cụ thể, mà bàn đó người chơi không được thấy.
- **Bộ quân ván hơn hai người** viết theo phía Trắng rồi quay sang góc của từng người, như trên bàn Tam Quốc.

## Lỗi cũ tìm ra

Bộ quân **bốc theo seed** (`arcane`, `legion`, trộn loại cờ…) trên bàn nhỏ có lúc cho Trắng ăn Vua ngay nước đầu tiên. Nay bốc lại, vẫn vướng thì bỏ loại quân đó khỏi túi. Ván lưu và PGN cũ vẫn mở ra đúng bộ quân cũ.

## Để lại

- ~~Chỉnh lịch dời cổng; `[scatter]` rải cổng và bốc sự kiện theo seed; sông trên bàn 9 hàng; bàn kim cương, bát giác, vành khuyên; quân khách có kỹ năng, nhảy qua ngòi, phong cấp trên bàn Cờ Tư Lệnh; Fairy-Stockfish làm máy phân tích sau ván~~: xong ở [roadmap 40](40-viec-con-lai-4.md).

Chưa ai làm:

- **Đo Elo với người thật** (công cụ đo có từ [roadmap 41](41-viec-con-lai-5.md)); thử online qua hai mạng khác nhau: chỉ user làm được.
- ~~Fairy-Stockfish trong các lần đoán của bot trong sương~~: xong ở [roadmap 41](41-viec-con-lai-5.md).
- ~~Hướng Obscuro (bot suy luận về việc đối thủ đoán gì về mình, roadmap 03)~~: đã thử ở [roadmap 41](41-viec-con-lai-5.md), yếu hơn nên không dùng.
