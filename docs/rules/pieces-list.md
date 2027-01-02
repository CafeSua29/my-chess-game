# Danh sách quân

## Các quân có sẵn

Cột "Nước đi" viết đúng như trong file: `kind vectors symmetry …`. Nhiều quân dùng chung một chữ cái, nên biến thể nào dùng hai quân trùng chữ phải đổi bằng bảng `[symbols]` ([game.md](game.md)).

### chess (6)

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `bishop` | B |  | 320 | slide [1,1] rotate4 |
| `king` | K |  | 0 | leap [1,0],[1,1] rotate4. `royal`, `castling` |
| `knight` | N |  | 300 | leap [1,2] all8 |
| `pawn` | P |  | 100 | slide [0,1] mode=move max=1; slide [0,1] mode=move max=2 only_unmoved; leap [1,1] mirror mode=capture. `en_passant`, → queen/rook/bishop/knight |
| `horde_pawn` | P |  | 100 | slide [0,1] mode=move max=1; slide [0,1] mode=move max=2 from_zone=camp; leap [1,1] mirror mode=capture. `en_passant`, `en_passant_from = "second"`, → queen/rook/bishop/knight. Tốt của `horde` (roadmap 45), giao diện vẽ như Tốt |
| `queen` | Q |  | 900 | slide [1,0],[1,1] rotate4 |
| `rook` | R |  | 500 | slide [1,0] rotate4. `castle_partner` |

### draughts (4)

Quân cờ đam thật, không có Vua (roadmap 22, biến thể `checkers`, `draughts-10`). Quân đam có Vua của roadmap 11 (`checker`, `checker_king`) ở họ `original`.

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `draughts_man` | M | Đ | 100 | leap [1,1] mirror mode=move; jump [1,1] rotate4 mode=capture max=1 (ăn cả lùi). → flying_king |
| `flying_king` | K | ĐV | 350 | slide [1,1] rotate4 mode=move; jump [1,1] rotate4 mode=capture, `multi` (đáp ô trống nào phía sau cũng được) |
| `english_man` | M | Đ | 100 | leap [1,1] mirror mode=move; jump [1,1] mirror mode=capture max=1 (chỉ ăn tới). → english_king |
| `english_king` | K | ĐV | 170 | leap [1,1] rotate4 mode=move; jump [1,1] rotate4 mode=capture max=1 |

### original (48)

Ba quân đầu tiên (Dragon, Mage, Scout) có từ bootstrap; 45 quân còn lại thêm ở roadmap 11 (16/12/2026), đặt tên và luật riêng, dùng lại các kỹ năng sẵn có cùng hai thứ mới: rule `jump` và `leaves_tile`. Chữ trên quân (`glyph`) là 2 ký tự để không trùng nhau khi nhiều quân chung chữ cái.

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `barricade` | B | Bd | 100 | (không đi). `only_royal_captures`, `immobile` |
| `beacon` | B | Be | 150 | (không đi). `immobile`, `sight = 4` |
| `berserker` | B | Bz | 550 | leap [1,0],[1,1],[2,0],[2,2] rotate4. `moves_again` |
| `bombardier` | B | Bb | 500 | slide [1,0] rotate4 mode=move; hop [1,0] rotate4 mode=capture. `explodes = 1` |
| `bowman` | A | Bw | 220 | slide [0,1] mode=move max=1; slide [0,1],[1,1],[-1,1] mode=capture max=2. `returns` |
| `cavalier` | C | Cy | 450 | leap [1,2] all8; slide [0,1],[0,-1] max=2 |
| `checker` | C | Ck | 150 | leap [1,1] mirror mode=move; jump [1,1] rotate4 mode=capture max=1. → checker_king |
| `checker_king` | K | CK | 450 | slide [1,1] rotate4 mode=move; jump [1,1] rotate4 mode=capture |
| `dragon` | D |  | 1200 | slide [1,0],[1,1] rotate4; leap [1,2] all8. tags [flying] |
| `druid` | D | Dr | 350 | leap [1,0],[1,1],[2,0] rotate4. `leaves_tile = "forest"` |
| `drummer` | D | Dm | 300 | leap [1,0] rotate4. `grants = "knight"` |
| `emperor` | E | Ep | 0 | leap [1,0],[1,1] rotate4. `royal`, `sight = 2`, `detect = 2` |
| `flag` | F | Fa | 0 | (không đi). `royal`, `immobile` |
| `frost_giant` | F | Fg | 500 | leap [1,0],[1,1] rotate4. `freezes` |
| `ghost` | G | Gh | 500 | slide [1,1] rotate4; leap [1,0] rotate4. tags [phasing], `warded` |
| `golem` | O | Go | 300 | leap [1,0] rotate4. tags [breaker], `only_royal_captures` |
| `hunter` | H | Hu | 600 | leap [1,2] all8. `steps = 2` |
| `hydra` | H | Hy | 500 | slide [1,0] rotate4 max=2; leap [1,1] rotate4. `respawns` |
| `jester` | J | Je | 350 | leap [1,2] all8. `copies = "last_enemy_mover"` |
| `juggernaut` | J | Jg | 450 | slide [0,1],[0,-1]; leap [1,0],[-1,0]. tags [breaker] |
| `kamikaze` | K | Kz | 350 | slide [1,0],[1,1] rotate4 max=2. `explodes = 1` |
| `kraken` | K | Kr | 550 | slide [1,0] rotate4 max=4; leap [1,1] rotate4. tags [swimming] |
| `locust` | L | Lc | 550 | slide [1,0],[1,1] rotate4 mode=move; jump [1,0],[1,1] rotate4 mode=capture |
| `mage` | M |  | 850 | slide [1,1] rotate4; leap [1,2] all8. tags [phasing] |
| `martyr` | M | Mt | 160 | leap [0,1] mode=move; leap [1,1] mirror mode=capture. `kills_captor`, → queen |
| `mason` | M | Ms | 300 | leap [1,0],[1,1] rotate4. `leaves_tile = "rock"` |
| `necromancer` | N | Nc | 550 | slide [1,1] rotate4 max=3. `leaves = "skeleton"` |
| `nightmare` | N | Nm | 1500 | slide [1,0],[1,1] rotate4; slide [1,2] all8 |
| `oracle` | O | Or | 300 | leap [1,1],[2,0] rotate4. `sight = 3`, `detect = 4` |
| `paladin` | P | Pd | 650 | leap [1,0],[1,1] rotate4; leap [1,2] all8. `shields = 1` |
| `panther` | P | Pt | 450 | leap [1,2] all8 mode=move; jump [1,0],[1,1] rotate4 mode=capture max=1 |
| `pirate` | P | Pa | 550 | leap [1,2] all8; slide [1,0] rotate4 max=2. tags [swimming] |
| `ranger` | R | Rg | 350 | leap [1,2] all8. `sight = 2`, `detect = 3` |
| `sage` | S | Sa | 300 | leap [1,1] rotate4. `grants = "bishop"` |
| `scarecrow` | S | Sc | 150 | (không đi). `immobile`, `freezes` |
| `scout` | S |  | 250 | slide [1,0],[1,1] rotate4 max=2. `detect = 2` |
| `shade` | S | Sd | 500 | teleport mode=move; leap [1,2] all8 mode=capture |
| `shieldbearer` | E | Sf | 150 | leap [0,1],[1,0],[-1,0] mode=move; leap [1,1] mirror mode=capture. `shields = 1`, → queen |
| `skeleton` | S | Sl | 90 | leap [1,0] rotate4 |
| `sniper` | S | Sn | 700 | leap [1,0],[1,1] rotate4 mode=move; slide [1,0],[1,1] rotate4 mode=capture min=2. `returns` |
| `spearman` | S | Sr | 130 | slide [0,1] mode=move max=1; leap [0,1],[0,2] mode=capture. → queen |
| `swamp_witch` | W | Sw | 350 | slide [1,1] rotate4 max=2; leap [1,0] rotate4. `leaves_tile = "mud"` |
| `thief` | T | Tf | 400 | leap [1,2] all8. `mirrors` |
| `torchbearer` | T | Tc | 120 | slide [0,1] mode=move max=1; leap [1,1] mirror mode=capture. `sight = 2`, → queen |
| `totem` | T | To | 250 | (không đi). `immobile`, `grants = "rook"` |
| `trickster` | T | Tk | 350 | swap mode=move; leap [1,2] all8 |
| `vampire` | V | Vp | 400 | slide [1,1] rotate4 max=2; leap [1,0] rotate4. `infects` |
| `wyvern` | Y | Wv | 700 | slide [1,0],[1,1] rotate4 max=3. tags [flying] |

