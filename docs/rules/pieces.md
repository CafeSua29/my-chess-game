# Quân cờ

Mỗi quân là một file `data/pieces/<id>.toml`. Thêm quân = thêm file + test. Chỉ sửa movegen (`crates/core/src/movegen.rs`) khi cần một *kiểu* di chuyển mới. Hiện có **412 quân** thuộc 21 họ: cờ vua, quân lục giác (`hex`, 6 quân, roadmap 15), quân tiên lục giác (`hex_fairy`, 12 quân, roadmap 33), quân huyền thuật, quân đoàn, quân phương Đông lục giác (`hex_arcane` 12, `hex_legion` 11, `hex_eastern` 9, roadmap 35), quân nhẹ lục giác (`hex_light` 5, roadmap 36), Tốt vòng của cờ tròn (`circular` 2, roadmap 41), quân của cờ nửa bàn (`banqi` 8, roadmap 46), quân riêng của game (`original`, 48 quân, 45 thêm ở roadmap 11), cờ tướng, janggi, shogi, makruk (cờ Thái), cờ cổ, fairy chess, cờ đam (`draughts`, 4 quân, roadmap 22), Cờ Tư Lệnh (`commander`, 21 quân, roadmap 23), `rogue` (45 quân lấy cảm hứng từ các game cờ roguelike, đặt tên riêng; xem "Quân lấy từ game khác") `arcane` (45 quân huyền thuật của roadmap 20, phần lớn dùng 7 kỹ năng mới: ẩn thân, rút lui, kẹp, tê liệt, hộ vệ, thu phục, liều thân) và `legion` (38 quân đoàn của roadmap 21, dùng 6 kỹ năng mới: áp sát, phối hợp, đẩy lùi, màn khói, tắc kè, nhảy dài). Phần lớn quân `rogue`, `original`, `arcane` và `legion` có **kỹ năng** thụ động (roadmap 04, mục "Kỹ năng").

## Định dạng file

```toml
id = "dragon"          # bắt buộc trùng tên file; [a-z0-9_]
name = "Dragon"
name_en = ""           # tùy chọn: tên trên giao diện tiếng Anh; rỗng = dùng name. Bắt buộc khi name có chữ tiếng Việt (Pháo → "Cannon")
symbol = "D"           # 1 chữ HOA ASCII. Phải duy nhất trong biến thể; biến thể đổi được bằng bảng [symbols]
glyph = "龍"           # tùy chọn, tối đa 2 ký tự: thứ vẽ trên quân thay cho symbol (chữ Hán của cờ tướng, shogi)
value = 1200           # centipawn (tốt = 100): số bot dùng để tính nước
cost = 0               # tùy chọn: điểm khi người chơi tự xếp bộ quân (prepare.md); 0 = dùng value
family = "original"    # tùy chọn: chess | original | xiangqi | janggi | shogi | makruk | historic | fairy | rogue | hex | arcane | legion | draughts | commander. Phân nhóm, hiển thị, và túi quân của loại cờ (game.md)
icon = "dragon"        # tùy chọn: hình đầu quân trong thư viện hình của giao diện (PieceArt.tsx); rỗng = giao diện tự đoán từ cách đi
tags = ["flying"]      # tùy chọn: ô địa hình cho quân qua theo tag (xem map.md)
royal = false          # mất hết quân royal là thua
promotes_to = []       # id các quân được phong cấp thành (phải có trong biến thể)
promotes_in = ""       # tùy chọn: tên vùng. Có thì phong cấp là TÙY CHỌN trong vùng đó (shogi); xem "Phong cấp"
castling = false       # khi chưa đi: nhập thành được với một castle_partner chưa đi cùng hàng (vua)
castle_partner = false # là quân còn lại của nước nhập thành (xe)
en_passant_from = ""   # với en_passant: chỉ nước 2 hàng đi từ vùng này mới bị bắt qua đường (roadmap 45); rỗng = mọi chỗ
en_passant = false     # bị bắt qua đường ngay sau khi tiến 2 hàng, và tự bắt kiểu đó bằng rule mode = "capture" (tốt)
detect = 1             # tầm dò quân địch đang mai phục, tính bằng bước vua; 0 = không dò được; tối đa 16
# Kỹ năng (xem mục "Kỹ năng"):
becomes = ""           # id quân nó biến thành sau mỗi nước đi của nó (Shifter)
promotes_on_capture = "" # id quân nó biến thành sau khi ăn quân (Squire Errant → queen)
only_royal_captures = false # chỉ quân royal ăn được nó (Undying)
infects = false        # quân không royal nào ăn nó thì biến thành nó (Plaguebearer)
moves_again = false    # ăn quân xong thì PHẢI đi thêm một nước trong cùng lượt, mỗi lượt một lần (Reaver)
steps = 1              # số nước tối đa trong một lượt, 1..8 (Marauder: 3)
copies = "enemy_kinds" # tùy chọn, bỏ trống = không: "last_enemy_mover" | "enemy_kinds" (đi như quân địch)
sight = 0              # khi có sương: thấy thêm mọi ô cách nó tối đa sight bước vua; tối đa 16
immobile = false       # không đi được (không có [[moves]]): Egg
spares_royal = false   # không bao giờ ăn quân royal (Undying, Wraith)
warded = false         # quân dịch chuyển không ăn được nó (Doppel, Chimera, Amazon)
respawns = false       # chết thì sống lại ở góc bàn bên mình (Ember, Firebird)
mirrors = false        # ăn quân xong thì thành quân vừa bị ăn, trừ quân royal (Mirage)
returns = false        # ăn quân xong thì quay về ô xuất phát (Arquebusier)
leaves = ""            # id quân mới đứng lại ở ô nó vừa rời sau mỗi nước (Recruiter để lại marcher)
leaves_tile = ""       # id loại ô: ô thường nó vừa rời thành loại ô này (Mason để lại đá, Druid để lại rừng)
kills_captor = false   # quân ăn nó chết theo (Lure)
explodes = 0           # chết thì nổ: mọi quân cách nó tối đa explodes bước vua đều chết (Zealot: 1)
bomb_proof = false     # ô bom không làm nó chết (Zealot)
grants = ""            # id quân: quân phe mình đứng kề nó đi thêm được như quân này (Standard Bearer → queen)
freezes = false        # quân đứng kề nó, phe nào cũng vậy, không đi được (Basilisk)
shields = 0            # quân royal phe mình cách nó tối đa shields bước vua không bị ăn (Heir: 3)
# Kỹ năng của roadmap 20:
stealth = false        # luôn bị che với đối thủ như quân trong rừng; cần fog = true (Lurker, Umbra)
withdraws = false      # đi thẳng ra xa quân địch đứng sát sau lưng thì ăn quân đó (Withdrawer)
pinches = false        # quân địch kề ngang/dọc ô nó dừng mà phía bên kia có quân mình thì bị ăn (Pincer)
paralyzes = false      # quân ĐỊCH đứng kề nó không đi được (Immobilizer)
guards = 0             # quân không royal phe mình cách nó tối đa guards bước vua (trừ chính nó) không bị ăn (Guardian: 1)
converts = false       # ăn quân không royal thì quân đó sang phe mình, đứng ở ô nó vừa rời (Enchanter)
perishes = false       # ăn quân xong (kể cả rút lui, kẹp) thì nó chết (Duelist)
# Kỹ năng của roadmap 21:
approaches = false     # đi thẳng rồi dừng thì ăn quân địch ngay phía trước ô dừng (Advancer)
coordinates = false    # ăn quân địch ở hai góc còn lại của hình chữ nhật với quân royal phe mình (Coordinator)
pushes = false         # ăn quân không royal bằng nước thẳng thì đẩy nó thêm một ô thay vì giết (Behemoth)
cloaks = false         # quân không royal phe mình đứng kề nó bị che như trong rừng; cần fog = true (Mistweaver)
# copies = "victims"   # tắc kè: ăn mỗi loại quân địch bằng chính cách đi của loại đó (Chameleon)
# Roadmap 46:
prey = []              # chỉ ăn được các loại quân nêu ở đây (bậc quân của banqi); rỗng = ăn mọi quân
# Hiệp đồng binh chủng của roadmap 23 (xem mục riêng); quân có một field này chỉ chơi được ở biến thể kiểu Cờ Tư Lệnh:
carries = 0            # chở tối đa mấy quân phe mình trên ô của nó, tối đa 2 (Navy: 2)
carries_tags = []      # bắt buộc khi carries > 0: chở quân mang một trong các tag này
flak = [0, 0]          # phòng không: bắn rơi quân airborne địch trong mấy ô ngang dọc, mấy ô chéo (Missile: [2, 1])
airborne = false       # bị phòng không bắn rơi (Air Force)
hero = ""              # id quân anh hùng: thành quân này khi cuối lượt đang ăn được quân royal địch, hoặc là quân cuối cùng
abilities = []         # CHƯA CÀI (phép có mục tiêu, hồi chiêu): khác rỗng thì báo lỗi "not implemented"

[[moves]]              # nước đi = hợp của mọi rule, TỰ LOẠI TRÙNG (giữ lần xuất hiện đầu)
kind = "slide"         # "leap" | "slide" | "hop" | "bent" | "teleport" | "path" | "edge" | "swap" | "jump" (xem "Cách sinh nước đi")
vectors = [[1, 0], [1, 1]]  # [file, rank] nhìn từ phía Trắng; Đen nhân rank với -1. Tiến = [0, 1]
symmetry = "rotate4"   # none | mirror (f,r)+(−f,r) | rotate4 (4 hướng xoay 90°) | all8 (xoay + lật); bỏ vector trùng
mode = "both"          # both | move (chỉ vào ô trống) | capture (chỉ để ăn)
max = 0                # slide, bent: số bước tối đa; hop: số ô tối đa sau ngòi; path: số bước, bắt buộc 1..8; jump: khoảng cách tối đa tới quân bị ăn; 0 = không giới hạn
min = 0                # slide, bent: không được dừng trước bước thứ min (vẫn phải đi qua được các ô gần); 0 và 1 = không có
turn = "orthogonal"    # bent (bắt buộc): "orthogonal" | "diagonal", hướng đi tiếp sau chặng đầu; path (tùy chọn): "fan"
only_unmoved = false   # chỉ dùng được khi quân chưa đi lần nào
lame = false           # chỉ cho leap: bị cản chân (Mã, Tượng cờ tướng)
royal_only = false     # chỉ ăn quân royal; bắt buộc đi cùng mode = "capture" (hai Tướng đối mặt)
same_color = false     # chỉ cho teleport mode = "capture": chỉ ăn quân đứng trên ô cùng màu với ô của nó (Wraith)
multi = false          # chỉ cho jump, cần max = 0: nhảy dài, hạ xuống ô trống bất kỳ phía sau, nhảy tiếp qua nhiều quân (Long Leaper)
from_zone = ""         # rule chỉ dùng được khi quân đang đứng trong vùng này
to_zone = ""           # ô hạ cánh phải nằm trong vùng này
# Roadmap 23, chỉ cho leap và slide:
remote = "when_barred" # tùy chọn: ăn mà không rời chỗ. "when_barred" = khi không đứng được ở ô đích; "optional" = người chơi chọn
targets = []           # chỉ ăn quân mang một trong các tag này; rỗng = mọi quân
blocked_by = []        # chỉ slide: chỉ quân mang một trong các tag này chặn đường; rỗng = mọi quân
# Roadmap 24:
again = "any"          # tùy chọn, chỉ leap một ô: đi rồi được đi thêm một bước nữa trong cùng lượt. "any" = mọi bước của các rule có again; "line" = chỉ đi tiếp cùng hướng hoặc quay lại (Lion, Soaring Eagle)
shuns = []             # chỉ hop: không nhảy qua và không ăn quân mang một trong các tag này (Pháo janggi: ["cannon"])
```

