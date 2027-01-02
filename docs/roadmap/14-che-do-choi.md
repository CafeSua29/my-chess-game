# Roadmap 14 — Chế độ chơi, chọn bàn, chọn độ khó, mức "Unfair"

User yêu cầu (16/12/2026), không cần chốt:

> làm cho tôi nhiều mode chơi, mỗi mode là 1 luật đặc biệt như sương mù, địa hình, map có vật thể, ... và 1 mode có hết tất cả mấy cái trên, 1 mode cơ bản không có luật đặc biệt như cờ vua bình thường, 1 mode cơ bản như trước nhưng chơi được với các chess piece custom, các mode đều có thể chơi ở nhiều loại bàn cờ khác nhau như 8x8, 10x10, ...
> khi chọn chế độ chơi và chọn bàn cờ thì đến bước chọn độ khó bot, làm theo stockfish hay chess.com đều được, làm thêm 1 độ khó là unfair, độ khó này dùng bot mạnh nhất mà game đang có, bot không bị sương mù che tầm nhìn (cái này giấu không cho user biết).

## Đã làm (16–17/12/2026)

- **Chế độ chơi là dữ liệu** (`data/modes/*.toml`, 7 file), **bàn cờ là dữ liệu** (`data/boards/*.toml`, 5 file: vuông 8x8, 10x10, 12x12, 14x14, 16x16, mỗi bàn khai báo hàng quân cổ điển cho cỡ đó). Định dạng: `docs/rules/modes.md`, mục "Chế độ chơi và bàn".
- **Ván mới = chế độ × bàn × seed**: hàm thuần `chess_core::compose::compose(mode, board, pieces, tiles, seed) -> VariantDef`, rồi `Variant::build` kiểm như mọi biến thể khác. Cùng seed thì cùng bàn. `chess-data` ghép thử mọi chế độ × bàn (seed 0) ngay khi nạp, nên dữ liệu sai bị bắt sớm.
- 7 chế độ: **Cổ điển**, **Quân tùy biến**, **Sương mù**, **Địa hình** (đá, nước, bùn, 25% ô trống giữa bàn), **Vật thể** (bom, kho báu, thánh địa, tháp canh, một cặp cổng), **Mai phục** (tối đa 2 quân ẩn), **Hỗn loạn** (tất cả, thêm rừng). Cộng thêm **Biến thể có sẵn** (37 biến thể viết tay) trong giao diện.
- **Bot nhìn xuyên sương**: trait riêng `chess_brain::seer::Seer` nhận `GameState` (không phải `Brain`); `SeeingSearch` chạy tìm kiếm alpha-beta trên thế thật, chỉ trong danh sách nước bên nó được phép. Chỉ host tạo, chỉ cho ván offline.
- **Mức 6 "Bất công" (Unfair)**: biến thể có sương hoặc mai phục → `SeeingSearch` (1,5 s/nước); không sương → `fsf` mức 5 nếu chơi được biến thể, không thì `alphabeta` 3 s/nước. Thanh người chơi ghi `alphabeta` (hoặc `fsf`) cấp 6; giao diện không nói bot thấy gì.
- **Giao diện**: tab "Ván mới" thành 3 bước Chế độ → Bàn cờ → Độ khó (thẻ mức có tên, Elo ước lượng, mô tả; mức 6 màu đỏ), rồi màu, thời gian, nút Chơi. Phòng online chọn được chế độ và bàn (chọn "Biến thể có sẵn" thì như cũ).
- **Giao thức v11** (gộp với roadmap 13, chưa commit): `ListModes` → `Modes { modes, boards }` (một request thay vì `ListModes` + `ListBoards` như thiết kế ban đầu); `NewGame` và `OpenRoom` nhận `mode` + `board` tùy chọn; `level` 1..6; file lưu ghi `mode`, `board`.
- Test: `crates/core/tests/compose.rs` (7), `crates/host/tests/modes.rs` (6), `crates/brain/tests/seer.rs` (2), vitest "game modes and levels" (4), bước mới trong `host:smoke` và e2e (ảnh `28`–`32`).

## Cách hiểu của Claude (đổi được)

| Điểm | Cách đã làm |
|---|---|
| Quân tùy biến | Mỗi loại quân cổ điển (trừ Vua, Tốt) đổi sang một quân của họ `original`, `rogue`, `fairy`, `historic`, `makruk` có giá trị trong khoảng 3/5 tới 3/2 giá trị quân cũ, không cần quân/ô khác, không bất động, không royal; ván chiếu hết bỏ quân chỉ chơi được với luật bắt vua. Hai bên giống nhau. |
| Đặt bản đồ | Chỉ ở nửa giữa bàn (từ hàng 3 tới giữa bàn của mỗi bên), đối xứng gương qua giữa bàn: cổng trước, rồi mỗi vật thể một lần mỗi nửa, rồi địa hình. |
| Luật thắng | Sương, mai phục, vật thể, hỗn loạn dùng bắt vua (core chưa cho chiếu hết đi cùng sương, mai phục, bom); cổ điển, quân tùy biến, địa hình dùng chiếu hết. |
| Giới hạn ply | 300, bàn lớn hơn 10x10 thì 600. |
| Elo | 400 / 800 / 1200 / 1600 / 2000 cho mức 1–5, mức 6 là "???". Lúc làm roadmap này **chỉ là ước lượng thô**; từ roadmap 24 là số đo ([bots.md](../rules/bots.md#elo-của-các-mức)). |
| Bot không có mức (`random`, `greedy`) | Không có mức 6; giao diện gửi tối đa mức 5 cho chúng. |
| Unfair với `fsf` đã chọn | Mức 6 bỏ qua bot đã chọn, luôn dùng bot mạnh nhất như trên. |

## Để lại

- Bàn nhiều người, bàn không phải hình chữ nhật: roadmap 15.
- Chưa đo Elo thật của các mức; chưa đo mức 6 thắng mức 5 bao nhiêu (test chỉ kiểm `SeeingSearch` thắng `alphabeta` cùng số nút trong sương nhiều hơn thua).
- Chế độ Địa hình chưa có dòng chảy, sông, cần gạt/cửa (các ô đó cần đặt theo cặp hoặc theo hướng).
