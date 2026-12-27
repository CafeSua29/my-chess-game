# Bản đồ: ô địa hình, cổng, vùng, địa hình động

Bản đồ là lớp nằm **dưới quân**: mỗi ô của bàn có một loại ô (tile). Mọi thứ ở đây là dữ liệu: loại ô ở `data/tiles/<id>.toml`, còn lưới ô, cổng, vùng và lịch đổi địa hình nằm trong file biến thể. Biến thể không khai báo gì thì cả bàn là ô thường và mọi con số cũ giữ nguyên.

**Bản đồ là thông tin công khai**: sương không che ô địa hình, cổng hay lịch đổi địa hình. Sương chỉ che quân.

## Loại ô: `data/tiles/<id>.toml`

```toml
id = "rock"               # trùng tên file; [a-z0-9_]; "plain" là ô thường có sẵn, không khai báo lại
name = "Đá"
name_en = "Rock"          # tùy chọn: tên trên giao diện tiếng Anh; bắt buộc khi name có chữ tiếng Việt
symbol = "#"              # 1 ký tự ASCII không phải chữ, không phải số, không phải "." ; duy nhất trong biến thể
enter = "tags"            # ai ĐỨNG được ở ô này: "all" | "none" | "tags"
enter_tags = ["flying"]   # bắt buộc khác rỗng khi enter = "tags", và chỉ được có khi đó
pass = "tags"             # quân trượt đi XUYÊN qua được không: "all" | "none" | "tags"
pass_tags = ["flying", "phasing"]
explodes = 0              # bom: bán kính nổ (bước vua) khi có quân dừng ở ô này; 0 = không phải bom; tối đa 16
broken_by = ["breaker"]   # tùy chọn: quân mang một trong các tag này dừng lên ô được (dù enter không cho) và phá nó thành ô thường
# Hiệu ứng (roadmap 10, xem "Ô hiệu ứng"); mặc định tắt:
sight = 0                 # trong sương: quân đứng đây thấy mọi ô cách nó tối đa sight bước vua (tháp canh); tối đa 16
conceals = false          # quân không royal đứng đây bị che khỏi mắt đối thủ trừ khi bị dò ra (rừng); cần fog
sanctuary = false         # quân không royal đứng đây không bị nước nào ăn (thánh địa)
slows = false             # quân đứng đây chỉ đi được sang 8 ô kề bên (bùn)
drift = [0, 1]            # tùy chọn [file, rank], mỗi số -1..1: cuối lượt, quân của bên vừa đi đứng đây trôi 1 ô (dòng chảy)
transforms_to = ""        # id quân: quân không royal đầu tiên dừng ở đây thành quân này, ô thành ô thường (kho báu)
switch = false            # quân dừng ở đây thì mọi ô có flips_to đổi trạng thái (cần gạt)
flips_to = ""             # id loại ô: thành loại này khi cần gạt được gạt (cửa đóng ↔ cửa mở)
# Ô đổi theo bước chân (roadmap 24); cả ba cần win = "capture_royal":
fatal = false             # bẫy: quân đầu tiên dừng ở đây (trừ quân royal và quân bomb_proof) bị mất, ô thành ô thường
trodden_to = ""           # id loại ô ("plain" được): có quân dừng ở đây thì thành loại này (đất lún, mầm cây)
crumbles_to = ""          # id loại ô ("plain" được): quân đứng đây rời đi thì thành loại này (băng)
```

Quân mang tag qua field `tags` của file quân ([pieces.md](pieces.md)). Quân có **một trong** các tag của danh sách là đủ. Tag mà không quân nào khai báo bị `chess-data` từ chối (gần như chắc chắn là gõ sai, và sẽ lặng lẽ đóng ô đó với mọi quân).

| id | symbol | Đứng | Đi xuyên | Ý nghĩa |
|---|---|---|---|---|
| `rock` | `#` | chỉ `flying` (và `breaker`, phá đá) | `flying`, `phasing` | Vật cản. Dragon bay qua và đậu lên được; Mage đi xuyên được nhưng không dừng trên đá; Prowler (`breaker`) dừng lên được và phá đá |
| `water` | `~` | mọi quân | `flying`, `swimming` | Sông: vào thì phải dừng lại ở ô đó (trừ quân bay và quân bơi: Kraken, Pirate) |
| `wall` | `=` | không ai | không ai | Tường: chặn cả Dragon |
| `chasm` | `^` | không ai | mọi quân | Vực: trượt và bắn qua được, không đứng được |
| `bomb` | `*` | mọi quân | mọi quân | Bom (`explodes = 1`), xem "Ô bom" |
| `forest` | `&` | mọi quân | mọi quân | Rừng (`conceals`): quân không royal đứng trong rừng bị che, xem "Ô hiệu ứng" |
| `watchtower` | `!` | mọi quân | mọi quân | Tháp canh (`sight = 3`) |
| `sanctuary` | `+` | mọi quân | mọi quân | Thánh địa: quân không royal đứng đây không bị ăn |
| `mud` | `%` | mọi quân | mọi quân | Bùn (`slows`): quân đứng trong bùn chỉ đi 1 ô |
| `current_north`, `current_south`, `current_east`, `current_west` | `'` `,` `>` `<` | mọi quân | mọi quân | Dòng chảy (`drift`): về phía hàng cuối, hàng 1, cột cuối, cột a |
| `treasure` | `$` | mọi quân | mọi quân | Kho báu: quân đầu tiên (không royal) dừng ở đây thành Rồng (`dragon`) |
| `shrine` | `@` | mọi quân | mọi quân | Đền thiêng: như kho báu, thành Hậu (`queen`) |
| `lever` | `?` | mọi quân | mọi quân | Cần gạt (`switch`): đổi mọi cửa |
| `gate` | `\|` | không ai | không ai | Cửa đóng, thành `gate_open` khi gạt cần |
| `gate_open` | `:` | mọi quân | mọi quân | Cửa mở, thành `gate` khi gạt cần |
| `trap` | `(` | mọi quân | mọi quân | Bẫy sập (`fatal`): nuốt quân đầu tiên dừng ở đây |
| `thin_ice` | `/` | mọi quân | mọi quân | Băng mỏng: quân rời đi thì thành băng nứt |
| `cracked_ice` | `{` | mọi quân | mọi quân | Băng nứt: quân rời đi thì thành nước |
| `soft_ground` | `}` | mọi quân | mọi quân | Đất lún: quân đầu tiên dừng ở đây làm nó thành bùn |
| `sapling` | `[` | mọi quân | mọi quân | Mầm cây: quân đầu tiên dừng ở đây làm nó mọc thành rừng (nên biến thể cần sương) |
| `duck` | `"` | không | không | Con vịt của cờ vịt (roadmap 45): chắn đường, quân nhảy vẫn qua. Không đặt trong `map`: luật `duck = true` tự đặt và dời nó |
| `sea` | `-` | chỉ `ship` | `ship`, `aircraft` | Biển của Cờ Tư Lệnh (roadmap 23): quân khác chỉ ra đó khi ở trên tàu |
| `ground` | `;` | `land`, `aircraft` | `land`, `aircraft` | Đất liền của Cờ Tư Lệnh: tàu không vào. Bờ biển là ô thường |
| `river_east`, `river_west` | `)` `]` | mọi quân | `flying`, `swimming` | Sông chảy (roadmap 33, cách chơi `river`): như nước, quân trượt vào thì dừng; cuối lượt quân của bên vừa đi đứng ở đây trôi 1 ô ra xa cột a (`river_east`) hay về phía cột a (`river_west`) |

