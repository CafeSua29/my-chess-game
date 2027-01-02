# Tộc và hệ: kích mốc theo bộ quân

Roadmap 52, mở ra mọi bàn ở roadmap 56. Mỗi quân có một **tộc** và một **hệ**, như các game cờ tự hành. Bộ quân lúc bắt đầu có đủ số **loại quân khác nhau** của một tộc hay hệ thì đạt mốc, và các quân đó mạnh lên suốt ván. Có ở mọi trận của Phiêu lưu ([quest.md](quest.md)) và ở ván ghép có cách chơi "Tộc hệ" (`synergy`).

Chỉ lấy cơ chế chung của thể loại. Tên, lời và hiệu ứng là của game này.

## Luật

1. **Đếm loại quân, không đếm số con**: hai Mã tính một, tám Tốt tính một. Quân mang trang bị vẫn là loại quân gốc.
2. **Chốt lúc bắt đầu ván.** Quân chết giữa ván không làm mất mốc; quân phong cấp, thu phục hay gọi ra giữa ván không làm lên mốc.
3. Đạt mốc nào thì có mốc đó **và mọi mốc thấp hơn** của cùng tộc, hệ.
4. **Quân royal được đếm nhưng không nhận sức mạnh**: bắt Vua phải dễ như cũ.
5. Phần nào của mốc không hợp với một quân (thêm nước đi cho quân bất động, thêm nước nữa cho quân vốn đi nhiều bước) thì quân đó bỏ qua phần ấy, phần còn lại vẫn có. Quân không được thêm gì thì giữ nguyên.
6. Quân phong cấp ra là quân thường, không có mốc. Quân biến hình (`becomes`) giữ mốc ở mọi hình.
7. Mốc không tính vào điểm của bộ quân: đó là phần thưởng của việc xếp quân.
8. **Quân lão luyện**: mốc có `after_capture` (Chiến binh, Long tộc, Khổng lồ…) cho quân mạnh lên sau khi nó ăn quân lần đầu, tới hết ván. Giao diện vẽ thêm một ngôi sao vàng.
9. **Bàn khác thì mốc có thể khác** (roadmap 56): bàn lục giác, Tam Quốc, Cờ Tư Lệnh có bảng riêng ở cuối trang. Trong ván chỉ hiện mốc của bàn đang chơi; thư viện quân hiện cả bốn.

### Loại bàn

"Bước thẳng bốn hướng" không có nghĩa trên ô lục giác, và binh chủng của Cờ Tư Lệnh không có kỹ năng. `Ground` (`crates/core/src/ground.rs`) chia bàn theo thứ một mốc cho được:

| Bàn | Bảng mốc trong file | Mốc không cho được |
|---|---|---|
| ô vuông, tròn | `[[tiers]]` | |
| lục giác | `[[hexagon]]`; thiếu thì tộc hệ đó không có quân nào ở đây | quân, cách đi của ô vuông |
| Tam Quốc | `[[kingdoms]]`; thiếu thì dùng `[[tiers]]` | `approaches` |
| Cờ Tư Lệnh | `[[commander]]`; thiếu thì dùng `[[tiers]]` | `converts`, `grants`, tag `flying` |

Mốc dùng thứ ở cột cuối thì file bị từ chối: mốc không được hứa điều không xảy ra. Ngoài ra ở bàn Cờ Tư Lệnh:

- **Binh chủng chỉ nhận cách đi, cách bắn, tầm nhìn.** Cách bắn mới cũng là "bắn khi không vào được ô đó", như cách bắn sẵn có. Anh hùng giữ mốc của quân nó từng là. Nước **đi** mới của khí tài nặng không được qua sông (`from_zone`, `to_zone`).
- **Quân của cờ khác** nhận thêm kỹ năng nếu quân đó còn đánh cùng được (`may_enlist`).
- Luật mất cả hạm đội, không quân hay lục quân thì thua vẫn tính đúng với các quân đã đổi.

### Sương và mai phục

