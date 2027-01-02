# Danh sách biến thể

## Các biến thể có sẵn

Trong giao diện, biến thể được nhóm theo cỡ bàn. "Mở đầu" là số nước hợp lệ của Trắng ở thế ban đầu.

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `fog` | 8x8 | có | bắt vua | 20 | Quân chuẩn. |
| `fantasy-fog` | 8x8 | có | bắt vua | 22 | Setup `rmbdkbmr`: Dragon thay Hậu, Mage thay Mã. `pieces` gồm cả queen và knight để tốt phong cấp được. |
| `open` | 8x8 | không | bắt vua | 20 | Giống `fog` nhưng thấy toàn bàn. Dùng để debug và đo engine. |
| `standard` | 8x8 | không | chiếu hết | 20 | Cờ vua chuẩn, `max_plies = 0`. |
| `ambush-fog` | 8x8 | có | bắt vua | 33 | Mai phục (`max_hidden = 1`), Scout thay Mã cột g. 18 nước đi + 15 hành động mai phục. |
| `rocks-fog` | 8x8 | có | bắt vua | 20 | Quân của `fantasy-fog`, 4 ô đá giữa bàn, cổng a4–h5. |
| `quake-fog` | 8x8 | có | bắt vua | 20 | Địa hình động: 4 ô giữa bàn thành đá rồi lại thành ô thường, chu kỳ 24 ply. |
| `shatranj` | 8x8 | không | chiếu hết | 16 | Cờ cổ Ba Tư: Shah, Rukh, Alfil, Ferz, tốt Baidaq đi 1 ô và phong thành Ferz; không nhập thành. |
| `makruk` | 8x8 | không | chiếu hết | 23 | Cờ Thái: Khon, Met (= `ferz`, chữ M), tốt Bia ở hàng 3, phong cấp tùy chọn thành Met từ hàng 6. Có luật đếm nước (`[counting]`, roadmap 22). |
| `capablanca` | 10x8 | không | chiếu hết | 28 | Cờ Capablanca: thêm Archbishop và Chancellor, setup `rnabqkbcnr`. |
| `courier` | 12x8 | không | chiếu hết | 20 | Cờ Courier trung cổ: Courier (= `bishop`), Alfil (chữ E), Mann (= `commoner`), Ferz, Schleich (= `wazir`); tốt đi 1 ô. |
| `shogi-lite` | 9x9 | không | chiếu hết | 30 | Quân và bàn shogi, phong cấp tùy chọn ở 3 hàng cuối, **không thả quân** (bản có thả quân: `shogi`). |
| `xiangqi` | 9x10 | không | chiếu hết | 44 | Cờ tướng: cung, sông, cản chân Mã, Pháo, hai Tướng không đối mặt. |
| `xiangqi-fog` | 9x10 | có | bắt vua | 44 | Cờ tướng trong sương; Tướng đối mặt thì ăn luôn Tướng kia. Chiếu mãi, đuổi mãi theo những gì mình thấy thì thua (roadmap 26). |
| `river-10` | 10x10 | có | bắt vua | 28 | Sông hai hàng giữa bàn có hai cây cầu; thêm Scout, Dragon, Mage. |
| `chaos-10` | 10x10 | không | bắt vua | 104 | 12 quân có kỹ năng (Shifter, Squire Errant, Undying, Plaguebearer, Reaver, Whirlwind, Raider, Marauder, Mimic, Doppel, Blinker) cùng Vua, Hậu, tốt Marcher; 4 ô bom c5, c6, h5, h6. 60 nước của Blinker, 5 của Doppel. |
| `chaos-fog` | 10x10 | có | bắt vua | 138 | Như `chaos-10`, có sương và mai phục 1 quân. Blinker dịch chuyển được tới cả 80 ô không có quân mình (ô trong sương coi như trống). 119 nước đi + 19 hành động. |
| `mythic-fog` | 10x10 | có | bắt vua | 84 | Bộ quân `rogue`: Warlord (royal) và Chimera, Griffon, Manticore, Archer, Trebuchet, Pilgrim, Sentinel, Skyrider, Squire, tốt Marcher. Mai phục 2 quân. Hai bên xếp lật nửa vòng để không Trebuchet nào đứng chung cột với Trebuchet đối phương. 60 nước đi + 24 hành động. |
| `dungeon-fog` | 10x10 | có | bắt vua | 118 | 18 loại quân hầm ngục (Wraith, Basilisk, Heir, Lure, Skirmisher, Raider, Drake, Prowler, Zealot, Ember, Firebird, Recruiter, Standard Bearer, Mirage, Arquebusier) cùng Vua, Hậu, tốt Marcher; mai phục 1 quân; 4 ô đá c5, c6, h5, h6. 24 nước tốt, 7 của Basilisk, 29 nước đổi chỗ của mỗi Lure, 29 hành động. |
| `wild-12` | 12x12 | có | bắt vua | 81 | Đá, hai cặp cổng, mai phục 2 quân, Pháo, Archbishop, Grasshopper. 54 nước đi + 27 hành động. |
| `bestiary-12` | 12x12 | không | bắt vua | 85 | 22 loại quân: cờ vua cùng Griffon, Manticore, Osprey, Mammoth, Lynx, Banshee, Raven, Caliph, Canvasser, Unicorno, Zurafa, Picket, Half-Duck, Colonel, Lion Hopper, Leon. |
| `dungeon-12` | 12x12 | không | bắt vua | 91 | 26 loại quân hầm ngục (mọi quân `rogue` mới của ngày 15/12/2026 trừ Skirmisher) cùng Vua, Hậu, tốt Marcher; 4 ô đá và 4 ô bom giữa bàn. Wraith ăn được ngay 18 quân địch cùng màu ô; Basilisk làm đông cứng 5 quân bên cạnh; hai tốt kề Standard Bearer đi như Hậu. |
| `mega-16` | 16x16 | có | bắt vua | 54 | 20 loại quân, đủ 4 loại ô, hai cặp cổng, cầu ngập theo chu kỳ. |

