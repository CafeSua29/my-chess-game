# Chế độ chơi và bàn

## Chế độ chơi và bàn

Roadmap 14, 18, 20–22, 24, 29. Ngoài 89 biến thể viết tay, người chơi chọn một hay nhiều **loại cờ**, các **cách chơi** và **bàn** (cỡ, số người, hàng quân), host ghép ra một biến thể mới cho mỗi ván bằng hàm thuần `chess_core::compose::compose(mode, board, pieces, tiles, seed)`, rồi `Variant::build` kiểm như mọi biến thể. Cùng lựa chọn, bàn và seed thì cùng ván.

### Chế độ: `data/modes/<id>.toml`

Từ roadmap 18 mỗi file là **một lớp** của lựa chọn: `layer = "army"` là loại cờ (ít nhất một, từ roadmap 24 chọn nhiều được), `layer = "rule"` là một cách chơi (bao nhiêu cũng được, mỗi cái một lần). Chuỗi chế độ nối các phần bằng `+`, các loại cờ đứng đầu: `classic`, `custom+fog`, `classic+eastern+fog`, `classic+fog+terrain+ambush`. Host xếp các cách chơi theo `order` (`custom+terrain+fog` thành `custom+fog+terrain`); thiếu loại cờ thì dùng loại cờ đầu tiên (`fog` là `classic+fog`). `chaos` của roadmap 14 vẫn đọc được (ván lưu): nó là `custom+fog+terrain+forest+objects+ambush` nhưng giữ 20% địa hình như trước (các phần cộng lại là 35%) và id `chaos`, nên ván lưu cũ ghép lại đúng bản đồ cũ (`LEGACY_MODES` trong `crates/data/src/lib.rs`). Các chế độ cũ khác (`fog`, `terrain`, `objects`, `ambush`) thành `classic+<cách chơi>` và ra đúng bàn cũ.

```toml
id = "terrain"
layer = "rule"               # "army" (loại cờ) hoặc "rule" (cách chơi); mặc định "army"
name = "Địa hình"
name_en = "Terrain"
description = "…"            # hiện trên thẻ
description_en = "…"
order = 2                    # thứ tự trong lớp của nó
win = "checkmate"            # hoặc "capture_royal"
fog = false                  # mặc định false
ambush = 0                   # số quân ẩn tối đa mỗi bên; 0 = không có mai phục
custom_pieces = false        # thay Mã, Tượng, Xe, Hậu bằng quân tùy biến
terrain = ["rock", "water", "mud"]  # loại ô rải ở chỗ ngẫu nhiên trên bàn (mục "Bản đồ")
terrain_percent = 25         # số ô địa hình, theo phần trăm số ô trống giữa hai đội quân (1..=50)
objects = []                 # mỗi bên một ô của mỗi thứ: bomb, treasure, sanctuary, watchtower
portals = 0                  # số cặp cổng tính cho mỗi bên
river = false                # roadmap 33: một con sông chảy ngang bàn (mục "Bản đồ")
# Roadmap 20:
families = []                # loại cờ có custom_pieces: họ quân để bốc; rỗng = original, rogue, fairy, historic, makruk
shuffle = false              # xáo hàng sau (kiểu Fischer Random)
atomic = 0                   # bán kính nổ của mỗi lần ăn (cần capture_royal)
forced_capture = false       # có nước ăn thì phải ăn
extinction = false           # mất hết quân một loại là thua
moves_per_turn = 0           # số nước mỗi lượt; 0 và 1 = một (trên 1 cần capture_royal)
rifle = false                # ăn quân mà không di chuyển
stalemate_loses = false      # hết nước là thua
# Roadmap 21:
andernach = false            # quân ăn quân thì đổi phe
circe = false                # quân bị ăn sống lại ở ô xuất phát (cần capture_royal)
progressive = 0              # lượt thứ k có min(k, n) nước; 0 = tắt, 2..8 (cần capture_royal)
checks_to_win = 0            # chiếu đủ n lần thì thắng, 1..9
# Roadmap 22:
drops = false                # quân bị ăn vào tay và thả lại được; tốt không thả ở hàng 1
benedict = false             # không ăn quân, quân bị tấn công đổi phe (cần capture_royal)
# Roadmap 24:
portal_stops = 0             # số chỗ các cổng lần lượt đứng, gồm chỗ đầu (từ 2); 0 = không dời; cần portals
portal_every = 0             # cứ n ply thì cổng dời sang chỗ kế tiếp; đặt cùng portal_stops
# Roadmap 34:
ranks = 0                    # số hàng quân mỗi bên, hàng đầu là Tốt (3..=7); 0 = hai hàng như cờ vua
front = false                # hàng Tốt bốc thăm quân yếu thay cho Tốt
# Roadmap 44:
facedown = false             # cờ úp: quân của mỗi bên xáo và đặt úp (facedown.md)
# Roadmap 45:
duck = false                 # cuối mỗi lượt dời con vịt; cần win = "capture_royal"
# Roadmap 52:
synergy = false              # mốc tộc, hệ của bộ quân (synergy.md); cần win = "capture_royal"
```

