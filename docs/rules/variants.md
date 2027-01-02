# Biến thể: định dạng file

Danh sách các biến thể có sẵn: [variants-list.md](variants-list.md).

## Biến thể: `data/variants/<id>.toml`

```toml
id = "fog"
name = "Fog of War"
description = "…"
name_en = ""           # tùy chọn: rỗng = dùng name; bắt buộc khi name có chữ tiếng Việt
description_en = "…"   # mô tả trên giao diện tiếng Anh; bắt buộc với biến thể có sẵn (test the_english_interface_has_every_name_it_needs)
width = 8              # 1..16
height = 8             # 1..16
pieces = ["pawn", "knight", "bishop", "rook", "queen", "king"]
fog = true
win = "capture_royal"  # hoặc "checkmate", "capture_all", "lose_all" (ba luật này không dùng cùng fog = true; hai luật sau không cùng [ambush])
max_plies = 300        # hòa khi đạt; 0 = không giới hạn; mặc định 300
setup = ["rnbqkbnr", "pppppppp", "8", "8", "8", "8", "PPPPPPPP", "RNBQKBNR"]  # từ hàng TRÊN xuống, cú pháp hàng FEN dùng symbol

[ambush]               # tùy chọn: bật hành động mai phục (xem ambush.md)
max_hidden = 1

atomic = 0             # tùy chọn: bán kính nổ của mỗi lần ăn quân (cờ nguyên tử); 0 = không; tối đa 16; không dùng với checkmate
forced_capture = false # tùy chọn: có nước ăn thì phải ăn (cờ đam)
chain_captures = false # tùy chọn: quân vừa nhảy ăn (`jump`) còn ăn được thì phải ăn tiếp; cần quân `jump`, không dùng với checkmate
fischer_castling = false # tùy chọn: nhập thành Chess960 (hai người, bàn ô vuông)
stalemate_loses = false # tùy chọn: hết nước mà không bị chiếu là thua (cờ tướng, shogi, shatranj)
extinction = false     # tùy chọn: mất hết quân của một loại có từ đầu ván là thua; hai người
bare_king = false      # tùy chọn: chỉ còn Vua là thua, trừ khi ngay lượt sau gỡ hòa được (roadmap 43)
blocked_pair = []      # tùy chọn: hai loại Tốt đi ngược chiều; chặn đầu nhau thì đối thủ được nhấc cả hai (roadmap 43)
facedown = false       # tùy chọn: cờ úp, quân xáo và đặt úp lúc đầu (roadmap 44, facedown.md)
no_checks = false      # tùy chọn: không nước nào được chiếu (roadmap 45); cần checkmate, không cùng checks_to_win
kingless = "White"     # tùy chọn: bên này không có quân royal, thua khi mất hết quân (roadmap 45); hai người
stalemate_wins = false # tùy chọn: tới lượt mà hết nước thì thắng (roadmap 45); không cùng stalemate_loses
duck = false           # tùy chọn: cuối mỗi lượt dời con vịt (roadmap 45); cần capture_royal, hai người, ô `duck` trong tiles
covered = ""           # tùy chọn: id quân bìa; quân hai phe xáo chung và úp hết, lật là một nước (roadmap 46, banqi)
quiet_limit = 100      # tùy chọn: hòa sau bấy nhiêu ply không ăn, không đi Tốt, không lật quân (roadmap 46); mặc định 100
tables = 1             # tùy chọn: 2 = hai bàn cạnh nhau cho hai đội hai người, quân ăn được sang tay đồng đội (roadmap 46, bughouse)
moves_per_turn = 1     # tùy chọn: số nước mỗi lượt, 1..3 (0 = 1); trên 1 cần capture_royal, hai người
rifle = false          # tùy chọn: ăn quân mà không di chuyển
andernach = false      # tùy chọn: quân ăn quân thì đổi sang phe quân bị ăn (trừ royal)
circe = false          # tùy chọn: quân bị ăn sống lại ở ô xuất phát; cần capture_royal, hai người
moves_by_side = []     # tùy chọn: [w, b] số nước mỗi lượt của Trắng và Đen (1..3), từ lượt đầu
progressive = 0        # tùy chọn: lượt thứ k có min(k, n) nước; 0 = tắt, 2..8
checks_to_win = 0      # tùy chọn: chiếu đủ n lần thì thắng (1..9); không sương, không mai phục
repetition = 3         # tùy chọn: thế xuất hiện n lần thì hòa (2..9); mặc định 3 ở checkmate, không có ở capture_royal; hai người, không che gì
pass = false           # tùy chọn: được bỏ lượt khi không bị chiếu; hai người
bikjang = false        # tùy chọn: hai Tướng đối mặt thì tránh hoặc bỏ lượt để hòa; cần pass và checkmate
benedict = false       # tùy chọn: không ăn quân, quân bị tấn công đổi phe; cần capture_royal, hai người
max_capture = false    # tùy chọn: phải chọn chuỗi ăn nhiều quân nhất; cần forced_capture và chain_captures

[drops]                # tùy chọn: quân bị ăn vào tay và thả lại được; mỗi danh sách là id quân, đều tùy chọn
one_per_file = []      # không thả vào cột đã có quân cùng loại chưa phong (tốt shogi)
no_mate = []           # không chiếu hết bằng quân vừa thả (tốt shogi); cần checkmate
not_first_rank = []    # không thả ở hàng 1 của mình (tốt cờ vua)

[perpetual]            # tùy chọn (roadmap 24, 26): bên ép lặp thế bằng chiếu mãi thì thua; không che gì thì cần repetition
times = 3              # chỉ khi có sương hay mai phục: thấy lại một cảnh mấy lần (2..9, mặc định 3)
chase = false          # đuổi mãi một quân cũng thua
free = []              # quân được đuổi mãi (tốt); cần chase
prized = []            # quân có người bảo vệ vẫn không được đuổi bằng quân kém hơn (xe); cần chase

[trade]                # tùy chọn (roadmap 24): không đổi hai quân loại này cho nhau dễ dàng (Lion)
piece = "lion"
small = ["shogi_pawn"] # ăn thêm quân này trên đường thì không bù được

[promotions]           # tùy chọn (roadmap 24): thay cho promotes_to, promotes_in của file quân; mỗi quân phong một lần
zone = "promotion_zone"
on_entry = false       # chỉ phong khi đi vào vùng hay ăn quân từ, trong vùng
[promotions.pieces]
lance = "white_horse"

[counting]             # tùy chọn: luật đếm nước của makruk; cần checkmate
board = 64             # giới hạn khi hai bên còn quân, và khi không quân nào dưới đây còn lại
[counting.pieces]      # giới hạn khi bên đếm chỉ còn Vua: [bên kia có một quân, có từ hai quân]
rukh = [16, 8]

[symbols]              # tùy chọn: đổi chữ cái của quân trong biến thể này, khi hai quân trùng symbol
chancellor = "H"

enlisted = []          # tùy chọn (roadmap 37, 40): quân của cờ khác đánh cạnh quân Cờ Tư Lệnh, phải có trong pieces, kể cả quân mà một con trong đó biến thành hay để lại (đặt trước mọi bảng [..])

[[losses]]             # tùy chọn, lặp lại được: bên không còn quân nào trong nhóm này là thua (Cờ Tư Lệnh); cần capture_royal, hai người
pieces = ["navy", "navy_hero"]

[points]               # tùy chọn (roadmap 25, 26): ván đáng lẽ hòa thì ai nhiều điểm hơn thắng; cần max_plies
counts = "taken"       # "taken": điểm quân đã diệt (Tổng lực, cần luật hiệp đồng); "kept": điểm quân còn lại (janggi)
bonus = 100            # chỉ "taken": cộng cho bên thắng trên bàn (bắt quân royal cuối cùng, hay hết một nhóm của [[losses]])
second_tenths = 0      # chỉ "kept": Đen, bên đi sau, được cộng thêm mấy phần mười điểm
[points.pieces]        # điểm của từng quân; kể ĐỦ mọi quân của biến thể, không tính thì ghi 0
navy = 80

[[lineups]]            # tùy chọn (roadmap 26), từ hai mục trở lên: các cách xếp quân để mỗi bên chọn trước ván
id = "inner"
name = "Hai Tượng ở trong"
name_en = "Elephants inside"
squares = { b1 = "horse", c1 = "janggi_elephant" }   # ô của Trắng; mọi mục cùng ô, cùng số quân mỗi loại; của Đen là bàn xoay nửa vòng

[goal]                 # tùy chọn: thắng khi đưa quân vào vùng đích (vùng khai báo bằng [[zones]], map.md)
zone = "hill"
pieces = []            # id các quân tính; rỗng = các quân royal
reply = false          # bên đi sau còn một lượt để cũng tới đích mà hòa (roadmap 45); hai người
```