Ghi chú: `bowman` không phong cấp (nó lùi về sau khi ăn nên coi như cung thủ, không phải tốt); `totem` và `scarecrow` chưa có trong biến thể nào (Totem cho tốt đi như Xe làm ván kết thúc quá nhanh ở `marsh-fog`). Quân `swimming` (Kraken, Pirate) đi xuyên qua sông (`water`) như quân bay.

### xiangqi (9)

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `advisor` | A | 仕 | 200 | leap [1,1] rotate4 to_zone=palace |
| `cannon` | C | 砲 | 450 | slide [1,0] rotate4 mode=move; hop [1,0] rotate4 mode=capture |
| `chariot` | R | 車 | 500 | slide [1,0] rotate4 |
| `elephant` | E | 相 | 200 | leap [2,2] rotate4 lame to_zone=home_side |
| `general` | G | 帥 | 0 | leap [1,0] rotate4 to_zone=palace; slide [0,1],[0,-1] mode=capture royal_only. `royal` |
| `horse` | H | 傌 | 270 | leap [1,2] all8 lame |
| `kingdom_banner` | F | 旗 | 300 | leap [1,3] all8 lame (Cờ hiệu Hỏa, Kỳ, Phong của Cờ Tam Quốc, roadmap 19) |
| `kingdom_general` | G | 帥 | 0 | leap [1,0] rotate4 to_zone=palace. `royal` (Chúa công của Cờ Tam Quốc: không có luật hai Tướng đối mặt) |
| `soldier` | S | 兵 | 100 | leap [0,1]; leap [1,0] mirror from_zone=far_side |

### janggi (8)

Năm quân `palace_*` đi và ăn được theo đường chéo kẻ trong cung nhờ `from_zone` và `to_zone` cùng là vùng `palace_lines` (roadmap 24, biến thể `janggi`). `janggi_cannon`, `janggi_soldier` là bản đơn giản có từ trước, không cần vùng nào; giữ lại cho túi quân và ván đã lưu.

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `janggi_cannon` | C | 包 | 400 | hop [1,0] rotate4 |
| `janggi_elephant` | E | 象 | 300 | leap [2,3] all8 lame |
| `janggi_soldier` | S | 卒 | 150 | leap [0,1]; leap [1,0] mirror |
| `palace_cannon` | C | 包 | 400 | hop [1,0] rotate4 shuns=cannon; hop [1,1] rotate4 max=1 from_zone=palace_lines to_zone=palace_lines shuns=cannon. Tag `cannon` |
| `palace_chariot` | R | 車 | 650 | slide [1,0] rotate4; slide [1,1] rotate4 max=2 from_zone=palace_lines to_zone=palace_lines |
| `palace_general` | G | 楚 | 0 | leap [1,0] rotate4 to_zone=palace; leap [1,1] rotate4 from_zone=palace_lines to_zone=palace_lines. `royal` (giao diện vẽ 漢 cho bên kia) |
| `palace_guard` | A | 士 | 250 | leap [1,0] rotate4 to_zone=palace; leap [1,1] rotate4 from_zone=palace_lines to_zone=palace_lines |
| `palace_soldier` | S | 卒 | 150 | leap [0,1]; leap [1,0] mirror; leap [1,1] mirror from_zone=palace_lines to_zone=palace_lines |