Biến thể của roadmap 10 và 11 (16/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `atomic` | 8x8 | không | bắt vua | 20 | Cờ nguyên tử (`atomic = 1`): mỗi lần ăn nổ 8 ô quanh ô bị ăn, cả quân vừa ăn. |
| `hill` | 8x8 | không | chiếu hết hoặc đích | 20 | Vua đồi: đưa Vua vào 4 ô giữa bàn (d4, e4, d5, e5) là thắng. |
| `hill-fog` | 8x8 | có | bắt vua hoặc đích | 20 | Vua đồi trong sương. |
| `race-fog` | 8x8 | có | bắt vua hoặc đích | 12 | Vượt sương: đưa Vua sang hàng cuối bên kia; Người cầm đuốc (nhìn 2 ô) thay tốt. |
| `builders-fog` | 8x8 | có | bắt vua | 16 | Thợ xây, Tu sĩ rừng, Phù thủy đầm lầy để lại đá, rừng, bùn; Người đá phá đá; 2 Người đá thay 2 tốt giữa. |
| `flag-fog` | 8x9 | có | bắt cờ | 12 | Cướp cờ: quân royal là Lá cờ (không đi được) sau hàng Rào chắn (chỉ cờ ăn được); Ngọn hải đăng nhìn 4 ô, Kiểm lâm, Người mang khiên. |
| `checkers-10` | 10x10 | không | bắt vua | 11 | Cờ đam có vua: quân đam ăn bằng cách nhảy qua, lên hàng cuối thành đam vua; mỗi bên có một Vua cần bảo vệ. Bắt buộc ăn (`forced_capture`), ăn liên tiếp (`chain_captures`). |
| `forest-fog` | 10x10 | có | bắt vua | 23 | Rừng che quân và tháp canh giữa bàn; Kiểm lâm, Tu sĩ rừng, Nhà tiên tri, Người cầm đuốc. |
| `sanctum-10` | 10x10 | không | chiếu hết | 78 | Thánh địa giữa bàn, kho báu a5, j6 (thành Rồng); Hiền giả, Kỵ binh nặng, Rồng. |
| `scattered` | 8x8 | không | chiếu hết | ≤ 20, tùy seed | Roadmap 33: quân chuẩn, mỗi ván rải lại đá, nước, bùn theo seed (`[scatter]`, 25%: 4 ô mỗi nửa bàn); từ roadmap 34 ở chỗ ngẫu nhiên trên cả bàn, không đối xứng. |
| `scattered-fog` | 8x8 | có | bắt vua | ≤ 20, tùy seed | Roadmap 33: như trên trong sương, thêm rừng và một tháp canh mỗi bên (30%: 5 ô mỗi bên). |
| `scattered-cross` | chữ thập 12x12 | có | bắt vua, người cuối cùng thắng | tùy seed | Roadmap 37: bốn người, quân như bàn `cross-12`; mỗi ván rải lại đá, nước, bùn, rừng và một tháp canh mỗi người, phần của ai cũng bằng nhau. |
| `scattered-hex` | lục giác 91 ô | không | bắt vua, người cuối cùng thắng | tùy seed | Roadmap 37: ba người, quân như bàn `hex-11-3`; mỗi ván rải lại đá, nước, bùn. |
| `scattered-quake` | 10x10 | có | bắt vua | tùy seed | Roadmap 37: rải đá, nước, bùn, rừng theo seed; bốn ô giữa trồi thành đá ở ply 16, 48…, sụt ở ply 32, 64…; một cặp cổng dời chỗ mỗi 12 ply qua ba chỗ. |
| `scattered-gates` | 8x8 | không | chiếu hết | tùy seed | Roadmap 40: quân chuẩn; cổng, chỗ cổng dời tới và ô biến đổi đều bốc theo seed ([map.md](map-boards.md#rải-địa-hình-theo-seed-scatter)): hai cặp cổng dời mỗi 10 ply qua ba chỗ, hai ô bùn hay nước, bốn ô trồi thành đá ở ply 12, 36…, sụt ở ply 24, 48… |
| `scattered-gates-hex` | lục giác 91 ô | có | bắt vua, người cuối cùng thắng | tùy seed | Roadmap 40: ba người, quân như bàn `hex-11-3`; ba cặp cổng, mỗi người một tháp canh và hai ô nước dâng ở ply 15, 45…, rút ở ply 30, 60… |
| `marsh-fog` | 10x10 | có | bắt vua | 24 | Đầm lầy: dòng chảy hai hàng giữa, 4 ô sông, bùn; Kraken, Cướp biển bơi qua sông; Phù thủy đầm lầy. |
| `necropolis-fog` | 10x10 | có | bắt vua | 30 | Nghĩa địa: thánh địa, Pháp sư tử linh để lại Bộ xương, Ma cà rồng, Thủy xà hồi sinh, Cảm tử quân nổ, Tử sĩ chết kéo theo. |
| `beasts-10` | 10x10 | không | chiếu hết | 38 | Mãnh thú: Châu chấu (Hậu nhảy qua để ăn), Báo đen, Juggernaut phá đá; đá d5, g6. |
| `labyrinth-12` | 12x12 | không | bắt vua | 25 | Mê cung: tường có cửa, hai cần gạt d4, i9, kho báu a9, l4, hai cổng một chiều f3 → f10, g10 → g3. |
| `legends-12` | 12x12 | có | bắt vua | 84 | Huyền thoại: Hoàng đế (royal, nhìn 2 ô) và 20 quân mới; rừng và tháp canh. |

Biến thể của roadmap 19 (18/12/2026), ba người:

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `three-kingdoms` | 9x15, ba nửa bàn cờ tướng | không | bắt Chúa công | 39 | Cờ Tam Quốc: Thục, Ngụy, Ngô; mục "Cờ Tam Quốc" của [players.md](players.md) bên dưới. |
| `three-kingdoms-fog` | 9x15 | có | bắt Chúa công | 39 | Cờ Tam Quốc trong sương. |
| `red-cliffs` | 9x15 | không | bắt Chúa công | 39 | Trận Xích Bích (roadmap 39): Cờ Tam Quốc có con nước. Mỗi 30 lượt đi bờ sông của ba nước ngập rồi lại cạn, lần này nước chảy ra, lần sau chảy về ngã ba ([map.md](map-boards.md#bàn-tam-quốc)). |

Biến thể của roadmap 20 (18/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `marseillais` | 8x8 | không | bắt vua | 20 | Cờ Marseille (`moves_per_turn = 2`): mỗi lượt hai nước, lượt đầu của Trắng một nước. |
| `extinction` | 8x8 | không | bắt vua hoặc tuyệt chủng | 20 | Cờ tuyệt chủng (`extinction`): mất hết Hậu, hai Xe, hai Tượng, hai Mã, mọi Tốt hay Vua là thua. |
| `rifle` | 8x8 | không | chiếu hết | 20 | Cờ súng trường (`rifle`): ăn quân mà không di chuyển. |
| `knightmate` | 8x8 | không | chiếu hết | 18 | Knightmate: quân royal là Vua-Mã (`royal_knight`, đi như Mã, nhập thành), hai Thường dân (`commoner`) thay hai Mã; tốt vẫn phong được Mã. |
| `arcana` | 8x8 | không | bắt vua | 32 | Bộ quân kiểu Ultima: hàng tốt là Kẹp (`pincer`), Rút lui, Bất động, Mê hoặc, Cai ngục, Chim săn. |
| `shadows-fog` | 8x8 | có | bắt vua | 22 | Sương với quân ẩn thân: Nightblade (S), Phantom (F), Umbra (U) thay Mã, Tượng, Hậu. |
| `conclave-10` | 10x10 | không | bắt vua | 32 | Enchanter và Siren thu phục quân, Templar hộ vệ, Jailer kẹp, Wasp liều thân (thay tốt c, h). |

Biến thể của roadmap 21 (18/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `ultima` | 8x8 | không | bắt vua | 32 | Bộ quân Ultima đủ: Kẹp (hàng tốt), Phối hợp, Nhảy dài, Tắc kè, Rút lui, Bất động, Vua. |
| `andernach` | 8x8 | không | chiếu hết | 20 | Cờ Andernach (`andernach`): quân ăn quân thì đổi phe. |
| `circe` | 8x8 | không | bắt vua | 20 | Cờ Circe (`circe`): quân bị ăn sống lại ở ô xuất phát. |
| `monster` | 8x8 | không | bắt vua | 10 | Cờ Quái vật (`moves_by_side = [2, 1]`): Trắng chỉ có Vua và Tốt c2–f2 nhưng đi hai nước mỗi lượt. |
| `progressive` | 8x8 | không | bắt vua | 20 | Cờ lũy tiến (`progressive = 5`): 1, 2, 3, 4 rồi 5 nước mỗi lượt. |
| `three-check` | 8x8 | không | chiếu hết hoặc 3 lần chiếu | 20 | Cờ ba lần chiếu (`checks_to_win = 3`). |
| `legion-10` | 10x10 | không | bắt vua | 14 | Quân đoàn: Lính giáo hàng trước, Xe công thành, Chiến mã, Nhảy dài, Áp sát, Người khổng lồ, Phối hợp, Tắc kè, Linh dương. |
| `smoke-fog` | 8x8 | có | bắt vua | 20 | Sương với màn khói: Kỵ sĩ khói (S) thay Mã, Mạng che (V) thay Tượng. |
| `siege-10` | 10x10 | không | bắt vua | 14 | Công thành: Đội hình (áp sát + kẹp) hàng trước, Xe phá thành, Chiến mã, Voi chiến, Bò rừng đẩy lùi; Người phóng lao, Kỵ binh xung kích áp sát. |

Biến thể của roadmap 22 (20/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `crazyhouse` | 8x8 | không | chiếu hết | 20 | Cờ vua có thả quân (`[drops]`). `max_plies = 600`: ăn và thả đều đặt lại bộ đếm 50 nước. |
| `crazyhouse-fog` | 8x8 | có | bắt vua | 20 | Crazyhouse trong sương: chỉ thả vào ô đang thấy, không biết tay đối thủ. |
| `shogi` | 9x9 | không | chiếu hết | 30 | Shogi đủ luật thả (nhị bộ, không chiếu hết bằng tốt thả). Quân royal hai bên là `king` (không phân biệt Vương, Ngọc). |
| `minishogi` | 5x5 | không | chiếu hết | 14 | Shogi nhỏ: Vua, Vàng, Bạc, Tượng, Xe, một Tốt; phong cấp ở hàng cuối. |
| `benedict` | 8x8 | không | làm vua đổi phe | 20 | Cờ Benedict (`benedict`): không ăn quân. |
| `checkers` | 8x8 | không | ăn hết hoặc hết nước | 7 | Cờ đam Anh: quân đam ăn về phía trước, Đam vương đi 1 ô, ăn cách nào cũng được. |
| `draughts-10` | 10x10 | không | ăn hết hoặc hết nước | 9 | Cờ đam quốc tế (`max_capture`): quân đam ăn cả lùi, Đam vương bay. |

Biến thể của roadmap 23 (21/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `commander-chess` | 11x12 | không | bắt Tư lệnh, hoặc diệt hết hải quân, không quân hay lục quân | 116 | Cờ Tư Lệnh Việt Nam (mục "Cờ Tư Lệnh" của [commander.md](commander.md)). `max_plies = 400`. |
| `commander-fog` | 11x12 | có | như trên | 116 | Cờ Tư Lệnh trong sương: phòng không chưa thấy vẫn bắn rơi máy bay. |

Biến thể của roadmap 24 (21/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `janggi` | 9x10 | không | chiếu hết | 32 | Cờ tướng Triều Tiên: Pháo nhảy qua quân để đi và để ăn, không nhảy qua Pháo, không ăn Pháo; quân đi theo đường chéo trong cung; bỏ lượt, bikjang; chọn cách xếp Mã, Tượng trước ván; ván đáng lẽ hòa thì tính điểm quân còn lại (roadmap 26). `max_plies = 400`. |
| `chu-shogi` | 12x12 | không | bắt mọi vua | 36 | Chu shogi, 46 quân mỗi bên: Lion, 21 loại quân lúc đầu, phong cấp khi vào bốn hàng cuối, luật đổi Lion; lặp thế 4 lần thì hòa. |
| `glacier-10` | 10x10 | không | bắt vua | 16 | Sông băng: ô băng mỏng nứt rồi tan khi quân rời đi ([map.md](map.md)); Khổng lồ băng, Thủy quái. |
| `ruins-fog` | 10x10 | có | bắt vua | 24 | Phế tích: bẫy sập, mầm cây mọc thành rừng, cổng dời chỗ mỗi 12 ply, đá; Zealot thoát được bẫy. |

Biến thể của roadmap 25 (21/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `commander-total` | 11x12 | không | chỉ khi bắt Tư lệnh; hết 90 lượt mỗi bên thì tính điểm | 116 | Cờ Tư Lệnh, cách chơi "Tổng lực" (`[points]`, `max_plies = 180`, không có `[[losses]]`). |
| `commander-total-fog` | 11x12 | có | như trên | 116 | Tổng lực trong sương: trong ván mỗi bên chỉ thấy phần điểm mình biết. |

Biến thể của roadmap 26 (22/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `chu-shogi-fog` | 12x12 | có | bắt mọi vua | 36 | Chu shogi trong sương, cùng 46 quân mỗi bên; luật đổi Lion và phong cấp xét theo những gì mình thấy; không có hòa vì lặp thế. |

Biến thể của roadmap 29 (22/12/2026):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `antichess` | 8x8 | không | mất hết quân hoặc hết nước | 20 | Cờ ăn hết để thắng (losing chess, như antichess của lichess): bắt buộc ăn, Vua là quân thường không nhập thành, Tốt phong Hậu, Xe, Tượng, Mã. Perft 20 / 400 / 8 067 / 153 299. `max_plies = 300`. |

Nhập thành và bắt tốt qua đường là thuộc tính của vua, xe, tốt, nên có ở **mọi** biến thể dùng các quân đó. Nhập thành tính theo khoảng cách (vua sang ngang 2 ô về phía xe), nên chạy trên mọi cỡ bàn.

Biến thể của roadmap 41 (24/12/2026), trên [bàn tròn](players.md#bàn-tròn) 16 múi, 4 vòng, giữa là lỗ:

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `circular` | 64 ô, vành khăn | không | chiếu hết | 12 | Cờ vòng (circular chess) với quân cờ vua hiện đại: hai cột quân đứng lưng vào nhau, bốn Tốt mỗi phía đi vòng về hai chiều, được chọn phong cấp sau sáu ô (vùng `far_line`: hai múi quân đối thủ đứng lúc đầu). Không nhập thành, không bắt qua đường. |
| `byzantine` | 64 ô, vành khăn | không | chiếu hết | 14 | Zatrikion, cờ của người Byzantine (từ khoảng thế kỷ 10), quân của shatranj; Tốt không phong cấp (bảng `[promotions]` rỗng); hết nước đi là thua. Từ roadmap 43 có đủ hai luật riêng của nó: [chỉ còn Vua là thua](players.md#cờ-byzantine) và [nhấc hai Tốt chặn đầu nhau](players.md#cờ-byzantine). |

Biến thể của roadmap 44 (25/12/2026), luật ở [facedown.md](facedown.md):

| id | Bàn | Sương | Thắng | Mở đầu | Mô tả |
|---|---|---|---|---|---|
| `xiangqi-facedown` | 9x10 | không, quân úp | chiếu hết | 44 | Cờ tướng úp (jieqi): mọi quân trừ Tướng xáo và úp; Sĩ, Tượng đã lật đi được khắp bàn. Hết nước là thua, chiếu mãi và đuổi mãi là thua như `xiangqi`. |
| `standard-facedown` | 8x8 | không, quân úp | chiếu hết | 20 | Cờ vua úp: mọi quân trừ Vua, kể cả Tốt, xáo và úp. |
| `racing-kings` | 8x8 | không | Vua tới hàng 8 | 21 | Đua Vua (roadmap 45): không Tốt, hai đội quân cùng đứng ở hai hàng đầu, không ai được chiếu. |
| `horde` | 8x8 | không | chiếu hết, hoặc ăn hết quân Trắng | 8 | Bầy Tốt (roadmap 45): Trắng 36 Tốt không Vua, Đen đội quân cờ vua. |
| `duck` | 8x8 | không | bắt vua | 20 | Cờ vịt (roadmap 45): đi xong thì dời con vịt sang ô trống khác. |
| `banqi` | 8x4 | không, quân úp | ăn hết quân, hoặc đối thủ hết nước | 32 | Cờ nửa bàn (roadmap 46): 32 quân cờ tướng xáo chung và úp, mỗi lượt lật hay đi một quân, ăn theo bậc. |
| `bughouse` | hai bàn 8x8 (18x8) | không | đội bắt được một Vua | 20 | Bughouse (roadmap 46): bốn người, hai đội; quân ăn được sang tay đồng đội. `max_plies = 800`. |

Khác với luật gốc của các hệ cờ nhập về: xem mục "Chưa cài" của [pieces.md](pieces.md).
