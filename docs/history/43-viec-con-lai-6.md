# Roadmap 43 — nhật ký

Các việc còn lại: hai luật cờ Byzantine; mọi kiểu nước và kỹ năng trên bàn tròn; thách đấu; mùa giải; Fairy-Stockfish trong sương có bản đồ đã thử, không dùng

Đặc tả và việc để lại: [docs/roadmap/43-viec-con-lai-6.md](../roadmap/43-viec-con-lai-6.md).

## Nhật ký

- **Roadmap 43 — các việc còn lại, đợt 6** (24–25/12/2026, user yêu cầu "làm nốt các việc để lại của roadmap 41, 42 đi", không cần chốt), giao thức v36, file lưu `version` 12, PGN `Edition` 43:
  - Cờ Byzantine đủ luật: chỉ còn Vua là thua; hai Tốt của đối thủ chặn đầu nhau thì nhấc được cả hai mà không mất lượt.
  - Bàn tròn nhận mọi kiểu nước và mọi kỹ năng, nên quân nào cũng ghép được vào đó.
  - Đã thử cho Fairy-Stockfish chấm bàn đoán ở biến thể có sương kèm bản đồ hay mai phục: đo lại bằng ván mới thì không hơn `alphabeta` (`river-10` 51,7%, `rocks-fog` 48,9%, 180 ván mỗi cái), nên không dùng. Bot `fsf` vẫn chơi 6 biến thể trong sương.
  - Thách đấu một người trên bảng xếp hạng; mùa giải theo quý (điểm không đặt lại).
  - Lỗi cũ tìm ra: test sao lưu tài khoản có lúc quá hạn khi máy bận; đã tách làm hai, hạn giờ giữ nguyên.
  - → `docs/roadmap/43-viec-con-lai-6.md`

## Quyết định

- **Roadmap 43, cách làm** (25/12/2026): nước nhiều bước trên bàn tròn đi qua `Variant::stride`, giữ hướng khi tia qua tâm; test trải bàn tròn thành dải phẳng để tính lại bằng tay. Hai luật Byzantine là field của biến thể, việc nhấc Tốt là hành động trong một lượt còn dở. Thách đấu dùng lại đường ghép trận (cửa, thư kín, hẹn), nên không có đường mở ván thứ hai. Mùa giải suy từ ngày trong thỏa thuận đã ký, không thêm tin nào lên broker. Thử nhiều cách cùng lúc thì cách cao nhất phải **đo lại bằng ván khác** mới được tin: `river-10` 62,5% ở vòng đầu chỉ còn 51,7%.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 43 (25/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 2 131 giây (máy đang chạy nhiều việc khác): 1 040 test Rust, 93 test sinh type, không test nào bị bỏ qua, 377 test vitest |
| `npm run host:smoke` | qua (giao thức 36, 82 biến thể) |
| e2e | qua `smoke.mjs` (63 bước), `club.mjs` (11), `boards.mjs` (14), `online.mjs` (21), `ladder.mjs` (12). Ảnh đã xem: `ladder-04`, `07`, `08`, `09`, `10`, `boards/33`, `34`, `35`. Lần chạy đầu `smoke` quá hạn 240 giây khi chạy cạnh bài khác; chạy riêng thì qua nhưng cũng mất khoảng 240 giây, tức **sát hạn**. `ladder` hỏng một lần vì test đọc bảng xếp hạng trước khi thẻ mới tới; đã cho test chờ |
| Fairy-Stockfish trong sương có bản đồ hay mai phục | 840 ván vòng đầu, 360 ván đo lại: không hơn (`docs/rules/bots.md`) |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,7 MB (chưa mở thử bản đóng gói) |

## Cách hiểu của Claude (đổi được)

- **Roadmap 43, cách hiểu của Claude** (đổi được; `docs/roadmap/43-viec-con-lai-6.md`):
  - Nhấc hai Tốt chặn đầu nhau là quyền, không bắt buộc, và không tính là nước đi. Bên chỉ còn Vua có một lượt để ăn nốt quân cuối của bên kia; ăn được thì hòa.
  - Một mùa là một quý theo giờ UTC; điểm không đặt lại.
  - Mặc định ai cũng thách được bạn khi bạn đang mở trang Xếp hạng hay đang tìm trận; đổi trong mục Tài khoản.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 43 bằng tay**: một ván `byzantine`; một ván bàn tròn với "Quân đoàn"; hai máy cùng mở trang "Xếp hạng", một bên bấm "Thách đấu" cạnh tên bên kia.
