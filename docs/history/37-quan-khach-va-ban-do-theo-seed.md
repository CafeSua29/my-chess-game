# Roadmap 37 — nhật ký

Quân của cờ khác đánh trên bàn Cờ Tư Lệnh (`custom`, `arcane`, `eastern`, `uneven`, bộ quân, thế cờ); `[scatter]` cho mọi số người, mọi hình bàn, cùng sự kiện địa hình và cổng dời chỗ

Đặc tả và việc để lại: [docs/roadmap/37-quan-khach-va-ban-do-theo-seed.md](../roadmap/37-quan-khach-va-ban-do-theo-seed.md).

## Nhật ký

- **Roadmap 37 — quân khách trên bàn Cờ Tư Lệnh, `[scatter]` cho mọi bàn** (23/12/2026, user yêu cầu "ok tiếp tục đi", không cần chốt; roadmap 36 do phiên khác làm sau). Không đổi giao thức và file lưu:
  - **Bàn Cờ Tư Lệnh** ghép được loại cờ `custom`, `arcane`, `eastern`, trộn chúng và `uneven`; bộ quân, cấm quân, thế cờ nhận thêm quân của cờ khác chỉ nhảy và trượt. Chúng đánh như quân bộ, máy bay hay tàu tùy quân (`VariantDef.enlisted`), thế chỗ Bộ binh, Dân quân, Xe tăng, Pháo binh.
  - **`[scatter]`** rải được cho mọi số người, bàn chữ thập, lục giác, Tam Quốc, cùng sự kiện địa hình và cổng dời chỗ; ba biến thể mới `scattered-cross` (4 người), `scattered-hex` (3 người), `scattered-quake`.
  - Lỗi cũ tìm ra khi xem ảnh, đã sửa: trên bàn lục giác, ô địa hình nằm ở ô "màu giữa" không có màu của nó, chỉ có họa tiết.
  - → `docs/roadmap/37-quan-khach-va-ban-do-theo-seed.md`

## Quyết định

- **Roadmap 37, cách làm** (23/12/2026): quân khách không sửa file quân: `PieceDef::enlisted` suy binh chủng từ tag và giá lúc dựng biến thể. Bàn nêu quân nào nhường chỗ (`BoardDef.stand_ins`); quân bốc ra bắn được ngay nước đầu thì bị loại và bốc lại. `[scatter]` cho hai người trên bàn vuông giữ đường cũ, để ván đã lưu ra đúng bản đồ cũ; mọi bàn khác đi `scatter::shared_floor`.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 37 (23/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 17 phút (máy đang bận): 905 test Rust (Fairy-Stockfish bắt buộc, không test nào bị bỏ qua) và 88 test sinh type (bảng của roadmap 35 cộng hai số này thành 983, nay là 993), 266 test vitest, type giao thức đồng bộ |
| `npm run host:smoke` | qua (giao thức 31, 77 biến thể) |
| `npm run e2e` | qua `smoke.mjs`, `club.mjs`, `online.mjs`: 91 bước, 141 ảnh. Ảnh mới đã xem: `67b-commander-guests.png`, `67c-scattered-cross.png`, `67d-scattered-hex.png`. Sau khi sửa màu ô lục giác (chỉ CSS và e2e) đã chạy lại `smoke.mjs` và vitest: qua |
| `npm run dist` | chưa chạy lại sau roadmap 35 |

## Cách hiểu của Claude (đổi được)

- **Roadmap 37, cách hiểu của Claude** (đổi được; `docs/roadmap/37-quan-khach-va-ban-do-theo-seed.md`):
  - Quân của cờ khác chỉ thế chỗ Bộ binh, Dân quân, Xe tăng, Pháo binh (7 quân mỗi bên); tàu, máy bay, phòng không, công binh, sở chỉ huy và Tư lệnh ở lại.
  - Quân giá tới 350 (Mã, Tượng…) nhẹ như bộ binh, lên được xe, máy bay, tàu; quân nặng hơn thì không.
  - ~~Loại cờ "Quân đoàn" (`legion`) bị từ chối trên bàn này, vì quân nào của họ đó cũng có kỹ năng mà luật hiệp đồng không biết.~~ Xong ở roadmap 40.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 37 bằng tay**: bàn Cờ Tư Lệnh với "Quân tùy biến", rồi với "Hai bên khác quân"; `scattered-cross`, `scattered-hex`, `scattered-quake` hai lần với seed khác nhau.