Bộ quân lúc đầu là công khai kể cả trong sương ([prepare.md](prepare.md)), nên mốc của mọi bên cũng công khai và không lộ gì mới. Đếm lại theo quân còn sống thì mỗi lần địch tụt mốc sẽ báo cho đối thủ biết quân nào vừa chết trong sương; vì thế mốc chốt lúc đầu. Thứ tự quân trong danh sách là royal trước, rồi đắt trước: không nói quân nào đứng ở đâu. Trước một trận của Phiêu lưu chỉ nêu mốc và loại quân của địch, không nêu số lượng.

## Cách làm

Một mốc là thay đổi trên **loại quân** người ta bắt đầu ván với nó. `chess_core::synergy::add_synergy` chạy sau khi ghép xong ván (`compose::write_game`, và `battle::compose` của Phiêu lưu): đếm từng bộ quân, làm ra các quân mới (`VariantDef.made`, id là `<quân gốc>__s<số>`), viết lại hàng quân bằng chúng, và ghi kết quả đếm vào `VariantDef.synergy`. Từ đó về sau đó là một biến thể bình thường: movegen, sương, va chạm với quân ẩn, bot, ký hiệu nước không cần biết gì về tộc hệ.

- `PieceKind::source_id()` là id của quân gốc; hỏi "đây có phải quân X không" ở ván có mốc thì dùng nó, đừng so `kind.id`.
- `PieceKind.letter` là chữ dùng để viết nước đi: chữ của quân gốc. Hai loại có thể chung một chữ, nên phân biệt quân cùng đích phải so chữ, không so loại. `symbol` vẫn là duy nhất trong ván (FEN, hàng quân đọc theo nó).
- `VariantInfo.synergy` cho giao diện biết tộc, hệ có mặt trong ván và kết quả đếm của từng bên, theo thứ tự lượt đi.

### Không đi cùng

| Với | Vì |
|---|---|
| biến thể `banqi`, `circular`, `byzantine` | luật gốc cố định bộ quân; quân riêng của chúng không có tộc hệ |
| luật chiếu hết | nhiều mốc không đi cùng nó; cách chơi `synergy` ép thắng bằng bắt Vua |
| `giveaway` (cờ ngược) | một bên thưởng đội mạnh, bên kia thắng nhờ mất quân |
| `drops` (thả quân) | quân đổi phe, mà tộc hệ đếm bộ quân lúc đầu |
| `double`, `progressive` | có mốc cho ăn xong đi thêm một nước, mà luật kia đã quy định số nước một lượt |
| `extinction` | có mốc biến quân thành loại khác, mà luật kia xử thua khi một loại không còn |
| `benedict` | nhiều mốc thưởng cho nước ăn |

Cờ úp thì đi cùng được: đội quân của mỗi bên vẫn công khai, chỉ chỗ đứng bị xáo.

Bot `fsf` từ chối ván có quân `revives_as` kèm lý do; các mốc khác nó dịch được như mọi quân lạ.

## Dữ liệu

`data/traits/<id>.toml`, tên file là id. Quân khai `traits = ["<tộc>", "<hệ>"]` trong file của nó: đúng một tộc và một hệ; quân riêng của `banqi` và cờ tròn (họ bắt đầu bằng `banqi`, `circular`) thì không khai. `chess-data` kiểm cả hai khi nạp.

```toml
id = "undead"
axis = "race"              # race (tộc) hay class (hệ)
order = 6                  # thứ tự trong trục của nó
name = "Vong linh"
name_en = "Undead"
description = "…"          # cả hai ngôn ngữ đều bắt buộc
description_en = "…"
icon = "skull"             # khóa trong QuestIcon.tsx

[[tiers]]                  # mốc ít quân đứng trước, tối đa 6 mốc
count = 2
description = "…"
description_en = "…"
to = "members"             # members (mặc định) hay army (cả đội)
max_cost = 200             # chỉ quân giá tới mức này; bỏ trống: mọi quân

[tiers.boon]
revives_as = "skeleton"    # id một quân, hay "self"
value = 20                 # bot coi quân đó đáng thêm bao nhiêu

[[hexagon]]                # bảng riêng của bàn lục giác, viết như [[tiers]]; còn [[kingdoms]], [[commander]]
```

