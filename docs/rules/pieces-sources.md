# Quân lấy từ game khác

## Quân lấy từ game khác

User yêu cầu (14/12/2026) thêm quân từ các game cờ có quân tùy biến, trong đó có **The Ouroboros King** (game roguelike cờ, user có cài). Ngày 15/12/2026 user yêu cầu thêm **đủ mọi quân** của game đó, làm lại cho đúng những quân lệch gốc, cài trước cơ chế còn thiếu, và cho phép đọc toàn bộ file của game để kiểm tra. Cách làm:

- Chỉ lấy **cách đi và luật** của quân. Nguồn: bảng quân game tự ghi ra file log của nó (57 quân, cột luật đi), và mã của game (đọc bằng công cụ dịch ngược .NET) cho những chỗ bảng mô tả không rõ. Không dùng tên nhân vật, hình, chữ của game đó: quân mang tên truyền thống của fairy chess (Griffon, Manticore…) hoặc tên riêng của Fog Chess (họ `rogue`).
- Cách đi đã có sẵn thì dùng quân có sẵn, không thêm file trùng: Tượng + Vua = `dragon_horse`, Xe + Vua = `dragon_king`, trượt chéo + trượt dọc = `flying_ox`, Xe + Tượng + Mã = `amazon` (thêm `warded`), Xe + Mã = `chancellor`, Tượng + Mã = `archbishop`, nhảy tới viền hình vuông 5x5 quanh nó = `squirrel`, một hoặc hai bước Mã cùng hướng = `skyrider`, và các quân cờ vua.
- Đủ 57/57 quân của game có quân tương ứng (15/12/2026). Quân họ `rogue`:

| id | Cách đi |
|---|---|
| `chimera` | Griffon + Manticore: một bước bất kỳ rồi trượt tiếp, rẽ 45° ra ngoài; dịch chuyển không ăn được |
| `roc` | Griffon + Xe |
| `sphinx` | Manticore + Tượng |
| `archer` | đường của Hậu nhưng ít nhất 2 ô |
| `trebuchet` | trượt ngang tối đa 2 ô, hoặc nhảy tới bất kỳ ô nào trên cột của nó |
| `pilgrim` | trượt chéo về phía trước hoặc thẳng về sau |
| `sentinel` | không đi được, chỉ ăn: như Xe, Vua hoặc Mã |
| `marcher` | tốt luôn đi được 2 ô, đi hoặc ăn chéo lên 1 ô, không bắt qua đường; phong thành Hậu |
| `skyrider` | một hoặc hai bước Mã cùng hướng, nhảy |
| `warlord` | quân royal đi như Vua hoặc Mã, không nhập thành |
| `squire` | Vua + nhảy chéo 2 ô |
| `conjurer` | nhảy chéo 2 ô, nhảy kiểu Mã, nhảy (2,3) |
| `halberdier` | đi như Vua, ăn như Hậu |
| `brute_left` ↔ `brute_right` | nhảy tới một trong 9 ô của khối 3x3 chéo trước-trái hoặc sau-phải (bản kia: trước-phải, sau-trái), rồi lật hướng |
| `skirmisher` | tối đa 2 bước ngang/dọc qua ô trống, rẽ được (`path`) |

- Quân cần **kỹ năng** (roadmap 04 từ 15/12/2026, phần lớn thêm cùng ngày theo yêu cầu "đủ quân"), cùng ô **bom** và ô đá phá được:

