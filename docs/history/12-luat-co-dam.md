# Roadmap 12 — nhật ký

Luật cờ đam: bắt buộc ăn (`forced_capture`), ăn liên tiếp (`chain_captures`)

Đặc tả và việc để lại: [docs/roadmap/12-luat-co-dam.md](../roadmap/12-luat-co-dam.md).

## Nhật ký

- **Roadmap 12 — luật cờ đam** (16/12/2026, user yêu cầu "luật cờ đam đúng: bắt buộc ăn, ăn liên tiếp"): field biến thể `forced_capture` (có nước ăn thì chỉ còn nước ăn, chỉ tính quân bên đi thấy) và `chain_captures` (quân vừa nhảy ăn bằng `jump` còn ăn được thì phải ăn tiếp; dựng trên lượt nhiều nước, `Pending.chain`); `checkers-10` bật cả hai. Giao thức vẫn v10 (thêm `VariantInfo.forced_capture`, `chain_captures`, `Continuation.chain`). Giao diện: chú giải và dòng trạng thái "phải nhảy ăn tiếp". FSF từ chối kèm lý do. `alphabeta` thắng `greedy` 10–0 trên `checkers-10`. 10 test core mới (gồm test không rò rỉ), 1 test host. → `docs/roadmap/12-luat-co-dam.md`

## Quyết định

- **Giao thức giữ v10 cho roadmap 12**: v10 làm cùng ngày và chưa được commit, nên ba field mới (`VariantInfo.forced_capture`, `chain_captures`, `Continuation.chain`) gộp vào v10 thay vì tăng lên v11. Sau khi user commit v10, field mới trên đường host ↔ giao diện thì tăng phiên bản như thường.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 12 (16/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (276 s): 364 test Rust (FSF bắt buộc chạy), 88 test vitest, 40 file type đồng bộ |
| `npm run host:smoke` | pass; giao thức 10, `checkers-10` có `forced_capture` và `chain_captures`, `atomic` không có |
| `npm run e2e` | pass: `smoke.mjs` (thêm bước chú giải `checkers-10`), `online.mjs` |
| `selfplay --variant checkers-10 --a alphabeta --b greedy --games 10` | +10 −0 =0, 51,3 ply trung bình |

## Cách hiểu của Claude (đổi được)

- **Roadmap 12, cách hiểu của Claude** (đổi được; bảng ở `docs/roadmap/12-luat-co-dam.md`): nhiều cách ăn thì chọn tùy ý (không có luật "phải ăn nhiều quân nhất"); Vua cờ vua cũng bị bắt buộc ăn; quân bị ăn biến mất ngay sau từng bước nhảy; quân đam lên hàng cuối giữa chuỗi thì thành Đam vương và hết lượt (luật cờ đam Anh); chuỗi chỉ nối các nước `jump`. Cờ đam không Vua (thắng khi đối thủ hết quân/hết nước) chưa làm, ghi ở "Ý tưởng chưa xếp lịch".
