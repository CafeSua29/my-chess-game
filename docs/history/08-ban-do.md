# Lịch sử — Roadmap 08: bản đồ và quân nhập (14/12/2026)

Luật đã cài: `docs/rules/map.md` (bản đồ), `docs/rules/pieces.md` (80 quân). Quyết định của user, chỗ làm khác thiết kế ban đầu và việc để lại: `docs/roadmap/08-ban-do.md`.

## Nhật ký

- **`chess-core`**
  - `tile.rs` (mới): `TileDef`, `TileKind`, `Access`; ô `plain` có sẵn. `Board` mang lưới ô (`tiles`).
  - `variant.rs`: `tiles`, `map`, `portals`, `[[zones]]`, `[[events]]`, `[symbols]`; validate đầy đủ; `tiles_at(ply)`, `next_terrain_change(ply)`; `VariantInfo`/`VariantSummary` mở rộng.
  - `movegen.rs` viết lại quanh một bộ đi bàn cờ (`walk`): kiểu nước `hop`, `lame`, `royal_only`, `from_zone`/`to_zone`, ô địa hình, cổng (`Candidate.landing`), phong cấp ba mức (`Promotion::{None, Optional, Mandatory}`).
  - `terrain.rs` (mới): `advance` áp sự kiện địa hình và đẩy quân; gọi trong `GameState::finish`, mô phỏng trong `is_legal`.
  - `ambush.rs`: `collision` trả `Reality::{AsPlanned, Diverted, Blocked}`, xử lý cổng, ô địa hình, `hop`, `lame`.
  - `view.rs`: `tiles`, `next_terrain_change`, `my_last_landing`; tầm nhìn thấy cả hai đầu cổng.
  - `fen.rs`: lưới ô theo ply; từ chối quân trên ô nó không đứng được. Hash lặp thế gồm lưới ô khi có sự kiện.
- **`chess-data`**: nạp `data/tiles/` (tùy chọn), kiểm tag của ô với quân trong catalog; sắp file theo tên không tính đuôi.
- **Dữ liệu**: 4 loại ô; 71 quân mới (tổng 80: chess 6, original 3, xiangqi 7, janggi 3, shogi 28, fairy 33); Dragon thêm tag `flying`, Mage thêm `phasing`; 9 biến thể mới (tổng 14): `rocks-fog`, `quake-fog`, `river-10`, `wild-12`, `mega-16`, `xiangqi`, `xiangqi-fog`, `shogi-lite`, `capablanca`.
- **Giao thức**: `PROTOCOL_VERSION` 3 → 4.
- **`chess-brain`**: `greedy` tính điểm nước vào cổng theo quân ở đầu ra.
- **`chess-cli`**: `list` in cỡ bàn và đặc điểm; `show` in loại ô, cổng, vùng, lịch địa hình; `play` vẽ ô địa hình và cổng, báo ô ra của cổng và ply đổi địa hình.
- **Giao diện**: vẽ 4 loại ô (cả dưới sương), cổng theo màu và số, ô ra của cổng khi chọn quân, viền cho ô sắp đổi, cung/sông/vùng phong cấp; quân nhập hiện chữ Hán hoặc chữ cái; chọn biến thể theo nhóm cỡ bàn; bàn không vuông và bàn tới 16x16 vừa cửa sổ; lựa chọn "Không phong cấp"; chú giải bản đồ; đếm ngược tới lần đổi địa hình.
- **Test mới**: `crates/core/tests/map.rs` (27), `crates/core/tests/pieces.rs` (12), thêm vào `catalog.rs` (+3), `host.rs` (+3), `brains.rs` (+2), `logic.test.ts` (+11); 2 bước mới trong `host:smoke` (4 ván: `rocks-fog`, `quake-fog`, `mega-16`, `xiangqi`), 4 kịch bản mới trong `e2e` (ảnh `05`–`09` ở `app/e2e/out/`).

## Số đo