Không có field "buộc dừng": `enter = "all"` cùng `pass = "none"` (hoặc `tags`) nghĩa là vào được nhưng không đi tiếp được.

### Ô địa hình tác động lên nước đi thế nào

- **Ô đích**: quân chỉ dừng (và chỉ ăn quân) ở ô nó được `enter`. Áp dụng cho mọi kiểu nước, kể cả nước nhảy.
- **slide**: trượt tới ô nào thì ô đó phải `pass` được mới đi tiếp. Ô không `enter` được nhưng `pass` được (vực, hoặc đá với Mage) thì bỏ qua ô đó và trượt tiếp.
- **leap**: không xét ô ở giữa, nên Mã nhảy qua đá như nhảy qua quân. Nước nhảy **có `lame`** thì các ô trên đường đi phải trống và `pass` được.
- **hop** (Pháo): chỉ **quân** mới làm ngòi; đá không phải ngòi. Đường bắn dừng ở ô đầu tiên không `pass` được.
- **slide có `min`**: các ô chưa đủ `min` bước vẫn phải `pass` được để đi qua; quân chỉ dừng ở ô đã đủ bước và `enter` được.
- **bent** (Griffon, Manticore): chặng đầu là một cú nhảy, ô đích của nó xét như ô đích của leap (dừng ở đó nếu `enter` được và không có `min`; là ô cổng thì dịch chuyển và nước kết thúc). Quân chỉ đi tiếp chặng trượt khi ô chặng đầu trống, `pass` được và không phải ô cổng. Chặng trượt xét như slide.
- **path** (Raider, Drake): mỗi bước đi tiếp từ một ô thì ô đó phải trống, `pass` được và không phải ô cổng; quân dừng ở ô `enter` được. Bước vào ô cổng trống thì ra ở đầu kia và nước kết thúc.
- **edge** (Prowler): xét như slide dọc viền bàn.
- **swap** (Lure): quân đi phải `enter` được ô của quân kia, quân kia phải `enter` được ô của quân đi.
- **teleport** để ăn (Wraith): ô của quân bị ăn phải `enter` được và không phải đầu cổng.
- **Nhập thành**: mọi ô giữa vua và xe phải là ô thường và không phải đầu cổng.
- **Bắt tốt qua đường**: ô đích phải `enter` được và không phải đầu cổng.
- Quân trong `setup` (và trong FEN) phải đứng trên ô nó `enter` được.

### Ô bom

Loại ô có `explodes > 0` là bom (roadmap 04, user chốt "làm như game gốc", 15/12/2026):

- Quân **dừng** ở ô bom (đi tới, ăn quân ở đó, dịch chuyển tới, hay ra ở đầu cổng là ô bom) thì bom nổ ngay sau nước đi. Quân trượt **đi qua** ô bom không làm nó nổ.
- Nổ xóa **mọi quân** cách ô bom tối đa `explodes` bước vua, của cả hai bên, kể cả quân vừa tới, quân royal và quân bất tử (`only_royal_captures` chỉ chống bị ăn). Chỉ quân `bomb_proof` (Zealot) sống sót; nó tự bước lên bom cũng làm bom nổ. Ô bom thành ô thường. Quân chết vì nổ mà có kỹ năng khi chết (`explodes`, `respawns`) thì kỹ năng đó chạy tiếp ([game.md](game.md), "Cái chết của quân").
- Mất quân royal vì bom xét như bị bắt: bên đi mất hết quân royal của đối thủ thì thắng, **kể cả khi** quân royal của chính nó cũng bị nổ (cùng thứ tự xét như mọi nước ở `capture_royal`). Chỉ mất quân royal của mình thì thua.
- Nổ là **công khai** vì bản đồ công khai: hai bên thấy ô bom thành ô thường. Quân bị xóa (`MoveEvent.destroyed`) ở lại trong authority; người chơi chỉ thấy kết quả qua `cells`.
- Bom chỉ đặt bằng `map`: `setup` không được đặt quân lên bom, sự kiện địa hình không được đặt bom. Biến thể `checkmate` không dùng được bom.

### Ô hiệu ứng

Roadmap 10 (16/12/2026). Mọi hiệu ứng là field của loại ô, nên ô mới chỉ cần file TOML. Một loại ô có tối đa một trong `explodes`, `broken_by`, `transforms_to`, `switch`, `fatal`, `trodden_to` (các hiệu ứng "khi quân dừng"); bom không đi cùng hiệu ứng nào khác. Các hiệu ứng "khi đứng" (`sight`, `conceals`, `sanctuary`, `slows`, `drift`) không dùng được với `enter = "none"`.

- **Tháp canh** (`sight = n`): khi có sương, quân đứng trên ô thấy mọi ô cách nó tối đa n bước vua (lấy số lớn hơn giữa `sight` của quân và của ô). Không có sương thì vô nghĩa nhưng không bị cấm.
- **Rừng** (`conceals`): quân **không royal** đứng trên ô bị che khỏi mắt đối thủ như quân mai phục: không hiện trong `cells`, không chặn nước trong danh sách nước của đối thủ, và đối thủ đụng phải thì là **va chạm** ([ambush.md](ambush.md)): quân trượt dừng trước nó, nước nhảy vào ô của nó thì ăn nó. Quân trong rừng **lộ ra** khi một quân địch đứng trong tầm dò (`detect`, mặc định 1 = ô kề) của nó, đúng như quân mai phục; ra khỏi rừng là hết bị che. Vua (quân royal) không bao giờ bị che, để không ai mất vua mà không biết vì sao. Rừng **cần `fog = true`** (không sương thì không có gì để che). Khác mai phục: không tốn nước, không giới hạn số quân, không có cờ `hidden` (lộ ra rồi vào rừng lại thì lại bị che).
- **Thánh địa** (`sanctuary`): không nước nào ăn được quân **không royal** đứng trên ô, kể cả bắt tốt qua đường, nhảy kiểu cờ đam, dịch chuyển để ăn. Quân đó vẫn chặn đường như quân thường. Vụ nổ (bom, quân `explodes`, `atomic`) và chết theo vẫn giết nó. Trong sương: nước dịch chuyển vào ô thánh địa có quân địch khuất thì bị chặn như với quân royal; bot tin ô chặn là thánh địa có quân.
- **Bùn** (`slows`): quân đứng trên ô chỉ dùng được những nước tới ô **kề bên** (cách tối đa 1 bước vua). Xe trong bùn đi được 1 ô, Mã kẹt hẳn (trừ khi có nước kề bên khác). Áp dụng cho cả việc chiếu và tầm nhìn.
- **Dòng chảy** (`drift = [df, dr]`): cuối lượt của một bên (sau nước cuối của lượt, cùng lúc với sự kiện địa hình), **quân của bên đó** đang đứng trên ô dòng chảy trôi một ô theo hướng đó (hướng tuyệt đối, giống nhau cho hai bên), nếu ô đích nằm trong bàn, trống, quân đứng được, không phải đầu cổng có lối vào và không phải bom. Mỗi quân trôi tối đa một lần mỗi lượt; một hàng quân nối nhau trong dòng chảy trôi cùng nhau (quân trước đi rồi quân sau mới đi). Quân bị trôi ghi vào `MoveEvent.pushed` (ở lại trong authority như quân bị địa hình đẩy). Chỉ trôi quân của bên vừa đi (cách Claude hiểu: dòng chảy là một phần nước đi của chính bên đó; đổi được). Giao diện vẽ mũi tên theo hướng trôi, xoay theo bàn.
- **Kho báu** (`transforms_to = "<piece>"`): quân **không royal** đầu tiên **dừng** ở ô (đi tới, ăn quân ở đó, ra từ cổng) thành quân `<piece>`, giữ màu, `moved` và trạng thái mai phục; ô thành ô thường. Quân đã là `<piece>` thì ô vẫn mất mà quân không đổi. Vua dừng ở đây thì không có gì xảy ra (kho báu còn nguyên). Quân `<piece>` phải có trong `pieces` của biến thể và không được là quân royal. Ô đổi thành ô thường là công khai (bản đồ); quân đổi thành gì thì chỉ ai thấy ô đó mới biết.
- **Cần gạt** (`switch`) và **cửa** (`flips_to`): quân **dừng** ở ô cần gạt thì **mọi** ô có `flips_to` trên bàn cùng đổi sang loại `flips_to` của nó (cửa đóng ↔ cửa mở). Cần gạt không mất, gạt lại thì đổi lại. Quân đang đứng trên ô vừa đóng bị đẩy như khi địa hình đổi theo lịch ("Địa hình động"). Biến thể có cần gạt phải có ít nhất một ô `flips_to` và phải dùng `capture_royal` (mở cửa có thể làm lộ vua, nên luật chiếu không xét được trước). Cần gạt không có `flips_to`; `flips_to` không trỏ tới chính nó, không trỏ tới ô thường, bom hay cần gạt.

