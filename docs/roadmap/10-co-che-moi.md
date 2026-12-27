# 10 — Cơ chế và lối chơi mới

**XONG (16/12/2026).** Luật đã cài mô tả ở `docs/rules/map.md` (mục "Ô hiệu ứng", cổng một chiều), `docs/rules/game.md` (đích, atomic, bảng biến thể), `docs/rules/fog.md`, `docs/rules/ambush.md` (quân trong rừng); con số test ở `docs/dev/testing.md` (`tests/mechanics.rs`). File này giữ yêu cầu, những gì đã làm, cách Claude hiểu những chỗ yêu cầu không nói rõ, và việc để lại.

## Yêu cầu của user (16/12/2026)

> làm thêm cho tôi thật nhiều cơ chế/lối chơi (như fog, portal, ...) cho game đa dạng cho tôi

Không có câu hỏi CẦN CHỐT: mọi cơ chế dưới đây là dữ liệu (loại ô, field của biến thể), đi cùng luật sẵn có (sương, mai phục, bản đồ), và biến thể cũ không đổi. Những chỗ phải chọn cách hiểu được ghi ở bảng cuối, user đổi được.

## Đã làm

**Loại ô mới (13, tổng 18)**, mỗi hiệu ứng là một field của `data/tiles/<id>.toml`:

| Ô | Field | Lối chơi |
|---|---|---|
| Rừng `forest` | `conceals` | Quân không royal đứng trong rừng bị che như quân mai phục, trừ khi bị dò ra; cần sương |
| Tháp canh `watchtower` | `sight = 3` | Quân đứng trên tháp nhìn xa 3 ô |
| Thánh địa `sanctuary` | `sanctuary` | Quân không royal đứng đây không bị ăn (vẫn chết vì nổ) |
| Bùn `mud` | `slows` | Quân đứng trong bùn chỉ đi 1 ô |
| Dòng chảy `current_*` (4 hướng) | `drift` | Cuối lượt, quân của bên vừa đi trôi 1 ô |
| Kho báu `treasure`, đền thiêng `shrine` | `transforms_to` | Quân đầu tiên tới thành Rồng, Hậu; ô biến mất |
| Cần gạt `lever`, cửa `gate` / `gate_open` | `switch`, `flips_to` | Dừng trên cần gạt thì mọi cửa đóng/mở, quân trong cửa vừa đóng bị đẩy ra |

Sông (`water`) nay cho cả quân `swimming` đi xuyên qua.

**Luật mới của biến thể**: cổng một chiều (`one_way_portals`); luật thắng bằng **đích** (`[goal]`: vua đồi, đua sang bên kia); **atomic** (`atomic = n`: mỗi lần ăn quân gây nổ).

**Biến thể mới** (cùng roadmap 11, tổng 37): `atomic`, `hill`, `hill-fog`, `race-fog`, `forest-fog`, `sanctum-10`, `marsh-fog`, `labyrinth-12`, `necropolis-fog`, `flag-fog`, `builders-fog`, `checkers-10`, `legends-12`, `beasts-10`. Bảng ở `docs/rules/game.md`.

**Code**: `tile.rs` (field và validate), `variant.rs` (resolve, `Goal`, cổng một chiều, `map_may_change`), `terrain.rs` (dòng chảy, `flip`), `game.rs` (`tile_effects`, nổ atomic, `goal_reached`, `WinReason::Goal`), `movegen.rs` (bùn, thánh địa trong `immune`), `ambush.rs` (`is_covered`, `is_secretive`), `view.rs` (tầm nhìn của tháp, quân trong rừng bị dò ra). Bot: khóa bảng chuyển vị tính lưới ô khi bản đồ đổi được, `belief.rs` giải thích lần chặn bằng thánh địa. FSF từ chối `[goal]` và `atomic` kèm lý do. Giao thức **v10**. Giao diện: màu và hình cho 13 ô, mũi tên dòng chảy xoay theo bàn, viền vàng cho đích, vòng nét đứt cho đầu ra cổng một chiều, chú giải bằng chữ cho mọi hiệu ứng, lý do thắng "tới đích". `chess-data` kiểm thêm tham chiếu giữa các file (kho báu → quân, cửa → ô).

**Test**: `crates/core/tests/mechanics.rs` (32 test, cả roadmap 11), cập nhật `catalog.rs`, `host.rs`, `brains.rs`, FSF, vitest, `host:smoke`.

## Cách Claude hiểu (đổi được)

| Chỗ | Đã chọn | Lý do |
|---|---|---|
| Dòng chảy trôi quân của ai | Chỉ của bên vừa đi, cuối lượt của bên đó | Trôi là một phần nước đi của chính mình: tính trước được, và không đẩy quân đối thủ đi trong lúc họ chưa đi |
| Rừng che vua? | Không | Mất vua mà không biết vì sao thì không chơi được |
| Đụng phải quân trong rừng | Nó vẫn bị che nếu không ai dò ra (không có cờ `hidden` để "lộ" lâu dài) | Rừng là chỗ đứng, không phải trạng thái của quân |
| Kho báu, cửa, ô quân để lại trong sương | Công khai (bản đồ luôn công khai) | Giữ quy tắc "bản đồ công khai"; hệ quả: thấy kho báu mất là biết có quân ở đó |
| Atomic | Mọi quân trong bán kính chết, cả tốt, cả quân vừa ăn; chỉ quân `bomb_proof` sống | Cùng luật với ô bom sẵn có; khác cờ nguyên tử của lichess (tốt không nổ) |
| Đích xét bên nào trước | Bên vừa đi trước | Như mọi luật thắng khác của game |
| Đích ở `checkmate` | Xét trước chiếu hết | Vua lên đồi là thắng ngay |
| Cần gạt với `checkmate` | Không cho | Mở cửa có thể làm lộ vua; luật chiếu không xét trước được |

## Để lại

- Bot `greedy` không biết luật đích (thắng `random` 43% ở `hill`); `alphabeta` biết qua tìm kiếm nhưng lượng giá không thưởng việc tới gần đích.
- FSF: dịch `hill` sang `flagPiece`/`flagRegion`, `atomic` sang `blastOnCapture` (cần kiểm luật khớp core).
- Ô kích hoạt theo lượt (bẫy dùng một lần, ô dịch chuyển ngẫu nhiên theo seed), cổng đổi chỗ: ghi ở `README.md`, "Ý tưởng chưa xếp lịch".
- e2e chưa có ảnh của các ô mới.
