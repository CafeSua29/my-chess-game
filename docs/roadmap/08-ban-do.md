# 08 — Bản đồ: vật cản, địa hình, portal, nhiều cỡ bàn

**XONG** 14/12/2026. Luật đã cài nằm ở [../rules/map.md](../rules/map.md) (bản đồ) và [../rules/pieces.md](../rules/pieces.md) (quân nhập); nhật ký ở [../history/08-ban-do.md](../history/08-ban-do.md). File này chỉ giữ: yêu cầu của user, những chỗ làm khác thiết kế ban đầu, và việc để lại.

## Yêu cầu của user

Ý tưởng gốc (14/12/2026): vật cản trên bàn (không quân nào qua, hoặc chỉ vài quân đặc biệt qua được), địa hình làm đổi luật (như sông cờ tướng), portal (vào ô này thì ra ô kia).

| # | Câu hỏi | Quyết định của user |
|---|---|---|
| 1 | Bản đồ có bị sương che không | Không: địa hình công khai, sương chỉ che quân |
| 2 | Ô ra của portal có quân địch | Ăn quân đó; có quân mình thì nước không hợp lệ |
| 3 | Nhìn xuyên portal | Có, đúng một ô: thấy ô portal và ô ra |
| 4 | Trượt qua portal mà không dừng | Không: chạm portal là bị dịch chuyển, hết nước đi |
| 5 | Portal một hay hai chiều | Hai chiều |
| 6 | Mã nhảy qua vật cản | Có |
| 7 | Quân nào là "quân đặc biệt" | Mọi quân không có trong các hệ cờ sẵn có (cờ vua, cờ tướng, shogi…): Dragon, Mage, Scout |
| 7b | Quân đặc biệt và vật cản | **Chỉ một số** quân đặc biệt xuyên được vật cản. Dragon bay qua và đậu lên được |
| 8 | Địa hình đầu tiên | Sông kiểu cờ tướng |
| 9 | Địa hình đổi trong ván | Có. Quân đang đứng trên ô biến thành vật cản thì **bị đẩy đi** |
| 10 | Biến thể mẫu | Nhiều cỡ bàn để người chơi chọn: 8x8, 10x10, 16x16… |
| 11 | Quân | Nhập **nhiều quân nhất có thể** từ cờ tướng, shogi và các hệ cờ khác |

Cách Claude hiểu câu 7b (đổi được bằng dữ liệu, không cần sửa code): Dragon có tag `flying` (bay qua và đậu lên đá), Mage có tag `phasing` (đi xuyên đá, không dừng trên đá), Scout không có tag nào. Quân nhập từ hệ cờ khác không vượt được vật cản.

## Đã làm

- **Loại ô** là dữ liệu (`data/tiles/`): `rock`, `water`, `wall`, `chasm`. Luật `enter`/`pass` theo tag của quân.
- **Cổng** hai chiều, **vùng** (cung, sông, vùng phong cấp), **địa hình động** theo lịch ply với luật đẩy quân.
- **Kiểu nước mới**: `hop` (Pháo, Grasshopper), `lame` (cản chân Mã, mắt Tượng), `royal_only` (hai Tướng đối mặt), rule theo vùng (`from_zone`, `to_zone`), phong cấp tùy chọn (`promotes_in`).
- **80 quân** (71 quân mới): 7 quân cờ tướng, 3 janggi, 28 shogi, 33 fairy chess.
- **14 biến thể** trên 7 cỡ bàn: 8x8, 10x8, 9x9, 9x10, 10x10, 12x12, 16x16.
- Giao thức v4, giao diện vẽ bản đồ và chọn bàn theo cỡ, CLI in bản đồ, bot `greedy` hiểu cổng.

## Khác với thiết kế ban đầu

| Thiết kế | Đã cài | Lý do |
|---|---|---|
| `special = true` và tag `special` tự gắn | Không có. Quân đặc biệt = họ `original`; vượt vật cản = `tags` | User chốt "chỉ một số quân đặc biệt xuyên được", nên phải khai báo theo từng quân |
| Field `stop` của ô | Không có | `enter = "all"` + `pass = "none"` đã là "vào thì phải dừng" |
| `zone` khai báo trên loại ô | `[[zones]]` trong biến thể, viết theo phía Trắng và lật cho Đen | Cung và sông cờ tướng là vùng theo từng bên, không phải thuộc tính của ô |
| Rule có `zone = "…"` | `from_zone` và `to_zone` riêng | Tốt cần "đang ở vùng", Tướng/Sĩ/Tượng cần "đích trong vùng" |
| Lưới ô nằm trong `GameState` | Nằm trên `Board` | Bàn mỗi bên tin (mai phục) và bàn thật tự mang cùng lưới ô |
| `trigger = "enter"`, `move_portal`, sự kiện ngẫu nhiên | Chưa cài; field bị từ chối | Lịch theo ply đủ cho yêu cầu; xem "Để lại" |
| Kiểm tag lạ trong `Variant::build` | Kiểm ở `chess-data` | Tag hợp lệ khi có quân nào đó trong **cả catalog** khai báo, không phải trong một biến thể |
| `PROTOCOL_VERSION` lên 2 | Lên 4 | Roadmap 01 và 09 đã dùng 2 và 3 |
| Bàn 16x16 "mỗi bên hai hàng quân" | Ba hàng: 20 loại quân | Để dùng được nhiều quân nhập |

## Để lại

- **Thả quân của shogi**, quân đi hai lần một nước (Lion), luật riêng của Pháo janggi, "hết nước là thua" của cờ tướng/shogi: xem mục "Chưa cài" của [../rules/pieces.md](../rules/pieces.md). Thả quân cần "tay quân" trong `GameState` và `PlayerView`: nên thành một roadmap riêng nếu user muốn shogi đúng luật.
- Sự kiện địa hình kích hoạt khi quân bước vào ô, sự kiện ngẫu nhiên theo seed, dời cổng. Kỹ năng của quân (roadmap 04) dựng tường hay phá cầu sẽ dùng lại `terrain::advance`.
- Giao diện: hình vẽ quân riêng cho từng quân nhập (hiện dùng chữ Hán hoặc chữ cái trong token), hoạt cảnh khi quân qua cổng hay bị đẩy: roadmap 06.
- Bot: `greedy` không biết tránh ô sắp thành đá và không biết dùng địa hình. Engine của roadmap 02 phải hiểu bản đồ và so khớp perft với các con số ở [../dev/testing.md](../dev/testing.md).
- Fairy-Stockfish (roadmap 05): cổng, vùng tùy biến và địa hình động không biểu diễn được; biến thể có bản đồ thì ẩn brain `fsf`, kèm lý do.
- Quân bị địa hình đẩy có thể làm lộ gián tiếp một ô có quân ẩn ([../rules/map-boards.md](../rules/map-boards.md), mục "Bản đồ và mai phục"). Muốn kín hoàn toàn thì phải đổi luật đẩy; chờ ý user nếu cần.