Trường của `boon`: `sight`, `detect` (cộng thêm); `bomb_proof`, `warded`, `kills_captor`, `respawns`, `moves_again`, `converts`, `returns`, `approaches`, và từ roadmap 67 `paralyzes`, `withdraws`, `pinches`, `mirrors`, `perishes`; `guards`, `shields` (số bước Vua), `steps` (số bước một lượt): lấy số lớn hơn giữa quân và `boon`; `explodes` (bán kính); `grants`, `moves_of` (id một quân); `revives_as`; `tags`; `[[tiers.boon.moves]]` (như `[[moves]]` của quân); `[tiers.boon.after_capture]` (một `boon` nữa, có sau lần ăn đầu tiên); `value`. `value` **không được bỏ quên**: bot đổi quân theo nó.

Tám trường của roadmap 67 là kỹ năng `PieceDef` đã có; chưa mốc nào dùng, dấu ấn và di vật của Phiêu lưu dùng ([quest-growth.md](quest-growth.md)). Phần làm quân không hợp lệ thì `Boon::given_to` tự bỏ (`steps` với quân `moves_again` hay `perishes`, `mirrors` với quân phong cấp khi ăn); `withdraws`, `pinches` không có ở Tam Quốc, `mirrors` không có ở Cờ Tư Lệnh (`Boon::unheard_of`).

`revives_as` (cũng là trường của quân): chết thì trở lại ở góc bên mình thành loại quân này. Khác `respawns` (trở lại mãi mãi): quân trở lại không có `revives_as` nữa, nên chỉ một lần.

## Mốc hiện có

Cột "Quân" đếm cả quân royal. Các bảng này chép từ `data/traits`; sửa dữ liệu thì sửa cả ở đây.

### Bàn ô vuông, bàn tròn: tộc (10)

