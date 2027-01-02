# Bản đồ: rải theo seed, bàn Tam Quốc, bàn lục giác, biến thể mẫu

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

- **Ô được rải** (roadmap 34): ô thường bất kỳ trên cả bàn, trừ đầu cổng và ô mà `[[events]]` đổi, theo đúng luật của ván ghép ([game.md](modes.md#cách-ghép)): thứ chặn, giữ hay giết quân chỉ ở ô trống và không kề Vua, thứ vô hại (rừng, tháp canh) nằm được cả dưới chân quân, hàng của Vua để trống. Không có ảnh gương. Trước đó ô rải nằm giữa hai hàng quân trước nhất, nửa bên Đen là ảnh gương nửa bên Trắng; ván lưu trước `version` 7 giữ bản đồ ấy (`scatter::mirrored`).
- **Hai người trên bàn vuông**, số ô địa hình: `2 × (ô trống của nửa bàn Trắng, giữa hai hàng quân trước nhất, × percent / 100)`, ít nhất một ô mỗi nửa. Không đủ chỗ thì biến thể bị từ chối kèm số ô trống và số ô cần.
- **Hơn hai người, bàn chữ thập, lục giác, Tam Quốc** (roadmap 37): phần bàn của một người là các ô gần quân royal của họ nhất (bàn Tam Quốc: nửa bàn của họ); ai cũng có một ô của mỗi `objects` và số ô địa hình bằng nhau: `(mọi ô trống / số người) × percent / 100`, ít nhất một. Hàng của Vua mỗi người để trống trên bàn ô vuông, hàng cuối mỗi nửa để trống trên bàn Tam Quốc; bàn lục giác không có hàng nào như vậy (không nhập thành). Ai cũng phải có quân royal, để biết ô nào là phần của ai. Bàn Tam Quốc vẫn từ chối các loại ô nó không có (mục "Bàn Tam Quốc").
- **Cùng `[[events]]` và `[portal_cycle]`** (roadmap 37): không rải gì lên ô mà một sự kiện đổi, và lên đầu cổng ở **mọi** chặng, nên lịch của biến thể chạy đúng như viết và không xóa thứ đã rải.
- **Cổng và sự kiện bốc theo seed** (roadmap 40): seed chọn **ở đâu**, file nói **khi nào**. Mọi ván của biến thể vì thế có cùng lịch, và lịch của ván đang chơi vẫn công khai từ đầu (`VariantInfo.events`, `portal_cycle`).
  - Cổng đặt như cổng của ván ghép: đầu nào cũng ở bất kỳ đâu, hai đầu cách nhau ít nhất 3 bước vua khi còn chỗ. Không bên nào ăn được gì **qua cổng** ở nước đầu tiên: bản đồ như thế bị vẽ lại, tối đa 32 lần (`PORTAL_TRIES`), vẫn vướng thì biến thể bị từ chối.
  - Ô sẽ biến đổi là ô thường, trống lúc đầu, mỗi người `count` ô ở phần bàn của mình; không trùng ô địa hình, vật thể hay đầu cổng ở bất kỳ chặng nào.
  - Dùng được trên mọi hình bàn và mọi số người. Không đi cùng `[portal_cycle]` viết tay ("portals do not go with a [portal_cycle] of the file"); `[[events]]` viết tay thì đi cùng được.
- `map` trong file vẫn dùng được: ô đã có loại ô thì không bị rải đè; `tiles` tự thêm các loại ô được rải.
- `chess-data` kiểm biến thể với các seed `0, 1, 2, u64::MAX` khi nạp (`SCATTER_SEEDS`), nên một `[scatter]` không dựng được ván bị báo ngay. `VariantInfo` và `PreviewVariant` không seed cho bản đồ của seed 0; `Variant::has_map` bật khi có `[scatter]`.
- **Bị từ chối** khi: không rải gì ("lays nothing"); chỉ có một trong `portal_stops`, `portal_every`, hay có chúng mà không có `portals`; sự kiện có cả `at_ply` lẫn `every`, `first` mà không có `every`, `lasts` không nhỏ hơn `every` (ô sẽ không bao giờ trở lại); có `terrain` mà không `percent` hay ngược lại ("go together"); `percent` trên 40; loại ô không tồn tại; `void` ("a hole is the shape of the board"); ô có `drift` (dòng chảy kéo quân về một bên). Bản đồ rải xong qua mọi kiểm tra của mục "Validate" của [map.md](map.md) như bản đồ viết tay (rừng cần sương, bom và cần gạt không đi với chiếu hết…).

## Bàn Tam Quốc

Roadmap 33, 35: bàn `kingdoms` (Cờ Tam Quốc, [game.md](players.md#cờ-tam-quốc)) nhận ô của cách chơi. Từ roadmap 34 các ô rơi vào chỗ ngẫu nhiên **khác nhau trong ba nửa bàn**: mỗi nửa một ô của mỗi vật thể và phần địa hình bằng nhau, ở bất kỳ ô nào trừ hàng cuối của mỗi nửa; thứ chặn hay giữ quân không kề Tướng; số ô như trước. (Trước đó ô chọn cho nửa của Thục, ở hàng 4–5, được đặt lại ở đúng chỗ đó trong nửa của Ngụy và Ngô.) Đường nối giữa ba nửa (`Variant::step`) dùng chung luật ô như bàn vuông: quân đi qua bờ sông sang nửa khác vẫn bị đá, nước, cửa chặn; bùn giữ quân đi tới các ô kề theo đường nối.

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
