# Roadmap 30 — nhật ký

Cờ Tư Lệnh ghép với cách chơi khác (bàn `commander`: sương, mai phục, rừng, địa hình, bẫy, cổng, luật ghép), bot biết điểm lượt đi, nghĩ ngắn trong sương tốt hơn, tính Tư lệnh hở

Đặc tả và việc để lại: [docs/roadmap/30-co-tu-lenh-ghep-luat.md](../roadmap/30-co-tu-lenh-ghep-luat.md).

## Nhật ký

- **Roadmap 30 — Cờ Tư Lệnh ghép với cách chơi khác** (22/12/2026, user yêu cầu "làm nốt các việc còn thiếu/còn lại/chưa làm đi", không cần chốt; làm trên bản sao trong lúc roadmap 29 chạy, gộp sau), giao thức v26:
  - **Bàn `commander`** trong "Bàn của cờ khác": Cờ Tư Lệnh với sương, mai phục, rừng, địa hình, vật thể (không kho báu), bẫy, cổng dời chỗ, hết nước là thua, tuyệt chủng, bắt buộc ăn, chiếu n lần. Quân giữ nguyên (chỉ loại cờ cổ điển); ô của cách chơi nằm trên đất liền (`over`).
  - **Core**: quân hiệp đồng đi qua cổng, bùn, bẫy, bom, băng, thánh địa, dòng chảy, sự kiện địa hình; nhóm quân mai phục và trốn trong rừng (trừ nhóm có Tư lệnh), va chạm với quân ẩn, súng ẩn bắn thì lộ.
  - **Bot**: lượt về của trận hai lượt chơi cho tổng điểm (`PlayerView.earlier_points`); nghĩ rất ngắn trong sương giữ các nước đã chấm (máy bận: 90,0% so với 81,9% trước `greedy`); lượng giá Tư lệnh hở (57,7% so với bản không có khi không sương, ngang trong sương). Tính nước trả lời khi lượt còn dở ở `dungeon-12`, `chu-shogi`: không mạnh hơn, giữ chỉ cho Cờ Tư Lệnh.
  - → `docs/roadmap/30-co-tu-lenh-ghep-luat.md`

## Quyết định

- **Roadmap 30, cách làm** (22/12/2026): bàn của cờ có luật hiệp đồng giữ quân của nó (`Sources::keeps_its_pieces`): chỉ loại cờ `classic`, không bộ quân, cấm quân, thế cờ. Ô do cách chơi rải lên bàn của cờ khác chỉ đặt trên loại ô nhiều nhất trong các ô trống ở giữa và nằm trên nó (`VariantDef.over`; ô mất thì trở lại ô bên dưới, `Variant::bare`). Va chạm của nước hiệp đồng nằm ở `GameState::meet_truth`: tìm đúng nước đó trên bàn thật trước, không có thì dừng trước quân ẩn đầu tiên trên đường. Điểm lượt đi chỉ vào view ở lượt về, do host điền; `view_for` để trống.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 30 (22/12/2026, sau khi gộp vào repo đã có roadmap 29):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước (lần cuối, sau khi sửa e2e: 274 giây): 882 test Rust (gồm 85 test sinh type; thêm 26 test `corps_map.rs`, 5 test `commander_board.rs`, 1 test bot), không test nào bị bỏ qua, `tsc` sạch, 252 test vitest |
| `npm run host:smoke` | qua (giao thức 26) |
| `npm run e2e` | qua cả `smoke.mjs`, `club.mjs` và `online.mjs` (84 bước, 120 ảnh); bước mới: Cờ Tư Lệnh với Rừng trên bàn `commander` (thẻ bộ quân, thế cờ bị khóa; 24 ô biển; một cặp ô rừng trên đất liền). Lần đầu hỏng vì test đòi ít nhất 4 ô rừng, mà Rừng phủ 10% đất liền trống ở giữa, luôn ra 2 ô trên bàn này (đếm 40 seed): sửa ngưỡng của test. Đã xem `66-commander-board-prepare.png`, `67-commander-forest.png` (rừng ở i5, i8) |
| Bot | `commander-fog` nghĩ ngắn: 90,0% so với 81,9% trước `greedy` khi máy bận (160 ván); Tư lệnh hở: 57,7% không sương (240 ván), 51,7% trong sương (120 ván); `stop_turn` ở `dungeon-12` 48,1%, `chu-shogi` 40,0% (không bật). Số đầy đủ ở `docs/rules/bots.md` |
| `npm run dist` | sau khi roadmap 31 gộp xong (22/12/2026, 10:38): `app/dist/FogChess-0.1.0-portable.exe`, 107,3 MB, host release giao thức 27, có Fairy-Stockfish |

## Cách hiểu của Claude (đổi được)

- **Roadmap 30, cách hiểu của Claude** (đổi được; `docs/roadmap/30-co-tu-lenh-ghep-luat.md`):
  - Bàn Cờ Tư Lệnh chỉ nhận luật không đổi quân; không có kho báu (nó biến quân thành quân khác).
  - Nhóm có Tư lệnh không mai phục và không trốn trong rừng được.
  - Va chạm theo luật mai phục chung: dừng ở ô cuối trước quân ẩn; phát bắn gặp quân ẩn trên đường thì không bắn.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 30 bằng tay**: Cờ Tư Lệnh với Sương mù + Mai phục, với Rừng, với Địa hình + Bẫy; trận hai lượt `commander-total` với bot (lượt về bot có chơi cho tổng điểm không).
