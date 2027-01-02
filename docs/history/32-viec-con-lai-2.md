# Roadmap 32 — nhật ký

Các việc còn lại: nhập thành Chess960, cờ tướng WXF có ba Tốt cùng cột, phân tích ván mấy người, đo bot thả quân và bot trong sương nhiều người

Đặc tả và việc để lại: [docs/roadmap/32-viec-con-lai-2.md](../roadmap/32-viec-con-lai-2.md).

## Nhật ký

- **Roadmap 32 — các việc còn lại** (22/12/2026, user yêu cầu "làm nốt các việc chưa làm đi", không cần chốt), giao thức v28, file lưu phiên bản 5:
  - **Nhập thành Chess960** cho cách chơi "Xáo hàng sau" và ván nhập từ thế Chess960: bấm Vua rồi bấm Xe của mình. Perft trùng số công bố, tập nước trùng Fairy-Stockfish.
  - **Cờ tướng WXF** có từ ba Tốt cùng cột; **phân tích ván** mấy người (biểu đồ một đường mỗi người); sửa lỗi chấm 0 điểm ở lượt chỉ có một nước.
  - **Bot**: trong sương với hơn hai người, tính quân sẽ bị ăn lại (37,7% so với 35,3%). Lượng giá "Vua hở" cho `crazyhouse`, `shogi` đo không hơn nên không dùng; `selfplay --opening N` để đo không bị lặp ván.
  - **Fairy-Stockfish** không có luật của `marseillais`, `rifle`, `circe`, `andernach`: giữ từ chối.
  - → `docs/roadmap/32-viec-con-lai-2.md`
- **Lỗi vitest "reading 'config'" tìm ra nguyên nhân** (17/12/2026): không phải cache mà là chữ hoa/thường của ổ đĩa trong đường dẫn tới `vitest.mjs` (`g:\` từ shell, `G:\` thật); `repoRoot` nay qua `fs.realpathSync.native`. → `.claude/rules/app.md`

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 32 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 452 giây: 904 test Rust (gồm cả test sinh type), không test nào bị bỏ qua, `tsc` sạch, 254 test vitest. Fairy-Stockfish bắt buộc (`FOG_CHESS_FSF_REQUIRED=1`). Sau đó chỉ sửa chữ trên thẻ quân Vua: chạy lại `tsc`, vitest: qua |
| `npm run host:smoke` | qua (giao thức 28, file lưu 5) |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs` (91 bước); bước mới: nhập thành Chess960 bằng chuột, phân tích ván bốn người. Đã xem ảnh `49-chess960.png`, `34b-analysis-four.png` |
| Bot | số đo ở `docs/rules/bots.md` |

## Cách hiểu của Claude (đổi được)

- **Roadmap 32, cách hiểu của Claude** (đổi được; `docs/roadmap/32-viec-con-lai-2.md`):
  - Nhập thành Chess960 viết và bấm là Vua đi vào ô của Xe mình, như lichess và chess.com. Trong sương, đường nhập thành có ô chưa thấy thì chưa nhập thành được.
  - Ván mấy người: điểm phân tích là phần hơn so với trung bình các đối thủ còn trong ván.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 32 bằng tay**: "Xáo hàng sau" với bot rồi nhập thành, "Xáo hàng sau" + "Sương mù", phân tích một ván Cờ Tam Quốc.