| Tộc | Quân | Mốc | Được gì (cộng dồn) |
|---|---|---|---|
| **Vương quốc** `human` | 89 | 3 | Quân Vương quốc giá tới 2 điểm bước ngang được một ô (không ăn). |
|  |  | 5 | Mọi quân Vương quốc lùi thẳng được một ô (không ăn). |
|  |  | 7 | Quân Vương quốc giá tới 2 điểm ăn được một quân thì từ đó đi và ăn thêm được một ô theo tám hướng. |
| **Đông triều** `eastern` | 27 | 2 | Quân Đông triều tiến chéo được một ô (không ăn). |
|  |  | 4 | Quân Đông triều giá tới 2 điểm ăn được bằng bước chéo đó. |
|  |  | 6 | Quân Đông triều giá tới 2 điểm ăn được một quân thì từ đó đi thêm như Kim tướng. |
| **Thú tộc** `beast` | 65 | 3 | Quân Thú tộc giá tới 4 điểm bước thẳng được một ô theo bốn hướng (không ăn). |
|  |  | 5 | Quân Thú tộc giá tới 2 điểm ăn được bằng bước thẳng đó. |
|  |  | 7 | Quân Thú tộc giá tới 3 điểm đã ăn một quân thì mỗi lần ăn sau đó phải đi thêm một nước. |
| **Vũ tộc** `avian` | 22 | 2 | Quân Vũ tộc bay qua địa hình chặn đường và nhảy thẳng được hai ô (không ăn). |
|  |  | 4 | Quân Vũ tộc giá tới 3 điểm ăn được bằng cú nhảy hai ô đó. |
| **Long tộc** `dragon` | 15 | 2 | Quân Long tộc bước được một ô theo tám hướng (không ăn). |
|  |  | 3 | Quân Long tộc ăn được quân đứng sát mình theo hàng ngang, hàng dọc, và không sợ bom. |
|  |  | 4 | Quân Long tộc ăn được một quân thì từ đó phun lửa: đi theo đường thẳng tới sát trước mặt một quân địch là thiêu luôn quân đó. |
| **Vong linh** `undead` | 16 | 2 | Quân Vong linh chết thì trở lại một lần ở góc bàn bên mình, thành Bộ xương. |
|  |  | 4 | Quân Vong linh giá tới 4 điểm trở lại thành Plaguebearer thay cho Bộ xương: quân thường nào ăn nó thì cũng thành Plaguebearer. |
| **Linh tộc** `spirit` | 17 | 2 | Quân Linh tộc đi xuyên đá, không bị dịch chuyển tới ăn, và bước chéo được một ô (không ăn). |
|  |  | 3 | Quân Linh tộc hiện ra được ở ô cách đúng ba ô theo đường thẳng (không ăn). |
|  |  | 4 | Quân Linh tộc giá tới 3 điểm chết thì nổ: mọi quân kề bên chết theo. |
| **Tiên tộc** `fae` | 22 | 2 | Quân Tiên tộc nhìn xa thêm một ô, dò mai phục xa thêm một ô, và nhảy được như Mã (không ăn). |
|  |  | 4 | Quân Tiên tộc đi và ăn được một ô theo đường chéo. |
| **Khổng lồ** `giant` | 14 | 2 | Quân Khổng lồ phá đá trên đường và bước thẳng được một ô theo bốn hướng (không ăn). |
|  |  | 3 | Bước thẳng đó cũng ăn được. |
|  |  | 4 | Quân Khổng lồ ăn được một quân thì từ đó đi thẳng được tới ba ô, ăn được. |
| **Cơ giới** `construct` | 39 | 2 | Quân Cơ giới không sợ bom và tiến thẳng được một ô (không ăn). |
|  |  | 4 | Quân Cơ giới giá tới 4 điểm bị phá thì nổ: mọi quân kề bên chết theo. |

### Bàn ô vuông, bàn tròn: hệ (8)

| Hệ | Quân | Mốc | Được gì (cộng dồn) |
|---|---|---|---|
| **Lính** `soldier` | 45 | 2 | Lính lùi chéo được một ô (không ăn). |
|  |  | 4 | Lính tiến chéo được một ô (không ăn). |
| **Chiến binh** `warrior` | 43 | 2 | Chiến binh ăn được một quân thì từ đó đi thêm như Vua. |
|  |  | 4 | Chiến binh đã ăn quân còn nhảy được như Mã (không ăn). |
|  |  | 6 | Cú nhảy như Mã đó cũng ăn được. |
| **Kỵ binh** `rider` | 54 | 2 | Kỵ binh bước thẳng được một ô theo bốn hướng (không ăn). |
|  |  | 4 | Kỵ binh bước chéo được một ô (không ăn). |
|  |  | 6 | Kỵ binh giá tới 4 điểm ăn được quân đứng sát mình theo hàng ngang, hàng dọc. |
| **Xạ thủ** `ranger` | 35 | 2 | Xạ thủ nhìn xa thêm hai ô và lùi thẳng được tới hai ô (không ăn). |
|  |  | 4 | Xạ thủ ăn được quân cách đúng hai ô theo đường thẳng, kể cả có quân chắn giữa. |
| **Pháp sư** `mage` | 39 | 2 | Pháp sư không bị dịch chuyển tới ăn và bước thẳng được một ô theo bốn hướng (không ăn). |
|  |  | 4 | Pháp sư hiện ra được ở ô cách đúng hai ô theo đường chéo (không ăn). |
|  |  | 6 | Pháp sư giá tới 5 điểm đã ăn một quân thì quân nào nó ăn sau đó sang phe mình, đứng ở ô Pháp sư vừa rời. |
| **Sát thủ** `assassin` | 39 | 2 | Sát thủ nhảy chéo được hai ô (không ăn). |
|  |  | 4 | Sát thủ giá tới 5 điểm đã ăn một quân thì mỗi lần ăn sau đó biến về ô vừa đi. |
| **Hộ vệ** `guardian` | 38 | 2 | Quân nào ăn Hộ vệ giá tới 4 điểm thì chết theo. |
|  |  | 4 | Hộ vệ bước được một ô theo tám hướng (không ăn). |
| **Thống soái** `leader` | 33 | 2 | Mọi quân giá tới 2 điểm của đội bước ngang được một ô (không ăn). |
|  |  | 3 | Quân đứng cạnh một Thống soái (trừ Vua) đi và ăn thêm được một ô theo đường chéo. |
|  |  | 4 | Mọi quân giá tới 4 điểm của đội lùi thẳng được một ô (không ăn). |