| id | Kỹ năng |
|---|---|
| `shifter_rook` ↔ `shifter_bishop` | đi như Xe rồi thành quân đi như Tượng, và ngược lại |
| `shifter_queen` ↔ `shifter_knight` | đi như Hậu rồi thành quân đi như Mã, và ngược lại |
| `squire_errant` | 1 ô ngang/dọc hoặc trượt chéo tối đa 2 ô; ăn quân thì thành Hậu |
| `undying` | như Vua; chỉ quân royal ăn được; không ăn quân royal |
| `plaguebearer` | như Vua; quân nào ăn nó thì thành nó (trừ royal) |
| `reaver` | như Vua; ăn quân thì phải đi thêm một nước (mỗi lượt một lần) |
| `whirlwind` | nhảy 2 ô (ngang, dọc, chéo) hoặc kiểu Mã; ăn quân thì phải đi thêm một nước |
| `raider` | tối đa 3 bước ngang/dọc qua ô trống trong **một** nước, rẽ được (`path`) |
| `marauder` | tối đa 3 nước bước Vua mỗi lượt, ăn được quân trên đường (`steps = 3`) |
| `drake`, `wyrmling` | hình quạt 3 (2) bước: bước đầu ngang/dọc, mỗi bước sau thẳng hoặc lệch một ô (`path` + `fan`) |
| `mimic` | đi như quân địch vừa đi (nếu thấy nước đó), không thì như Vua |
| `doppel` | đi như mọi loại quân địch đang thấy, không thấy thì như Vua; dịch chuyển không ăn được |
| `blinker` | dịch chuyển tới ô trống bất kỳ, ăn như Vua, thấy các ô kề |
| `wraith` | đi (không ăn) như Vua; ăn bằng dịch chuyển mọi quân địch đang thấy trên ô cùng màu, trừ quân royal |
| `prowler` | Vua; đứng ở mép bàn thì chạy dọc viền; đi lên ô đá được và phá nó (tag `breaker`) |
| `lure` | đổi chỗ với quân mình, ăn chéo 1 ô; quân ăn nó chết theo |
| `egg` | không đi được |
| `basilisk` | đi (không ăn) như Hậu; quân kề nó (hai phe) không đi được |
| `heir` | Vua; quân royal phe nó trong vòng 3 ô không bị ăn |
| `standard_bearer` | Vua; quân phe nó đứng kề đi thêm được như Hậu |
| `zealot` | Vua; chết thì nổ (bán kính 1); chịu được bom |
| `mirage` | Hậu; ăn quân thì thành quân vừa ăn (trừ royal) |
| `arquebusier` | trượt dọc; nhảy chéo 1 ô; ăn xong thì về ô cũ |
| `firebird`, `ember` | Hậu tối đa 2 ô / Vua; chết thì hồi sinh ở góc bàn bên mình |
| `recruiter` | Vua; đi thì để lại `marcher` ở ô cũ và tự thành `marcher` |

- **Đã làm lại cho đúng gốc** (15/12/2026): `raider` (trước: 3 nước bước ngang/dọc, ăn được giữa đường; nay một nước `path` 3 bước qua ô trống), `whirlwind` (bỏ bước Vua), `squire_errant` (trước: như `squire`), `marcher` (thêm đi chéo lên không ăn), `undying` (thêm `spares_royal`; bom và nổ giết được nó), `reaver`/`whirlwind` (đi thêm bắt buộc, một lần mỗi lượt), `doppel`/`chimera`/`amazon` (thêm `warded`).
- **Còn khác gốc** (cố ý, vì luật của Fog Chess):
  - Mimic khi đối thủ chưa đi nước nào thì đi như Vua (game gốc: chưa đi được).
  - Quân bắt chước không mượn được quân dịch chuyển (cả Wraith) hay quân bắt chước khác.
  - Một bên mà mọi quân đều bị đóng băng thì ván hòa `no_moves`, như hết nước ở `capture_royal`.
  - Đồ vật, bùa (item, relic) và địa hình của game không phải quân: không thêm.
  - Recruiter đang mai phục để lại `marcher` cũng ẩn (không xuất hiện từ hư không), dù vượt `max_hidden`.
  - Quân hồi sinh đè chết quân địch bên mình không thấy ở ô hồi sinh (để không lộ quân trong sương).
  - Trong sương hay mai phục, Basilisk và Heir địch mà bên mình không thấy vẫn có hiệu lực: nước bị chúng ngăn vẫn có trong danh sách, gửi đi thì không xảy ra (lượt mất, quân chặn lộ ra). Game gốc không có sương nên không có trường hợp này ([fog.md](fog.md)).
  - Vụ nổ giết mọi quân trong bán kính, kể cả quân bất tử và quân royal.
