# 11 — Quân mới

**XONG (16/12/2026).** Danh sách và cách đi ở `docs/rules/pieces.md` (họ `original`), con số test ở `docs/dev/testing.md`.

## Yêu cầu của user (16/12/2026)

> làm thêm cho tôi thật nhiều quân cờ mới (custom ches piece) cho game đa dạng cho tôi

Làm cùng roadmap 10. Không có câu hỏi CẦN CHỐT: quân là dữ liệu, tên và luật do Claude đặt (không lấy từ game khác), quân cũ không đổi.

## Đã làm

- **45 quân mới** họ `original` (tổng 226 quân, họ `original` có 48), dùng lại kỹ năng sẵn có và hai thứ mới:
  - **Kiểu nước `jump`** (ăn kiểu cờ đam): đi tới quân đầu tiên, nhảy qua nó xuống ô ngay phía sau, quân bị nhảy qua bị ăn. `Candidate::taken_on()` là ô quân bị ăn; chiếu, tầm ăn (`capture_reaches`), `threats`, tầm nhìn, va chạm với quân ẩn và FSF (từ chối) đều đã xét. Quân: `checker`, `checker_king`, `locust`, `panther`.
  - **Kỹ năng `leaves_tile`**: ô thường quân vừa rời thành một loại ô (Mason để lại đá, Druid để lại rừng, Swamp Witch để lại bùn).
- Các quân khác, theo nhóm:
  - Tầm nhìn: `ranger`, `oracle`, `beacon`, `torchbearer`, `emperor` (royal, nhìn 2 ô).
  - Tag địa hình: `wyvern` (bay), `ghost` (xuyên đá, `warded`), `golem`, `juggernaut` (phá đá), `kraken`, `pirate` (bơi qua sông).
  - Sống chết: `hydra` (hồi sinh), `necromancer` + `skeleton` (để lại quân), `kamikaze`, `bombardier` (nổ), `martyr` (chết theo), `vampire` (lây), `thief` (thành quân bị ăn).
  - Nhiều nước và bắn: `berserker` (đi thêm sau khi ăn), `hunter` (2 bước), `sniper`, `bowman` (ăn từ xa rồi về).
  - Hào quang: `paladin`, `shieldbearer` (che chắn), `frost_giant`, `scarecrow` (đóng băng), `drummer`, `sage`, `totem` (ban nước), `barricade` (chỉ vua ăn được), `flag` (royal không đi được).
  - Khác: `shade` (dịch chuyển), `trickster` (đổi chỗ), `jester` (bắt chước), `nightmare` (Hậu + Nightrider), `cavalier`, `spearman`.
- Biến thể dùng các quân này: `checkers-10`, `beasts-10`, `builders-fog`, `necropolis-fog`, `flag-fog`, `legends-12`, `forest-fog`, `marsh-fog`, `race-fog`, `sanctum-10` (bảng ở `docs/rules/game.md`).
- Test: bảng bàn trống `EMPTY_BOARD` thêm 45 dòng (đếm bằng script độc lập), `tests/mechanics.rs` (jump, leaves_tile), FSF: 13 quân mới dịch được (136 / 226).

## Cách Claude hiểu (đổi được)

| Chỗ | Đã chọn | Lý do |
|---|---|---|
| Cờ đam | Không bắt buộc ăn, mỗi nước ăn một quân (không ăn liên tiếp) | Bắt buộc ăn cần luật mới ở cấp ván; ăn liên tiếp làm được sau bằng lượt nhiều nước. **Đã đổi** theo yêu cầu của user: roadmap 12 thêm cả hai luật, `checkers-10` bật cả hai |
| `checkers-10` có Vua | Mỗi bên có một Vua (royal), thắng khi bắt Vua | Game cần quân royal; ăn hết quân đam là một luật thắng mới |
| `bowman` | Không phong cấp | Nó ăn xong lùi về, không phải quân tốt |
| `totem`, `scarecrow` | Có dữ liệu, chưa nằm trong biến thể nào | Totem cho tốt đi như Xe làm `marsh-fog` hết ván sau khoảng 6 nước |
| Frost Giant ở `legends-12` | Đứng cạnh quân mình từ đầu ván (đóng băng cả quân mình) | Đúng luật đóng băng sẵn có (cả hai phe) |
| `leaves_tile` trong sương | Ô mới công khai | Bản đồ luôn công khai |

## Để lại

- ~~Bắt buộc ăn và ăn liên tiếp của cờ đam~~ (xong ở roadmap 12); luật thắng "ăn hết quân" (cờ đam thật).
- Hình vẽ riêng cho quân mới (hiện là token 2 chữ theo `glyph`).
