# Roadmap 34 — nhật ký

Bản đồ ở chỗ ngẫu nhiên trên cả bàn, không đối xứng; rà các cách chơi đụng nhau; giải thích ô và vật thể trên bàn; cách chơi 3–7 hàng quân, hàng Tốt ngẫu nhiên

Đặc tả và việc để lại: [docs/roadmap/34-ban-do-ngau-nhien-va-luat-khong-dung-nhau.md](../roadmap/34-ban-do-ngau-nhien-va-luat-khong-dung-nhau.md).

## Nhật ký

- **Roadmap 34 — bản đồ ngẫu nhiên, luật không đụng nhau, giải thích ô, số hàng quân, hàng Tốt ngẫu nhiên** (22/12/2026, user chơi thử rồi yêu cầu, không cần chốt), giao thức v30, file lưu `version` 7:
  - **Bản đồ**: địa hình, vật thể, cổng, sông của ván ghép (mọi bàn) và của `[scatter]` rơi vào chỗ ngẫu nhiên trên cả bàn, không có ảnh gương (`crates/core/src/lay.rs`); mỗi bên vẫn đủ số ô như nhau; không ai ăn được quân qua cổng ở nước đầu (không đạt thì vẽ lại). Ván lưu và PGN cũ giữ bản đồ đối xứng (`legacy_maps`, header PGN `Edition`).
  - **Luật đụng nhau**: rà mọi cặp, mỗi cặp có lý do; "Hai bên khác quân" với "Xáo hàng sau" (chỗ user gặp), nguyên tử với đổi phe, Benedict với `arcane`/`legion`; phần đã có sẵn trong phần khác thì tự đánh dấu; cách chơi bốc quân khóa bộ quân tự xếp và ngược lại; ván mới bị host từ chối (`check_offered`), ván lưu cũ vẫn nạp.
  - **Giải thích**: rê chuột hay chạm giữ một ô, khung "Trên bàn có gì" cạnh bàn, chú giải và thẻ cách chơi kể từng loại ô.
  - **Cách chơi mới**: `ranks3` … `ranks7` (3 tới 7 hàng quân, hàng đầu là Tốt), `front` (hàng Tốt bốc quân yếu).
  - Nạp dữ liệu: thêm cách chơi làm số lần ghép thử tăng gần gấp đôi, nên `chess-data` nay kiểm trên mọi nhân CPU và mỗi ván chỉ dựng một lần: khoảng 0,6 giây (trước roadmap 34 là 0,47 giây).
  - Lỗi tìm ra khi chạy e2e: số ô địa hình lẻ làm một bên hơn một ô (bàn 10×10), nay làm tròn cho hai bên bằng nhau.
  - → `docs/roadmap/34-ban-do-ngau-nhien-va-luat-khong-dung-nhau.md`

## Quyết định

- **Roadmap 34, cách làm** (22/12/2026): bản đồ có luồng ngẫu nhiên riêng và được vẽ sau khi bốc quân, nên cùng seed thì quân giống nhau dù bản đồ đổi. "Công bằng" nghĩa là bằng nhau về số lượng, không về chỗ; thế đầu cho ai lợi ngay thì bốc lại (`starts_fairly`), nên ván vẫn là hàm của seed. Đụng nhau có hai loại: cứng (không ghép được) và mềm (triệt tiêu nhau): cặp mềm chỉ chặn ván mới, vì ván lưu cũ có thể đã dùng. Bản đồ vẽ tay của biến thể có sẵn không đổi.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 34 (22/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (581 s): 946 test Rust (FSF bắt buộc chạy), 265 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | pass; giao thức 30, 35 phần chế độ, xung đột kèm lý do, `custom+shuffle+uneven` bị từ chối |
| `npm run e2e` | pass: `smoke.mjs` (thêm ảnh `70`–`75`, đã xem: thẻ bị khóa kèm lý do, thẻ số hàng quân, bàn 12×12 ba hàng quân với hàng đầu bốc thăm, khung "Trên bàn có gì", lời giải thích của bom và cổng, chú giải), `club.mjs`, `online.mjs` |
| `npm run dist` | `app/dist/FogChess-0.1.0-portable.exe`, 107,4 MB (chưa mở thử bản đóng gói) |

## Cách hiểu của Claude (đổi được)

- **Roadmap 34, cách hiểu của Claude** (đổi được; `docs/roadmap/34-ban-do-ngau-nhien-va-luat-khong-dung-nhau.md`):
  - "Đừng đặt giữa bàn" là đừng **chỉ** đặt giữa bàn: ô nào cũng có thể có đồ, kể cả ở giữa. Thứ chặn, giữ hay giết quân không nằm dưới chân quân và không kề Vua lúc bắt đầu; hàng của Vua để trống cho nhập thành.
  - Mỗi bên vẫn có số ô bằng nhau, chỉ chỗ là khác nhau. Bản đồ vẽ tay của biến thể có sẵn giữ nguyên.
  - Hàng quân thêm vào có đủ quân như hàng sau, Hậu ở chỗ của Vua; luôn còn hai hàng trống ở giữa (8×8 tối đa 3 hàng, 16×16 tối đa 7). Từ roadmap 36 có cả trên các loại bàn khác.
  - Hàng Tốt ngẫu nhiên: quân yếu 60–260 điểm, hai bên giống nhau trừ khi bật "Hai bên khác quân".

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 34 bằng tay**: "Vật thể" + "Địa hình" vài ván liền, rê chuột lên từng loại ô; 3 hàng quân + Hàng Tốt ngẫu nhiên trên 12×12; mở một ván lưu cũ có địa hình.