### Bàn lục giác

"Kề" là qua một cạnh của ô (sáu hướng), "qua góc" là ô ở đầu một góc (sáu hướng). Vũ tộc, Vong linh, Tiên tộc không có quân nào ở đây.

| Tộc, hệ | Quân | Mốc | Được gì (cộng dồn) |
|---|---|---|---|
| **Vương quốc** `human` | 19 | 3 | Quân Vương quốc giá tới 2 điểm bước ngang qua góc được một ô (không ăn). |
|  |  | 5 | Mọi quân Vương quốc lùi thẳng được một ô (không ăn). |
|  |  | 7 | Quân Vương quốc giá tới 2 điểm ăn được một quân thì từ đó đi và ăn thêm được một ô, qua cạnh hay qua góc. |
| **Đông triều** `eastern` | 6 | 2 | Quân Đông triều nhảy qua một ô để tiến đúng hai ô theo ba hướng trước mặt (không ăn). |
|  |  | 4 | Quân Đông triều giá tới 3 điểm ăn được bằng cú nhảy đó. |
| **Thú tộc** `beast` | 8 | 3 | Quân Thú tộc nhảy được như Mã (không ăn). |
|  |  | 5 | Quân Thú tộc giá tới 3 điểm ăn được bằng cú nhảy đó. |
| **Long tộc** `dragon` | 3 | 2 | Quân Long tộc ăn được một quân thì từ đó phun lửa: đi theo đường thẳng tới sát trước mặt một quân địch là thiêu luôn quân đó. |
|  |  | 3 | Quân Long tộc không sợ bom và nhảy được như Mã (không ăn). |
| **Linh tộc** `spirit` | 7 | 2 | Quân Linh tộc đi xuyên đá, không bị dịch chuyển tới ăn, và nhảy thẳng được đúng hai ô (không ăn). |
|  |  | 3 | Quân Linh tộc hiện ra được ở ô cách đúng ba ô theo đường thẳng (không ăn). |
|  |  | 4 | Quân Linh tộc giá tới 4 điểm chết thì nổ: mọi quân ở ô kề chết theo. |
| **Khổng lồ** `giant` | 3 | 2 | Quân Khổng lồ phá đá trên đường và bước qua đầu quân khác: nhảy thẳng đúng hai ô (không ăn). |
|  |  | 3 | Quân Khổng lồ ăn được một quân thì từ đó cú nhảy hai ô cũng ăn được, và đi thêm được một ô mọi hướng. |
| **Cơ giới** `construct` | 9 | 2 | Quân Cơ giới không sợ bom và tiến chéo qua góc được một ô (không ăn). |
|  |  | 4 | Quân Cơ giới giá tới 4 điểm bị phá thì nổ: mọi quân ở ô kề chết theo. |
| **Lính** `soldier` | 8 | 2 | Lính lùi chéo qua góc được một ô (không ăn). |
|  |  | 4 | Lính đi và ăn được một ô ngang qua góc. |
| **Chiến binh** `warrior` | 7 | 2 | Chiến binh ăn được một quân thì từ đó nhảy được như Mã (không ăn). |
|  |  | 4 | Cú nhảy như Mã đó cũng ăn được. |
| **Kỵ binh** `rider` | 9 | 2 | Kỵ binh bước được sang một ô kề (không ăn). |
|  |  | 4 | Kỵ binh bước chéo qua góc được một ô (không ăn). |
|  |  | 6 | Kỵ binh giá tới 4 điểm ăn được quân ở ô kề. |
| **Xạ thủ** `ranger` | 5 | 2 | Xạ thủ nhìn xa thêm hai ô và lùi thẳng được tới hai ô (không ăn). |
|  |  | 4 | Xạ thủ ăn được quân cách đúng hai ô theo đường thẳng, kể cả có quân chắn giữa. |
| **Pháp sư** `mage` | 8 | 2 | Pháp sư không bị dịch chuyển tới ăn và nhảy thẳng được đúng hai ô (không ăn). |
|  |  | 4 | Pháp sư hiện ra được ở ô cách đúng hai ô theo đường chéo qua góc (không ăn). |
|  |  | 6 | Pháp sư giá tới 5 điểm đã ăn một quân thì quân nào nó ăn sau đó sang phe mình, đứng ở ô Pháp sư vừa rời. |
| **Sát thủ** `assassin` | 5 | 2 | Sát thủ nhảy được đúng hai ô theo đường chéo qua góc (không ăn). |
|  |  | 4 | Sát thủ giá tới 5 điểm đã ăn một quân thì mỗi lần ăn sau đó biến về ô vừa đi. |
| **Hộ vệ** `guardian` | 9 | 2 | Quân nào ăn Hộ vệ giá tới 4 điểm thì chết theo. |
|  |  | 4 | Hộ vệ bước được sang một ô kề (không ăn). |
| **Thống soái** `leader` | 4 | 2 | Mọi quân giá tới 2 điểm của đội bước ngang qua góc được một ô (không ăn). |
|  |  | 3 | Quân đứng cạnh một Thống soái (trừ Vua) đi và ăn thêm được một ô chéo qua góc. |