Bản đồ khai báo thêm `tiles`, `map`, `portals`, `[[zones]]`, `[[events]]`, và `[scatter]` (roadmap 33: rải địa hình theo seed của ván): cú pháp và luật ở [map.md](map.md).

Cú pháp một hàng setup: chữ cái là symbol của quân (HOA = Trắng, thường = Đen), **dãy chữ số liên tiếp là một số** ô trống (`"12"` là 12 ô trống, không phải 1 rồi 2). Cần quy ước này vì bàn rộng tới 16.

`id` của biến thể dùng `[a-z0-9_-]` (cho phép dấu `-`, ví dụ `fantasy-fog`). `max_plies` mặc định 300; `[ambush]`, `[symbols]`, `[goal]`, `atomic`, `forced_capture`, `chain_captures`, `stalemate_loses`, `extinction`, `moves_per_turn`, `rifle`, `andernach`, `circe`, `moves_by_side`, `progressive`, `checks_to_win`, `benedict`, `max_capture`, `[drops]`, `[counting]`, `[[losses]]`, `[scatter]` và các field bản đồ tùy chọn; các field khác bắt buộc. Field lạ bị từ chối.

### Validate

Biến thể bị từ chối khi:

- `width` hoặc `height` nằm ngoài 1..16.
- `win = "checkmate"` mà có quân `steps > 1`, `moves_again`, `copies`, `respawns`, `kills_captor` hoặc `explodes`, hay có ô bom.
- `becomes`, `promotes_on_capture`, `leaves` hoặc `grants` của một quân trỏ tới quân không nằm trong biến thể.
- `win` không phải `"capture_royal"`, `"checkmate"`, `"capture_all"` hay `"lose_all"`; `"checkmate"` đi cùng `fog = true`; `no_checks` hay `[drops] no_mate` đi cùng `[ambush]`; `"lose_all"` cùng một luật kể ở mục "Ăn hết để thắng".
- `[ambush]` có `max_hidden = 0` hoặc có field lạ.
- `pieces` rỗng, có quân không tồn tại, hoặc lặp lại một quân.
- Hai quân trong biến thể trùng `symbol` sau khi áp `[symbols]` (hàng setup đọc theo symbol nên symbol phải duy nhất).
- `[symbols]` nêu quân không có trong `pieces`, hoặc cho symbol không phải một chữ HOA (từ roadmap 24 có dấu cũng được, như `É`, vì chu shogi có hơn 26 loại quân; chữ thường tương ứng phải là một ký tự).
- Một quân tham chiếu vùng (`from_zone`, `to_zone`, `promotes_in`) mà biến thể không khai báo.
- Bản đồ sai: các ca ở [map.md](map.md), mục "Validate".
- `promotes_to` của một quân trỏ tới quân không nằm trong biến thể.
- Số hàng `setup` khác `height`.
- Một hàng không phủ đúng `width` ô (lỗi dạng `covers 9 files, expected 8`).
- Hàng có chữ cái không phải symbol của quân nào trong biến thể, có ký tự lạ, hoặc có số ô trống bằng 0.
- Một bên không có quân royal nào trong setup (trừ `capture_all`, nơi quân royal lại bị từ chối, và `lose_all`, nơi quân royal thành quân thường).
- Hai file biến thể trùng `id`, hoặc thư mục không có biến thể nào (kiểm ở `chess-data`).
- `[goal]`: `zone` không có trong `[[zones]]` ("does not define"), `pieces` có quân không nằm trong biến thể, hoặc setup đặt sẵn một quân tính vào trong đích của nó ("inside its goal": ván sẽ kết thúc trước nước đầu).
- `atomic` cùng `win = "checkmate"`, hoặc lớn hơn 16.
- `chain_captures = true` cùng `win = "checkmate"` ("only works with"), hoặc không có quân nào có rule `jump` ("needs a piece that captures by jumping").
- `moves_per_turn` lớn hơn 3; lớn hơn 1 mà `win = "checkmate"`, khác hai người, có `chain_captures` hay có quân `steps > 1` hoặc `moves_again`.
- `extinction` khác hai người, hoặc có quân `becomes`.
- Có quân `stealth` mà `fog = false` ("needs fog"); quân `withdraws`, `pinches` trên bàn không vuông (xem [pieces.md](pieces.md)).
- Roadmap 21: hai trong ba luật `moves_per_turn`, `moves_by_side`, `progressive` cùng lúc ("pick one"); `moves_by_side` không đúng hai số trong 1..3, `progressive` ngoài 2..8, hai luật đó cùng `checkmate`, khác hai người, `chain_captures` hay quân `steps > 1`, `moves_again`; `circe` cùng `checkmate` hay khác hai người; `checks_to_win` lớn hơn 9, khác hai người, cùng sương hay `[ambush]`. Quân `cloaks` mà `fog = false`; kỹ năng mới trên bàn không vuông, bàn Tam Quốc ([pieces.md](pieces.md)).
- Roadmap 22: `[drops]` trên bàn không vuông hay khác hai người, cùng `circe` ("pick one") hay `capture_all`; `no_mate` mà không `checkmate`; `benedict` cùng một trong các luật kể ở mục "Benedict", hay không phải `capture_royal`; `max_capture` thiếu `forced_capture`, `chain_captures`, hay cùng sương, mai phục; `capture_all` cùng sương, mai phục, khác hai người; `[counting]` không phải `checkmate`, hay có giới hạn 0; danh sách quân trong `[drops]`, `[counting]` nêu quân không có trong biến thể.
- Roadmap 23: `[[losses]]` không phải `capture_royal`, khác hai người, cùng `[drops]`, hoặc có bên khởi đầu đã không có quân nào của nhóm. Có quân dùng luật hiệp đồng (`carries`, `flak`, `airborne`, `hero`, hay rule có `remote`, `targets`, `blocked_by`) thì biến thể phải có bàn ô vuông, hai người, `capture_royal`, chỉ các rule `leap`, `slide`, và không có kỹ năng khác. Từ roadmap 30 đi được cùng: vùng, mọi ô (kể cả ô hiệu ứng, ô nằm trên ô khác), cổng, sự kiện địa hình, sương, `[ambush]`, `forced_capture`, `extinction`, `checks_to_win`, `stalemate_loses`. Vẫn bị từ chối kèm tên ("does not go with … yet (roadmap 23)"): `[drops]`, `[goal]`, `atomic`, `chain_captures`, `moves_per_turn`, `moves_by_side`, `progressive`, `rifle`, `andernach`, `circe`, `benedict`, và ô biến quân (`transforms_to`, kho báu). Quân không được chở chính loại của nó; quân anh hùng phải chở, lên được và đứng được mọi nơi quân gốc làm được.
- Roadmap 25, 26, 33: `[points]` `counts = "taken"` trong biến thể không có luật hiệp đồng, hay có `second_tenths`; `counts = "kept"` khi khác hai người, hay có `bonus` (từ roadmap 33 có gì bị che vẫn được); `[points]` thiếu `max_plies`, bỏ sót một quân của biến thể hay nêu quân không có trong biến thể.
- Roadmap 26, 33: `[[lineups]]` có dưới hai mục, trùng id, nêu ô hay quân không có, hay các mục không cùng ô, cùng quân; không phải hai người, bàn không vuông (từ roadmap 33 có gì bị che vẫn được), cùng luật hiệp đồng hay `circe`; quân có cách đi phụ thuộc chỗ xuất phát.
- Roadmap 32: `fischer_castling` khi khác hai người hay không phải bàn ô vuông.
- Roadmap 24, 26: `repetition` ngoài 2..9, hay cùng sương, mai phục (kết thúc ván sẽ lộ nước ngoài tầm nhìn); `[perpetual]` không có quân royal để chiếu (`capture_all`), có `free`, `prized` mà không `chase`, không che gì mà thiếu `repetition` hay có `times`; `[trade]` khác hai người; `[promotions]` cùng `[drops]`, hay nêu quân không có trong biến thể; `pass` khác hai người hay cùng `forced_capture`, `stalemate_loses`, nhiều nước mỗi lượt, luật hiệp đồng; `bikjang` thiếu `pass` hay `checkmate`, có gì bị che, hay có bên không đúng một quân royal.

- Roadmap 46: `covered` nêu quân không có trong `pieces`, quân bìa đi được (phải `immobile`) hay có mặt trong `setup`; không phải `capture_all`, hai người, bàn ô vuông; hay cùng bất cứ luật nào phải biết một quân úp là của ai (bản đồ, cổng, `facedown`, `duck`, `[goal]`, `[points]`, nổ, bắt buộc ăn, nhiều nước mỗi lượt, bỏ lượt…). `tables` lớn hơn 2; `tables = 2` khi không phải bốn người, `capture_royal` và có `[drops]`, thiếu hai cột `void` ở giữa, có sương, mai phục, bản đồ, nổ, `annex`, bắt buộc ăn, hay có quân làm được nhiều hơn trượt và nhảy tối đa hai cột (quân phải ở lại bàn của nó). `prey` nêu quân không có trong biến thể.
