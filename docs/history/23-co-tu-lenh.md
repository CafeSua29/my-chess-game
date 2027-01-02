# Roadmap 23 — nhật ký

Cờ Tư Lệnh: 21 quân họ `commander`, biến thể `commander-chess`, `commander-fog`; quân chở quân, bắn không rời chỗ, phòng không, anh hùng, mất một binh chủng là thua

Đặc tả và việc để lại: [docs/roadmap/23-co-tu-lenh.md](../roadmap/23-co-tu-lenh.md).

## Nhật ký

- **Roadmap 23 — Cờ Tư Lệnh** (21/12/2026, user yêu cầu "thêm các quân cờ và 1 luật chơi nữa từ Cờ Tư Lệnh Việt Nam", không cần chốt), giao thức v18:
  - 21 quân họ `commander` (11 quân, 10 anh hùng), ô `sea`, `ground`, biến thể `commander-chess` và `commander-fog` (bàn 11x12).
  - Luật mới đều là dữ liệu: quân chở quân và đổ từng quân trong một lượt (`carries`, `Move.unit`), bắn không rời chỗ (`remote`, `*fire`), phòng không (`flak`, `airborne`), anh hùng (`hero`), mất một binh chủng là thua (`[[losses]]`). Code ở `crates/core/src/corps.rs`; luật khác bị từ chối khi ghép cùng.
  - Bot chơi được cả hai biến thể (`alphabeta` thắng `greedy` 100% không sương, 62,5% trong sương); FSF từ chối kèm lý do.
  - Giao diện: hình binh chủng, quân được chở, dấu ngắm, hộp chọn quân đi, biển và sông, chữ cho mọi luật, mục trong Hướng dẫn.
  - Sửa kèm: vạch sông mất ở ô tô sáng (cả cờ tướng); e2e "mất quân trong sương" hỏng ngẫu nhiên 14/400 seed (bot không đổi: bản trước cho kết quả y hệt trên 400 seed), nay đặt seed; họ quân `hex` trong thư viện có tên ("Cờ lục giác").
  - → `docs/roadmap/23-co-tu-lenh.md`

## Quyết định

- **Roadmap 23, cách làm** (21/12/2026): quân được chở nằm trong `Piece.cargo`, nên một ô vẫn có tối đa một `Piece`. Biến thể có luật hiệp đồng dùng bộ đi riêng (`corps.rs`) và từ chối mọi luật, kỹ năng khác thay vì làm nửa vời. Thế ban đầu theo biên bản ván của tác giả (các nguồn khác nhau). Mỗi anh hùng là một loại quân riêng, không phải cờ trên quân, nên giao diện, FEN và bot không cần biết gì thêm. Phòng không chưa thấy: nước vẫn được mời, súng bắn lúc `apply`, chủ súng không được báo.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 23 (21/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 597 giây: 656 test Rust, 63 file type sinh tự động khớp, `tsc` sạch, 178 test vitest |
| `npm run host:smoke` | qua (giao thức 18, 64 biến thể, 343 quân) |
| `npm run e2e` | qua cả `smoke.mjs` và `online.mjs`, 162 giây kể cả build; đã xem ảnh 55–59 và ảnh thư viện |
| Bot và perft | `chess-cli selfplay`, `perft` bản release; số ở `docs/rules/bots.md`. Perft `commander-chess`: 116, 13 460, 1 579 700 |

## Cách hiểu của Claude (đổi được)

- **Roadmap 23, cách hiểu của Claude** (đổi được; `docs/roadmap/23-co-tu-lenh.md`, luật đầy đủ ở `docs/rules/commander.md`, mục "Cờ Tư Lệnh"):
  - Thế ban đầu: Pháo ở d3, j3, Cao xạ ở e4, i4, Không quân ở e2, i2 (theo biên bản ván của tác giả). Bộ cờ của bạn xếp khác thì sửa `setup` trong `data/variants/commander-*.toml`.
  - Tư lệnh được đi vào ô đang bị tấn công (và bị bắt): không có "vùng kiểm soát".
  - Trong sương, chủ súng không được báo khi súng của mình bắn rơi máy bay.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 23 bằng tay**: `commander-chess` (chở quân, đổ quân, ném bom), `commander-fog`.