- **Bẫy** (`fatal`, roadmap 24): quân **dừng** ở ô (đi tới, ăn quân ở đó, ra từ cổng) thì mất, ghi vào `MoveEvent.destroyed`, và ô thành ô thường. Quân **royal** không sập bẫy (bẫy còn nguyên). Quân `bomb_proof` (Zealot) thoát được, bẫy vẫn mất. Trượt **qua** thì vô sự. Quân bị địa hình đẩy hay trôi theo dòng chảy không bao giờ tới ô bẫy. Bẫy chỉ đặt bằng `map`, như bom. Bot không tự bước vào bẫy khi không ăn được gì đáng (`greedy` tính là mất quân).
- **Ô đổi khi có quân dừng** (`trodden_to`, roadmap 24): quân nào dừng ở đó cũng làm ô đổi, kể cả quân royal. Hiệu ứng của ô **mới** tính ngay cho quân đang đứng: đất lún thành bùn thì quân ấy đã ở trong bùn, mầm cây thành rừng thì quân ấy bị che từ lượt của đối thủ. Quân không đứng được trên ô mới bị đẩy như khi địa hình đổi.
- **Ô vỡ khi quân rời đi** (`crumbles_to`, roadmap 24): chỉ tính khi quân rời ô **bằng nước đi của nó** và ô trống sau nước đó. Quân bị ăn, bị đổi chỗ, bị đẩy hay trôi đi thì ô không vỡ; trong nhóm chở nhau, còn quân ở lại thì ô chưa vỡ.

Mọi thay đổi bản đồ ở đây (kho báu mất, cửa đóng mở, bẫy sập, băng nứt, đất lún, ô do `leaves_tile` của quân để lại) là **công khai**: `PlayerView.tiles` của hai bên giống nhau. Hệ quả được chấp nhận: thấy kho báu biến mất hay cửa đổi là biết có quân vừa dừng ở đó, dù ô đó trong sương. Biến thể có kho báu, cần gạt, dòng chảy hay quân `leaves_tile` thì hash lặp thế tính cả lưới ô (`Variant::map_may_change`).

### Ô bị phá

Loại ô có `broken_by` (đá: `["breaker"]`) bị quân mang một trong các tag đó phá (thêm 15/12/2026 cho Prowler):

- Quân đó **dừng** lên ô được (đi tới, chạy viền tới, ăn quân ở đó) dù `enter` không cho; nó **không đi xuyên** qua ô nếu `pass` không cho.
- Ngay khi quân dừng ở đó, ô thành ô thường. Ô bị phá là thay đổi bản đồ **công khai**: `PlayerView.tiles` của hai bên giống nhau.
- Biến thể có quân phá ô thì hash lặp thế tính cả lưới ô.
- Không có tag nào trong `broken_by` mà không quân nào mang thì `chess-data` từ chối (như `enter_tags`).

### Ô nằm trên ô khác

Roadmap 30, `over = { mud = "ground" }` trong biến thể: ô `mud` của bản đồ nằm trên ô `ground`. Dùng khi cách chơi rải ô lên bàn của cờ khác (bàn Cờ Tư Lệnh: ô của cách chơi nằm trên đất liền).

- Quân vào hay đi qua ô đó khi **cả hai** loại ô cho phép: tàu không vào được bùn trên đất liền, dù bùn một mình cho mọi quân vào.
- Ô đó mất (bẫy sập, bom nổ, kho báu dùng rồi, đá bị phá) thì trở lại **ô bên dưới** (`Variant::bare`), không thành ô thường.
- Ô bên dưới phải là ô khác có trong `tiles`, không làm gì (chỉ cho vào hay cấm vào: `does_something()` sai) và không nằm trên ô nào. Sai thì `Variant::build` từ chối, nói rõ ô nào.
- `TileInfo` không đổi: giao diện vẽ ô bên trên.

Chỉ quân có tag mới vượt được vật cản. Trong ba quân đặc biệt (xem [pieces.md](pieces.md)): Dragon có `flying`, Mage có `phasing`, Scout không có tag nào nên bị đá chặn như quân thường. Đổi điều này chỉ cần sửa `tags` trong file quân.

## Khai báo trong biến thể

```toml
tiles = ["rock", "water"]          # loại ô dùng trong biến thể này (không ghi "plain")
# Cùng thứ tự với setup: hàng đầu là hàng trên cùng. Chữ số (hoặc ".") = ô thường.
map = ["8", "8", "8", "2#2#2", "2#2#2", "8", "8", "8"]
over = { mud = "ground" }          # tùy chọn (roadmap 30): ô nằm trên ô khác, mục "Ô nằm trên ô khác"
portals = [["a4", "h5"]]           # mỗi cặp là hai đầu của một cổng

[portal_cycle]                     # tùy chọn (roadmap 24): các cổng hai chiều dời chỗ
every = 12                         # cứ 12 ply thì sang chỗ kế tiếp, hết thì về `portals`
stops = [[["e5", "f6"]], []]       # các chỗ sau chỗ đầu; [] = lúc đó không có cổng

[[zones]]                          # vùng: viết theo phía Trắng, Đen là ảnh lật theo hàng
id = "palace"
squares = ["d1:f3"]                # ô lẻ ("e1") hoặc hình chữ nhật cho bởi hai góc

[[events]]                         # địa hình động
every = 24                         # lặp lại mỗi 24 ply...
first = 12                         # ...lần đầu ở ply 12 (bỏ trống thì lần đầu = every)
set = [["d4", "rock"], ["e4", "rock"]]

[[events]]
at_ply = 40                        # hoặc đúng một lần ở ply 40
set = [["d4", "plain"]]
```

