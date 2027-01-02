# Roadmap 21 — nhật ký

38 quân mới (họ `legion`: áp sát, phối hợp, đẩy lùi, màn khói, tắc kè, nhảy dài), luật biến thể (Andernach, Circe, Quái vật, lũy tiến, ba lần chiếu), 9 biến thể, 5 chế độ

Đặc tả và việc để lại: [docs/roadmap/21-quan-va-luat-moi-2.md](../roadmap/21-quan-va-luat-moi-2.md).

## Nhật ký

- **Roadmap 21 — quân và luật mới, đợt 2** (18/12/2026, user yêu cầu lại "game vẫn quá ít các quân cờ custom và luật đặc biệt, làm thêm nhiều nhất có thể", không cần chốt), giao thức v16:
  - 5 kỹ năng mới: áp sát (`approaches`), phối hợp (`coordinates`), đẩy lùi (`pushes`), màn khói (`cloaks`, cần sương), tắc kè (`copies = "victims"`); rule `jump` có `multi = true` (nhảy dài, ăn nhiều quân một lần).
  - 5 luật biến thể: đổi phe khi ăn (`andernach`), tái sinh (`circe`), mỗi bên một số nước (`moves_by_side`, cờ Quái vật), lũy tiến (`progressive`), chiếu n lần (`checks_to_win`, lý do thắng mới `checks`, `PlayerView.checks` công khai).
  - 38 quân mới họ `legion`; 9 biến thể mới: `ultima`, `andernach`, `circe`, `monster`, `progressive`, `three-check`, `legion-10`, `smoke-fog`, `siege-10`.
  - Chế độ: loại cờ `legion` và 4 cách chơi `andernach`, `circe`, `progressive`, `checks`; cách chơi đụng nhau (`double` với `progressive`; `checks` với `fog`, `forest`, `ambush`) nằm trong `ModeInfo.clashes`, giao diện khóa thẻ kèm lý do.
  - Bot `alphabeta` thưởng số lần chiếu ở biến thể chiếu n lần; FSF từ chối kỹ năng và luật mới kèm lý do (153 / 318 quân).
  - Giao diện: chữ cho kỹ năng, luật, kết quả, họ quân; huy hiệu số lần chiếu trên thanh người chơi.
  - → `docs/roadmap/21-quan-va-luat-moi-2.md`

## Quyết định

- **Roadmap 21, cách làm** (18/12/2026): áp sát, phối hợp, nhảy dài là ăn phụ như rút lui, kẹp (cùng luật bảo vệ, không kích hoạt `moves_again`); áp sát, phối hợp, đẩy lùi, tắc kè, nhảy dài chỉ đi với `capture_royal`. Màn khói dùng lại đường của quân trong rừng (`ambush::is_covered`). `moves_by_side`, `progressive` dùng lại `Pending.any_piece` của `moves_per_turn`; số nước của một lượt luôn lấy từ `Variant::moves_in_turn(bên, ply)`. Hai cách chơi đụng nhau thì `ModeDef::clash` nói lý do, `ModeInfo.clashes` đưa lên giao diện; thêm cách chơi mới nói số nước mỗi lượt hay cần thấy vua thì sửa `clash`. Họ `legion` không vào túi quân của loại cờ `custom` (ván lưu cũ ghép lại đúng quân cũ). Id cách chơi ba lần chiếu là `checks` (không có `_`, vì id biến thể ghép nối các phần bằng `_`).

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 21 (18/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass, 7 bước trong 379,8 s (lần chạy cuối, sau mọi thay đổi): fmt, clippy, 556 test Rust (FSF bắt buộc chạy; mới: 21 trong `legion.rs`, 1 compose, 1 bot), 57 file type sinh khớp, tsc hai phía, 149 test vitest |
| `npm run host:smoke` | pass; giao thức 16, 55 biến thể, 318 quân, `ListModes` 20 phần (4 loại cờ, 16 cách chơi) có `clashes`, `legion+circe` trên `square-8`, `three-check` đếm chiếu `[0, 0]` |
| `npm run e2e` | pass: `smoke.mjs` 59 ảnh (6 thẻ loại cờ, 16 thẻ cách chơi; bước mới: thẻ `checks` bị khóa khi có rừng, chọn `checks` thì Sương mù, Rừng, Mai phục bị khóa kèm lý do, `31d-checks-lock-fog.png`), `online.mjs` 8 ảnh. Đã xem ảnh 28, 31d |
| Số nước mở đầu (`perft --depth 1`) | `ultima` 32, `monster` 10, `legion-10` 14, `siege-10` 14, `smoke-fog` 20 |

## Cách hiểu của Claude (đổi được)

- **Roadmap 21, cách hiểu của Claude** (đổi được; `docs/roadmap/21-quan-va-luat-moi-2.md`, luật đầy đủ ở `docs/rules/pieces.md` và `docs/rules/game.md`):
  - Tái sinh (Circe): về ô xuất phát cùng loại gần nhất theo cột rồi theo hàng; không tái sinh lên ô quân vừa đi đứng; chỉ bắt vua. (Từ roadmap 22 quân tái sinh coi như chưa đi, như luật gốc.)
  - Chiếu n lần: chỉ ván không sương, không mai phục; thắng ngay khi đủ n lần, kể cả khi lần chiếu đó cũng là chiếu hết.
  - Lũy tiến tối đa 8 nước mỗi lượt; cách chơi `progressive` dùng 5.
  - Đẩy lùi: ô phía sau có quân bị che thì quân bị ăn chết thay vì bị đẩy (bên đi đoán được có gì ở đó, như hộ vệ trong sương). Nước kiểu Mã không đẩy.
  - Tắc kè là bản đơn giản: chỉ mượn cách ăn của loại quân địch nó thấy bằng luật riêng.
  - Đổi phe khi ăn: quân royal không đổi phe; ăn phụ không đổi phe.
  - Tên, giá trị, biểu tượng của 38 quân mới và bố cục 9 biến thể mới là ước lượng của Claude.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 21 bằng tay**: `ultima` (Phối hợp, Nhảy dài, Tắc kè), `three-check` (huy hiệu số lần chiếu), `monster`, `progressive`, `smoke-fog` (quân kề Kỵ sĩ khói bị che), cách chơi "Tái sinh" ghép với loại cờ "Quân đoàn".