### shogi (46)

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `blind_tiger` | T | 虎 | 280 | leap [0,-1],[1,0],[-1,0],[1,1],[-1,1],[1,-1],[-1,-1] |
| `chariot_soldier` | C | 車兵 | 780 | slide [0,1],[0,-1]; slide [1,1] rotate4; slide [1,0],[-1,0] max=2 |
| `copper` | C | 銅 | 200 | leap [0,1],[0,-1]; leap [1,1] mirror |
| `crane` | C | 鶴 | 240 | leap [1,1] rotate4; leap [0,1],[0,-1] |
| `crown_prince` | C | 太 | 0 | leap [1,0],[1,1] rotate4. `royal` (Voi Say phong thành trong chu shogi) |
| `dog` | D | 犬 | 90 | leap [0,1]; leap [1,-1] mirror |
| `dragon_horse` | H | 馬 | 550 | slide [1,1] rotate4; leap [1,0] rotate4 |
| `dragon_king` | D | 龍 | 700 | slide [1,0] rotate4; leap [1,1] rotate4 |
| `drunk_elephant` | E | 酔 | 300 | leap [0,1],[1,0],[-1,0],[1,1],[-1,1],[1,-1],[-1,-1] |
| `eagle` | E | 鵰 | 650 | leap [1,0],[1,1] rotate4; slide [1,1] mirror; slide [0,-1]; slide [1,-1] mirror max=2 |
| `evil_wolf` | W | 狼 | 230 | leap [0,1],[1,0],[-1,0],[1,1],[-1,1] |
| `flying_dragon` | D | 竜 | 220 | slide [1,1] rotate4 max=2 |
| `flying_ox` | O | 牛 | 600 | slide [1,1] rotate4; slide [0,1],[0,-1] |
| `flying_stag` | Y | 鹿 | 450 | slide [0,1],[0,-1]; leap [1,0],[-1,0],[1,1],[-1,1],[1,-1],[-1,-1] |
| `free_boar` | F | 猪 | 600 | slide [1,1] rotate4; slide [1,0],[-1,0] |
| `go_between` | G | 仲 | 60 | leap [0,1],[0,-1] |
| `gold` | G | 金 | 280 | leap [1,0] rotate4; leap [1,1] mirror |
| `goose` | G | 鴈 | 120 | leap [2,2] mirror; leap [0,-2] |
| `horned_falcon` | F | 鷹 | 1000 | slide [1,1] rotate4; slide [1,0],[-1,0],[0,-1]; leap [0,1] again=line; leap [0,2] |
| `iron` | I | 鉄 | 150 | leap [0,1]; leap [1,1] mirror |
| `kirin` | K | 麒 | 300 | leap [1,1] rotate4; leap [2,0] rotate4 |
| `lance` | L | 香 | 180 | slide [0,1]. → gold trong `promotion_zone` |
| `leopard` | L | 豹 | 260 | leap [0,1],[0,-1],[1,1],[-1,1],[1,-1],[-1,-1] |
| `lion` | N | 獅 | 1400 | leap [1,0],[1,1] rotate4 again=any; leap [2,0],[2,1],[2,2] all8 |
| `multi_general` | M | 雑 | 400 | slide [0,1]; slide [1,-1] mirror |
| `pheasant` | H | 雉 | 120 | leap [0,2]; leap [1,-1] mirror |
| `phoenix` | X | 鳳 | 300 | leap [1,0] rotate4; leap [2,2] rotate4 |
| `quail_left` | L | 左鶉 | 250 | slide [0,1]; slide [1,-1]; leap [-1,-1] |
| `quail_right` | R | 右鶉 | 250 | slide [0,1]; slide [-1,-1]; leap [1,-1] |
| `reverse_chariot` | R | 反 | 300 | slide [0,1],[0,-1] |
| `shogi_bishop` | B | 角 | 330 | slide [1,1] rotate4. → dragon_horse trong `promotion_zone` |
| `shogi_knight` | N | 桂 | 130 | leap [1,2] mirror. → gold trong `promotion_zone` |
| `shogi_pawn` | P | 歩 | 80 | leap [0,1]. → tokin trong `promotion_zone` |
| `shogi_rook` | R | 飛 | 500 | slide [1,0] rotate4. → dragon_king trong `promotion_zone` |
| `side_mover` | S | 横 | 350 | slide [1,0],[-1,0]; leap [0,1],[0,-1] |
| `side_soldier` | S | 横兵 | 380 | slide [1,0],[-1,0]; slide [0,1] max=2; leap [0,-1] |
| `silver` | S | 銀 | 250 | leap [1,1] rotate4; leap [0,1]. → gold trong `promotion_zone` |
| `soaring_eagle` | E | 鷲 | 1050 | slide [1,0] rotate4; slide [1,-1],[-1,-1]; leap [1,1] mirror again=line; leap [2,2] mirror |
| `stone` | O | 石 | 100 | leap [1,1] mirror |
| `tokin` | T | と | 280 | leap [1,0] rotate4; leap [1,1] mirror |
| `vertical_mover` | V | 竪 | 350 | slide [0,1],[0,-1]; leap [1,0],[-1,0] |
| `vertical_soldier` | V | 竪兵 | 330 | slide [0,1]; slide [1,0],[-1,0] max=2; leap [0,-1] |
| `violent_ox` | V | 猛 | 250 | slide [1,0] rotate4 max=2 |
| `water_buffalo` | B | 水 | 750 | slide [1,0],[-1,0]; slide [1,1] rotate4; slide [0,1],[0,-1] max=2 |
| `whale` | W | 鯨 | 480 | slide [0,1],[0,-1]; slide [1,-1] mirror |
| `white_horse` | W | 白 | 500 | slide [0,1],[0,-1]; slide [1,1] mirror |

### makruk (2)

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `bia` | P | Bi | 90 | slide [0,1] mode=move max=1; leap [1,1] mirror mode=capture. → ferz trong `promotion_zone` |
| `khon` | S | Kh | 250 | leap [1,1] rotate4; leap [0,1] |

### commander (21)

