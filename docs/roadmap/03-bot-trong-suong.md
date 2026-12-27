# 03 — Bot trong sương

**XONG** 15/12/2026. Việc đã làm, quyết định và số đo: [docs/history/03-bot-trong-suong.md](../history/03-bot-trong-suong.md). Cách bot chơi: [docs/rules/bots.md](../rules/bots.md), mục "Trong sương".

## Đặc tả gốc

**03 — Bot trong sương.** Belief (quân địch thấy lần cuối, số lượng còn lại), determinization (lấy mẫu N thế cờ khớp belief, gọi `search` cho từng mẫu, gộp điểm hoặc phiếu, chỉ xét `view.legal_moves`), lượng giá thêm nguy cơ mất vua từ các ô sương. Bot nghĩ trong thread (đa luồng nhưng vẫn tất định nhờ gộp theo thứ tự cố định). **CẦN CHỐT VỚI USER**: có thêm sự kiện công khai "quân bạn ở X vừa bị ăn" vào view không; có hiển thị "bot đang nghĩ X%" không. Bot nhìn xuyên sương nếu làm thì là `trait OmniscientBrain` riêng, gắn nhãn rõ trong UI. Mục tiêu: ≥ 90% trước greedy trên `fog` và `fantasy-fog`. Hướng nâng cấp: Obscuro (Zhang & Sandholm 2025, AI siêu người cho fog of war chess).

## Trả lời của user (15/12/2026)

- **Có** thêm sự kiện công khai "quân bạn ở X vừa bị ăn" vào view: `PlayerView.lost` (giao thức v7).
- **Không** hiển thị "bot đang nghĩ X%".

## Để lại

- `OmniscientBrain` (bot nhìn xuyên sương): không làm, đặc tả ghi là tùy chọn.
- ~~Hướng Obscuro (tìm kiếm trên tập thông tin, tính cả việc đối thủ suy luận về mình)~~: đã thử ở [roadmap 41](41-viec-con-lai-5.md), yếu hơn nên không dùng. Bot hiện đoán bàn rồi tìm một nước cộng các nước ăn quân trên mỗi lần đoán.
- ~~Quân địch mai phục tại chỗ: bot coi quân biến mất khỏi ô đang thấy là đã đi vào sương, chưa đoán nó có thể đang ẩn ở đó.~~ Xong ở [roadmap 39](39-viec-con-lai-3.md).
