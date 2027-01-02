# Roadmap 20 — nhật ký

46 quân mới (họ `arcane`: ẩn thân, rút lui, kẹp, tê liệt, bảo vệ, thu phục, chết sau khi ăn), luật biến thể (hết nước là thua, tuyệt chủng, nhiều nước mỗi lượt, súng trường), 7 biến thể, 8 chế độ (Chess960…)

Đặc tả và việc để lại: [docs/roadmap/20-quan-va-luat-moi.md](../roadmap/20-quan-va-luat-moi.md).

## Nhật ký

- **Roadmap 20 — quân và luật mới** (18/12/2026, user yêu cầu "game vẫn quá ít các quân cờ custom và luật đặc biệt, làm thêm nhiều nhất có thể", không cần chốt), giao thức v15:
  - 7 kỹ năng mới của quân: ẩn thân (`stealth`, cần sương), rút lui (`withdraws`), kẹp (`pinches`), tê liệt (`paralyzes`), hộ vệ (`guards = n`), thu phục (`converts`), liều thân (`perishes`). Tê liệt và hộ vệ từ trong sương chặn nước khi gửi, như Basilisk; bot trong sương giải thích được lần chặn.
  - 4 luật biến thể: hết nước là thua (`stalemate_loses`, bật cho `xiangqi`, `xiangqi-fog`, `shogi-lite`, `shatranj`), tuyệt chủng (`extinction`), nhiều nước mỗi lượt (`moves_per_turn`, tối đa 3, quân nào cũng được: `Pending.any_piece`), súng trường (`rifle`). Lý do thắng mới `stalemate`, `extinction`.
  - 46 quân mới: họ `arcane` 45 quân (Assassin, Withdrawer, Pincer, Immobilizer, Guardian, Charmer, Duelist…) và `royal_knight`. 7 biến thể mới: `marseillais`, `extinction`, `rifle`, `knightmate`, `arcana`, `shadows-fog`, `conclave-10`.
  - Chế độ: loại cờ `arcane` (bốc quân họ `arcane`) và 7 cách chơi `shuffle` (Chess960), `atomic`, `forced`, `extinction`, `double`, `rifle`, `stalemate`; ghép được với nhau và với các phần cũ.
  - FSF: thêm `knightmate` (9 biến thể), `stalemateValue`; từ chối kỹ năng và luật mới kèm lý do (153 / 280 quân).
  - Giao diện: chữ cho kỹ năng, luật (chú giải và hướng dẫn), kết quả, họ quân; lượt nhiều nước không tự chọn quân, dòng trạng thái "còn N nước".
  - → `docs/roadmap/20-quan-va-luat-moi.md`

## Quyết định

- **Roadmap 20, cách làm** (18/12/2026): ẩn thân dùng lại toàn bộ đường của quân trong rừng (`ambush::is_covered`), nên bàn tin, va chạm, dò tự áp dụng. Rút lui, kẹp, thu phục, liều thân chỉ đi cùng `capture_royal` (luật chiếu không tính được ăn phụ). Ăn phụ (rút lui, kẹp) không kích hoạt `moves_again`. Họ `arcane` không vào túi quân của loại cờ `custom`, để ván lưu cũ ghép lại đúng quân cũ; loại cờ `arcane` dùng field mới `families`. `shuffle` xáo hàng sau bằng một luồng `Rng` riêng (`SHUFFLE_STREAM`), nên bản đồ và loại quân giống hệt khi không xáo; nhập thành dùng luật nhập thành có sẵn (vua tới cột c/g, xe tới d/f).

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 20 (18/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass, 7 bước trong 287,8 s: fmt, clippy, 533 test Rust (FSF bắt buộc chạy; mới: 20 trong `arcane.rs`, 3 compose, 1 bot, 1 FSF, 1 host), 57 file type sinh khớp, tsc hai phía, 146 test vitest |
| `npm run host:smoke` | pass; giao thức 15, 46 biến thể, 280 quân, `ListModes` 15 phần (3 loại cờ, 12 cách chơi), `fsf` 9 biến thể |
| `npm run e2e` | pass: `smoke.mjs` 58 ảnh (bước mới `marseillais`: chú giải có luật hai nước, nước thứ hai bằng quân khác, `14a-marseillais.png`; bước loại cờ có 5 thẻ, 12 cách chơi), `online.mjs` 8 ảnh. Đã xem ảnh 00b, 14a, 28b |
| Đếm quân FSF dịch được (crate tạm trong thư mục scratchpad, ngoài repo) | 153 / 280 |

## Cách hiểu của Claude (đổi được)

- **Roadmap 20, cách hiểu của Claude** (đổi được; `docs/roadmap/20-quan-va-luat-moi.md`, luật đầy đủ ở `docs/rules/pieces.md` và `docs/rules/game.md`):
  - Tuyệt chủng: phong cấp Tốt cuối cùng cũng là mất loại Tốt (như luật gốc); vua là một loại như mọi loại khác.
  - Hai nước mỗi lượt (Marseillais): lượt đầu của Trắng chỉ một nước; bắt tốt qua đường chỉ ngay sau nước đi hai ô; nước bị quân ẩn chặn vẫn tính là một nước của lượt; nước thứ hai ăn vua thì thắng.
  - Thu phục: quân bị thu phục đổi phe và đứng ở ô quân thu phục vừa rời, không tính là chết; quân nổ, hồi sinh hay làm chết theo (như Zealot) bị ăn như thường, không theo phe; vua không bị thu phục.
  - Hộ vệ hay thánh địa ở trong sương chặn ăn phụ (rút lui, kẹp) im lặng: nước vẫn đi, chỉ quân đó không bị ăn.
  - Ẩn thân: bị che ở mọi ô như quân trong rừng; đối thủ chỉ thấy khi một quân của họ đứng trong tầm dò (kề nó, hoặc xa hơn với quân `detect`); quân royal không ẩn thân được.
  - Tên, giá trị, biểu tượng của 46 quân mới và bố cục 7 biến thể mới là ước lượng của Claude.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 20 bằng tay**: `marseillais` (hai nước mỗi lượt, dòng trạng thái "đi thêm 1 nước nữa"), `shadows-fog` (quân ẩn thân hiện ra khi đứng kề), `arcana` (quân kiểu Ultima), cách chơi "Xáo hàng sau".