Cờ Tư Lệnh (roadmap 23). Cách đi bằng chữ và sức chở: bảng ở [game.md](commander.md#cờ-tư-lệnh). Mỗi quân (trừ Tư lệnh) có một quân anh hùng `<id>_hero`: xa thêm một ô, đủ 8 hướng, giá trị +100, cùng tag, cùng sức chở; `air_force_hero` không `airborne`.

| id | symbol | value | Tag | Anh hùng |
|---|---|---|---|---|
| `commander` | C | 0 (royal) | land, foot, commander | |
| `infantry` | I | 100 | land, foot | J |
| `militia` | M | 100 | land, foot | L |
| `engineer` | E | 100 | land, engineer | K |
| `tank` | T | 200 | land, tank | W |
| `artillery` | A | 300 | land, heavy | B |
| `anti_air` | G | 100 | land, heavy | Q |
| `missile` | S | 200 | land, heavy | R |
| `air_force` | F | 400 | aircraft | P |
| `navy` | N | 800 | ship | V |
| `headquarters` | H | 50 | land, base | O |

### historic (7)

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `baidaq` | P | Bq | 90 | slide [0,1] mode=move max=1; leap [1,1] mirror mode=capture. → ferz |
| `leon` | L | Le | 320 | leap [3,0] rotate4; leap [3,1] all8 |
| `picket` | I | Pk | 300 | slide [1,1] rotate4 min=2 |
| `rukh` | R | Rk | 500 | slide [1,0] rotate4 |
| `shah` | K | Sh | 0 | leap [1,0],[1,1] rotate4. `royal` |
| `unicorno` | U | Un | 650 | bent [1,2] all8 turn=diagonal |
| `zurafa` | Z | Zu | 350 | bent [1,1] rotate4 turn=orthogonal min=4 |

### fairy (67)

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `alfil` | L |  | 110 | leap [2,2] rotate4 |
| `alfil_rider` | A |  | 200 | slide [2,2] rotate4 |
| `alibaba` | A | Ab | 220 | leap [2,0],[2,2] rotate4 |
| `amazon` | Z |  | 1150 | slide [1,0],[1,1] rotate4; leap [1,2] all8 |
| `antelope` | N | An | 250 | leap [3,4] all8 |
| `archbishop` | A |  | 800 | slide [1,1] rotate4; leap [1,2] all8 |
| `banshee` | B | Bn | 750 | slide [1,1] rotate4; slide [1,2] all8 |
| `barc` | B | Bc | 180 | leap [2,1] mirror; leap [1,-2] mirror |
| `bede` | B |  | 480 | slide [1,1] rotate4; leap [2,0] rotate4 |
| `berolina_pawn` | P |  | 100 | slide [1,1] mirror mode=move max=1; slide [1,1] mirror mode=move max=2 only_unmoved; leap [0,1] mode=capture. → queen/rook/bishop/knight |
| `bishop_hopper` | B | Bh | 80 | hop [1,1] rotate4 max=1 |
| `bison` | B |  | 420 | leap [1,3],[2,3] all8 |
| `buffalo` | U |  | 720 | leap [1,2],[1,3],[2,3] all8 |
| `caliph` | C | Ca | 600 | slide [1,1] rotate4; leap [1,3] all8 |
| `camel` | C |  | 220 | leap [1,3] all8 |
| `camel_rider` | C |  | 350 | slide [1,3] all8 |
| `canvasser` | V | Cv | 780 | slide [1,0] rotate4; leap [1,3] all8 |
| `carpenter` | C | Cp | 450 | leap [1,2] all8; leap [2,0] rotate4 |
| `centaur` | U |  | 550 | leap [1,0],[1,1] rotate4; leap [1,2] all8 |
| `champion` | H |  | 420 | leap [1,0],[2,0],[2,2] rotate4 |
| `chancellor` | C |  | 900 | slide [1,0] rotate4; leap [1,2] all8 |
| `charging_knight` | N | CN | 330 | leap [1,2],[2,1] mirror; leap [1,0],[-1,0],[0,-1],[1,-1],[-1,-1] |
| `charging_rook` | R | CR | 480 | slide [0,1],[1,0],[-1,0]; leap [0,-1],[1,-1],[-1,-1] |
| `colonel` | O | Co | 650 | slide [0,1],[1,0],[-1,0]; leap [1,2],[2,1] mirror; leap [1,0],[1,1] rotate4 |
| `commoner` | M |  | 300 | leap [1,0],[1,1] rotate4 |
| `crab` | C | Cr | 150 | leap [1,2] mirror; leap [2,-1] mirror |
| `dabbaba` | D |  | 120 | leap [2,0] rotate4 |
| `dabbaba_rider` | D |  | 250 | slide [2,0] rotate4 |
| `fad` | F |  | 450 | leap [1,1],[2,2],[2,0] rotate4 |
| `ferz` | F |  | 130 | leap [1,1] rotate4 |
| `fibnif` | F | Fb | 300 | leap [1,1] rotate4; leap [1,2],[1,-2] mirror |
| `fiveleaper` | V | Fi | 300 | leap [5,0] rotate4; leap [3,4] all8 |
| `flamingo` | F | Fl | 200 | leap [1,6] all8 |
| `frog` | F | Fr | 220 | leap [1,1] rotate4; leap [3,0] rotate4 |
| `giraffe` | G |  | 180 | leap [1,4] all8 |
| `gnu` | G |  | 520 | leap [1,2],[1,3] all8 |
| `grasshopper` | G |  | 180 | hop [1,0],[1,1] rotate4 max=1 |
| `griffon` | G | Gf | 830 | bent [1,1] rotate4 turn=orthogonal |
| `half_duck` | D | Hd | 480 | leap [1,1] rotate4; leap [2,0],[3,0] rotate4 |
| `hawk` | H |  | 600 | leap [2,0],[3,0],[2,2],[3,3] rotate4 |
| `knight_hopper` | N | Nh | 100 | hop [1,2] all8 max=1 |
| `leo` | L |  | 650 | slide [1,0],[1,1] rotate4 mode=move; hop [1,0],[1,1] rotate4 mode=capture |
| `lion_hopper` | L | Lh | 300 | hop [1,0],[1,1] rotate4 |
| `lynx` | L | Ly | 550 | slide [1,1] rotate4 max=2; leap [1,2] all8 |
| `mammoth` | M | Mm | 500 | leap [1,0],[1,1] rotate4; leap [2,0],[2,2] rotate4 |
| `manticore` | M | Mc | 700 | bent [1,0] rotate4 turn=diagonal |
| `marquis` | Q | Mq | 480 | leap [1,2] all8; leap [1,0] rotate4 |
| `nao` | N | Na | 320 | slide [1,2] all8 mode=move; hop [1,2] all8 mode=capture |
| `nightrider` | N |  | 480 | slide [1,2] all8 |
| `okapi` | O |  | 480 | leap [1,2],[2,3] all8 |
| `osprey` | O | Os | 550 | bent [2,0] rotate4 turn=diagonal |
| `priest` | P | Pr | 450 | leap [1,2] all8; leap [1,1] rotate4 |
| `raven` | R | Rv | 900 | slide [1,0] rotate4; slide [1,2] all8 |
| `rook_hopper` | R | Rh | 100 | hop [1,0] rotate4 max=1 |
| `royal_knight` | K | Kn | 0 | leap [1,2] all8. `royal`, `castling` (Vua của Knightmate, roadmap 20) |
| `sergeant` | S | Sg | 130 | leap [0,1]; leap [1,1] mirror. → queen/rook/bishop/knight |
| `short_rook` | R |  | 400 | slide [1,0] rotate4 max=4 |
| `squirrel` | Q |  | 600 | leap [2,0],[2,2] rotate4; leap [1,2] all8 |
| `threeleaper` | H | Th | 150 | leap [3,0] rotate4 |
| `tripper` | T | Tr | 120 | leap [3,3] rotate4 |
| `vao` | V |  | 250 | slide [1,1] rotate4 mode=move; hop [1,1] rotate4 mode=capture |
| `war_elephant` | E |  | 260 | leap [1,1],[2,2] rotate4 |
| `wazir` | W |  | 120 | leap [1,0] rotate4 |
| `wizard` | W |  | 380 | leap [1,1] rotate4; leap [1,3] all8 |
| `woody_rook` | W |  | 280 | leap [1,0],[2,0] rotate4 |
| `zebra` | Z |  | 200 | leap [2,3] all8 |
| `zebra_rider` | Z | Zr | 350 | slide [2,3] all8 |

### rogue (45)

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `archer` | A | Ar | 750 | slide [1,0],[1,1] rotate4 min=2 |
| `arquebusier` | A | Aq | 450 | slide [0,1],[0,-1]; leap [1,1] rotate4. `returns` |
| `basilisk` | S | Bs | 600 | slide [1,0],[1,1] rotate4 mode=move. `freezes` |
| `blinker` | T | Bl | 450 | teleport mode=move; leap [1,0],[1,1] rotate4 mode=capture. `sight = 1` |
| `brute_left` | U | B< | 450 | leap [-1,1],[-2,1],[-3,1],… (18 vector). `becomes = "brute_right"` |
| `brute_right` | U | B> | 450 | leap [1,1],[2,1],[3,1],… (18 vector). `becomes = "brute_left"` |
| `chimera` | X | Ch | 1300 | bent [1,1] rotate4 turn=orthogonal; bent [1,0] rotate4 turn=diagonal. `warded` |
| `conjurer` | J | Cj | 600 | leap [2,2] rotate4; leap [1,2],[2,3] all8 |
| `doppel` | D | Dp | 500 | leap [1,0],[1,1] rotate4. `warded`, `copies = "enemy_kinds"` |
| `drake` | D | Dk | 1100 | path [1,0] rotate4 max=3 turn=fan |
| `egg` | G | Eg | 100 | `immobile` |
| `ember` | E | Em | 300 | leap [1,0],[1,1] rotate4. `respawns` |
| `firebird` | B | Fb | 500 | slide [1,0],[1,1] rotate4 max=2. `respawns` |
| `halberdier` | N | Hb | 600 | leap [1,0],[1,1] rotate4 mode=move; slide [1,0],[1,1] rotate4 mode=capture |
| `heir` | H | He | 600 | leap [1,0],[1,1] rotate4. `shields = 3` |
| `lure` | L | Lu | 200 | swap mode=move; leap [1,1] rotate4 mode=capture. `kills_captor` |
| `marauder` | Z | Mr | 550 | leap [1,0],[1,1] rotate4. `steps = 3` |
| `marcher` | M | Ma | 130 | slide [0,1] mode=move max=2; leap [1,1] mirror. → queen |
| `mimic` | I | Mi | 300 | leap [1,0],[1,1] rotate4. `copies = "last_enemy_mover"` |
| `mirage` | M | Mg | 950 | slide [1,0],[1,1] rotate4. `mirrors` |
| `pilgrim` | L | Pi | 350 | slide [1,1] mirror; slide [0,-1] |
| `plaguebearer` | L | Pl | 200 | leap [1,0],[1,1] rotate4. `infects` |
| `prowler` | X | Pw | 400 | leap [1,0],[1,1] rotate4; edge. tags [breaker] |
| `raider` | V | Rd | 550 | path [1,0] rotate4 max=3 |
| `reaver` | A | Rv | 350 | leap [1,0],[1,1] rotate4. `moves_again` |
| `recruiter` | C | Re | 300 | leap [1,0],[1,1] rotate4. `becomes = "marcher"`, `leaves = "marcher"` |
| `roc` | R | Rc | 1200 | bent [1,1] rotate4 turn=orthogonal; slide [1,0] rotate4 |
| `sentinel` | S | Se | 450 | slide [1,0] rotate4 mode=capture; leap [1,1] rotate4 mode=capture; leap [1,2] all8 mode=capture |
| `shifter_bishop` | Y | Sx | 420 | slide [1,1] rotate4. `becomes = "shifter_rook"` |
| `shifter_knight` | O | SL | 600 | leap [1,2] all8. `becomes = "shifter_queen"` |
| `shifter_queen` | J | S* | 600 | slide [1,0],[1,1] rotate4. `becomes = "shifter_knight"` |
| `shifter_rook` | H | S+ | 420 | slide [1,0] rotate4. `becomes = "shifter_bishop"` |
| `skirmisher` | V | Sm | 300 | path [1,0] rotate4 max=2 |
| `skyrider` | Y | Sk | 450 | leap [1,2],[2,4] all8 |
| `sphinx` | X | Sp | 1000 | bent [1,0] rotate4 turn=diagonal; slide [1,1] rotate4 |
| `squire` | Q | Sq | 350 | leap [1,0],[1,1] rotate4; leap [2,2] rotate4 |
| `squire_errant` | E | Se | 400 | leap [1,0] rotate4; slide [1,1] rotate4 max=2. `promotes_on_capture = "queen"` |
| `standard_bearer` | F | Sb | 400 | leap [1,0],[1,1] rotate4. `grants = "queen"` |
| `trebuchet` | T | Tb | 400 | slide [1,0],[-1,0] max=2; leap [0,1],[0,-1],[0,2],… (30 vector) |
| `undying` | U | Ud | 300 | leap [1,0],[1,1] rotate4. `only_royal_captures`, `spares_royal` |
| `warlord` | W | Wl | 0 | leap [1,0],[1,1] rotate4; leap [1,2] all8. `royal` |
| `whirlwind` | W | Ww | 600 | leap [2,0],[2,2] rotate4; leap [1,2] all8. `moves_again` |
| `wraith` | T | Wr | 500 | leap [1,0],[1,1] rotate4 mode=move; teleport mode=capture same_color. `spares_royal` |
| `wyrmling` | W | Wy | 500 | path [1,0] rotate4 max=2 turn=fan |
| `zealot` | Z | Zl | 500 | leap [1,0],[1,1] rotate4. `bomb_proof`, `explodes = 1` |

Ghi chú về các quân nhập:

- Tên họ: `xiangqi` cờ tướng, `janggi` cờ tướng Hàn, `shogi` gồm shogi chuẩn và các quân của chu shogi, dai shogi, tenjiku shogi, tori shogi; `makruk` cờ Thái; `historic` là quân của các thế cờ cổ (shatranj, courier chess, cờ Tamerlane, Grande Acedrex); `fairy` là quân của fairy chess và các biến thể phương Tây (Capablanca, Grand, Omega…); `rogue` xem mục dưới.
- `shah`, `rukh` là Vua và Xe không nhập thành; `baidaq` và `bia` là tốt không đi 2 ô, phong thành `ferz` (Met của makruk là `ferz`, biến thể `makruk` đổi chữ của nó thành M).
- `chariot` và `shogi_rook` đi như `rook` nhưng không nhập thành; `shogi_bishop` đi như `bishop`. Chúng là file riêng để mang chữ Hán và luật phong cấp của hệ mình.
- `amazon` đi như `dragon` (Hậu + Mã) nhưng không bay.
- Giá trị (`value`) của quân nhập là ước lượng, chỉ dùng cho bot `greedy`.

### arcane (45)

Roadmap 20 (18/12/2026): quân riêng của Fog Chess, đặt tên và luật riêng; 26 quân dùng 7 kỹ năng mới (mục "Kỹ năng" của [abilities.md](abilities.md)), 19 quân là cách đi mới ghép từ các kiểu nước sẵn có. Họ này là túi quân của loại cờ `arcane` ([game.md](modes.md#chế-độ-chơi-và-bàn)), **không** nằm trong túi quân của loại cờ `custom` (để ván lưu cũ ghép lại đúng quân cũ). Quân ẩn thân chỉ được bốc khi có sương.

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `aegis` | A | Ae | 300 | leap [1,1] rotate4; leap [2,0] rotate4. `guards = 2` |
| `alchemist` | A | Al | 400 | slide [1,1] rotate4 max=2; leap [2,0] rotate4; leap [1,0] rotate4 mode=move |
| `assassin` | A | As | 550 | leap [1,0],[1,1] rotate4; leap [1,2] all8. `stealth` |
| `bat` | B | Bt | 320 | slide [1,1] rotate4 max=2; leap [2,0] rotate4. tags `flying` |
| `bear` | B | Ba | 430 | leap [1,0],[1,1] rotate4; slide [1,0] rotate4 max=2 |
| `catapult` | C | Cq | 600 | slide [1,0],[1,1] rotate4 mode=move; hop [1,0],[1,1] rotate4 mode=capture |
| `centurion` | C | Cn | 360 | leap [1,0],[1,1] rotate4; slide [0,1] max=3 |
| `charmer` | C | Cm | 420 | leap [1,0],[1,1] rotate4. `converts` |
| `comet` | C | Ct | 500 | slide [1,0],[1,1] rotate4 min=2 max=4 |
| `cyclops` | C | Cc | 340 | leap [2,0],[2,2] rotate4; leap [3,0] rotate4. `sight = 2` |
| `djinn` | D | Dj | 450 | teleport mode=move; leap [1,1] rotate4 |
| `duelist` | D | Du | 420 | slide [1,0],[1,1] rotate4. `perishes` |
| `enchanter` | E | En | 650 | slide [1,1] rotate4. `converts` |
| `fugitive` | F | Fu | 280 | leap [1,0],[1,1] rotate4. `withdraws` |
| `gorgon` | G | Gr | 850 | slide [1,1] rotate4; leap [1,0] rotate4. `paralyzes` |
| `guardian` | G | Gu | 330 | leap [1,0],[1,1] rotate4. `guards = 1` |
| `harbinger` | H | Hg | 450 | leap [1,0],[1,1] rotate4 mode=move; teleport mode=capture same_color. `perishes`, `spares_royal` |
| `harrier` | H | Hr | 420 | slide [1,0],[1,1] rotate4 max=2. `withdraws` |
| `herald` | H | Hl | 430 | leap [1,2] all8; leap [2,0],[2,2] rotate4. `sight = 1` |
| `immobilizer` | I | Im | 600 | slide [1,0],[1,1] rotate4 mode=move. `paralyzes` |
| `inquisitor` | I | Iq | 700 | slide [1,0],[1,1] rotate4 max=3. `withdraws`, `converts` |
| `jailer` | J | Jl | 650 | slide [1,0] rotate4. `pinches` |
| `lancer` | L | La | 330 | slide [0,1]; leap [1,1] rotate4; leap [0,-1] |
| `lurker` | L | Lk | 250 | leap [1,0],[1,1] rotate4. `stealth` |
| `mesmer` | M | Me | 500 | slide [1,1] rotate4 max=2; leap [1,0] rotate4. `stealth`, `paralyzes` |
| `minotaur` | M | Mn | 480 | leap [1,0] rotate4; leap [2,0] rotate4; leap [1,2] all8 |
| `nightblade` | N | Nb | 360 | leap [1,2] all8; leap [2,2] rotate4. `stealth` |
| `owl` | O | Ow | 330 | leap [1,1] rotate4; leap [3,1] all8. `sight = 3` |
| `peregrine` | P | Pe | 480 | slide [1,1] rotate4; leap [3,0] rotate4 |
| `phantom` | P | Ph | 330 | slide [1,1] rotate4 max=3; leap [1,0] rotate4. `stealth` |
| `pincer` | P | Pc | 300 | slide [1,0] rotate4 mode=move. `pinches` |
| `rhino` | R | Ri | 420 | slide [0,1],[0,-1]; leap [1,1] rotate4; leap [1,0],[-1,0] |
| `scorpion` | S | Sj | 300 | leap [1,0],[1,1] rotate4; hop [1,0],[1,1] rotate4 mode=capture max=1 |
| `serpent` | S | Sv | 420 | bent [1,0] rotate4 turn=diagonal max=3 |
| `siren` | S | Si | 480 | leap [1,2] all8. `converts` |
| `stalker` | S | St | 450 | slide [1,0] rotate4 max=3; leap [1,1] rotate4. `stealth` |
| `templar` | T | Tp | 480 | slide [1,0] rotate4 max=2; leap [1,1] rotate4. `guards = 1` |
| `tiger` | T | Ti | 560 | leap [1,2] all8; slide [1,1] rotate4 max=2 |
| `troll` | T | Tl | 380 | leap [1,0],[1,1] rotate4; leap [3,0] rotate4. tags `breaker` |
| `umbra` | U | Ub | 1000 | slide [1,0],[1,1] rotate4. `stealth` |
| `vise` | V | Vi | 380 | leap [1,0],[1,1] rotate4; leap [2,0] rotate4. `pinches` |
| `warden` | W | Wn | 350 | leap [1,0],[1,1] rotate4. `paralyzes` |
| `wasp` | W | Ws | 220 | leap [1,2] all8; leap [1,1] rotate4. `perishes` |
| `withdrawer` | W | Wd | 450 | slide [1,0],[1,1] rotate4 mode=move. `withdraws` |
| `wolf` | W | Wo | 450 | path [1,0],[1,1] rotate4 max=2 |

### legion (38)

Roadmap 21 (18/12/2026): quân riêng của Fog Chess, đặt tên và luật riêng, dùng 6 kỹ năng mới (mục "Kỹ năng" của [abilities.md](abilities.md)). Họ này là túi quân của loại cờ `legion` ([game.md](modes.md#chế-độ-chơi-và-bàn)), **không** nằm trong túi quân của loại cờ `custom`. Quân tung khói (`cloaks`) chỉ được bốc khi có sương.

| id | symbol | glyph | value | Nước đi |
|---|---|---|---|---|
| `advancer` | A | Ad | 450 | slide [1,0],[1,1] rotate4 mode=move. `approaches` |
| `aurochs` | A | Au | 700 | slide [1,0] rotate4; leap [1,1] rotate4. `pushes` |
| `battering_ram` | R | Ra | 450 | slide [1,0] rotate4 max=2. `pushes` |
| `behemoth` | B | Be | 550 | slide [1,0] rotate4. `pushes` |
| `chameleon` | H | Ch | 500 | slide [1,0],[1,1] rotate4 mode=move. `copies = "victims"` |
| `changeling` | N | Cl | 400 | leap [1,0],[1,1] rotate4 mode=move; leap [1,2] all8 mode=move. `copies = "victims"` |
| `charger` | G | Cg | 500 | slide [1,0] rotate4 max=3. `approaches` |
| `coordinator` | C | Co | 450 | slide [1,0],[1,1] rotate4 mode=move. `coordinates` |
| `cricket` | C | Cr | 300 | leap [1,1] rotate4 mode=move; jump [1,1] rotate4 mode=capture multi |
| `gecko` | E | Gk | 300 | leap [1,0],[1,1] rotate4 mode=move. `copies = "victims"` |
| `grand_leaper` | G | GL | 850 | slide [1,0],[1,1] rotate4 mode=move; leap [1,2] all8; jump [1,0],[1,1] rotate4 mode=capture multi |
| `harpooner` | P | Hp | 350 | slide [1,1] rotate4 mode=move max=2; leap [1,0] rotate4. `approaches` |
| `heron` | E | He | 450 | slide [1,1] rotate4 mode=move; jump [1,1] rotate4 mode=capture multi |
| `kangaroo` | K | Kg | 400 | leap [1,0],[1,1] rotate4 mode=move; jump [1,0] rotate4 mode=capture multi |
| `long_leaper` | L | LL | 500 | slide [1,0],[1,1] rotate4 mode=move; jump [1,0],[1,1] rotate4 mode=capture multi |
| `marshal` | M | Ms | 400 | leap [1,0],[1,1] rotate4. `coordinates` |
| `mistweaver` | M | Mw | 250 | leap [1,0],[1,1] rotate4. `cloaks` |
| `phalanx` | X | Ph | 300 | leap [1,0] rotate4. `approaches`, `pinches` |
| `pikeman` | K | Pk | 200 | leap [1,0] rotate4 mode=move. `approaches` |
| `regent` | Q | Rg | 1000 | slide [1,0],[1,1] rotate4. `coordinates` |
| `sapper` | P | Sa | 350 | leap [1,0],[1,1] rotate4 mode=move. `approaches`, `coordinates` |
| `shield_wall` | W | SW | 300 | leap [1,0] rotate4. `pushes`, `guards = 1` |
| `shroud` | D | Sh | 600 | slide [1,0] rotate4. `cloaks`, `stealth` |
| `siege_ram` | R | SR | 500 | slide [1,0] rotate4 max=2. `pushes`, `guards = 1` |
| `skinwalker` | S | Sk | 600 | slide [1,0],[1,1] rotate4 mode=move max=2. `copies = "victims"` |
| `smoke_rider` | S | Sr | 350 | leap [1,2] all8. `cloaks` |
| `soothsayer` | O | So | 450 | slide [1,1] rotate4; leap [1,0] rotate4. `cloaks`, `sight = 2` |
| `springbok` | B | Sb | 500 | leap [1,2] all8; jump [1,0] rotate4 mode=capture multi |
| `strategist` | S | St | 550 | leap [1,2] all8. `coordinates` |
| `tactician` | T | Tc | 650 | slide [1,0],[1,1] rotate4 max=2. `coordinates`, `withdraws` |
| `titan` | T | Ti | 950 | slide [1,0],[1,1] rotate4. `pushes` |
| `tusker` | U | Tu | 350 | slide [1,1] rotate4 max=2; leap [1,0] rotate4. `pushes` |
| `typhoon` | Y | Ty | 800 | slide [1,0],[1,1] rotate4 max=3. `approaches`, `withdraws` |
| `vanguard` | V | Vg | 650 | slide [1,0] rotate4 max=4; leap [1,1] rotate4. `approaches`, `withdraws` |
| `veil` | V | Ve | 350 | slide [1,1] rotate4. `cloaks` |
| `warhorse` | N | Wh | 400 | leap [1,2] all8; leap [1,0] rotate4. `pushes` |
| `wisp` | I | Wi | 300 | leap [1,0],[1,1] rotate4. `cloaks`, `stealth` |
| `wrestler` | W | Wr | 300 | leap [1,0],[1,1] rotate4. `pushes` |

### hex (6)

Roadmap 15: bộ quân của bàn lục giác (kiểu Gliński), chỉ dùng trên biến thể `geometry = "hex"`. Vector viết theo tọa độ trục của bàn lục giác ([game.md](players.md#nhiều-người-chơi-bàn-nhiều-hình)): sáu hướng kề là `[1,0] [-1,0] [0,1] [0,-1] [1,-1] [-1,1]`, sáu hướng chéo là `[1,1] [-1,-1] [2,-1] [-2,1] [1,-2] [-1,2]`. Giao diện vẽ chúng bằng hình của quân cờ vua tương ứng.

| id | symbol | value | Nước đi |
|---|---|---|---|
| `hex_bishop` | B | 300 | slide theo 6 hướng chéo |
| `hex_king` | K | 0 | leap 6 hướng kề và 6 hướng chéo. `royal` |
| `hex_knight` | N | 300 | leap 12 ô kiểu Gliński (`[1,2] [2,1] [3,-1] [3,-2] …`) |
| `hex_pawn` | P | 100 | slide [0,1] mode=move max=1; slide [0,1] mode=move max=2 only_unmoved; leap [1,0],[-1,1] mode=capture. → hex_queen/hex_rook/hex_bishop/hex_knight |
| `hex_queen` | Q | 900 | slide 6 hướng kề và 6 hướng chéo |
| `hex_rook` | R | 500 | slide 6 hướng kề |

Khác Gliński: Tốt không bắt qua đường, đi 2 ô từ bất kỳ ô xuất phát nào; phong cấp khi ô trước mặt nằm ngoài bàn (mép đối diện). Vua không nhập thành.

### hex_fairy (12)

Roadmap 33 (user yêu cầu "quân tùy biến trên bàn lục giác"): quân tiên riêng của Fog Chess cho bàn lục giác. Loại cờ "Quân tùy biến" (`custom`) trên bàn lục giác bốc trong họ này thay cho Hậu, Xe, Tượng, Mã lục giác (Vua, Tốt giữ nguyên; giá trị trong khoảng 3/5 tới 3/2 quân cũ, như trên bàn vuông). Vector theo tọa độ trục như họ `hex`; "Mã" là 12 bước kiểu Gliński.

| id | symbol | value | Nước đi |
|---|---|---|---|
| `hex_amazon` | M | 1250 | Hậu + Mã lục giác |
| `hex_chancellor` | C | 850 | Xe + Mã lục giác |
| `hex_archbishop` | A | 650 | Tượng + Mã lục giác |
| `hex_dragon` | D | 650 | Xe + leap 6 hướng chéo (Long vương) |
| `hex_horse` | H | 420 | Tượng + leap 6 hướng kề (Long mã) |
| `hex_nightrider` | Y | 600 | slide theo 12 bước Mã (Kỵ sĩ đêm) |
| `hex_cannon` | O | 400 | slide 6 hướng kề để đi; `hop` 6 hướng kề để ăn (Pháo) |
| `hex_squire` | S | 400 | leap 12 bước Mã và 6 hướng kề |
| `hex_guard` | G | 300 | leap 6 hướng kề và 6 hướng chéo (như Vua, không royal) |
| `hex_camel` | L | 250 | leap 12 bước dài `[1,3] [3,1] [4,-1] …` |
| `hex_elephant` | E | 250 | leap 1 và 2 bước theo 6 hướng chéo |
| `hex_ram` | W | 250 | leap 1 và 2 bước theo 6 hướng kề |

### hex_arcane (12)

Roadmap 35: loại cờ "Quân huyền thuật" (`arcane`) trên bàn lục giác bốc trong họ này. Vector theo tọa độ trục như họ `hex`; kỹ năng là của roadmap 20 ([Kỹ năng](abilities.md#kỹ-năng)), đo theo ô lục giác: tê liệt và hộ vệ xét **sáu** ô kề, rút lui theo sáu đường cạnh và sáu đường chéo, kẹp theo ba trục cạnh.

| id | symbol | value | Nước đi |
|---|---|---|---|
| `hex_aegis` | A | 330 | leap 6 hướng kề và 6 hướng chéo. `guards = 1` |
| `hex_assassin` | S | 480 | leap 6 hướng kề và 12 bước Mã. `stealth` |
| `hex_charmer` | C | 420 | leap 6 hướng kề và 6 hướng chéo. `converts` |
| `hex_comet` | T | 420 | slide 6 hướng kề và 6 hướng chéo, min=2 max=4 |
| `hex_fugitive` | F | 300 | leap 6 hướng kề và 6 hướng chéo. `withdraws` |
| `hex_gorgon` | G | 850 | slide 6 hướng chéo; leap 6 hướng kề. `paralyzes` |
| `hex_immobilizer` | I | 600 | slide 6 hướng kề và 6 hướng chéo mode=move. `paralyzes` |
| `hex_inquisitor` | Q | 800 | slide 6 hướng kề và 6 hướng chéo max=3. `withdraws`, `converts` |
| `hex_jailer` | J | 650 | slide 6 hướng kề. `pinches` |
| `hex_phantom` | P | 400 | slide 6 hướng chéo max=3; leap 6 hướng kề. `stealth` |
| `hex_stalker` | K | 450 | slide 6 hướng kề max=3. `stealth` |
| `hex_umbra` | U | 1050 | slide 6 hướng kề và 6 hướng chéo. `stealth` |

### hex_legion (11)

Roadmap 35: loại cờ "Quân đoàn" (`legion`) trên bàn lục giác. Kỹ năng của roadmap 21. Phối hợp (`coordinates`) cần hình chữ nhật nên không có quân lục giác nào dùng.

| id | symbol | value | Nước đi |
|---|---|---|---|
| `hex_advancer` | A | 430 | slide 6 hướng kề và 6 hướng chéo mode=move. `approaches` |
| `hex_battering_ram` | R | 420 | slide 6 hướng kề max=2. `pushes` |
| `hex_behemoth` | B | 550 | slide 6 hướng kề. `pushes` |
| `hex_chameleon` | H | 500 | slide 6 hướng kề và 6 hướng chéo mode=move. `copies = victims` |
| `hex_charger` | C | 480 | slide 6 hướng kề max=3. `approaches` |
| `hex_cricket` | K | 300 | leap 6 hướng kề và 6 hướng chéo mode=move; jump 6 hướng chéo mode=capture multi |
| `hex_grand_leaper` | G | 900 | slide 6 hướng kề và 6 hướng chéo mode=move; leap 12 bước Mã; jump 6 hướng kề và 6 hướng chéo mode=capture multi |
| `hex_leaper` | L | 500 | slide 6 hướng kề và 6 hướng chéo mode=move; jump 6 hướng kề và 6 hướng chéo mode=capture multi |
| `hex_phalanx` | P | 300 | leap 6 hướng kề. `approaches`, `pinches` |
| `hex_shield_wall` | W | 320 | leap 6 hướng kề. `guards = 1`, `pushes` |
| `hex_titan` | T | 1000 | slide 6 hướng kề và 6 hướng chéo. `pushes` |

### hex_eastern (9)

Roadmap 35: loại cờ "Quân phương Đông" (`eastern`) trên bàn lục giác: quân cờ tướng, janggi, shogi viết lại cho ô lục giác. "Phía trước" là hướng thẳng và hai hướng kề bên nó.

| id | symbol | value | Nước đi |
|---|---|---|---|
| `hex_flying_ox` | F | 560 | slide 6 hướng chéo và 2 hướng dọc |
| `hex_gold` | G | 270 | leap 6 hướng kề và 2 hướng chéo phía trước |
| `hex_lance` | L | 300 | slide 3 hướng kề phía trước; leap lùi thẳng mode=move |
| `hex_lion` | N | 850 | leap mọi ô trong vòng 2 bước (18 ô) |
| `hex_ma` | M | 250 | leap 12 bước Mã, `lame` (ô chân là ô kề mà từ đó một bước chéo tới đích) |
| `hex_paoche` | P | 750 | slide 6 hướng kề; hop 6 hướng kề mode=capture |
| `hex_po` | O | 340 | hop 6 hướng kề |
| `hex_silver` | S | 220 | leap 3 hướng kề phía trước và 4 hướng chéo (trừ hai góc phía sau) |
| `hex_vao` | V | 320 | slide 6 hướng chéo mode=move; hop 6 hướng chéo mode=capture |

Mã cản chân (`lame`) trên bàn lục giác: bước Mã là một bước kề rồi một bước chéo, chân là ô kề đó (`movegen::hex_legs`); nhảy cản chân không có đúng một ô chân thì bị từ chối.

Từ roadmap 35 mọi loại cờ, trộn nhiều loại cờ, "Hai bên khác quân" và nguyên tử đi được trên bàn lục giác. Từ roadmap 36 có cả hàng Tốt ngẫu nhiên và, trên bàn đủ sâu, thêm hàng quân. Xáo hàng sau và bộ quân tự mang thì không, vì quân ở đó không đứng thành hàng ([game.md](modes.md#cách-ghép)). Ba họ trên và `hex_light` chỉ dành cho bàn lục giác: không vào túi quân của bàn nào khác.

### hex_light (5)

Roadmap 36: quân yếu cho hàng đầu của bàn lục giác, vì họ `hex` chỉ có một quân yếu là Tốt. Cách chơi "Hàng Tốt ngẫu nhiên" (`front`) bốc chúng.

| id | symbol | value | Nước đi |
|---|---|---|---|
| `hex_berolina` | B | 110 | đi 2 hướng kề chếch phía trước, ăn thẳng phía trước (ngược với Tốt lục giác); phong cấp |
| `hex_dabbaba` | D | 140 | nhảy đúng 2 ô theo 6 hướng kề |
| `hex_ferz` | F | 130 | leap 6 hướng chéo, nên chỉ ở một phần ba số ô |
| `hex_sergeant` | S | 150 | leap 3 hướng kề phía trước, đi và ăn như nhau; phong cấp |
| `hex_wazir` | Z | 160 | leap 6 hướng kề |

### circular (2)

Roadmap 41: Tốt của cờ tròn thời xưa (biến thể `circular`, `byzantine`, [game.md](players.md#bàn-tròn)). Nó đi vòng quanh bàn chứ không đi vào tâm. Trái và phải tính theo người nhìn từ mép vào. Hai người đều có bốn Tốt mỗi loại, nên họ này không vào túi quân bốc thăm của loại cờ nào.

| id | symbol | value | Nước đi |
|---|---|---|---|
| `circular_pawn_right` | P | 100 | slide [1,0] mode=move max=1; leap [1,1],[1,-1] mode=capture. Được chọn phong cấp ở vùng `far_line`, → queen/rook/bishop/knight |
| `circular_pawn_left` | T | 100 | như trên, đi về bên trái |

### banqi (8)

Roadmap 46: quân của cờ nửa bàn (biến thể `banqi`, luật ở [game.md](game.md#luật)). Khác quân cờ tướng cùng tên, mọi quân chỉ đi một ô ngang hay dọc; `prey` nói nó ăn được quân nào. Họ này không vào túi quân bốc thăm của loại cờ nào, vì trên bàn khác `prey` chẳng khớp với quân nào.

| id | Hình | symbol | value | Ăn được |
|---|---|---|---|---|
| `banqi_general` | 帥 | G | 900 | mọi quân trừ Tốt |
| `banqi_advisor` | 仕 | A | 550 | Sĩ, Tượng, Xe, Mã, Pháo, Tốt |
| `banqi_elephant` | 相 | E | 320 | Tượng, Xe, Mã, Pháo, Tốt |
| `banqi_chariot` | 俥 | R | 240 | Xe, Mã, Pháo, Tốt |
| `banqi_horse` | 傌 | H | 200 | Mã, Pháo, Tốt |
| `banqi_cannon` | 炮 | C | 450 | mọi quân, bằng cách nhảy qua đúng một quân (`hop`); không ăn quân đứng cạnh |
| `banqi_soldier` | 兵 | S | 100 | Tướng, Tốt |
| `banqi_covered` | ？ | X | 250 | quân chưa lật: `immobile`, chỉ là quân bìa (`covered` của biến thể); `value` là giá trị trung bình cho bot |

Con số đã kiểm bằng test: trên bàn 8x8 trống, Dragon đứng d4 có 35 nước, Mage có 21, Hậu 27, Mã 8, Scout 16. 384 quân khác (trừ các quân gắn với vùng của cờ tướng và Cờ Tam Quốc, có test riêng) có bảng số ô tới được từ d4, a1 (8x8) và f6 (10x10) trong `crates/core/tests/pieces.rs`, đếm bằng một chương trình độc lập với engine. Cách đi `bent` và `min` còn có test vị trí cụ thể trong `crates/core/tests/bestiary.rs`; `path`, `edge`, `swap`, dịch chuyển để ăn và các kỹ năng của quân `rogue` mới trong `crates/core/tests/rogue.rs`; kỹ năng của roadmap 20 trong `crates/core/tests/arcane.rs`; kỹ năng của roadmap 21 trong `crates/core/tests/legion.rs`.