| id | Lớp | Thắng | Thêm gì |
|---|---|---|---|
| `classic` | loại cờ | chiếu hết | không gì: quân cờ vua |
| `custom` | loại cờ | chiếu hết | quân tùy biến |
| `fog` | cách chơi | bắt vua | sương mù |
| `terrain` | cách chơi | chiếu hết | đá, nước, bùn (25%) |
| `forest` | cách chơi | bắt vua | rừng che quân (10%); kéo theo sương (rừng chỉ có nghĩa trong sương) |
| `objects` | cách chơi | bắt vua | bom, kho báu, thánh địa, tháp canh, 1 cặp cổng |
| `ambush` | cách chơi | chiếu hết (bắt vua khi ghép với cách chơi bắt vua, như sương) | mai phục, tối đa 2 quân ẩn; Vua bị quân ẩn nhắm mà không biết thì bị bắt (roadmap 50) |
| `arcane` | loại cờ | bắt vua | quân huyền thuật (roadmap 20): như `custom` nhưng bốc trong họ `arcane`; quân ẩn thân chỉ khi có sương |
| `shuffle` | cách chơi | chiếu hết | hàng sau xáo theo seed (roadmap 20) |
| `atomic` | cách chơi | bắt vua | mỗi lần ăn nổ 1 ô quanh ô bị ăn |
| `forced` | cách chơi | chiếu hết | bắt buộc ăn |
| `extinction` | cách chơi | bắt vua | tuyệt chủng; hai người |
| `double` | cách chơi | bắt vua | hai nước mỗi lượt; hai người |
| `rifle` | cách chơi | chiếu hết | ăn quân mà không di chuyển |
| `stalemate` | cách chơi | chiếu hết | hết nước là thua |
| `legion` | loại cờ | bắt vua | quân đoàn (roadmap 21): như `custom` nhưng bốc trong họ `legion`; quân tung khói chỉ khi có sương |
| `eastern` | loại cờ | chiếu hết | quân phương Đông (roadmap 24): như `custom` nhưng bốc trong họ `xiangqi`, `janggi`, `shogi` |
| `andernach` | cách chơi | chiếu hết | quân ăn quân thì đổi phe (roadmap 21) |
| `circe` | cách chơi | bắt vua | quân bị ăn sống lại ở ô xuất phát; hai người |
| `progressive` | cách chơi | bắt vua | lũy tiến tới 5 nước mỗi lượt; hai người |
| `checks` | cách chơi | chiếu hết | chiếu 3 lần thì thắng; không cùng sương, rừng, mai phục; hai người |
| `drops` | cách chơi | chiếu hết | thả quân (roadmap 22); không cùng tái sinh; hai người |
| `benedict` | cách chơi | bắt vua | không ăn quân (roadmap 22); không cùng các cách chơi về ăn quân, thả quân, đếm chiếu; hai người |
| `traps` | cách chơi | bắt vua | bẫy sập, băng mỏng, đất lún (25%, roadmap 24) |
| `wander` | cách chơi | chiếu hết | cổng ở chỗ ngẫu nhiên, và mọi cổng dời chỗ sau mỗi 10 ply, vòng qua 4 chỗ (roadmap 24) |
| `uneven` | cách chơi | chiếu hết | mỗi bên bốc một bộ quân riêng, tổng điểm gần bằng nhau; cần một loại cờ bốc quân ([prepare.md](prepare.md#hai-bên-khác-quân-uneven), roadmap 28) |
| `giveaway` | cách chơi | ăn hết để thắng | mất hết quân hay hết nước thì thắng, bắt buộc ăn (roadmap 29); hai người, bàn vuông; không cùng sương, rừng, mai phục, tái sinh, thả quân, đếm chiếu, tuyệt chủng, hết nước là thua, `benedict` |
| `river` | cách chơi | chiếu hết | sông chảy ngang bàn ở chỗ ngẫu nhiên giữa hai đội quân, chừa chỗ cạn (roadmap 33, 34); bàn vuông từ 9 hàng (roadmap 40: shogi có sông một hàng) và bàn Tam Quốc (roadmap 39) |
| `gates` | cách chơi | bắt vua | cửa đóng, cửa mở (15%) và mỗi bên một cần gạt (roadmap 33) |
| `ranks3` … `ranks7` | cách chơi | chiếu hết | 3 tới 7 hàng quân mỗi bên, hàng đầu vẫn là Tốt (roadmap 34, mục "Số hàng quân"); chỉ một trong năm; bàn nào đủ sâu (roadmap 36: cả chữ thập, lục giác, bàn của cờ khác) |
| `front` | cách chơi | chiếu hết | hàng Tốt bốc thăm quân yếu (roadmap 34, mục "Hàng Tốt ngẫu nhiên"); mọi bàn trừ `minishogi` và `commander` (roadmap 36) |
| `facedown` | cách chơi | chiếu hết | cờ úp (roadmap 44, [facedown.md](facedown.md)); đi với mọi loại cờ, mọi bàn, mọi cách chơi khác |
| `duck` | cách chơi | bắt vua | cờ vịt (roadmap 45): cuối mỗi lượt dời con vịt, hết nước là thắng; hai người; không cùng sương, rừng, mai phục |
| `synergy` | cách chơi | bắt vua | tộc hệ (roadmap 52, [synergy.md](synergy.md)): bộ quân có đủ loại quân khác nhau của một tộc hay hệ thì các quân đó mạnh lên; đi với mọi loại cờ, mọi số người, mọi bàn (roadmap 56: bàn lục giác, Tam Quốc, Cờ Tư Lệnh có mốc riêng) |

Thứ tự trong giao diện: loại cờ `classic`, `custom`, `arcane`, `legion`, `eastern`; cách chơi `fog`, `terrain`, `forest`, `objects`, `ambush`, `shuffle`, `atomic`, `forced`, `extinction`, `double`, `rifle`, `stalemate`, `andernach`, `circe`, `progressive`, `checks`, `drops`, `benedict`, `traps`, `wander`, `uneven`, `giveaway`, `river`, `gates`, `ranks3` … `ranks7`, `front` (cuối danh sách để thứ tự của ván lưu cũ giữ nguyên).

**Ghép các phần** (`ModeDef::combine`): thắng bằng ăn hết để thắng nếu có một phần `lose_all` (`giveaway`; khi đó không phần nào có quân royal), không thì bắt vua nếu có một phần bắt vua, không thì chiếu hết; `fog`, `custom_pieces`, `shuffle`, `forced_capture`, `extinction`, `rifle`, `stalemate_loses` là "có một phần bật"; `ambush`, `atomic`, `moves_per_turn`, `progressive` lấy số lớn nhất; `andernach`, `circe`, `drops`, `benedict`, `front` là "có một phần bật"; `ranks` là của phần duy nhất nói số hàng; `checks_to_win` lấy số nhỏ nhất khác 0; `families` lấy của loại cờ (nhiều loại cờ: mỗi loại giữ túi của mình, `ModeDef.mix`, xem "Trộn loại cờ"); `terrain`, `objects` gộp lại (bỏ trùng); `terrain_percent` cộng lại, tối đa 50; `portals` cộng lại; `portal_stops` lấy số lớn nhất, `portal_every` lấy số nhỏ nhất khác 0 (nên cổng của `objects` cũng dời khi chọn thêm `wander`). Tên là tên các phần nối bằng " + ". Biến thể ghép có id là các phần nối bằng `_`, rồi `-<bàn>` (ví dụ `classic-square-8`, `custom_fog-square-10`, `classic_fog_terrain-square-12`) và tên `<tên chế độ> · <tên bàn>`. Một tổ hợp chơi được trên bàn khi **mọi phần** chơi được trên bàn đó.

**Phần không ghép được** (`ModeDef::clash`; roadmap 34 rà lại mọi cặp). Mỗi cặp có lý do bằng hai thứ tiếng, và là một trong hai loại:

| Loại | Cặp | Lý do |
|---|---|---|
| cứng | `double` – `progressive` | cả hai đều quy định số nước đi trong một lượt |
| cứng | hai trong `ranks3` … `ranks7` | cả hai đều quy định số hàng quân |
| cứng | `checks` – `fog`, `forest`, `ambush` | số lần chiếu là công khai, sẽ lộ quân bị che |
| cứng | `giveaway` – `fog`, `forest`, `ambush`, `circe`, `drops`, `checks`, `extinction`, `stalemate` | cần thấy mọi quân, quân bị ăn mất hẳn, không có cách kết thúc ván khác |
| cứng | `circe` – `drops` | cả hai đều quy định quân bị ăn đi về đâu |
| cứng | `benedict` – `atomic`, `forced`, `rifle`, `andernach`, `circe`, `drops`, `checks`, `giveaway` | không có nước ăn hay nước chiếu nào |
| cứng | `duck` – `fog`, `forest`, `ambush` | vịt chỉ tới ô trống, nên ô nào không tới được sẽ lộ quân bị che |
| cứng | `duck` – `stalemate` | cờ vịt đã quy định hết nước là thắng |
| cứng | `synergy` – `giveaway` | một bên thưởng đội mạnh, bên kia thắng nhờ mất quân |
| cứng | `synergy` – `drops` | quân đổi phe, mà tộc hệ đếm bộ quân lúc đầu |
| cứng | `synergy` – `double`, `progressive` | có mốc cho ăn xong đi thêm một nước, mà luật kia đã quy định số nước một lượt |
| cứng | `synergy` – `extinction` | có mốc biến quân thành loại khác, mà luật kia xử thua khi một loại không còn |
| cứng | `synergy` – `benedict` | nhiều mốc thưởng cho nước ăn |
| mềm | `uneven` – `shuffle` | một bên cho mỗi người một bộ riêng, bên kia xáo hàng sau **giống nhau** cho mọi người |
| mềm | `atomic` – `andernach` | quân vừa ăn nổ tung, không còn để đổi phe |
| mềm | `benedict` – loại cờ `arcane`, `legion` | bộ quân sống nhờ những cách ăn riêng |

Cặp **cứng** thì `combine` từ chối. Cặp **mềm** ghép được về kỹ thuật và đã có trong ván lưu cũ, nên `combine` vẫn nhận; nhưng ván **mới** thì host từ chối kèm lý do (`Catalog::check_offered`, gọi ở `NewGame`, `OpenRoom`). `ModeInfo.clashes` có cả hai loại, và giao diện khóa ô kèm lý do.

**Phần có sẵn trong phần khác** (roadmap 34, `ModeDef::includes`, `ModeInfo.includes`): `forest` đã gồm `fog`, `giveaway` đã gồm `forced`. Chọn cả hai không sai nhưng không thêm gì, nên giao diện tự đánh dấu và khóa phần được gồm.

**Phần không có việc gì để làm**: `uneven` cần có gì được bốc thăm (một loại cờ bốc quân, hoặc `front`); không có thì bị từ chối kèm lý do. Trên bàn của cờ khác, cách chơi không đổi gì (`stalemate` trên bàn cờ tướng, nơi hết nước vốn đã là thua) thì bàn đó không có trong `ModeInfo.boards` (`ModeDef::adds_to`).

### Bàn: `data/boards/<id>.toml`

```toml
id = "square-10"
name = "10×10"
width = 10
height = 10
back = ["rook", "knight", "bishop", "bishop", "queen", "king", "bishop", "knight", "knight", "rook"]
```

`back` là hàng sau của Trắng, đúng `width` quân cổ điển (`king`, `queen`, `rook`, `bishop`, `knight`), đúng một `king`. Hàng 2 là tốt. Đen là ảnh gương theo hàng. Cạnh bàn từ 6 tới 16. Có 15 bàn: vuông 8, 10, 12, 14, 16 (hai người), 5 bàn của roadmap 15, 2 bàn của roadmap 24 (`cross-14-3`, `hex-13-5`) và 3 bàn của roadmap 36 (`cross-16`, `cross-16-3`, `hex-15`), đủ cho 2, 3, 4, 5, 6 người; roadmap 40 thêm 6 bàn hình bát giác, kim cương, vành khuyên, roadmap 41 thêm 4 bàn tròn (bảng dưới). Roadmap 28 thêm 9 bàn của cờ khác, có `base` thay cho `back` ([prepare.md](prepare.md#bàn-của-cờ-khác)):

```toml
id = "cross-12"
name = "Chữ thập 12 · 4 người"
name_en = "Cross 12 · 4 players"
width = 12
height = 12
shape = "cross"        # "rectangle" (mặc định), "cross", "hexagon"; roadmap 40: "octagon", "diamond", "ring"; roadmap 41: "round"
players = 4            # chữ nhật: 2; chữ thập: 3 hoặc 4; lục giác: 2, 3, 5 hoặc 6; ba hình của roadmap 40 và bàn tròn: 2 tới 4
corner = 3             # chữ thập, bát giác, vành khuyên: cạnh của góc bị cắt
moat = 0               # bàn tròn: khoảng trống giữa hai đội quân kề nhau sâu mấy vòng
hole = 0               # vành khuyên: lỗ ở giữa rộng mấy ô (từ 4 thì bốn góc của lỗ vẫn là ô của bàn)
back = ["rook", "knight", "queen", "king", "bishop", "rook"]  # chữ thập: width - 2·corner quân, từ cột `corner`

# lục giác, kim cương: không có `back`; đặt quân của Trắng theo ô. Bát giác, vành khuyên: viết cách nào cũng được
[army]
hex_king = ["g1"]
hex_pawn = ["b5", "c5", "d5"]
```

| id | Hình | Người | Quân |
|---|---|---|---|
| `hex-11` | lục giác 91 ô (bán kính 5) | 2 | bộ quân lục giác kiểu Gliński (9 tốt, 3 tượng) |
| `hex-11-3` | lục giác 91 ô | 3 | bộ nhỏ: vua, xe, mã, tượng, 5 tốt |
| `cross-12` | chữ thập 12x12, góc 3x3 | 4 | Xe, Mã, Hậu, Vua, Tượng, Xe và 6 tốt |
| `cross-14` | chữ thập 14x14, góc 3x3 | 4 | hàng sau cổ điển 8 quân và 8 tốt (như cờ 4 người quen thuộc) |
| `cross-14-3` | như `cross-14` | 3 | như `cross-14`, cạnh thứ tư để trống |
| `hex-13-6` | lục giác 127 ô (bán kính 6) | 6 | bộ nhỏ như `hex-11-3`, xếp khác |
| `hex-13-5` | như `hex-13-6` | 5 | như `hex-13-6`, góc thứ sáu để trống |
| `cross-16` | chữ thập 16x16, góc 4x4 | 4 | như `cross-14`; đủ sâu cho 3 hàng quân (roadmap 36) |
| `cross-16-3` | như `cross-16` | 3 | như `cross-16`, cạnh thứ tư để trống |
| `hex-15` | lục giác 169 ô (bán kính 7) | 2 | bộ quân của `hex-11`; đủ sâu cho 3 và 4 hàng quân (roadmap 36) |
| `octagon-10` | bát giác 88 ô, lưới 10x10, góc 2 | 2 | 8 quân, 8 tốt xếp theo viền: Xe và hai tốt trước nó cao hơn một hàng |
| `octagon-14` | bát giác 172 ô, lưới 14x14, góc 3 | 4 | hàng sau cổ điển và 8 tốt; thoáng hơn `cross-14` |
| `diamond-12` | kim cương 84 ô, lưới 12x12 | 2 | mỗi bên ở một mũi: 8 quân lấp đầy mũi, 8 tốt trên tám cột |
| `diamond-16` | kim cương 144 ô, lưới 16x16 | 4 | mỗi người một mũi: Vua, Hậu, hai Xe, Tượng, Mã và 6 tốt (8 tốt thì tốt hai người kề nhau ăn nhau ngay) |
| `ring-12` | vành khuyên 120 ô, lưới 12x12, góc 2, lỗ 12 ô | 2 | hàng sau cổ điển và 8 tốt |
| `ring-14` | vành khuyên 160 ô, lưới 14x14, góc 3, lỗ 12 ô | 4 | hàng sau cổ điển và 8 tốt |
| `round-18` | [bàn tròn](players.md#bàn-tròn) 18 múi × 4 vòng, 68 ô | 2 | hàng sau cổ điển và 8 tốt |
| `round-22` | bàn tròn 22 múi × 5 vòng, 104 ô | 2 | 10 quân (thêm Archbishop, Chancellor) và 10 tốt |
| `round-18-3` | bàn tròn 18 múi × 6 vòng, 99 ô | 3 | Xe, Mã, Vua, Hậu, Tượng và 5 tốt |
| `round-20-4` | bàn tròn 20 múi × 6 vòng, 108 ô | 4 | Vua, Hậu, hai Xe, hai Tượng, hai Mã, 4 tốt, xếp ba hàng |

**Bát giác, kim cương, vành khuyên** (roadmap 40): lưới ô vuông có các ô `void` (`compose::is_cut`), nên mọi luật ô vuông giữ nguyên, kể cả chiếu hết khi có hai người; từ ba người trở lên là bắt vua. Kim cương có các hàng dài 2, 4, 6… ô rồi ngắn lại. Tốt phong cấp ở **mép bàn trước mặt nó**, nên trên bàn kim cương mỗi cột phong ở một hàng khác nhau; lỗ giữa vành khuyên thì **không** phải mép bàn: tốt đứng trước lỗ phải ăn chéo để đi vòng. Quân trượt dừng trước lỗ, quân nhảy qua được. Mọi loại cờ và cách chơi hợp số người đều có, trừ sông (cần bàn chữ nhật) và xáo hàng sau trên bàn xếp quân theo ô (`octagon-10`, `diamond-12`, `diamond-16`). Thêm hàng quân: 3 hàng trên `octagon-10`, `diamond-12`, `diamond-16`, `ring-12`; `octagon-14`, `ring-14` có góc 3 nên không đủ sâu.

Bàn chữ thập phải vuông, `corner` ≥ 1 và để lại ít nhất 4 cột giữa; bàn lục giác có lưới vuông cạnh lẻ (cạnh 11 = bán kính 5) và mỗi người chơi một góc của hình lục giác. **Lúc đầu không ai thấy hay ăn được quân của người khác** (test `on_every_board_of_more_players_nobody_starts_within_reach_of_another`): vì vậy `cross-12` cắt góc 3x3 (góc 2x2 thì tốt cạnh góc ăn nhau ngay nước đầu), bàn 6 người có bán kính 6 (ở bán kính 5, mọi cách xếp bộ quân nhỏ đều chạm nhau lúc đầu; đã thử hết bằng chương trình), và hai bộ quân nhỏ xếp sao cho Tượng, Mã không nhìn thẳng sang quân người khác.

### Cách ghép

- **Quân tùy biến**: mỗi loại quân cổ điển trừ Vua (tốt giữ nguyên) đổi sang một quân bốc theo seed trong các họ `original`, `rogue`, `fairy`, `historic`, `makruk` (loại cờ `arcane`: họ `arcane`; loại cờ `legion`: họ `legion`), có giá trị trong khoảng 3/5 tới 3/2 giá trị quân cũ; bỏ quân cần quân hay loại ô khác (biến đổi, để lại ô, ban nước…), quân bất động, quân royal; ván chiếu hết bỏ thêm quân chỉ chơi được với luật bắt vua (`PieceDef::capture_royal_only`: nhiều bước, đi thêm, bắt chước, hồi sinh, nổ, rút lui, kẹp, thu phục, liều thân, áp sát, phối hợp, đẩy lùi, tắc kè, nhảy dài…); ván không sương bỏ quân ẩn thân và quân tung khói; ván nhiều nước mỗi lượt (kể cả lũy tiến) bỏ quân `steps > 1`, `moves_again`. Hai bên cùng một bộ. Thêm họ quân mới vào túi của `custom` là đổi quân của ván lưu cũ: họ `arcane` và `legion` vì thế có loại cờ riêng. **Trên bàn lục giác** mỗi loại cờ bốc trong họ viết riêng cho ô lục giác, thay cho Hậu, Xe, Tượng, Mã lục giác, cùng khoảng giá trị: `custom` → `hex_fairy` (roadmap 33), `arcane` → `hex_arcane`, `legion` → `hex_legion`, `eastern` → `hex_eastern` (roadmap 35, [pieces.md](pieces-list.md#hex_arcane-12)). Ba họ sau không bao giờ vào túi quân của bàn khác. **Trên bàn Tam Quốc** (roadmap 35) loại cờ nào cũng bốc được, trong các quân tìm được đường qua sông: chỉ dùng `leap`, `slide`, `hop` và không có kỹ năng phải đi theo hướng hay đường thẳng (rút lui, kẹp, áp sát, phối hợp, đẩy lùi, dịch chuyển).
- **Trộn loại cờ** (roadmap 24, `deal_armies`): chọn từ hai loại cờ trở lên thì hàng sau được chia **từng ô**, theo thứ tự ngẫu nhiên của seed, mỗi ô cho một trong những loại cờ đang có ít ô nhất, nên loại nào cũng có mặt. `classic` giữ quân cờ vua ở ô của nó; loại khác bốc một quân trong túi của mình hợp với quân cổ điển ở ô đó (cùng điều kiện như trên), ưu tiên quân chưa bốc, nên hai ô Mã có thể ra hai quân khác nhau. Loại không có quân nào hợp thì nhường ô cho loại khác. Vua, tốt giữ nguyên; mọi bên cùng một bộ. Một loại cờ thì ghép như trước (ván lưu cũ không đổi). Từ roadmap 35 trộn được cả trên bàn lục giác và bàn Tam Quốc.
- **Xáo hàng sau** (`shuffle`, roadmap 20): sau khi bốc quân tùy biến, hàng sau của Trắng được xáo bằng một dòng ngẫu nhiên riêng (seed trộn với hằng `SHUFFLE_STREAM`), nên bản đồ và quân bốc giống hệt ván không xáo cùng seed. Quân không bao giờ đổi màu ô (mọi vector có tổng tọa độ chẵn, như Tượng) được đặt trước, xen kẽ hai màu ô trong mỗi loại; rồi Vua (quân `castling`) đứng giữa hai quân `castle_partner` nếu có; còn lại xếp ngẫu nhiên. Đen là ảnh gương như mọi bàn. Nhập thành theo luật Chess960 từ roadmap 32 (`fischer_castling`, mục "Luật" của [game.md](game.md)); ván lưu và PGN cũ giữ luật nhập thành cũ (`legacy_castling`: Vua đi 2 ô, cần cách Xe ít nhất 3 cột). Không dùng trên bàn lục giác.
- **Bản đồ** (roadmap 34, `crates/core/src/lay.rs`; user yêu cầu "không cần đối xứng cho hai bên, cũng đừng đặt giữa bàn, đặt random"): mỗi ô địa hình, mỗi vật thể, mỗi đầu cổng rơi vào một ô riêng, bốc ngẫu nhiên trên **cả bàn**, không có ảnh gương.
  - **Ô nào nhận được gì**: thứ chặn, giữ hay giết quân (đá, nước, bùn, bom, bẫy, cửa…) chỉ nằm trên ô trống và không kề quân royal. Thứ không cản quân đang đứng trên nó (rừng, tháp canh, thánh địa, băng mỏng, đất lún, cổng) nằm được cả dưới chân quân lúc bắt đầu, trừ quân royal. Hàng của Vua để trống, để nhập thành không bị vướng.
  - **Bao nhiêu**: mỗi bên một ô của mỗi vật thể, đặt ở nửa bàn của mình khi còn chỗ; số ô địa hình là `terrain_percent` phần trăm ô trống giữa hai đội quân, làm tròn lên cho hai nửa bằng nhau (bàn 10×10: 60 ô trống, 25% là 15, thành 8 ô mỗi bên); số cặp cổng bằng `portals × số người`, hai đầu ở đâu cũng được, cách nhau ít nhất 3 bước vua (thiếu chỗ thì 2). Một phần ba số ô trống luôn để trơn: hết chỗ thì bớt, nhưng thứ nào cũng có ít nhất một.
  - Loại ô vô dụng trong ván thì không đặt: tháp canh khi không có sương (`lay::has_a_use`).
  - Người chơi chỉnh được lượng của từng thứ (roadmap 36, [map.md](map.md#chỉnh-lượng-từng-thứ)).
  - **Sông** (`river`) đặt trước mọi thứ khác: hai hàng liền nhau ở bất kỳ đâu trong khoảng trống giữa hai đội quân ([map.md](map.md#sông-cửa-và-cần-gạt-của-ván-ghép)).
  - Cổng dời chỗ (`portal_stops`): mỗi chặng bốc lại từ đầu, tránh ô đã có loại ô.
  - Ô mà ô khác biến thành (băng nứt, nước, bùn) được thêm vào danh sách ô của biến thể.
  - Bản đồ có luồng ngẫu nhiên riêng (`MAP_STREAM`), nên cùng seed thì bộ quân giống hệt dù có bản đồ hay không.
  - Ván lưu trước `version` 7 và PGN không có header `Edition` giữ bản đồ đối xứng gương cũ (`Choices.legacy_maps`, hàm `mirrored_map`).
- **Lúc bắt đầu không ai được lợi ngay** (roadmap 34, `starts_fairly`): không bên nào ăn được quân qua cổng, bắt được Vua, hay ăn được gì bằng hàng đầu bốc thăm ở nước đầu tiên; mỗi bên có ít nhất `width × 3 / 4` nước. Không đạt thì bốc lại phần bị vướng (tối đa 16 lần): chỉ cổng vướng thì chỉ vẽ lại bản đồ, sau ba bản đồ thì cổng chỉ còn nằm trên ô trống; chỉ vài loại quân ở hàng đầu vướng thì bỏ các loại đó. Vì vậy ván vẫn là hàm của seed.
- **Số hàng quân** (`ranks3` … `ranks7`, roadmap 34; user yêu cầu "tùy chỉnh số hàng quân, hàng đầu vẫn là tốt"): hàng đầu là Tốt, hàng cuối là hàng sau của bàn, các hàng ở giữa lặp lại hàng sau với Hậu ở chỗ của Vua. Loại cờ bốc quân thì bốc riêng cho từng hàng thêm vào. Giữa hai đội quân luôn còn ít nhất hai hàng trống, nên bàn cao `h` nhận nhiều nhất `(h - 2) / 2` hàng: 3 trên bàn 8×8, 4 trên 10×10, 5 trên 12×12, 6 trên 14×14, 7 trên 16×16. Mức điểm của bộ quân tự xếp tính theo đội quân đã thêm hàng. Mỗi hàng thêm vào cho ván dài thêm 100 ply (`longer`). Từ roadmap 36 có trên mọi loại bàn đủ sâu:
  - **Bàn chữ thập**: đội quân phải ngắn hơn góc cắt ít nhất một ô (`ranks < corner`), nếu không hai đội quân kề nhau chạm nhau ở góc. Góc 4×4 của `cross-16`, `cross-16-3` nhận 3 hàng; góc 3×3 của các bàn cũ thì không.
  - **Bàn lục giác** (`deep_hexagon`): mỗi Tốt tiến lên một ô cho mỗi hàng thêm, quân lấp các ô nó rời. Từ chối khi Tốt ra ngoài bàn, đụng quân mình, hay hai đội quân có ô kề nhau (qua cạnh hoặc góc). `hex-11-3` nhận 3 hàng, `hex-15` nhận 3 và 4.
  - **Bàn của cờ khác** (`deep_base`): hàng đầu (Tốt, Binh) dời lên hàng cuối cùng của đội quân mới; quân đứng giữa (Pháo, Xe và Tượng của shogi) giữ ô; ô trống ở giữa nhận quân của hàng sau cùng cột, hoặc quân mạnh nhất của cờ đó (`strongest`) khi ở đó là quân royal hay trống. Số hàng tính cả khoảng trống có sẵn của cờ đó, nên cờ tướng (Binh ở hàng 4) chỉ nhận 4, bàn Tam Quốc chỉ nhận 5. Bàn `commander` từ chối vì quân không đứng thành hàng.
- **Hàng Tốt ngẫu nhiên** (`front`, roadmap 34; user yêu cầu "random cả hàng tốt đầu"): mỗi chỗ ở hàng đầu bốc một quân yếu có điểm từ 60 tới 260 (`FRONT_LEAST`, `FRONT_COST`; Tốt = 100), trong các họ của loại cờ tùy biến và Tốt; khoảng một loại cho mỗi hai chỗ (tối đa 6 loại), nên loại nào cũng có từ hai quân. Cả hai bên cùng một hàng, trừ khi có `uneven`. Quân ăn được ngay ở nước đầu thì bị bốc lại. Từ roadmap 36 (`FrontOf`): trên **bàn lục giác** bốc trong họ `hex`, `hex_light` và họ của loại cờ đang chơi; trên **bàn của cờ khác** Tốt, Binh của cờ đó luôn có trong túi, và quân lạ có phong cấp thì không (hàng cuối ở đó không phải chỗ chúng phong). Không có trên `minishogi` (quá chật) và `commander`.
- Danh sách quân của biến thể: các quân của hàng sau, tốt, quân tốt phong cấp lên, quân mà ô biến thành (kho báu). Mỗi quân một chữ cái riêng (đụng thì ghi vào bảng `symbols`).
- `max_plies` = 300, bàn lớn hơn 10x10 thì 600; ván nhiều người nhân thêm `players / 2`.
- **Bàn chữ thập, bàn lục giác** (roadmap 15): chỉ viết quân của Trắng, quân người khác là ảnh qua frame (mục "Nhiều người chơi" của [players.md](players.md)). Bản đồ từ roadmap 34 đặt như bàn vuông: mỗi người một ô của mỗi vật thể và phần địa hình bằng nhau ở phần bàn gần Vua mình nhất, không phải ảnh xoay của nhau; cổng ở đâu cũng được. (Trước đó mỗi ô kéo theo ảnh của nó qua frame của mọi người.) Góc chữ thập là ô `void`. Luật thắng là bắt vua (`capture_royal`), kể cả ở chế độ cổ điển; riêng bàn lục giác **hai người** từ roadmap 35 theo luật của chế độ, nên cổ điển, quân tùy biến, địa hình… là **chiếu hết**, và thêm được thả quân, tái sinh, ăn hết để thắng, chiếu n lần. Ván lưu và PGN cũ của bàn đó vẫn là bắt vua (`Choices.legacy_rules`).
- Chế độ không chơi được trên bàn thì `ModeInfo.boards` không có bàn đó (giao diện làm mờ thẻ bàn) và `compose` từ chối kèm lý do: tuyệt chủng, hai nước mỗi lượt, tái sinh, lũy tiến, đếm chiếu, thả quân, Benedict với hơn hai người; xáo hàng sau trên bàn lục giác và bàn Tam Quốc (từ roadmap 35 mọi loại cờ, `uneven` và nguyên tử đi được trên cả hai); sông ngoài bàn chữ nhật hai người từ 9 hàng (trừ bàn Tam Quốc, roadmap 39); thêm hàng quân (`ranksN`) trên bàn không đủ sâu; hàng Tốt ngẫu nhiên (`front`) trên `minishogi` và `commander`.
- **Hai bên cần có việc để làm ngay từ đầu** (roadmap 35): trên bàn lục giác (mọi loại cờ trừ `custom` một mình), bàn Tam Quốc, và các hình của roadmap 40, `starts_fairly` xét mọi ván, không chỉ ván có cổng hay hàng đầu bốc thăm.
- **Giao diện** (roadmap 18, 24) hỏi theo lớp: 1. loại cờ (ô đánh dấu, chọn nhiều được; Cờ Tam Quốc và Biến thể có sẵn thì chọn một mình); 2. cách chơi (bật tắt từng cái; chọn Rừng thì Sương mù tự bật và khóa; từ roadmap 34 các cách chơi về đội quân — số hàng quân, hàng Tốt ngẫu nhiên, xáo hàng sau, hai bên khác quân — nằm chung một nhóm, thẻ có ô địa hình thì kể tên và tác dụng từng loại ô, chọn rồi thì chỉnh được lượng từng thứ); 3. **người chơi** (số bên 2–6, số người ở máy này, còn lại là bot; ai cầm màu nào); 4. bàn (chỉ hiện bàn mọi phần chơi được, đúng số bên); 5. bot, mức (chung hay riêng từng ghế), đồng hồ. "Cờ Tam Quốc" không phải file chế độ: nó mở biến thể `three-kingdoms` hoặc, khi bật sương, `three-kingdoms-fog` (cách chơi khác không có, bàn cố định). "Biến thể có sẵn" mở danh sách 72 biến thể viết tay. Cách chơi không ghép được với cách chơi đã chọn thì bị khóa, kèm tên cách chơi gây ra và lý do; đã tự xếp bộ quân hay thế cờ thì các cách chơi bốc hay xáo quân cũng bị khóa, và ngược lại.

### Validate

`chess-data` nạp `modes/` và `boards/` (hai thư mục tùy chọn; có chế độ mà không có bàn thì lỗi), kiểm tên file khớp `id`, phải có ít nhất một loại cờ, rồi **ghép thử với seed 0 trên mọi bàn** ngay khi nạp: mỗi loại cờ một mình, mọi loại cờ trộn chung, mỗi loại cờ với từng cách chơi, và mỗi loại cờ với nhiều cách chơi nhất có thể cùng lúc (lấy lần lượt theo danh sách rồi theo chiều ngược lại, bỏ cách chơi không ghép được với cái đã lấy). Chuỗi chế độ sai bị từ chối: phần lạ (`unknown mode`), một phần hai lần (`twice`). Lỗi có lý do: loại ô không có, không còn chỗ đặt (`no room left`), `checkmate` đi cùng sương hay bom (luật của core), rừng mà không có sương (`fog`), không có quân tùy biến nào hợp giá trị.
