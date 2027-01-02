# Quân cờ

Mỗi quân là một file `data/pieces/<id>.toml`. Thêm quân = thêm file + test. Chỉ sửa movegen (`crates/core/src/movegen.rs`) khi cần một *kiểu* di chuyển mới. Hiện có **412 quân** thuộc 21 họ: cờ vua, quân lục giác (`hex`, 6 quân, roadmap 15), quân tiên lục giác (`hex_fairy`, 12 quân, roadmap 33), quân huyền thuật, quân đoàn, quân phương Đông lục giác (`hex_arcane` 12, `hex_legion` 11, `hex_eastern` 9, roadmap 35), quân nhẹ lục giác (`hex_light` 5, roadmap 36), Tốt vòng của cờ tròn (`circular` 2, roadmap 41), quân của cờ nửa bàn (`banqi` 8, roadmap 46), quân riêng của game (`original`, 48 quân, 45 thêm ở roadmap 11), cờ tướng, janggi, shogi, makruk (cờ Thái), cờ cổ, fairy chess, cờ đam (`draughts`, 4 quân, roadmap 22), Cờ Tư Lệnh (`commander`, 21 quân, roadmap 23), `rogue` (45 quân lấy cảm hứng từ các game cờ roguelike, đặt tên riêng; xem "Quân lấy từ game khác") `arcane` (45 quân huyền thuật của roadmap 20, phần lớn dùng 7 kỹ năng mới: ẩn thân, rút lui, kẹp, tê liệt, hộ vệ, thu phục, liều thân) và `legion` (38 quân đoàn của roadmap 21, dùng 6 kỹ năng mới: áp sát, phối hợp, đẩy lùi, màn khói, tắc kè, nhảy dài). Phần lớn quân `rogue`, `original`, `arcane` và `legion` có **kỹ năng** thụ động (roadmap 04, mục "Kỹ năng" của [abilities.md](abilities.md)).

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
icon = "dragon"        # tùy chọn: hình của quân, là tên một file trong app/art/heads (hay khóa binh chủng trong PieceArt.tsx); rỗng = giao diện tự đoán từ cách đi
tags = ["flying"]      # tùy chọn: ô địa hình cho quân qua theo tag (xem map.md)
traits = ["dragon", "mage"]   # đúng một tộc và một hệ (synergy.md, roadmap 52); quân của họ banqi, circular thì không khai
royal = false          # mất hết quân royal là thua
promotes_to = []       # id các quân được phong cấp thành (phải có trong biến thể)
promotes_in = ""       # tùy chọn: tên vùng. Có thì phong cấp là TÙY CHỌN trong vùng đó (shogi); xem "Phong cấp"
castling = false       # khi chưa đi: nhập thành được với một castle_partner chưa đi cùng hàng (vua)
castle_partner = false # là quân còn lại của nước nhập thành (xe)
en_passant_from = ""   # với en_passant: chỉ nước 2 hàng đi từ vùng này mới bị bắt qua đường (roadmap 45); rỗng = mọi chỗ
en_passant = false     # bị bắt qua đường ngay sau khi tiến 2 hàng, và tự bắt kiểu đó bằng rule mode = "capture" (tốt)
detect = 1             # tầm dò quân địch đang mai phục, tính bằng bước vua; 0 = không dò được; tối đa 16
# Kỹ năng (xem mục "Kỹ năng" của [abilities.md](abilities.md)):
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
revives_as = ""        # id quân: chết thì sống lại MỘT lần ở góc bàn bên mình, thành quân đó (mốc Vong linh, roadmap 52); không cùng respawns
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
- Roadmap 23: `carries` lớn hơn 2; chỉ có một trong `carries`, `carries_tags`; quân `royal` có `carries` hay `hero`; `flak` lớn hơn cỡ bàn tối đa; `hero` là chính nó hay sai dạng id; `remote`, `targets` ở rule không phải `leap`, `slide` hoặc không ăn; `blocked_by` ở rule không phải `slide`. Quân có các field này chỉ vào được biến thể theo [game.md](modes.md#validate).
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
- **Đen**: rank của vector nhân với −1, file giữ nguyên. Nhiều người chơi: vector đi qua frame của người đó ([game.md](players.md#nhiều-người-chơi-bàn-nhiều-hình)).
- **Bàn Tam Quốc** (roadmap 19): mọi nước đi từng bước qua đường nối giữa ba nửa bàn (`Variant::step`; một bước từ cột giữa qua sông tới được hai ô), nên `leap` cũng đi theo đường của nó (thẳng trước, chéo sau) và đích có thể là hai ô; quân ở nửa bàn người khác đi theo hướng ngược lại. Chỉ `leap`, `slide`, `hop` chạy trên bàn này; kiểu khác bị từ chối kèm lý do ([game.md](players.md#cờ-tam-quốc)). Kỹ năng lan ra ô quanh (nổ, tê liệt, đóng băng, che chắn, hộ vệ, dò) dùng được từ roadmap 35, đo qua sông.
- **Bàn lục giác** (roadmap 35): kỹ năng lan ra ô quanh xét **sáu** ô kề; nhảy cản chân có chân theo bước lục giác (mục `hex_eastern`).
- **Ô địa hình và cổng** tác động lên từng kiểu nước thế nào: [map.md](map.md).
- **Nhập thành** và **bắt tốt qua đường** được sinh thêm sau các rule thường; chi tiết ở [game.md](game.md). Một ô đích đã có nước thường tới thì không sinh thêm nước nhập thành tới ô đó.

## Phong cấp

- Quân có `promotes_to` khác rỗng và **không có** `promotes_in` (tốt cờ vua): khi tới hàng cuối theo hướng tiến của nó thì **bắt buộc** chọn quân. Nước tới hàng cuối mà không kèm quân là không hợp lệ.
- Quân có `promotes_in` (shogi): nước đi **bắt đầu hoặc kết thúc** trong vùng đó thì **được chọn** phong cấp hoặc không. Khác shogi thật: tới hàng cuối cũng không bị ép phong cấp (quân không còn nước đi thì đứng yên ở đó).
- Mỗi lựa chọn là một nước riêng, viết `e7e8=queen`; không phong cấp thì viết `d6d7`.
- Vùng và hàng cuối xét ở ô quân **hạ cánh** (sau cổng, nếu có).

## Quân đặc biệt và vật cản

**Quân đặc biệt** là quân không có trong các hệ cờ sẵn có: họ `original`, hiện gồm Dragon, Mage, Scout. Không phải quân đặc biệt nào cũng vượt được vật cản; việc đó do `tags` quyết định (quyết định của user, 14/12/2026):

| Quân | Tag | Với ô đá |
|---|---|---|
| `dragon` | `flying` | bay qua và đậu lên được |
| `mage` | `phasing` | đi xuyên qua, không dừng trên đá |
| `scout` | (không) | bị chặn như quân thường |

| `prowler` | `breaker` | dừng lên ô đá được (bước Vua hoặc chạy viền tới), và phá đá: ô thành ô thường. Không đi xuyên qua đá |

Quân nhập từ hệ cờ khác không có tag nào, trừ `prowler` (`breaker`). Quân roadmap 11 có tag: Wyvern `flying`; Ghost `phasing`; Golem, Juggernaut `breaker`; Kraken, Pirate `swimming` (chỉ đi xuyên sông). Muốn đổi thì sửa `tags` trong file quân, không sửa code.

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

## Chưa cài

- `abilities` (phép chủ động có mục tiêu, tầm, hồi chiêu): chưa có quân nào cần; kỹ năng thụ động ở mục "Kỹ năng" của [abilities.md](abilities.md) đã cài. Hành động mai phục không khai báo ở quân: nó thuộc về biến thể (`[ambush]`) và quân nào không phải royal cũng dùng được.