### Bàn Cờ Tư Lệnh

Cột "Quân" chỉ đếm binh chủng, cả anh hùng. Quân của cờ khác đánh cùng thì giữ tộc hệ của nó. Tộc, hệ không có trong bảng thì dùng mốc của bàn ô vuông.

| Tộc, hệ | Quân | Mốc | Được gì (cộng dồn) |
|---|---|---|---|
| **Vương quốc** `human` | 9 | 4 | Quân Vương quốc giá tới 2 điểm đi và ăn được một ô theo đường chéo. |
|  |  | 6 | Quân Vương quốc giá tới 2 điểm bắn được quân cách đúng hai ô theo tám hướng, kể cả có quân chắn giữa. |
| **Vũ tộc** `avian` | chỉ quân khách | 2 | Quân Vũ tộc nhảy thẳng được hai ô (không ăn). |
|  |  | 4 | Quân Vũ tộc ăn được quân cách đúng hai ô theo tám hướng, kể cả có quân chắn giữa. |
| **Long tộc** `dragon` | chỉ quân khách | 2 | Quân Long tộc bước được một ô theo tám hướng (không ăn). |
|  |  | 3 | Quân Long tộc ăn được quân đứng sát mình theo hàng ngang, hàng dọc. |
|  |  | 4 | Quân Long tộc phun lửa: ăn được quân cách đúng hai ô theo tám hướng, kể cả có quân chắn giữa. |
| **Vong linh** `undead` | chỉ quân khách | 2 | Quân Vong linh chết thì trở lại một lần ở góc bàn bên mình, thành Bộ xương. |
|  |  | 4 | Quân Vong linh giá tới 5 điểm trở lại nguyên như cũ, thay cho Bộ xương. |
| **Cơ giới** `construct` | 12 | 5 | Quân Cơ giới giá tới 2 điểm bước chéo được một ô (không ăn, không qua sông). |
|  |  | 7 | Quân Cơ giới giá tới 3 điểm bắn được quân cách đúng bốn ô theo tám hướng, kể cả có quân chắn giữa. |
| **Lính** `soldier` | 4 | 2 | Lính tiến thẳng được đúng hai ô, qua đầu quân khác (không ăn). |
|  |  | 4 | Lính bắn được quân cách đúng hai ô ngay trước mặt, kể cả có quân chắn giữa. |
| **Kỵ binh** `rider` | 4 | 2 | Kỵ binh nhảy được như Mã (không ăn). |
|  |  | 4 | Kỵ binh giá tới 4 điểm ăn được bằng cú nhảy đó. |
| **Xạ thủ** `ranger` | 6 | 3 | Xạ thủ giá tới 3 điểm nhìn xa thêm hai ô và bắn được quân ở cách một nước Mã. |
|  |  | 5 | Xạ thủ giá tới 3 điểm bắn được quân cách đúng bốn ô theo đường thẳng, kể cả có quân chắn giữa. |
| **Pháp sư** `mage` | chỉ quân khách | 2 | Pháp sư không bị dịch chuyển tới ăn và bước thẳng được một ô theo bốn hướng (không ăn). |
|  |  | 4 | Pháp sư hiện ra được ở ô cách đúng hai ô theo đường chéo (không ăn). |
|  |  | 6 | Pháp sư giá tới 5 điểm ăn được quân cách đúng hai ô theo đường chéo, kể cả có quân chắn giữa. |
| **Hộ vệ** `guardian` | 4 | 2 | Hộ vệ bước chéo được một ô (không ăn, không qua sông). |
|  |  | 4 | Hộ vệ giá tới 4 điểm ăn được quân cách một hay hai ô theo đường chéo, kể cả có quân chắn giữa. |
| **Thống soái** `leader` | 3 | 2 | Mọi quân giá tới 2 điểm của đội tiến chéo được một ô (không ăn, không qua sông). |
|  |  | 4 | Mọi quân giá tới 2 điểm của đội ăn được bằng bước chéo đó. |