Mặc định khi bỏ trống: `glyph = ""`, `icon = ""`, `family = ""`, `tags = []`, `royal = false`, `promotes_to = []`, `promotes_in = ""`, `castling = false`, `castle_partner = false`, `en_passant = false`, `detect = 1`, `becomes = ""`, `promotes_on_capture = ""`, `only_royal_captures = false`, `infects = false`, `moves_again = false`, `steps = 1`, không có `copies`, `sight = 0`, các kỹ năng mới (`immobile` … `perishes`, `approaches` … `cloaks`, `carries` … `hero`) tắt (`false`, `""` hoặc `0`), `abilities = []`; trong mỗi rule: `vectors = []` (bắt buộc có, trừ `teleport`, `edge`, `swap`), `symmetry = "none"`, `mode = "both"`, `max = 0`, `min = 0`, không có `turn`, `only_unmoved = false`, `lame = false`, `royal_only = false`, `same_color = false`, `multi = false`, `from_zone = ""`, `to_zone = ""`, không có `remote`, `targets = []`, `blocked_by = []`. Các field còn lại bắt buộc. Field lạ bị từ chối (`deny_unknown_fields`).

Vùng (`from_zone`, `to_zone`, `promotes_in`) do **biến thể** khai báo ([map.md](map.md)); quân chỉ nêu tên. Quân dùng một vùng mà biến thể không có thì biến thể bị từ chối.

## Validate

File bị từ chối khi:

