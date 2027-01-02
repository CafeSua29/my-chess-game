# 56. Tộc hệ trên mọi bàn, đo lại cân bằng

**Trạng thái: XONG** 31/12/2026, nhật ký và số đo ở [history/56-toc-he-moi-ban.md](../history/56-toc-he-moi-ban.md). User yêu cầu 31/12/2026: "làm nốt các việc trong mục chưa có đi (chưa cần làm file cài đặt vội)", tức hai việc roadmap 52 để lại: bàn lục giác, Tam Quốc, Cờ Tư Lệnh chưa có tộc hệ, và sức của các mốc mới chỉ được đo sơ bằng bot. Không có câu hỏi nào phải chốt; chỗ Claude tự hiểu ở cuối file.

Luật và bảng mốc: [rules/synergy.md](../rules/synergy.md).

## Thiết kế

### Mốc theo loại bàn

"Bước thẳng bốn hướng" không có nghĩa trên ô lục giác, và quân của Cờ Tư Lệnh không có kỹ năng. Vì vậy một tộc hay hệ có thể có **bảng mốc riêng cho một loại bàn** (`Ground`), viết trong cùng file `data/traits/<id>.toml`:

| Bàn | Bảng mốc |
|---|---|
| ô vuông, tròn | `[[tiers]]` |
| lục giác | `[[hexagon]]`; thiếu thì tộc hệ đó không có quân nào ở đây |
| Tam Quốc | `[[kingdoms]]`; thiếu thì dùng `[[tiers]]` |
| Cờ Tư Lệnh | `[[commander]]`; thiếu thì dùng `[[tiers]]` |

- File bị từ chối khi một mốc dùng thứ mà bàn đó không có (áp sát trên bàn Tam Quốc, thu phục trên bàn Cờ Tư Lệnh…): mốc không được hứa điều không xảy ra.
- `Boon::given_to` hỏi `Ground` xem quân đã đổi còn đứng được trên bàn đó không; phần không hợp thì bỏ, như trước.
- Trong ván, `TraitInfo.tiers` là bảng của bàn đang chơi. Thư viện quân nhận thêm các bảng riêng (`elsewhere`).

### Bàn lục giác

- 55 quân họ `hex…` nhận tộc và hệ, theo quân ô vuông cùng tên; chỗ nào khác thì vì tộc đó có quá ít quân ở đây. Có 7 tộc (không có Vũ tộc, Vong linh, Tiên tộc) và đủ 8 hệ.
- Bộ mốc ít bậc hơn: mỗi tộc hệ có 3–20 quân.

### Bàn Cờ Tư Lệnh

- 21 quân họ `commander` nhận tộc và hệ; anh hùng giữ sức mạnh của quân gốc.
- Quân của binh chủng chỉ nhận **cách đi, cách bắn, tầm nhìn**: core không cho chúng kỹ năng. Vì vậy các tộc hệ có binh chủng có bảng riêng, toàn nước đi. Khí tài nặng không được mốc nào đưa qua sông.
- `[[losses]]`, `enlisted` viết lại theo các loại quân mới.

### Bàn Tam Quốc

Quân là quân ô vuông nên tộc hệ có sẵn. `[perpetual]` viết lại theo loại quân mới. Quân bị thu phục giữ mốc của nó.

### Đo lại

Roadmap 52 chỉ cho mốc vào **một** quân của mỗi loại, trong khi ván thật cả tám Tốt cùng nhận, nên các mốc có Tốt (Vương quốc, Lính, Thống soái) có thể bị đo thấp. `chess-cli tiers`:

- xếp đội như người chơi: tám Tốt vẫn là Tốt, và nhận mốc khi mốc cho chúng;
- `--board`: đo trên lục giác, Tam Quốc, Cờ Tư Lệnh; `--mode custom+fog`: đo trong sương;
- mục tiêu giữ như cũ: mốc đầu dưới 2 Tốt, mốc cuối 2–3 Tốt (65–75% điểm).

## Test bắt buộc

- core: mốc theo loại bàn; quân lục giác, Tam Quốc, binh chủng nhận đúng phần của mình; anh hùng giữ mốc; mất binh chủng vẫn thua đúng; sương không rò rỉ trên ba bàn.
- data: mọi quân có một tộc một hệ; mọi mốc của mọi bàn lên được bằng quân có thật và đổi được quân nó hứa; ván ngẫu nhiên trên mọi bàn.
- host: ván lưu, PGN trên ba bàn đọc lại đúng.
- e2e: chọn "Tộc hệ" trên bàn lục giác, bảng mốc nói đúng chữ của bàn đó.

## Cách hiểu của Claude (đổi được)

1. **Không làm file cài đặt**, theo lời user.
2. **"Chưa có người chơi thật thử" thì Claude không làm thay được.** Phần làm được là đo kỹ hơn: đội giống đội thật, nhiều bàn, trong sương.
3. **Quân lục giác theo tộc hệ của quân ô vuông cùng tên**, trừ khi tộc đó quá ít quân trên bàn này.