### Bàn Cờ Tam Quốc

Như bàn ô vuông, trừ Long tộc: bàn này không có nước áp sát.

| Tộc, hệ | Quân | Mốc | Được gì (cộng dồn) |
|---|---|---|---|
| **Long tộc** `dragon` | 15 | 2 | Quân Long tộc bước được một ô theo tám hướng (không ăn). |
|  |  | 3 | Quân Long tộc ăn được quân đứng sát mình theo hàng ngang, hàng dọc, và không sợ bom. |
|  |  | 4 | Quân Long tộc phun lửa: ăn được quân cách đúng hai ô theo tám hướng, kể cả có quân chắn giữa. |

## Đo sức

Đổi số hay thêm mốc thì đo lại:

```
cargo run --release -p chess-cli -- tiers --traits dragon,mage --games 96 --nodes 600 --threads 6
cargo run --release -p chess-cli -- tiers --board hex-11 --mode custom+fog --traits assassin
```

Mỗi ván các bên cùng một bộ quân: bộ quân thường của bàn, thay vài quân cho vừa đủ số loại của tộc hay hệ đó. Chỉ một bên có mốc, và mọi quân nó nhắm tới đều nhận, cả tám Tốt; các bên đổi vai, từ những khai cuộc bốc ngẫu nhiên. `--board` là bàn (mặc định `square-8`), `--mode` là loại cờ và cách chơi (quân ẩn thân cần `custom+fog`). Cột `worth` là mọi mốc tới đó đáng bao nhiêu phần trăm Tốt cho cả đội, `score` là tỉ lệ điểm của bên có mốc. Mục tiêu: mốc đầu dưới 2 Tốt, mốc cuối 2–3 Tốt (khoảng 65–75% điểm): xếp đủ quân cho mốc cuối phải đáng công, nhưng không quyết định ván. Sai số của 64 ván khoảng 6 điểm phần trăm, nên kết quả cao phải đo lại bằng `--seed` khác. Số đo của các mốc hiện có: [history/56-toc-he-moi-ban.md](../history/56-toc-he-moi-ban.md#số-đo).

Rút ra khi đo, để lần sau khỏi thử lại (mỗi con số là cho cả mốc):

| Cho **mọi** quân của tộc hay hệ | Đáng |
|---|---|
| quân bị ăn sang phe mình (6 quân) | trên 10 Tốt, thắng 100% |
| ăn xong đi thêm một nước (4–7 quân) | 6–8 Tốt |
| chết thì nổ, hay trở lại nguyên vẹn (4 quân) | 5–7 Tốt |
| quân nào ăn nó cũng chết theo, cộng bước như Vua (4 quân) | 7 Tốt |
| đổi chỗ với quân bất kỳ (3 quân) | 4,5 Tốt |
| một bước ngắn chỉ đi không ăn (2–3 quân) | 0–1 Tốt |

| Cho **cả tám Tốt** (Vương quốc, Lính) | Đáng |
|---|---|
| quân nào ăn nó cũng chết theo | trên 8 Tốt, thắng 92–100% (chỉ cho quân từ 3 điểm trở lên cũng vậy: Vua không dám ăn quân áp sát) |
| tiến chéo không ăn, cộng ăn được quân ngay trước mặt | 6 Tốt |
| tiến chéo không ăn | 2–2,5 Tốt |
| lùi hay bước ngang, không ăn | 0–1 Tốt |

Muốn dùng một thứ mạnh thì giới hạn bằng `max_cost`, hay chỉ cho sau lần ăn quân đầu tiên (`after_capture`).

## Trong Phiêu lưu

- Đếm các quân **khỏe** của đội (quân bị thương không ra trận). `QuestView.traits` là của mình, `StageView::Battle.enemy_traits` là của địch: kẻ địch cũng có mốc.
- **Ấn** (`data/quest/emblems.toml`, 18 cái): trang bị có `emblem = "<tộc hay hệ>"`, làm quân mang nó được tính thêm vào tộc, hệ đó và nhận mốc. Tốn chỗ trang bị duy nhất của quân; quân vốn thuộc tộc, hệ đó thì không đeo được.
- **Phần thưởng nghiêng về thứ đang có**: 35% số lần bốc quân ưu tiên quân đưa một tộc, hệ đã có từ hai loại tới gần mốc kế (`LEANING`); 30% số trang bị là ấn (`EMBLEMS`), ưu tiên ấn của tộc, hệ đã bắt đầu.
- Trận đang đánh dở lúc nâng cấp app thì chơi tiếp không mốc (`Battle.synergy = false` khi file cũ không ghi), vì nước đã đi được chơi lại từ đầu.

## Test

- `crates/core/tests/synergy.rs`: đếm, mốc cộng dồn, royal không nhận, trở lại đúng một lần, quân lão luyện, hai bên khác mốc, sương không rò rỉ, tổ hợp bị từ chối, file sai.
- `crates/data/tests/synergy.rs`: mọi quân có đúng một tộc, một hệ; mọi mốc của mọi bàn lên được bằng quân có thật và đổi được quân nó nhắm tới; mỗi tộc có quân chủ lực; ván ngẫu nhiên với mọi mốc.
- `crates/data/tests/synergy_boards.rs`: lục giác, Tam Quốc, Cờ Tư Lệnh: đúng bảng mốc, mỗi bên đếm riêng, sương không rò rỉ, mất hạm đội vẫn thua, anh hùng giữ mốc, khí tài nặng không vượt sông.
- `crates/data/tests/quest_rules.rs`: ấn, phần thưởng nghiêng, trận tính mốc hai bên.
- `crates/host/tests/synergy.rs`: ai cũng được báo mốc, chữ của nước đi, ván lưu và PGN đọc lại đúng.
- `app/src/renderer/src/shared/lib/synergy.test.ts`, e2e `smoke.mjs` và `quest.mjs`.