- `id` rỗng hoặc có ký tự ngoài `[a-z0-9_]`; `id` khác tên file (kiểm ở `chess-data`).
- `name` rỗng.
- `symbol` không phải đúng một chữ HOA ASCII.
- `glyph` dài hơn 2 ký tự hoặc có khoảng trắng; `icon` hoặc `family` có ký tự ngoài `[a-z0-9_]`; `tags` có tag sai dạng hoặc lặp lại.
- `abilities` khác rỗng (thông báo chứa "not implemented" và liệt kê các kỹ năng thụ động dùng được).
- `becomes`, `promotes_on_capture`, `leaves`, `leaves_tile` hoặc `grants` sai dạng id; `becomes` là chính nó; quân `royal` đặt `only_royal_captures` hoặc `respawns`; có cả `leaves` lẫn `leaves_tile`.
- `returns` cùng `steps > 1` hoặc `moves_again`; `mirrors` cùng `promotes_on_capture`; `explodes` hoặc `shields` lớn hơn 16; `spares_royal` cùng một rule `royal_only`.
- `immobile` mà vẫn có rule, `becomes`, `leaves`, `leaves_tile`, `moves_again`, `steps > 1`, `copies` hoặc `returns`; không có rule nào mà không `immobile`.
- Rule `jump` mà `mode` không phải `"capture"` (thông báo "only captures").
- `steps` ngoài 1..8; `steps > 1` cùng `moves_again`; `copies` cùng `steps > 1` hoặc `moves_again`; `sight` lớn hơn 16.
- Rule `teleport`, `edge` hoặc `swap` có `vectors`, `symmetry`, `max`, `min`, `turn`, `lame` hoặc `royal_only`. `teleport` cần `mode = "move"` hoặc `"capture"`, `swap` cần `mode = "move"`, `edge` nhận mọi `mode`.
- `same_color` ở rule khác `teleport mode = "capture"`.
- `promotes_to` có id sai dạng hoặc lặp lại; có `promotes_in` mà `promotes_to` rỗng.
- Rule (trừ `teleport`, `edge`, `swap`) không có vector; rule chứa vector `[0, 0]`.
- `max` khác 0 ở rule `leap` (`max` chỉ có nghĩa với `slide`, `hop`, `bent`, `path` và `jump`).
- Rule `path` có `max` ngoài 1..8, vector không phải một bước vua, hoặc `turn = "fan"` với vector chéo.
- `min` khác 0 ở rule khác `slide` và `bent`; `min` lớn hơn `max` khi `max` khác 0.
- Rule `bent` thiếu `turn` hoặc dùng `"fan"`; rule `path` có `turn` khác `"fan"`; rule khác `bent`, `path` có `turn` (thông báo "only bent and path rules turn"); `turn` có giá trị lạ.
- `lame = true` ở rule không phải `leap`; `royal_only = true` mà `mode` không phải `"capture"`; tên vùng sai dạng.
- `detect` lớn hơn 16.
- Roadmap 20: quân `royal` có `stealth`; `perishes` cùng `steps > 1` hoặc `moves_again`; `guards` lớn hơn 16; `immobile` cùng `withdraws`, `pinches`, `converts` hoặc `perishes`. Biến thể bị từ chối khi: có quân `stealth` mà `fog = false` ("needs fog"); quân `withdraws`, `pinches`, `converts`, `perishes` trong biến thể `checkmate` (như mọi kỹ năng chỉ dùng được khi bắt vua, thông báo nêu tên kỹ năng); `withdraws`, `pinches` trên bàn không vuông; `stealth`, `withdraws`, `pinches`, `paralyzes`, `guards` trên bàn Tam Quốc.
- Roadmap 21: `multi = true` ở rule không phải `jump` ("only jump rules jump more than once") hoặc cùng `max` khác 0 ("needs max = 0"); `immobile` cùng `approaches`, `coordinates` hoặc `pushes`. Biến thể bị từ chối khi: có quân `cloaks` mà `fog = false` ("needs fog"); quân `approaches`, `coordinates`, `pushes`, `copies` (mọi kiểu) hay rule `multi` trong biến thể `checkmate`; `approaches`, `coordinates`, `pushes`, `multi` trên bàn không vuông; `approaches`, `coordinates`, `pushes`, `cloaks` trên bàn Tam Quốc.
- Roadmap 23: `carries` lớn hơn 2; chỉ có một trong `carries`, `carries_tags`; quân `royal` có `carries` hay `hero`; `flak` lớn hơn cỡ bàn tối đa; `hero` là chính nó hay sai dạng id; `remote`, `targets` ở rule không phải `leap`, `slide` hoặc không ăn; `blocked_by` ở rule không phải `slide`. Quân có các field này chỉ vào được biến thể theo [game.md](game.md#validate).
- Roadmap 24: `again` ở rule không phải `leap`, hay có vector dài hơn một ô ("only applies to leaps of one square"); `again` cùng `steps > 1`, `moves_again`, `copies`, `returns`, `perishes` hoặc `becomes`; `shuns` ở rule không phải `hop`. Quân có `again` là quân đi nhiều nước một lượt, nên biến thể từ chối nó ở những chỗ từ chối `steps` và `moves_again` (`checkmate`, `moves_per_turn`, Cờ Tư Lệnh…).
- Roadmap 46: `prey` có id sai dạng hoặc lặp lại; biến thể thiếu một quân mà `prey` nêu.

## Cách sinh nước đi

- **leap**: nhảy thẳng tới ô đích, không quan tâm ô ở giữa.
- **leap có `again`** (roadmap 24): bước đầu là một nước bình thường (đi hoặc ăn); sau đó lượt chưa xong, quân được đi thêm **đúng một bước** hoặc dừng bằng `*stop`. `"any"` (Lion): bước sau theo hướng nào cũng được, kể cả quay về ô cũ, nên ăn được quân đứng cạnh mà không rời chỗ (igui), hoặc bỏ một lượt khi có ô trống bên cạnh. `"line"` (Soaring Eagle, Horned Falcon): đi tiếp cùng hướng hoặc quay lại. Nhảy thẳng qua ô thứ nhất là một rule `leap` khác.
- **leap có `lame`**: như trên, nhưng các ô trên đường đi phải trống. Đường đi: bước thẳng theo trục dài hơn trước, rồi mới bước chéo. Mã `[1,2]`: chân là ô kề theo hướng 2 bước. Tượng `[2,2]`: mắt là ô chéo ở giữa. Tượng janggi `[2,3]`: một bước thẳng rồi một bước chéo. Cờ hiệu `[1,3]` (Cờ Tam Quốc): hai bước thẳng rồi một bước chéo, chân là hai ô thẳng.
- **slide**: đi từng bước theo vector cho tới khi ra khỏi bàn, gặp quân, hoặc đủ `max` bước. Quân nào cũng chặn; quân địch ở ô chặn thì ăn được (nếu `mode` cho phép). Vector không cần là một bước: `[1,2]` trượt là Nightrider.
- **slide có `min`**: như slide, nhưng chỉ dừng (đi vào ô trống hoặc ăn) từ bước thứ `min` trở đi. Các ô gần hơn vẫn phải trống để đi qua; quân đứng ở đó chặn đường mà không bị ăn. Archer = Hậu với `min = 2`, Picket của cờ Tamerlane = Tượng với `min = 2`.
- **bent** (đi gãy khúc): nhảy tới ô vector chỉ (chặng đầu, như leap), rồi nếu ô đó trống thì đi tiếp như slide theo hướng `turn`, luôn **ra xa** điểm xuất phát:
  - `turn = "orthogonal"`: đi tiếp dọc theo cột hoặc hàng mà chặng đầu hướng tới. Sau `[1,1]` là sang phải hoặc lên trên (Griffon).
  - `turn = "diagonal"`: đi tiếp theo đường chéo cùng chiều với chặng đầu. Sau `[1,0]` là chéo phải-lên hoặc phải-xuống (Manticore); sau chặng chéo hoặc kiểu Mã (`[1,2]`) chỉ có một đường chéo.
  - Chặng đầu tính là bước 1 cho `min` và `max`. Không có `min` thì quân cũng dừng được ngay ở ô chặng đầu (vào ô trống hoặc ăn quân ở đó). Chặng đầu là một cú nhảy: ô ở giữa (nếu vector dài hơn 1 ô) không cần trống.
  - Ví dụ: Zurafa của cờ Tamerlane = `bent [1,1] rotate4 turn = "orthogonal" min = 4` (một bước chéo rồi ít nhất ba ô thẳng); Unicorno của Grande Acedrex = bent `[1,2] all8 turn = "diagonal"`.
- **hop**: đi theo vector tới **ngòi** (quân đầu tiên gặp, màu nào cũng được), nhảy qua nó, rồi tiếp tục như slide ở phía sau: các ô trống (nếu `mode` cho đi) và quân địch đầu tiên (nếu `mode` cho ăn). `max` đếm số ô sau ngòi: `max = 1` là Grasshopper. Pháo cờ tướng = slide `mode = "move"` + hop `mode = "capture"`.
- **hop có `shuns`** (roadmap 24): quân mang tag đó không làm ngòi được (hướng ấy không có nước nào) và không bị ăn. Pháo janggi: `shuns = ["cannon"]`, và mọi quân Pháo janggi mang tag `cannon`.
- **teleport** `mode = "move"`: tới **mọi ô trống** của bàn (trừ ô của chính nó, hai đầu cổng, ô địa hình nó không đứng được và ô ngoài `to_zone`), không cần đường đi. Blinker ăn bằng rule khác (như Vua). Trong sương, ô nó không thấy được coi là trống: xem "Kỹ năng". Dịch chuyển không cho tầm nhìn.
- **teleport** `mode = "capture"`: ăn **quân địch bên mình thấy** ở bất kỳ đâu (cùng các giới hạn ô như trên), không bao giờ quân `warded`, và như mọi nước ăn khác, không ăn quân royal nếu nó `spares_royal` (Wraith), không ăn quân bất tử. Có `same_color` thì chỉ quân đứng trên ô cùng màu với ô của nó (Wraith, như Tượng). Quân trong sương không bị nhắm tới: danh sách nước không lộ gì.
- **path** (đi từng ô): đi tối đa `max` bước, mỗi bước theo một vector (bước vua), chỉ đi tiếp qua ô **trống**; dừng được ở mọi ô đi tới, và ăn được quân địch ở ô mà một bước chạm tới (rồi dừng ở đó). Không có `turn` thì mỗi bước chọn vector bất kỳ, nên đường đi rẽ được và vòng qua quân chặn (Raider: tối đa 3 bước ngang/dọc). `turn = "fan"`: bước đầu chọn hướng, mỗi bước sau đi tiếp theo hướng đó, thẳng hoặc lệch một ô sang bên (Drake: hình quạt 3 bước). Tìm theo chiều rộng: mỗi ô có một nước, đi theo đường ngắn nhất tới nó (đường này dùng khi va chạm với quân ẩn, [ambush.md](ambush.md)). Bước vào cổng trống thì ra ở đầu kia và dừng, như slide.
- **edge** (chạy viền): chỉ khi quân **đứng trên mép bàn**; trượt dọc viền theo cả hai chiều, vòng qua góc, tới khi gặp quân (ăn quân địch nếu `mode` cho) hoặc đi hết một vòng. Prowler = Vua + edge.
- **swap** (đổi chỗ): đổi chỗ với một quân phe mình (trừ chính nó), không cần đường đi; quân kia sang ô cũ của nó và phải đứng được ở đó (ô địa hình). Quân đang mai phục không đổi chỗ được và không được chọn để đổi (nước đó sẽ lộ vị trí quân ẩn). Không phải nước ăn; kỹ năng sau nước đi (`becomes`…) vẫn xét như nước thường, riêng `leaves` không để lại quân. Lure = swap + ăn chéo.
- **jump có `multi`** (nhảy dài, Long Leaper của Ultima, roadmap 21): như jump với `max = 0`, nhưng sau quân bị nhảy qua thì hạ xuống **bất kỳ ô trống nào** phía sau trên cùng đường (tới quân chặn tiếp theo), và nhảy tiếp được qua quân địch khác có ô trống ngay sau nó; mọi quân bị nhảy qua bị ăn. Hai quân đứng sát nhau, quân mình, quân được bảo vệ hay đầu cổng thì chặn đường nhảy. Quân bị nhảy qua đầu tiên là `captured` của nước; các quân sau là ăn phụ (`MoveEvent.destroyed`). Va chạm với quân ẩn: [ambush.md](ambush.md).
- **jump** (ăn kiểu cờ đam, roadmap 11): chỉ để ăn (`mode = "capture"` bắt buộc). Đi theo vector qua các ô trống mà nó `pass` được, tối đa `max` bước (0 = không giới hạn), tới quân đầu tiên; nếu đó là quân địch ăn được thì **nhảy qua** nó, hạ xuống **ô ngay phía sau**, ô đó phải trống, `enter` được và không phải đầu cổng; quân bị nhảy qua bị ăn. Người chơi nêu ô hạ cánh (`c3e5`), không phải ô của quân bị ăn. Quân bị ăn không được đứng trên đầu cổng. Mỗi nước ăn một quân; bắt buộc ăn và ăn liên tiếp là luật của biến thể (`forced_capture`, `chain_captures`, xem [game.md](game.md)), `checkers-10` bật cả hai. Quân cờ đam `checker` = leap chéo tiến `mode = "move"` + jump `[1,1] max = 1`; `checker_king` = slide chéo + jump chéo dài; Locust = Hậu đi + jump dài để ăn; Panther = Mã đi + jump bước vua để ăn. Trong sương, nước jump làm thấy các ô đi qua, quân bị nhảy qua và ô hạ cánh.
- **mode**: `both` vào ô trống hoặc ăn quân địch; `move` chỉ vào ô trống; `capture` chỉ ăn quân địch. Không bao giờ ăn quân mình.
- **royal_only**: rule chỉ sinh nước khi quân bị ăn là quân royal. Dùng cho luật hai Tướng không được đối mặt: ở `checkmate`, Tướng địch "chiếu" dọc cột trống; ở `capture_royal`, Tướng ăn luôn Tướng kia.
- **only_unmoved**: rule bị bỏ qua khi quân đã đi ít nhất một lần.
- **from_zone / to_zone**: xem [map.md](map.md).
- **Loại trùng**: nhiều rule có thể cùng tới một ô (tốt đi 1 ô và tốt đi tối đa 2 ô đều tới ô thứ nhất). Mỗi ô đích chỉ sinh một nước cho mỗi quân. Không loại trùng thì thế ban đầu có 28 nước thay vì 20.
- **Đen**: rank của vector nhân với −1, file giữ nguyên. Nhiều người chơi: vector đi qua frame của người đó ([game.md](game.md#nhiều-người-chơi-bàn-nhiều-hình)).
- **Bàn Tam Quốc** (roadmap 19): mọi nước đi từng bước qua đường nối giữa ba nửa bàn (`Variant::step`; một bước từ cột giữa qua sông tới được hai ô), nên `leap` cũng đi theo đường của nó (thẳng trước, chéo sau) và đích có thể là hai ô; quân ở nửa bàn người khác đi theo hướng ngược lại. Chỉ `leap`, `slide`, `hop` chạy trên bàn này; kiểu khác bị từ chối kèm lý do ([game.md](game.md#cờ-tam-quốc)). Kỹ năng lan ra ô quanh (nổ, tê liệt, đóng băng, che chắn, hộ vệ, dò) dùng được từ roadmap 35, đo qua sông.
- **Bàn lục giác** (roadmap 35): kỹ năng lan ra ô quanh xét **sáu** ô kề; nhảy cản chân có chân theo bước lục giác (mục `hex_eastern`).
- **Ô địa hình và cổng** tác động lên từng kiểu nước thế nào: [map.md](map.md).
- **Nhập thành** và **bắt tốt qua đường** được sinh thêm sau các rule thường; chi tiết ở [game.md](game.md). Một ô đích đã có nước thường tới thì không sinh thêm nước nhập thành tới ô đó.

## Phong cấp

- Quân có `promotes_to` khác rỗng và **không có** `promotes_in` (tốt cờ vua): khi tới hàng cuối theo hướng tiến của nó thì **bắt buộc** chọn quân. Nước tới hàng cuối mà không kèm quân là không hợp lệ.
- Quân có `promotes_in` (shogi): nước đi **bắt đầu hoặc kết thúc** trong vùng đó thì **được chọn** phong cấp hoặc không. Khác shogi thật: tới hàng cuối cũng không bị ép phong cấp (quân không còn nước đi thì đứng yên ở đó).
- Mỗi lựa chọn là một nước riêng, viết `e7e8=queen`; không phong cấp thì viết `d6d7`.
- Vùng và hàng cuối xét ở ô quân **hạ cánh** (sau cổng, nếu có).

## Kỹ năng

Luật thụ động của quân, user chốt ngày 15/12/2026 ("làm như game gốc", không có hồi chiêu). Không phải hành động riêng: kỹ năng đi kèm nước đi bình thường.

- **Biến đổi** (`becomes`, `promotes_on_capture`, `infects`, `mirrors`): xét sau nước đi, ở ô quân dừng lại, khi quân thật sự rời ô cũ (bị chặn đứng yên thì không đổi). Thứ tự ưu tiên: ăn phải quân `infects` (và quân ăn không royal) → thành quân đó; không thì nếu nước có phong cấp thường → giữ phong cấp; không thì nếu ăn quân: quân `mirrors` thành quân vừa bị ăn (trừ quân royal), không thì `promotes_on_capture`, không thì `becomes`; nước không ăn → `becomes`. Quân mới giữ màu, cờ `moved` và trạng thái mai phục. `MoveEvent.transformed` ghi kind mới. Đích của `becomes` và `promotes_on_capture` phải có trong biến thể.
- **Bất tử** (`only_royal_captures`): quân không royal không sinh được nước ăn nó; nó chặn đường quân trượt như một quân thường. Trong sương nó vẫn **được thấy** bởi tia dừng trước nó (nếu không thì danh sách nước sẽ lộ một vật cản vô hình). Quân ẩn bất tử bị đụng phải thì nước bị chặn như va chạm và nó lộ ra ([ambush.md](ambush.md)). Bất tử chỉ chống **bị ăn**: nổ (ô bom, quân `explodes`) và quân `kills_captor` vẫn giết nó, như game gốc.
- **Lượt nhiều nước** (`moves_again`, `steps`): sau nước đầu, nếu quân còn quyền đi thì lượt **chưa kết thúc**: `GameState.pending` ghi ô quân và số nước còn lại; `to_move` và `ply` giữ nguyên, địa hình chưa đổi. `legal_moves` khi đó chỉ gồm nước của quân đó, cộng hành động dừng `d5d5*stop` ở cuối danh sách nếu được dừng (`Pending.may_stop`, view: `Continuation.may_stop`). Quân `steps = n` được tối đa n nước (mỗi nước theo rule của nó, được rẽ, ăn được quân trên đường) và dừng được sau bất kỳ nước nào. Quân `moves_again` ăn quân xong thì **phải** đi thêm đúng một nước, mỗi lượt chỉ một lần (nước thêm có ăn cũng không được thêm nữa); không có `*stop`, gửi `*stop` bị từ chối ("the extra move after a capture must be played"). Như game gốc. Lượt tự kết thúc khi hết số nước, khi quân không còn nước nào, khi một bên mất hết quân royal, hoặc khi nước bị quân ẩn chặn. Quân `steps`, `moves_again` và `copies` chỉ dùng được với `win = "capture_royal"` (luật chiếu phải xét cả lượt).
- **Hai bước một lượt** (rule có `again`, roadmap 24): cùng cơ chế `pending`, nhưng chỉ khi bước đầu dùng đúng rule đó; `Pending.again` giữ ô xuất phát của bước đầu. Phong cấp giữa chừng thì lượt hết. Luật đổi Lion nằm ở biến thể ([game.md](game.md#luật), bảng `[trade]`).
- **Bắt chước** (`copies`): quân đi bằng rule của quân khác thay cho rule của nó:
  - `"last_enemy_mover"`: như quân địch vừa đi ở lượt trước, **nếu bên mình thấy nước đó** (ô quân địch hạ xuống nằm trong tầm nhìn sau nước đi, và quân đó không ẩn). Không thấy, hoặc đối thủ chưa đi nước nào, thì quân đi theo rule của chính nó (Mimic: như Vua). Quân địch vừa đi là ô mà quân đó đang đứng (đã biến đổi thì lấy kind mới).
  - `"enemy_kinds"`: hợp rule của mọi loại quân địch bên mình đang thấy. Không thấy quân nào thì đi theo rule của nó (Doppel: như Vua).
  - Không bắt chước quân cũng biết bắt chước hay quân có rule dịch chuyển (cả Wraith): gặp chúng thì dùng rule của chính nó. Thứ để bắt chước nằm trên `Board` (`Board::borrowed`), cập nhật cuối mỗi lượt; view gửi nó cho chính bên đó (`PlayerView.copying`).
- **Dịch chuyển** (rule `teleport`, Q1): tới mọi ô trống. Trong sương, ô bên mình **không thấy** được coi là trống dù có quân địch, để danh sách nước không lộ quân trong sương. Dịch chuyển vào ô có quân địch khuất thì **ăn** quân đó; riêng quân royal, quân bất tử và quân `warded` thì nước bị chặn: quân dịch chuyển đứng yên, quân kia lộ ra (`collision` trong view), lượt mất. Không có sương thì quân địch đều thấy, nên dịch chuyển chỉ tới ô trống thật.
- **Dịch chuyển để ăn** (rule `teleport mode = "capture"`): chỉ nhắm quân bên mình **thấy**; Wraith chỉ ăn quân trên ô cùng màu và không ăn quân royal (`spares_royal`). Quân `warded` (Doppel, Chimera, Amazon) không bị dịch chuyển ăn, kể cả khi quân dịch chuyển `mode = "move"` vào ô sương có nó (nước bị chặn, nó lộ ra, như quân royal).
- **Không đi được** (`immobile`): quân không có rule, không bao giờ đi (Egg). Nó vẫn chặn đường, bị ăn, và nhìn: không thấy ô nào ngoài ô của nó.
- **Tha quân royal** (`spares_royal`): quân không sinh nước ăn quân royal nào (Undying, Wraith). Nó vẫn đứng cạnh, chặn đường vua địch như quân thường.
- **Hồi sinh** (`respawns`): mỗi lần chết (bị ăn, nổ, chết theo) quân trở lại ở **ô đầu tiên** bên mình không biết là có quân: Trắng quét từ a1 dọc hàng 1 rồi lên, Đen từ ô góc xa nhất dọc hàng cuối rồi xuống. Bỏ qua ô nó không đứng được, ô bom và đầu cổng. Quân địch bên mình **không thấy** (sương, mai phục) không giữ được ô: nó bị đè chết (để chỗ hồi sinh không lộ gì). Quân hồi sinh tính là đã đi. Hết ô thì không hồi sinh. Ember, Firebird. Quân royal không được `respawns`.
- **Quay về** (`returns`): ăn quân xong thì quân trở về ô xuất phát (ăn từ xa, Arquebusier). Không ăn thì đi như thường. Không đi cùng `steps`, `moves_again`.
- **Để lại quân** (`leaves`): sau mỗi nước của nó (trừ swap), một quân mới loại `leaves` cùng màu đứng ở ô nó vừa rời (Recruiter để lại `marcher` rồi tự thành `marcher` nhờ `becomes`). Quân mới tính là đã đi, ẩn nếu quân đi đang ẩn ([ambush.md](ambush.md)).
- **Để lại ô** (`leaves_tile = "<tile>"`, roadmap 11): sau mỗi nước nó thật sự rời ô, ô cũ thành loại ô `<tile>` nếu ô đó là **ô thường**, đang trống và không phải đầu cổng (Mason để lại đá, Druid để lại rừng, Swamp Witch để lại bùn). Thay đổi này là bản đồ, nên **công khai** như ô bị phá: đối thủ thấy ô mới dù quân ở trong sương (cách Claude hiểu: giống dấu chân, đổi được). Loại ô phải có trong `tiles` của biến thể, không được là bom, kho báu hay cần gạt; không đi cùng `leaves`; quân `immobile` không có nó. `chess-data` kiểm loại ô có tồn tại ngay khi nạp catalog.
- **Chết theo** (`kills_captor`): quân nào ăn nó cũng chết (Lure).
- **Nổ** (`explodes = n`): khi chết (bị ăn, nổ, chết theo), mọi quân **của cả hai bên** cách nó tối đa n bước vua đều chết, kể cả quân ăn nó, quân bất tử và quân royal; quân `explodes` khác bị nổ lây thì nổ tiếp (dây chuyền). Zealot: `explodes = 1`, `bomb_proof`. Bên nào mất hết quân royal thì thua; nếu một vụ nổ làm **cả hai** bên mất hết quân royal thì người vừa đi thắng (bên đối thủ được xét trước, như mọi nước ăn vua).
- **Chịu bom** (`bomb_proof`): ô bom không làm nó chết: nó đứng lên bom được, bom vẫn nổ (giết quân khác, thành ô thường).
- **Ban nước** (`grants = "<id>"`): quân phe mình đứng **kề** nó (8 ô) đi thêm được như quân `<id>` (Standard Bearer: như Hậu). Quân `moves_again` hoặc `explodes` chỉ dùng nước được ban để đi vào ô trống, không để ăn (như game gốc). Đích của `grants` phải có trong biến thể.
- **Đóng băng** (`freezes`): quân **kề** nó, phe nào cũng vậy, không đi được, trừ quân cũng `freezes` (Basilisk). Quân bị đóng băng vẫn nhìn như thường (tầm nhìn bỏ qua đóng băng). Trong sương, quân địch đóng băng mà bên mình không thấy thì không làm mất nước trong danh sách; nếu nước đó được gửi thì nó bị chặn: quân đứng yên, quân đóng băng lộ ra, lượt mất ([fog.md](fog.md)).
- **Che chắn** (`shields = n`): quân royal phe nó cách nó tối đa n bước vua không bị ăn (Heir: 3). Cùng cách xử lý sương như đóng băng.
- **Tầm nhìn thêm** (`sight`): khi có sương, quân thấy mọi ô cách nó tối đa `sight` bước vua, ngoài các ô nó đi tới được. Blinker có `sight = 1` ("làm lộ các ô xung quanh").

Kỹ năng của roadmap 20 (18/12/2026, user yêu cầu thêm nhiều quân và luật, không cần chốt; luật lấy ý từ cờ Ultima và các biến thể cổ điển):

- **Ẩn thân** (`stealth`): quân không royal luôn bị che với đối thủ **y như quân đứng trong rừng** ([ambush.md](ambush.md)): không có trong `cells` của đối thủ, không chặn nước của đối thủ trong danh sách (đụng phải thì va chạm), và lộ ra khi một quân đối thủ đứng trong tầm `detect` của quân đó. Cần sương: biến thể không sương mà có quân `stealth` bị từ chối. Không tốn nước, không tính vào `max_hidden`, không có cờ `hidden`.
- **Rút lui** (`withdraws`, Withdrawer của Ultima): nước đi theo đường thẳng (ngang, dọc, chéo, kể cả nhảy `[2,0]`, `[2,2]`) mà ô **ngay phía sau ô xuất phát** (ngược hướng đi một bước) có quân địch thì quân đó bị ăn. Nước kiểu Mã hay nước không thẳng hàng không rút lui. Quân rút lui có rule `mode = "move"` thì chỉ ăn được bằng cách rút lui.
- **Kẹp** (`pinches`, Pincer của Ultima, cờ hasami): sau nước của nó, mỗi quân địch đứng kề **ngang hoặc dọc** ô nó dừng mà ô kế tiếp cùng đường có quân phe mình thì bị ăn (tối đa bốn quân một nước). Quân kẹp vẫn ăn bình thường nếu rule cho.
- Ăn kiểu rút lui và kẹp là **ăn thật**: tôn trọng mọi luật bảo vệ (bất tử, thánh địa, che chắn, hộ vệ, tha quân royal), quân bị ăn chết như bị ăn (nổ, hồi sinh, chết theo), và có thể ăn quân royal (thắng). Chúng không kích hoạt `moves_again`, `mirrors`, `promotes_on_capture` (chỉ nước ăn bằng cách hạ xuống mới kích hoạt), nhưng có tính cho `perishes` và đặt lại đếm 50 nước. `MoveEvent.destroyed` ghi chúng (ở lại authority). Quân bị ăn kiểu này đang bị che (sương, mai phục, rừng, ẩn thân) vẫn chết: người đi không thấy gì thêm (ô vẫn là sương hay trống), người mất quân thấy qua `lost`. Một hộ vệ hay ô thánh địa trong sương làm quân không bị ăn mà không lộ ra.
- **Làm tê liệt** (`paralyzes`, Immobilizer của Ultima): quân **địch** đứng kề nó (8 ô) không đi được. Khác `freezes` (cả hai phe). Cùng cách xử lý sương như đóng băng: quân tê liệt mà bên mình không thấy không làm mất nước trong danh sách; nước đó bị chặn, quân đứng yên, quân làm tê liệt lộ ra.
- **Hộ vệ** (`guards = n`): quân **không royal** phe nó cách nó tối đa n bước vua, **trừ chính nó**, không bị ăn (như `shields` cho quân thường). Cùng cách xử lý sương như che chắn.
- **Thu phục** (`converts`): ăn quân không royal bằng cách hạ xuống (không phải quân `explodes`, `respawns` hay `kills_captor`) thì quân bị ăn không chết mà **đổi sang phe mình** và đứng ở ô quân thu phục vừa rời (tính là đã đi). Không thu phục khi quân thu phục không rời ô (quay về, bắn tại chỗ), ô cũ là đầu cổng hay ô quân đó không đứng được.
- **Liều thân** (`perishes`): ăn được quân (kể cả kiểu rút lui, kẹp, dịch chuyển để ăn) thì quân liều thân chết sau nước đó. Nước bị chặn hay không ăn được gì thì không chết. Harbinger = dịch chuyển để ăn + liều thân + tha quân royal.
- `withdraws`, `pinches`, `converts`, `perishes` chỉ dùng với `win = "capture_royal"` (luật chiếu không tính được ăn ngoài ô đích); `stealth`, `paralyzes`, `guards` dùng được với cả `checkmate`.

Kỹ năng của roadmap 21 (18/12/2026, user yêu cầu lần nữa thêm nhiều quân và luật, không cần chốt; lấy ý từ cờ Ultima, Rococo):

- **Áp sát** (`approaches`, Advancer của Rococo, ăn kiểu Fanorona): sau một nước theo đường thẳng (ngang, dọc, chéo), quân địch đứng ở ô **ngay phía trước** ô nó dừng (cùng hướng đi một bước) bị ăn. Ngược với rút lui. Nước nhảy qua cổng không áp sát (ô dừng phải là ô nêu).
- **Phối hợp** (`coordinates`, Coordinator của Ultima): sau nước của nó, quân địch đứng ở hai góc còn lại của hình chữ nhật tạo bởi ô nó dừng và mỗi quân royal phe mình (cột của nó × hàng của quân royal, cột của quân royal × hàng của nó) bị ăn.
- **Đẩy lùi** (`pushes`): ăn quân **không royal** bằng một nước thẳng (ngang, dọc, chéo) thì quân đó không chết mà bị đẩy sang ô kế tiếp theo hướng đi, nếu ô đó trên bàn, trống, quân đó đứng được, không phải đầu cổng hay ô bom; không thì nó chết như thường. Quân bị đẩy tính là đã đi, ghi trong `MoveEvent.pushed` (ở lại authority). Ô phía sau có quân bị che (sương, mai phục, rừng, màn khói) thì quân bị ăn chết như ô có quân: bên đi có thể đoán có gì đó ở ô đó, như khi một hộ vệ trong sương chặn ăn phụ. Nước kiểu Mã (Warhorse) không đẩy.
- **Màn khói** (`cloaks`): quân **không royal** phe nó đứng kề nó (8 ô, trừ chính nó) bị che với đối thủ **y như quân đứng trong rừng** ([ambush.md](ambush.md)). Quân tung khói tự nó không bị che (trừ khi đứng cạnh một quân tung khói khác). Cần sương.
- **Tắc kè** (`copies = "victims"`, Chameleon của Ultima, bản đơn giản): ăn quân địch **chỉ bằng chính cách đi của quân bị ăn**: với mỗi loại quân địch nó được mượn (như `enemy_kinds`: loại quân địch nó thấy bằng luật riêng, trừ quân bắt chước hay dịch chuyển), nó ăn được quân **loại đó** nếu rule của loại đó, đi từ ô của tắc kè, tới được. Các kỹ năng ăn phụ cũng vậy: tắc kè rút lui chỉ ăn quân rút lui, kẹp chỉ ăn quân kẹp, áp sát chỉ ăn quân áp sát, phối hợp chỉ ăn quân phối hợp, nhảy dài chỉ ăn quân nhảy dài. Tắc kè đứng kề quân **làm tê liệt** của địch thì quân đó không đi được (và tắc kè cũng bị nó làm tê liệt như thường). Không ăn thì nó đi bằng rule của chính nó.
- **Nhảy dài** (rule `jump` với `multi = true`): xem "Cách sinh nước đi".
- Áp sát, phối hợp và quân bị nhảy qua sau quân đầu tiên là **ăn phụ** như rút lui, kẹp (cùng mọi quy tắc ở trên: tôn trọng luật bảo vệ, ăn được vua, không kích hoạt `moves_again`, `mirrors`, `promotes_on_capture`). `approaches`, `coordinates`, `pushes`, `copies` và `multi` chỉ dùng với `win = "capture_royal"`; `cloaks` cần sương.

### Hiệp đồng binh chủng

Roadmap 23 (21/12/2026), dùng cho Cờ Tư Lệnh; luật đầy đủ ở [game.md](game.md#cờ-tư-lệnh), code ở `crates/core/src/corps.rs`. Biến thể có bất kỳ field nào dưới đây (`Variant::has_combined_arms`) sinh mọi nước, tấn công và tầm nhìn qua `corps::walk` thay cho `movegen`:

- **Chở quân** (`carries`, `carries_tags`): quân chở và quân được chở là **một** `Piece` có `cargo`. Nước đi nêu ai đi (`Move.unit`): cả nhóm, quân chở một mình, hay một quân được chở. Phần còn lại phải đứng được ở ô cũ.
- **Ăn không rời chỗ** (`remote`): nước có `action = "fire"`. `when_barred`: chỉ khi quân (hoặc cả nhóm) không đứng được ở ô đích; `optional`: thêm một nước bên cạnh nước chiếm ô.
- **Lọc mục tiêu, quân chặn** (`targets`, `blocked_by`): theo tag, như Hải quân chỉ bị tàu chặn và bắn tàu xa hơn bắn đất liền.
- **Phòng không** (`flak`, `airborne`): xét mọi ô trên đường bay thẳng. Nước chắc chắn rơi vô ích không được sinh; súng ngoài tầm nhìn thì nước vẫn được sinh và súng bắn lúc `apply`.
- **Anh hùng** (`hero`): `GameState::award_heroes` cuối mỗi lượt, tính theo những gì bên đó thấy.

- **Quân không có field nào ở trên** đánh chung được khi biến thể ghi nó trong `enlisted` (roadmap 37): `PieceDef::enlisted` thêm binh chủng theo tag và giá, xem [game.md](game.md#quân-của-cờ-khác-trên-bàn-cờ-tư-lệnh). Quân mới tự vào túi quân của bàn Cờ Tư Lệnh, kể cả khi có kỹ năng (roadmap 40), trừ những thứ nêu ở `PieceDef::bars_combined_arms`.

Ô **bom** (`explodes` ở loại ô) và ô bị quân phá (`broken_by` ở loại ô) là dữ liệu bản đồ: [map.md](map.md).

## Quân đặc biệt và vật cản

**Quân đặc biệt** là quân không có trong các hệ cờ sẵn có: họ `original`, hiện gồm Dragon, Mage, Scout. Không phải quân đặc biệt nào cũng vượt được vật cản; việc đó do `tags` quyết định (quyết định của user, 14/12/2026):

| Quân | Tag | Với ô đá |
|---|---|---|
| `dragon` | `flying` | bay qua và đậu lên được |
| `mage` | `phasing` | đi xuyên qua, không dừng trên đá |
| `scout` | (không) | bị chặn như quân thường |

| `prowler` | `breaker` | dừng lên ô đá được (bước Vua hoặc chạy viền tới), và phá đá: ô thành ô thường. Không đi xuyên qua đá |

Quân nhập từ hệ cờ khác không có tag nào, trừ `prowler` (`breaker`). Quân roadmap 11 có tag: Wyvern `flying`; Ghost `phasing`; Golem, Juggernaut `breaker`; Kraken, Pirate `swimming` (chỉ đi xuyên sông). Muốn đổi thì sửa `tags` trong file quân, không sửa code.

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

Cờ Tư Lệnh (roadmap 23). Cách đi bằng chữ và sức chở: bảng ở [game.md](game.md#cờ-tư-lệnh). Mỗi quân (trừ Tư lệnh) có một quân anh hùng `<id>_hero`: xa thêm một ô, đủ 8 hướng, giá trị +100, cùng tag, cùng sức chở; `air_force_hero` không `airborne`.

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

Roadmap 20 (18/12/2026): quân riêng của Fog Chess, đặt tên và luật riêng; 26 quân dùng 7 kỹ năng mới (mục "Kỹ năng"), 19 quân là cách đi mới ghép từ các kiểu nước sẵn có. Họ này là túi quân của loại cờ `arcane` ([game.md](game.md#chế-độ-chơi-và-bàn)), **không** nằm trong túi quân của loại cờ `custom` (để ván lưu cũ ghép lại đúng quân cũ). Quân ẩn thân chỉ được bốc khi có sương.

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

Roadmap 21 (18/12/2026): quân riêng của Fog Chess, đặt tên và luật riêng, dùng 6 kỹ năng mới (mục "Kỹ năng"). Họ này là túi quân của loại cờ `legion` ([game.md](game.md#chế-độ-chơi-và-bàn)), **không** nằm trong túi quân của loại cờ `custom`. Quân tung khói (`cloaks`) chỉ được bốc khi có sương.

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

Roadmap 15: bộ quân của bàn lục giác (kiểu Gliński), chỉ dùng trên biến thể `geometry = "hex"`. Vector viết theo tọa độ trục của bàn lục giác ([game.md](game.md#nhiều-người-chơi-bàn-nhiều-hình)): sáu hướng kề là `[1,0] [-1,0] [0,1] [0,-1] [1,-1] [-1,1]`, sáu hướng chéo là `[1,1] [-1,-1] [2,-1] [-2,1] [1,-2] [-1,2]`. Giao diện vẽ chúng bằng hình của quân cờ vua tương ứng.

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

Roadmap 35: loại cờ "Quân huyền thuật" (`arcane`) trên bàn lục giác bốc trong họ này. Vector theo tọa độ trục như họ `hex`; kỹ năng là của roadmap 20 ([Kỹ năng](#kỹ-năng)), đo theo ô lục giác: tê liệt và hộ vệ xét **sáu** ô kề, rút lui theo sáu đường cạnh và sáu đường chéo, kẹp theo ba trục cạnh.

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

Từ roadmap 35 mọi loại cờ, trộn nhiều loại cờ, "Hai bên khác quân" và nguyên tử đi được trên bàn lục giác. Từ roadmap 36 có cả hàng Tốt ngẫu nhiên và, trên bàn đủ sâu, thêm hàng quân. Xáo hàng sau và bộ quân tự mang thì không, vì quân ở đó không đứng thành hàng ([game.md](game.md#cách-ghép)). Ba họ trên và `hex_light` chỉ dành cho bàn lục giác: không vào túi quân của bàn nào khác.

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

Roadmap 41: Tốt của cờ tròn thời xưa (biến thể `circular`, `byzantine`, [game.md](game.md#bàn-tròn)). Nó đi vòng quanh bàn chứ không đi vào tâm. Trái và phải tính theo người nhìn từ mép vào. Hai người đều có bốn Tốt mỗi loại, nên họ này không vào túi quân bốc thăm của loại cờ nào.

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

## Điểm trong bộ quân (`cost`)

Roadmap 28. Khi người chơi tự xếp bộ quân ([prepare.md](prepare.md)), quân có giá `cost`, không khai thì là `value`. `value` do người viết quân ước lượng theo cách đi và đang được bot dùng; `cost` là chỗ sửa khi số đo cho thấy giá đó lệch.

**Cách đo** (`chess-cli appraise --pieces wolf,blinker`): bộ quân cờ vua trên bàn 8x8 đấu với chính nó, một bên có quân cần đo thay cho quân cờ vua gần giá nhất (Mã 300, Xe 500 hay Hậu 900), đổi màu từng cặp ván từ cùng một thế mở đầu ngẫu nhiên, 1500 nút mỗi nước, tối đa 24 ván. Tỉ lệ thắng đổi ra điểm quân với 60 Elo cho một Tốt (tỉ lệ này lấy từ cách đo các quân đã biết giá: Hậu thay Xe, Xe thay Mã). Sai số chuẩn khoảng 60 điểm, tức hơn nửa Tốt, nên chỉ sửa khi lệch ít nhất 100 điểm **và** gấp đôi sai số, và chỉ dời một phần về phía số đo (trung bình có trọng số với giá cũ, coi giá cũ lệch chừng 100).

Đo 22/12/2026, 42 quân có giá đáng ngờ nhất theo số ô chúng khống chế; 13 quân được sửa:

| Quân | `value` | Đo được | `cost` |
|---|---|---|---|
| `centaur` | 550 | 788 ± 81 | 690 |
| `chimera` | 1300 | 1042 ± 116 | 1190 |
| `gorgon` | 850 | 1426 ± 163 | 1010 |
| `janggi_elephant` | 300 | 99 ± 70 | 170 |
| `minotaur` | 480 | 651 ± 63 | 600 |
| `owl` | 330 | 483 ± 70 | 430 |
| `picket` | 300 | 133 ± 57 | 170 |
| `raider` | 550 | 763 ± 73 | 690 |
| `serpent` | 420 | 623 ± 64 | 560 |
| `undying` | 300 | 501 ± 70 | 430 |
| `wolf` | 450 | 720 ± 75 | 620 |
| `wraith` | 500 | 898 ± 117 | 670 |
| `zurafa` | 350 | 99 ± 70 | 180 |

Đo rồi giữ nguyên: `alchemist`, `antelope`, `archer`, `bat`, `blinker`, `bowman`, `catapult`, `champion`, `commoner`, `cyclops`, `djinn`, `flamingo`, `herald`, `leon`, `locust`, `mage`, `mammoth`, `plaguebearer`, `scorpion`, `scout`, `sentinel`, `shade`, `skirmisher`, `sniper`, `squire`, `trebuchet`, `trickster`, `troll`, `violent_ox`. Các quân khác chưa đo. Bàn lớn, bàn cờ tướng và ván có sương chưa đo riêng.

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

## Chưa cài

- `abilities` (phép chủ động có mục tiêu, tầm, hồi chiêu): chưa có quân nào cần; kỹ năng thụ động ở mục "Kỹ năng" đã cài. Hành động mai phục không khai báo ở quân: nó thuộc về biến thể (`[ambush]`) và quân nào không phải royal cũng dùng được.