- Số nước mở đầu: `rocks-fog` 20, `quake-fog` 20, `capablanca` 28, `shogi-lite` 30, `xiangqi` và `xiangqi-fog` 44, `river-10` 28, `wild-12` 81, `mega-16` 54.
- Perft khớp con số đã công bố: `xiangqi` d1..d4 = 44, 1920, 79666, 3290240; `shogi-lite` d1..d4 = 30, 900, 25470, 719731; `capablanca` d1..d4 = 28, 784, 25228, 805128.
- Perft khớp chương trình đếm độc lập (JS, viết riêng, không dùng code của engine): `open` và `fantasy-fog` d1..d4, `rocks-fog` d1..d4 = 20, 399, 9984, 248468; `river-10` d1..d4 = 28, 784, 25719, 843025.
- Con số cũ không đổi: perft `standard` d5 = 4865609 (8,9 giây ở release, như trước khi viết lại movegen), `open` d4 = 197742, Kiwipete d4 = 4085603.
- `greedy` đấu `random`: bảng ở `docs/rules/game.md`. Trên bàn 16x16 một ván trung bình 63 ply, 40 ván chạy trong 0,11 giây.
- Bản đóng gói Windows: 105,7 MB (trước đó 105,6 MB).

## Quyết định

- **Vượt vật cản là tag của quân, không phải của "quân đặc biệt"**: user chốt chỉ một số quân đặc biệt xuyên được. Dragon `flying`, Mage `phasing`, Scout không có.
- **Luật đẩy quân**: ô trống gần nhất đứng được (bước vua), hòa thì lùi về phía nhà rồi về phía cột a (Trắng) hoặc cột cuối (Đen): đối xứng giữa hai bên. Không còn ô thì quân bị loại.
- **Lịch địa hình chỉ phụ thuộc ply**: tất định, công khai, không cần lưu thêm trạng thái; `from_fen` dựng lại được lưới ô.
- **Tầm nhìn giữ nguyên định nghĩa** "thấy ô mình đi tới được", kể cả với cổng: cổng mà đầu ra có quân mình thì ô cổng trống là sương. Không thêm ngoại lệ để tránh một bộ luật tầm nhìn thứ hai.
- **Cổng bị quân đứng chắn là ô thường**: nhờ vậy va chạm với quân ẩn trên cổng có nghĩa rõ ràng (ăn tại chỗ).
- **Phong cấp theo vùng là tùy chọn và không bao giờ bị ép**, kể cả ở hàng cuối (khác shogi thật): tránh phải mô hình hóa "quân không còn nước đi".
- **Quân nhập là file riêng** dù đi giống quân có sẵn (`chariot`/`rook`, `shogi_bishop`/`bishop`): để mang chữ Hán, luật phong cấp và không kéo theo nhập thành.
- **Số ô tới được của 67 quân nhập đếm bằng chương trình độc lập** rồi mới ghi vào test, cùng nguyên tắc "tính tay trước" của `docs/dev/testing.md`.
- **`[symbols]` ở biến thể** thay vì đổi symbol trong file quân: 80 quân không thể có 80 chữ cái khác nhau.
- **Thứ tự biến thể theo `id`** (tên file không tính đuôi), giao diện nhóm lại theo cỡ bàn.

## Lỗi gặp và cách sửa

- Loại ô `rock` tham chiếu tag chưa quân nào khai báo → thêm `tags` cho Dragon và Mage trước khi nạp catalog.
- Luật đẩy quân ban đầu hòa theo chỉ số ô, lệch giữa hai màu → đổi sang hàng phía nhà rồi cột phía mình.
- `clippy::incompatible_msrv` với `u32::is_multiple_of` (MSRV 1.85) → dùng `%`.
- `xiangqi-fog.toml` xếp trước `xiangqi.toml` khi sắp theo đường dẫn → sắp theo tên không tính đuôi.
- Test dùng `"wizard"` làm quân không tồn tại, nay đã có quân đó → đổi sang `"unicorn"`.

## Chuyển từ `docs/progress.md` (27/12/2026)

### Cách hiểu của Claude (đổi được)

- **Roadmap 08, những cách hiểu của Claude** (đổi được bằng dữ liệu, xem `docs/roadmap/08-ban-do.md`): Mage xuyên đá nhưng không đậu, Scout không vượt được vật cản; quân bị đẩy lùi về phía nhà khi có nhiều ô gần bằng nhau; bố cục và tên các biến thể mới; giá trị (`value`) của quân nhập là ước lượng.
- **Khác luật gốc của các hệ cờ nhập về** (xem "Chưa cài" ở `docs/rules/pieces.md`): `shogi-lite` không thả quân (shogi đủ luật là `shogi`, từ roadmap 22); Lion và Pháo janggi đã đúng luật từ roadmap 24; `janggi` chưa tính điểm khi hòa; hết nước ở cờ tướng, shogi, shatranj là thua từ roadmap 20 (`stalemate_loses`).