## Cổng (portal)

- Cổng đi theo cặp, **hai chiều** (`portals`) hoặc **một chiều** (`one_way_portals`, roadmap 10). `Move.to` là **ô cổng** người chơi bấm; quân hạ xuống đầu kia. Trong ký hiệu nước đi vẫn viết ô cổng: `a2a4`.
- Cổng một chiều `[a, b]`: chỉ `a` là lối vào; `b` là ô bình thường nơi quân đi ra (đi qua, đứng, ăn ở `b` như ô thường), nhưng vẫn là đầu cổng ở mọi luật khác: luôn là ô thường, sự kiện không đổi được, quân `leaves_tile` không để ô ở đó, nhập thành không đi qua. Giao diện vẽ đầu ra bằng vòng nét đứt; giao thức có `Portal.one_way`.
- Vào cổng là hết nước đi: quân trượt không trượt tiếp sau khi ra, và không trượt (hay bắn, hay đi nước `lame`) **qua** một ô cổng.
- Đầu ra có **quân địch**: ăn quân đó, nếu rule đang dùng được phép ăn (tốt đẩy thẳng thì không). Đầu ra có **quân mình**, hoặc đầu ra chính là ô xuất phát: không có nước đó.
- Ô cổng **đang có quân đứng** thì là ô thường: quân đứng đó bị ăn tại chỗ, quân ăn ở lại ô cổng. Quân đang đứng trên cổng không bị hút đi; muốn dùng cổng phải bước ra rồi bước vào lại.
- Phong cấp, `to_zone` và `promotes_in` xét ở **ô hạ cánh**. Tốt ra khỏi cổng ở hàng cuối thì phải phong cấp.
- Tốt đi 2 ô vào cổng không để lại ô bắt qua đường.
- Đầu cổng phải là ô thường, hoặc ô chỉ cho vào hay cấm vào (đất liền, biển của Cờ Tư Lệnh; roadmap 30), và giữ nguyên như thế: sự kiện địa hình không được đổi ô đó.
- Quân hiệp đồng (Cờ Tư Lệnh, roadmap 30) cũng dùng cổng: quân, nhóm hay quân rời nhóm bước vào cổng thì dừng và ra ở đầu kia, nếu đứng được ở đó; phát bắn bay qua cổng như qua ô thường; súng phòng không che cả ô đầu kia của cổng mà máy bay sẽ ra.
- Bot `greedy` tính điểm nước vào cổng theo quân đứng ở đầu ra.

### Cổng của ván ghép

Roadmap 34 (user yêu cầu "portal, địa hình… không cần đối xứng cho hai bên, cũng đừng đặt giữa bàn, đặt random"): ván của các cách chơi `objects`, `wander` bốc **cả hai đầu cổng** ở bất kỳ ô nào của bàn, kể cả dưới chân quân lúc bắt đầu (trừ hàng của Vua), cách nhau ít nhất 3 bước vua khi còn chỗ. Không có cổng gương: số cổng bằng `portals` × số người, mỗi cổng một chỗ riêng. Ô cổng đang có quân đứng là ô thường, nên cổng dưới chân quân chỉ mở khi quân đó đi khỏi.

