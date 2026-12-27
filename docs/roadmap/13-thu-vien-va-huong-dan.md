# Roadmap 13 — Thư viện quân cờ, hình quân, hướng dẫn bản đồ

User yêu cầu (16/12/2026), không cần chốt (user treo máy, dặn làm hết trong một lượt):

> thêm 1 nút ở menu đầu game để xem các custom chess piece mà game hiện có, bấm vào thì ra 1 grid view hay 1 thư viện hiện hình ảnh và tên từng piece, ấn vào piece thì ra hình ảnh, tên và cách di chuyển ở trên, chú thích, tác dụng, hiệu ứng đặc biệt ở dưới, model như model cờ vua, cái nào chưa có thì tìm model trong game gốc, nếu không có model gốc thì tự tạo.
> ngoài ra cần "hướng dẫn sử dụng" cho các map có hiệu ứng đặc biệt hay vật thể để user biết mà chơi.

## Thiết kế

- **Nút "Thư viện quân"** ở thanh trái. Màn thư viện chiếm cả vùng giữa: ô tìm kiếm, lọc theo họ (cờ vua, cờ tướng, shogi, janggi, makruk, cờ cổ, fairy, hầm ngục, Fog Chess), lưới thẻ (hình + tên + giá trị). Bấm thẻ mở trang chi tiết: hình quân hai màu, tên, họ, giá trị; **sơ đồ nước đi** 11x11 (quân ở giữa); bên dưới là cách đi viết thành chữ, kỹ năng, thẻ, các biến thể có quân này.
- **Sơ đồ nước đi do Rust tính** (luật nằm trong Rust): `chess_core::sheet::piece_sheet` dựng một biến thể nhỏ chứa quân đó, đặt quân giữa bàn trống rồi hỏi movegen: ô đi được, ô chỉ đi lần đầu, ô ăn được (đặt một quân địch giả ở từng ô), ô cần ngòi (đặt thêm một quân làm ngòi), ô hạ xuống khi nhảy ăn. Ràng buộc vùng (cung, sông) được bỏ khỏi sơ đồ và nêu thành ghi chú.
- **Cách đi viết thành chữ do giao diện dịch từ dữ liệu** (`PieceInfo.moves`, hai ngôn ngữ, có vitest): quân mới thêm bằng TOML tự có trang thư viện.
- **Hình quân**: 6 quân cờ vua giữ SVG cũ. Quân cờ tướng, janggi, shogi giữ hình gốc của trò chơi đó (đĩa tròn chữ Hán, koma ngũ giác). Mọi quân khác có **hình kiểu quân cờ vua tự vẽ**: đế Staunton + thân + "đầu" lấy từ thư viện biểu tượng SVG (vương miện, mũ giám mục, tháp, đầu ngựa, rồng, chim, cung, khiên, đầu lâu…). Quân của game roguelike không dùng hình của game đó (bản quyền, xem quyết định cũ ở `docs/progress.md`): tự vẽ. Field tùy chọn `icon` trong TOML chọn biểu tượng; không có thì giao diện tự chọn theo id, họ và cách đi.
- **Hướng dẫn** (nút "Hướng dẫn" ở thanh trái): luật chung (sương mù, mai phục, bắt vua, chiếu hết), mọi loại ô và vật thể (mẫu ô, tác dụng, mẹo dùng), cổng, vùng/đích, địa hình đổi theo lịch; và **từng bản đồ** của các biến thể có bản đồ: ảnh thu nhỏ thế ban đầu (host trả bằng `PreviewVariant`), danh sách ô/vật thể có trên bản đồ đó, luật riêng.
- Trong ván, tab "Quân cờ" có nút mở trang thư viện của quân.

## Giao thức

Tăng lên v11 (gộp với roadmap 14, 15): `ListPieces`, `PieceSheet`, `ListTiles`, `PreviewVariant`; `PieceInfo` thêm `icon`, `moves`, `promotes_to`, `castling`, `en_passant`.

## Đã làm (16/12/2026)

- Core: `chess_core::sheet::{piece_card, piece_sheet}` (sơ đồ do movegen tính), `PieceInfo` mang luật dạng `RuleInfo`, `PieceDef.icon`, `TileInfo::from_def`. Host: `ListPieces`, `PieceSheet`, `ListTiles`, `PreviewVariant` (khách online không được gửi).
- Dữ liệu: field `icon` trong 168 file quân; quân không có thì giao diện tự đoán (`guessIcon`).
- Giao diện: nút "Thư viện quân" (lưới có tìm kiếm và lọc họ; trang quân có hình hai màu, sơ đồ nước đi với dấu đi/đi lần đầu/ăn/ngòi/hạ cánh, cách đi bằng chữ, kỹ năng, các biến thể có quân), nút "Hướng dẫn" (luật chung, 18 loại ô có mẹo dùng và danh sách bản đồ có ô đó, từng bản đồ với bàn ban đầu thu nhỏ, cổng, lịch địa hình, quân và nút "Chơi bản đồ này"); tab "Quân cờ" trong ván có nút mở thư viện.
- Hình quân: `PieceArt.tsx` vẽ quân kiểu Staunton với "đầu" theo `icon`; cờ tướng, janggi, shogi giữ hình gốc.
- Test: `crates/core/tests/sheet.rs` (7), test host thư viện, vitest (cách đi bằng chữ, lọc, hình quân, `art.test.ts` kiểm mọi `icon` của dữ liệu đều có hình), bước `host:smoke`, e2e ảnh `21`–`27`.

## Cách hiểu của Claude (đổi được)

- "Model như model cờ vua" hiểu là hình vẽ kiểu quân Staunton (đế, thân, đầu biểu tượng), tự vẽ bằng SVG; không lấy hình từ game gốc nào (bản quyền), kể cả quân lấy cảm hứng từ game roguelike.
- Quân cờ tướng, janggi, shogi giữ hình truyền thống (đĩa chữ Hán, koma) vì đó là "model gốc" của chúng.
- Sơ đồ nước đi bỏ ràng buộc vùng (cung, sông) và nêu thành chữ; quân cần quân khác (ngòi, đổi chỗ) có quân giả đặt sẵn.

## Trạng thái

Xong (16/12/2026). Xem `docs/progress.md`.