Lúc bắt đầu không bên nào **ăn được quân qua cổng** ở nước đầu tiên: bản đồ như thế bị bỏ và vẽ lại (`starts_fairly`, [game.md](game.md#cách-ghép)).

Trước đó: roadmap 28 đặt cổng giữa hai đội quân, kèm ảnh gương của nó; trước nữa đầu ra luôn đối diện đầu vào qua giữa bàn. Ván lưu giữ cách của lúc lưu (`Choices.legacy_maps` trước `version` 7, `legacy_portals` trước `version` 4). Biến thể viết tay thì cổng vẫn ở chỗ file ghi.

### Sông, cửa và cần gạt của ván ghép

Roadmap 33 (user yêu cầu "sông, cần gạt và cửa thành cách chơi"):

- **Sông** (cách chơi `river`, `ModeDef.river`): hai hàng nước liền nhau ở **bất kỳ đâu giữa hai đội quân** (roadmap 34; trước đó luôn là hai hàng giữa bàn), chừa một hàng khô mỗi bên khi còn chỗ (`lay::river_ranks`), chảy cùng một hướng bốc theo seed (`river_east` hay `river_west`). Khoảng trống dưới bốn hàng (khi có thêm hàng quân) thì sông chỉ còn một hàng. Chừa `max(1, width / 4)` chỗ **cạn** (ô thường) ở các cột bốc theo seed, không hai chỗ cạn kề nhau, và hai hàng cạn ở cùng cột. Bàn Tam Quốc có con sông riêng của nó (mục [Bàn Tam Quốc](#bàn-tam-quốc)). Ngoài bàn đó chỉ có trên bàn vuông, hai người, từ `RIVER_RANKS` = 9 hàng (bàn nhỏ hơn không còn chỗ cho phần còn lại), và các ô sông phải đang trống; bàn 9 hàng (shogi, roadmap 40) có sông một hàng, hàng 5, ngay giữa hai đội quân; không thì `compose` từ chối ("a river flows between two armies…"). Sông được đặt **trước** mọi thứ khác; khi có sông, cổng, vật thể, địa hình xếp vào phần còn lại.
- **Cửa và cần gạt** (cách chơi `gates`): vật thể `lever` và `gate_open` (mỗi thứ một ô mỗi nửa), rồi cửa đóng `gate` bằng 15% số ô trống giữa hai đội quân, đặt ở chỗ ngẫu nhiên như mọi địa hình của ván ghép ([game.md](game.md#cách-ghép)). Bắt vua để thắng, vì cần gạt không đi với chiếu hết ([Validate](#validate)).

### Chỉnh lượng từng thứ

Roadmap 36 (user yêu cầu, từ mục "Để lại" của roadmap 34: "tắt riêng từng loại địa hình hay chỉnh số lượng"). Áp dụng cho ván ghép, trên mọi bàn; code ở `crates/core/src/amounts.rs` (`MapChoices`), đi trong `Preparation.map` và `Choices.map`.

| Thứ | Chọn được | Mặc định | Nghĩa |
|---|---|---|---|
| Địa hình (`ModeDef.terrain`) | 0, 50, 100, 200 (`TERRAIN_AMOUNTS`) | 100 | phần trăm so với phần thường của loại đó. Không, ít, vừa, nhiều |
| Vật thể (`ModeDef.objects`) | 0 tới 3 (`MOST_OF_A_KIND`) | 1 | số ô cho mỗi người |
| Cổng (`ModeDef.portals`) | 0 tới 3 | 1 | số cặp cho mỗi người |
| Số chỗ cổng ghé qua (`portal_stops`, roadmap 40) | 2, 3, 4, 6 (`PORTAL_STOPS`) | 4 | gồm cả chỗ đầu; chỉ khi có cách chơi dời cổng |
| Mấy ply thì cổng dời (`portal_every`, roadmap 40) | 4, 6, 10, 16, 24 (`PORTAL_EVERY`) | 10 | chỉ khi có cách chơi dời cổng |

- **Tắt một loại địa hình không làm loại khác nhiều lên**: tổng địa hình là `terrain_percent` nhân trung bình các phần (kẹp trong 1..50), rồi mỗi ô bốc một loại theo tỉ lệ các phần.
- **Vật thể và cổng thêm** đặt sau những thứ thường (`Load.more`, `Load.more_portals`), và chỉ đặt khi còn chỗ cho **mọi** người: mỗi bên luôn có số lượng bằng nhau.
- **Mỗi cách chơi phải còn đặt thứ gì đó** (`MapChoices::check`): không thì bị từ chối, vì khi đó nên bỏ cách chơi đi. Cách chơi dời cổng (`wander`) cần ít nhất một cặp cổng; chỉnh lịch dời cổng mà không có nó thì bị từ chối ("stay where they are"). Tháp canh chỉ được tính khi ván có sương. Cần gạt và cửa cần nhau (`TileNeed`): phải còn cả hai.
- **Sông** luôn nguyên vẹn, không chỉnh được.
- Lượng khác mặc định được nói trong mô tả của ván ("Bản đồ tự chỉnh (Đá: nhiều; Bom: 2 mỗi bên)."), nên khách trong phòng cũng đọc được. Lượng đúng bằng mặc định thì bỏ đi (`trimmed`) và ván giống hệt ván không chọn gì, cùng seed.
- Không đi với `legacy_maps`: ván lưu trước `version` 7 giữ bản đồ của nó.

### Cổng dời chỗ

Roadmap 24, bảng `[portal_cycle]`. Các cổng **hai chiều** lần lượt đứng ở `portals`, rồi từng chỗ trong `stops`, rồi quay lại đầu, mỗi chỗ `every` ply. Cổng một chiều đứng yên.

- Lịch chỉ phụ thuộc số ply (`Variant::portal_stop(ply)`) và công khai: `VariantInfo.portal_cycle` có đủ các chỗ, `PlayerView.portals` là cổng đang mở lúc này (chỉ có khi cổng dời), `next_terrain_change` tính cả lần dời kế tiếp. Giao diện viền cam đứt nét các ô sắp mở hay sắp đóng cổng.
- Cổng dời **giữa hai lượt**, cùng lúc với sự kiện địa hình. Quân đang đứng ở chỗ cổng mở ra thì đứng yên (ô cổng có quân là ô thường); cổng đóng thì ô thành ô thường.
- Mọi đầu cổng ở **mọi** chỗ phải là ô thường và không sự kiện nào được đổi nó. Trong một chỗ các đầu cổng không trùng nhau; hai chỗ khác nhau được dùng chung ô.
- Ở `checkmate`, nước đi xét trên bàn sau khi cổng dời: không được đi nước mà cổng vừa mở ra cho quân địch bắn trúng vua mình.
- Hash lặp thế và bảng băm của bot gồm cả chỗ đang đứng của cổng.
- Chế độ chơi: `portal_stops`, `portal_every` ([game.md](game.md#chế-độ-datamodesidtoml)).

**Sương**: nước vào cổng làm thấy cả ô cổng lẫn ô ra, đúng một ô, không thấy gì quanh ô ra. Hệ quả của định nghĩa "thấy ô mình đi tới được": nếu đầu ra đang có quân mình thì nước vào cổng không tồn tại, nên ô cổng trống đó là sương dù nằm ngay trước mặt quân trượt.

## Vùng (zone)

Vùng là tập ô có tên, khai báo trong biến thể theo phía Trắng; vùng của Đen là ảnh lật theo hàng (`d1:f3` của Trắng là `d8:f10` của Đen trên bàn cao 10). Ván nhiều người (roadmap 15): vùng của mỗi người là ảnh qua frame của người đó ([game.md](game.md#nhiều-người-chơi-bàn-nhiều-hình)); `ZoneInfo.squares` có một danh sách ô cho mỗi người theo thứ tự lượt. Vùng không có tác dụng gì cho tới khi một quân tham chiếu tới nó:

| Ở đâu | Field | Ý nghĩa |
|---|---|---|
| rule của quân | `from_zone` | rule chỉ dùng được khi quân đang đứng trong vùng (Tốt cờ tướng qua sông mới đi ngang) |
| rule của quân | `to_zone` | ô hạ cánh phải nằm trong vùng (Tướng, Sĩ trong cung; Tượng không qua sông) |
| quân | `promotes_in` | phong cấp là **tùy chọn** khi nước đi bắt đầu hoặc kết thúc trong vùng (shogi) |

Quân tham chiếu một vùng mà biến thể không khai báo thì biến thể bị từ chối, kèm tên quân và tên vùng. Vùng đang dùng: `palace`, `home_side`, `far_side` (cờ tướng), `promotion_zone` (shogi, chu shogi), `palace_lines` (janggi: các điểm nối bằng đường chéo trong cung), `home`, `far`, `ford` (Cờ Tư Lệnh: hai bờ sông và hai cột có ngầm; một rule mỗi bờ với `from_zone` = `to_zone` nghĩa là không qua sông).

## Địa hình động

- Mỗi `[[events]]` đổi loại của một số ô khi ván **đạt** một ply: `at_ply = N` (một lần) hoặc `every = N` kèm `first` tùy chọn (lặp lại). Lịch chỉ phụ thuộc số ply, nên ván nào của biến thể cũng đổi địa hình giống nhau và cả hai bên biết trước: `VariantInfo.events` chứa toàn bộ lịch, `PlayerView.next_terrain_change` là ply của lần đổi kế tiếp.
- Sự kiện xảy ra **giữa hai lượt**: ngay sau nước đi làm ván đạt ply đó, trước khi bên kia tính nước. Nhiều sự kiện cùng ply áp dụng theo thứ tự khai báo.
- **Quân đang đứng trên ô vừa đóng lại** (ô nó không còn `enter` được) **bị đẩy** sang ô gần nhất mà nó đứng được: ô trống, không phải đầu cổng, khoảng cách tính bằng bước vua. Nhiều ô gần bằng nhau thì quân lùi về phía nhà: ưu tiên hàng gần hàng cuối của mình, rồi cột gần cột `a` (Trắng) hoặc cột cuối (Đen), tức là hai bên đối xứng nhau khi xoay bàn 180°. Các quân bị đẩy xử lý lần lượt theo thứ tự ô (`a1`, `b1`, …), quân trước chiếm chỗ thì quân sau tìm ô khác. Quân bị đẩy tính là đã đi (`moved`), vẫn giữ trạng thái mai phục. Cả bàn không còn ô nào thì quân bị loại.
- Dragon không bị đá đẩy (nó đậu được trên đá); không quân nào bị nước đẩy.
- Ở `checkmate`, nước đi được xét trên bàn **sau khi** địa hình đổi: không được đi nước mà sau sự kiện vua mình bị chiếu.
- Tốt vừa đi 2 ô mà bị đẩy thì mất luôn quyền bị bắt qua đường.
- Hash lặp thế gồm cả lưới ô khi biến thể có sự kiện. FEN không ghi lưới ô: `from_fen` dựng lưới của đúng ply mà số nước trong FEN chỉ ra (`Variant::tiles_at`).

- Quân bị đẩy không bao giờ vào ô bom hay ô bẫy (từ roadmap 24).

Đổi ô theo bước chân của quân là field của loại ô (`trodden_to`, `crumbles_to`, `fatal`, mục "Ô hiệu ứng"), không phải `[[events]]`. Sự kiện ở ô bốc theo seed: `[[scatter.events]]`, mục dưới. File biến thể dùng field lạ bị từ chối.

## Rải địa hình theo seed: `[scatter]`

Roadmap 33: biến thể viết tay cũng có bản đồ mới mỗi ván, như ván ghép. Bản đồ bốc từ seed của ván (`Catalog::variant_for(id, seed)`; host dùng seed của `NewGame`, `OpenRoom`), nên cùng seed thì cùng bản đồ, ván lưu và ván xem lại dựng lại đúng bản đồ đó.

```toml
[scatter]
objects = ["watchtower"]                       # mỗi người chơi một ô của mỗi loại, đặt trước
terrain = ["rock", "water", "mud", "forest"]   # mỗi ô bốc một loại trong danh sách
percent = 30                                   # số ô terrain, theo phần trăm ô trống (1..=40)
# Roadmap 40:
portals = 1                                    # số cặp cổng hai chiều cho mỗi người (tối đa 4)
portal_stops = 3                               # số chỗ cổng lần lượt đứng, gồm chỗ đầu (2 tới 6)…
portal_every = 10                              # …và cứ mấy ply thì dời; đặt cả hai hoặc bỏ cả hai

[[scatter.events]]                             # lặp lại được: ô thường bốc theo seed rồi biến đổi
tile = "rock"                                  # biến thành loại ô này
count = 2                                      # số ô của mỗi người (tối đa 8)
every = 24                                     # lặp lại; hoặc at_ply = N (một lần)
first = 12                                     # tùy chọn, chỉ đi với every: lần đầu
lasts = 12                                     # sau ngần ấy ply thì thành ô thường; 0 = giữ luôn
```

- **Ô được rải** (roadmap 34): ô thường bất kỳ trên cả bàn, trừ đầu cổng và ô mà `[[events]]` đổi, theo đúng luật của ván ghép ([game.md](game.md#cách-ghép)): thứ chặn, giữ hay giết quân chỉ ở ô trống và không kề Vua, thứ vô hại (rừng, tháp canh) nằm được cả dưới chân quân, hàng của Vua để trống. Không có ảnh gương. Trước đó ô rải nằm giữa hai hàng quân trước nhất, nửa bên Đen là ảnh gương nửa bên Trắng; ván lưu trước `version` 7 giữ bản đồ ấy (`scatter::mirrored`).
- **Hai người trên bàn vuông**, số ô địa hình: `2 × (ô trống của nửa bàn Trắng, giữa hai hàng quân trước nhất, × percent / 100)`, ít nhất một ô mỗi nửa. Không đủ chỗ thì biến thể bị từ chối kèm số ô trống và số ô cần.
- **Hơn hai người, bàn chữ thập, lục giác, Tam Quốc** (roadmap 37): phần bàn của một người là các ô gần quân royal của họ nhất (bàn Tam Quốc: nửa bàn của họ); ai cũng có một ô của mỗi `objects` và số ô địa hình bằng nhau: `(mọi ô trống / số người) × percent / 100`, ít nhất một. Hàng của Vua mỗi người để trống trên bàn ô vuông, hàng cuối mỗi nửa để trống trên bàn Tam Quốc; bàn lục giác không có hàng nào như vậy (không nhập thành). Ai cũng phải có quân royal, để biết ô nào là phần của ai. Bàn Tam Quốc vẫn từ chối các loại ô nó không có (mục "Bàn Tam Quốc").
- **Cùng `[[events]]` và `[portal_cycle]`** (roadmap 37): không rải gì lên ô mà một sự kiện đổi, và lên đầu cổng ở **mọi** chặng, nên lịch của biến thể chạy đúng như viết và không xóa thứ đã rải.
- **Cổng và sự kiện bốc theo seed** (roadmap 40): seed chọn **ở đâu**, file nói **khi nào**. Mọi ván của biến thể vì thế có cùng lịch, và lịch của ván đang chơi vẫn công khai từ đầu (`VariantInfo.events`, `portal_cycle`).
  - Cổng đặt như cổng của ván ghép: đầu nào cũng ở bất kỳ đâu, hai đầu cách nhau ít nhất 3 bước vua khi còn chỗ. Không bên nào ăn được gì **qua cổng** ở nước đầu tiên: bản đồ như thế bị vẽ lại, tối đa 32 lần (`PORTAL_TRIES`), vẫn vướng thì biến thể bị từ chối.
  - Ô sẽ biến đổi là ô thường, trống lúc đầu, mỗi người `count` ô ở phần bàn của mình; không trùng ô địa hình, vật thể hay đầu cổng ở bất kỳ chặng nào.
  - Dùng được trên mọi hình bàn và mọi số người. Không đi cùng `[portal_cycle]` viết tay ("portals do not go with a [portal_cycle] of the file"); `[[events]]` viết tay thì đi cùng được.
- `map` trong file vẫn dùng được: ô đã có loại ô thì không bị rải đè; `tiles` tự thêm các loại ô được rải.
- `chess-data` kiểm biến thể với các seed `0, 1, 2, u64::MAX` khi nạp (`SCATTER_SEEDS`), nên một `[scatter]` không dựng được ván bị báo ngay. `VariantInfo` và `PreviewVariant` không seed cho bản đồ của seed 0; `Variant::has_map` bật khi có `[scatter]`.
- **Bị từ chối** khi: không rải gì ("lays nothing"); chỉ có một trong `portal_stops`, `portal_every`, hay có chúng mà không có `portals`; sự kiện có cả `at_ply` lẫn `every`, `first` mà không có `every`, `lasts` không nhỏ hơn `every` (ô sẽ không bao giờ trở lại); có `terrain` mà không `percent` hay ngược lại ("go together"); `percent` trên 40; loại ô không tồn tại; `void` ("a hole is the shape of the board"); ô có `drift` (dòng chảy kéo quân về một bên). Bản đồ rải xong qua mọi kiểm tra của mục "Validate" như bản đồ viết tay (rừng cần sương, bom và cần gạt không đi với chiếu hết…).

## Bàn Tam Quốc

Roadmap 33, 35: bàn `kingdoms` (Cờ Tam Quốc, [game.md](game.md#cờ-tam-quốc)) nhận ô của cách chơi. Từ roadmap 34 các ô rơi vào chỗ ngẫu nhiên **khác nhau trong ba nửa bàn**: mỗi nửa một ô của mỗi vật thể và phần địa hình bằng nhau, ở bất kỳ ô nào trừ hàng cuối của mỗi nửa; thứ chặn hay giữ quân không kề Tướng; số ô như trước. (Trước đó ô chọn cho nửa của Thục, ở hàng 4–5, được đặt lại ở đúng chỗ đó trong nửa của Ngụy và Ngô.) Đường nối giữa ba nửa (`Variant::step`) dùng chung luật ô như bàn vuông: quân đi qua bờ sông sang nửa khác vẫn bị đá, nước, cửa chặn; bùn giữ quân đi tới các ô kề theo đường nối.

Từ roadmap 35 ô và luật có tác dụng **lan ra xung quanh** cũng dùng được: rừng, tháp canh, bom, nguyên tử, cổng (hai chiều, một chiều, dời chỗ), tầm dò của mai phục. Khoảng cách đo bằng bước Vua qua sông (`Variant::apart`), nên vụ nổ ở bờ sông của Thục lan sang cả Ngụy và Ngô, và tháp canh ở đó nhìn sang hai nước.

Từ roadmap 39 có cả **dòng chảy, sông và sự kiện địa hình**; bàn này không còn từ chối loại ô nào:

- **Hướng của `drift` tính theo chủ của nửa bàn** chứa ô đó: `[1, 0]` là từ cột a sang cột i của nửa ấy, `[0, 1]` là tiến về bờ sông. Ba nửa bàn vì thế trôi giống hệt nhau khi quay bàn. Trôi qua bờ sông thì sang nước láng giềng theo đường nối (`Variant::step`); ở đường giữa, nơi bước tới rẽ sang **hai** ô, quân đứng yên.
- **Sông** (cách chơi `river`): mỗi nửa một hàng nước, cùng một hàng ở cả ba nửa: bờ sông hoặc hàng ngay sau nó (`KINGDOM_FRONT`), hàng nào không có quân đứng; với bộ quân thường đó là hàng ngay **sau** lưng Tốt, vì Tốt đứng ngay trên bờ. Nước chảy từ cột giữa ra hai bên hoặc từ hai bên về giữa, bốc theo seed. Cạn ở cột e và một cặp cột đối xứng (a–i, b–h hay c–g). Đi với `ranks5` thì không hàng nào trống: nước chảy ngay **dưới chân hàng tốt** đứng trên bờ (mọi cặp cột đối xứng có quân, trừ Vua), các điểm xen giữa vẫn khô cho phần còn lại của bản đồ; tốt đứng trong nước thì trôi như mọi quân khác.
- **Sự kiện** (`[[events]]`) viết ô như mọi biến thể, theo ô thật của lưới 9x15. Biến thể `red-cliffs` dùng nó: bờ sông của ba nước ngập rồi cạn mỗi 30 lượt đi.
- Giao diện quay mũi tên của mỗi ô nước theo nửa bàn (`halfTurn`), vẽ ô thành điểm tròn có màu của loại ô.

## Bàn lục giác

Roadmap 35: "quanh nó" và "cách n bước" đếm theo ô lục giác, sáu ô kề (`Variant::apart`, `Variant::neighbours`): vụ nổ, tháp canh, dò, hào quang. Bùn cho quân đi tới ô nào Vua lục giác tới được trong một nước, kể cả theo sáu đường chéo (`Variant::is_king_move`). Ván lưu trước `version` 8 đo trên lưới vuông lưu bàn, như lúc chúng được chơi.

## Bản đồ và mai phục

Nước đi tính trên bàn mình tin rồi đối chiếu với bàn thật ([ambush.md](ambush.md)). Thêm các ca của bản đồ:

- Quân trượt bị quân ẩn chặn thì dừng ở ô cuối cùng **nó đứng được** trước quân ẩn (không dừng trên vực hay trên đá).
- Quân ẩn đứng trên **ô cổng**: quân đi vào ăn nó tại ô cổng và không được dịch chuyển.
- Quân ẩn đứng ở **đầu ra**: bị ăn nếu rule được phép ăn; không thì nước đi không xảy ra, quân ẩn lộ ra.
- Nước `hop` mà trên đường bắn có quân ẩn (số ngòi thật khác số ngòi mình tin): nước đi không xảy ra, quân ẩn lộ ra.
- Nước `lame` mà chân bị quân ẩn chặn: nước đi không xảy ra, quân ẩn lộ ra.
- Nước `bent` mà quân ẩn đứng ở ô chặng đầu: nước đi không xảy ra (trừ khi nhắm đúng ô đó thì ăn nó). Quân ẩn trên chặng trượt: dừng như nước trượt, không dừng trước `min` bước.
- `PlayerView.my_last_landing` luôn cho biết quân mình thật sự đứng ở đâu sau nước vừa đi.

**Suy luận được chấp nhận**: quân bị địa hình đẩy sẽ bỏ qua ô gần hơn đang có quân ẩn của đối thủ đứng, nên người chơi tinh ý có thể đoán ô đó không trống. Việc này chỉ xảy ra với quân đứng sát ô đổi địa hình vào đúng ply đổi.

## Biến thể mẫu

| id | Bàn | Có gì |
|---|---|---|
| `rocks-fog` | 8x8 | 4 ô đá c4, f4, c5, f5; cổng a4–h5; quân của `fantasy-fog` |
| `quake-fog` | 8x8 | 4 ô giữa bàn thành đá ở ply 12, 36, 60…, thành ô thường ở ply 24, 48… |
| `river-10` | 10x10 | sông (nước) hai hàng 5–6, cầu ở cột c và h; thêm Scout, Dragon, Mage |
| `wild-12` | 12x12 | 8 ô đá, hai cặp cổng a5–l8 và l5–a8, mai phục 2 quân, Pháo và Grasshopper |
| `mega-16` | 16x16 | đủ 4 loại ô, hai cặp cổng a5–p12 và p5–a12, cầu ngập ở ply 24, 48… và cạn lại ở ply 36, 60… |
| `chaos-10`, `chaos-fog` | 10x10 | 4 ô bom c5, c6, h5, h6; các quân có kỹ năng |
| `dungeon-fog` | 10x10 | 4 ô đá c5, c6, h5, h6 mà Prowler phá được; mai phục 1 quân |
| `dungeon-12` | 12x12 | 4 ô đá c6, c7, j6, j7 và 4 ô bom f6, g6, f7, g7; Zealot chịu được bom |
| `forest-fog` | 10x10 | rừng và tháp canh giữa bàn; Kiểm lâm, Druid (để lại rừng), Nhà tiên tri, Người cầm đuốc |
| `sanctum-10` | 10x10 | chiếu hết; thánh địa và kho báu (thành Rồng) |
| `marsh-fog` | 10x10 | dòng chảy hai hàng giữa (hàng 6 trôi về cột a, hàng 5 trôi ra cột cuối), 4 ô sông, bùn; Kraken, Pirate bơi qua sông |
| `builders-fog` | 8x8 | Thợ xây, Druid, Phù thủy đầm lầy để lại đá, rừng, bùn; Golem phá đá |
| `labyrinth-12` | 12x12 | tường, cửa và hai cần gạt (d4, i9), kho báu a9 và l4, hai cổng một chiều f3 → f10 và g10 → g3 |
| `necropolis-fog` | 10x10 | thánh địa; Pháp sư gọi hồn để lại Bộ xương, Kamikaze |
| `legends-12` | 12x12 | rừng và tháp canh; 20 quân mới quanh Hoàng đế |
| `beasts-10` | 10x10 | chiếu hết; đá d5, g6; Châu chấu, Báo đen, Juggernaut |
| `glacier-10` | 10x10 | mặt băng mỏng giữa bàn (hàng 4–7), nứt rồi tan thành nước; Khổng lồ băng, Thủy quái bơi qua nước |
| `ruins-fog` | 10x10 | 4 bẫy, 4 mầm cây, 4 đá; một cặp cổng dời mỗi 12 ply qua 4 chỗ; Zealot thoát được bẫy |
| `commander-chess`, `commander-fog`, `commander-total`, `commander-total-fog` | 11x12 | biển, đất liền, bờ biển, sông có hai ngầm (Cờ Tư Lệnh) |
| `scattered`, `scattered-fog` | 8x8 | roadmap 33: bản đồ rải theo seed mỗi ván (`[scatter]`): đá, nước, bùn; bản sương thêm rừng và một tháp canh mỗi bên |
| `scattered-cross` | chữ thập 12x12, 4 người | roadmap 37: `[scatter]` cho bốn người, có sương: đá, nước, bùn, rừng, mỗi người một tháp canh |
| `scattered-hex` | lục giác 91 ô, 3 người | roadmap 37: `[scatter]` trên bàn lục giác: đá, nước, bùn |
| `scattered-quake` | 10x10 | roadmap 37: `[scatter]` cùng bốn ô giữa trồi sụt theo lịch và một cặp cổng dời chỗ |
| `scattered-gates` | 8x8 | roadmap 40: hai cặp cổng qua ba chỗ, hai ô bùn hay nước, bốn ô trồi thành đá rồi sụt, tất cả ở ô bốc theo seed |
| `scattered-gates-hex` | lục giác 91 ô, 3 người | roadmap 40: ba cặp cổng, mỗi người một tháp canh và hai ô nước dâng, tất cả ở ô bốc theo seed |

Bảng đầy đủ các biến thể: [game.md](game.md).

## Ô `void`: ngoài bàn

Roadmap 15. `data/tiles/void.toml` (`symbol = "_"`, `enter = "none"`, `pass = "none"`) đánh dấu ô **không thuộc bàn**: góc bị cắt của bàn chữ thập, bát giác, kim cương, vành khuyên (roadmap 40), lỗ ở giữa vành khuyên, phần ngoài hình lục giác, kẽ hở giữa hai đội quân trên bàn tròn (`moat`, roadmap 41) và các vòng trong của vành khăn. Không quân nào đứng hay trượt qua; quân phong cấp đứng trước ô `void` thì coi như ở mép bàn (`Variant::at_far_end`). Biến thể lục giác tự đặt `void` ngoài hình lục giác (catalog phải có loại ô này). Giao diện không vẽ ô `void` (ô ẩn trên bàn vuông, không có ô trên bàn lục giác và bàn tròn); trang Hướng dẫn có mục riêng cho nó.

## Validate

Biến thể bị từ chối (thông báo chỉ rõ chỗ sai) khi:

- `tiles` có loại ô không tồn tại, lặp lại, có `plain`, hoặc hai loại ô trùng `symbol`.
- `map` sai số hàng, một hàng không phủ đúng `width`, hoặc có ký tự không phải symbol của loại ô nào trong `tiles`.
- `setup` đặt quân lên ô nó không `enter` được, hoặc lên ô bom, ô bẫy.
- Có loại ô bom mà `win = "checkmate"`.
- Roadmap 24: ô `fatal`, `trodden_to`, `crumbles_to` mà `win = "checkmate"` (một bước chân có thể mở đường tới vua, luật chiếu không xét trước được); `trodden_to`, `crumbles_to` trỏ tới loại ô không có trong `tiles`, tới bom, bẫy hay `void`; `[portal_cycle]` có `every = 0`, không có chỗ nào, hay không chỗ nào có cổng.
- Cổng (hai chiều và một chiều đánh số chung, hai chiều trước): ô ngoài bàn, hai đầu trùng nhau, một ô thuộc hai cổng, đầu cổng không phải ô thường hay ô chỉ cho vào, cấm vào (roadmap 30).
- Roadmap 30: `over` nêu loại ô không có trong `tiles`, ô nằm trên chính nó, trên ô thường, trên ô làm gì đó hay trên ô đã nằm trên ô khác.
- Loại ô `conceals` mà không có sương ("needs fog = true"); có cần gạt mà không ô nào `flips_to` ("no tile of this variant flips") hoặc `win = "checkmate"`; `flips_to` trỏ tới loại ô không có trong `tiles`, tới bom hay cần gạt; `transforms_to` trỏ tới quân không có trong `pieces` hoặc quân royal; quân `leaves_tile` trỏ tới loại ô không có trong `tiles`, tới bom, kho báu hay cần gạt.
- Vùng: `id` trùng hoặc sai dạng, không có ô nào, ô ngoài bàn; quân tham chiếu vùng không khai báo.
- Sự kiện: có cả `at_ply` lẫn `every` hoặc không có cái nào; `first` mà không có `every`; giá trị 0; `set` rỗng; loại ô không có trong `tiles`; ô ngoài bàn; một ô đổi hai lần trong cùng sự kiện; đổi ô là đầu cổng; đặt bom, bẫy; đặt `void` hay đổi một ô `void`.
- Bàn lục giác: ô ngoài hình lục giác có loại ô khác ô thường trong `map` (nó sẽ thành `void`); catalog không có `void`.
- `[scatter]`: mục "Rải địa hình theo seed".

File loại ô bị từ chối khi: `sight` lớn hơn 16; `drift` không phải một bước vua hoặc là `[0, 0]`; `transforms_to`, `flips_to` sai dạng id; `flips_to` là chính nó hoặc `plain`; cần gạt có `flips_to` ("cannot flip itself"); có hơn một trong `explodes`, `broken_by`, `transforms_to`, `switch`, `fatal`, `trodden_to`; `trodden_to`, `crumbles_to` sai dạng id hay là chính nó; bom có hiệu ứng khác ("no other effect"); hiệu ứng khi đứng cùng `enter = "none"`; `id` sai dạng hoặc là `plain`; `symbol` không phải đúng một ký tự, là chữ, số hoặc `.`; `enter = "tags"` mà `enter_tags` rỗng, hoặc có `enter_tags` khi `enter` không phải `"tags"` (tương tự với `pass`); tag lặp lại; `explodes` lớn hơn 16; bom mà `enter = "none"` (không bao giờ nổ được); `broken_by` có tag sai dạng hoặc lặp lại; bom có `broken_by` (bom nổ chứ không bị phá); field lạ.

## Test

`crates/core/tests/map.rs` (27 test), `crates/core/tests/mechanics.rs` (32 test: ô hiệu ứng, cổng một chiều, đích, atomic, `jump`, `leaves_tile`), `crates/core/tests/ground.rs` (11 test của roadmap 24: bẫy, băng, đất lún, mầm cây, cổng dời chỗ, ván ngẫu nhiên kiểm không quân nào đứng trên bẫy và view không lộ quân trong rừng, các ca bị từ chối), `crates/core/tests/abilities.rs` (bom), `crates/core/tests/rogue.rs` (ô đá bị phá, Zealot trên bom), `crates/core/tests/corps_map.rs` (roadmap 30: quân Cờ Tư Lệnh với cổng, bùn, bẫy, bom, băng, thánh địa, dòng chảy, sự kiện, ô nằm trên ô khác, mai phục, rừng), `crates/data/tests/commander_board.rs` (bàn Cờ Tư Lệnh với cách chơi khác), `crates/data/tests/river_gates.rs` (roadmap 33: sông, cửa và cần gạt), `crates/data/tests/scatter.rs` và `crates/host/tests/scatter.rs` (`[scatter]`), `crates/data/tests/shapes.rs` (roadmap 40: bàn bát giác, kim cương, vành khuyên), `crates/data/tests/round.rs` (roadmap 41: bàn tròn), `crates/data/tests/map_amounts.rs` (chỉnh lượng, lịch dời cổng), `crates/data/tests/kingdoms_board.rs` (bàn Tam Quốc với cách chơi), cộng `crates/data/tests/catalog.rs`, `crates/host/tests/host.rs` và `crates/brain/tests/brains.rs`. Con số bắt buộc: [../dev/testing.md](../dev/testing.md).
