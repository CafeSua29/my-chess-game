# Roadmap 40 — nhật ký

Các việc còn lại: chỉnh lịch dời cổng; `[scatter]` rải cổng và ô biến đổi (`scattered-gates`, `scattered-gates-hex`); sông trên bàn 9 hàng; 6 bàn bát giác, kim cương, vành khuyên; quân có kỹ năng, Pháo, Tốt của cờ khác trên bàn Cờ Tư Lệnh; Fairy-Stockfish phân tích sau ván

Đặc tả và việc để lại: [docs/roadmap/40-viec-con-lai-4.md](../roadmap/40-viec-con-lai-4.md).

## Nhật ký

- **Roadmap 40 — các việc còn lại, đợt 4** (24/12/2026, user yêu cầu "làm nốt các việc còn thiếu/còn lại/chưa làm đi", không cần chốt), giao thức v34, file lưu `version` 11, PGN `Edition` 40:
  - Cách chơi "Cổng dời chỗ" chỉnh được số chỗ và nhịp dời. `[scatter]` rải cả cổng, chỗ cổng dời tới và ô sẽ biến đổi; biến thể mới `scattered-gates`, `scattered-gates-hex`. Bàn shogi có Sông.
  - 6 bàn mới: `octagon-10`, `octagon-14`, `diamond-12`, `diamond-16`, `ring-12`, `ring-14`.
  - Bàn Cờ Tư Lệnh nhận quân có cách riêng của cờ khác (Pháo, Mã cờ tướng, Tốt phong cấp, quân có kỹ năng) và loại cờ `legion`; bot nhớ được chúng trong sương.
  - Fairy-Stockfish chấm ván sau trận ở biến thể nó chơi được; giao diện nói máy nào chấm.
  - Ván cũ không đổi: 24 336 tổ hợp chế độ, bàn cũ, biến thể, seed ra giống hệt bản trước; khác duy nhất là Sông trên bàn shogi, trước đây bị từ chối.
  - Lỗi cũ tìm ra, đã sửa: danh sách nước viết quân ăn mà đứng yên như chưa ăn gì (`Nd3` thay vì `Nxe5`); tọa độ quanh bàn bị cắt góc thiếu tên hàng, cột, và sai với người ngồi hai bên của bàn bốn người.
  - → `docs/roadmap/40-viec-con-lai-4.md`

## Quyết định

- **Roadmap 40, cách làm** (24/12/2026): quân có cách riêng trên bàn Cờ Tư Lệnh không dạy cho `corps.rs`, mà đi bằng `movegen` như ở cờ của nó (`Variant::moves_as_a_unit`); `corps.rs` chỉ học những gì chúng làm với một nhóm quân. Túi quân cũ nằm sau `Choices.legacy_guests`. Hình bàn mới là lưới ô vuông có ô `void`, không phải `Geometry` mới, nên mọi luật có sẵn. Seed của `[[scatter.events]]` chỉ chọn chỗ, lịch ở trong file. Máy phân tích chọn một lần cho cả ván, giới hạn bằng nút, và quên hết trước mỗi thế.

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 40 (24/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | qua cả 7 bước trong 527 giây: 996 test Rust, 93 test sinh type, không test nào bị bỏ qua, 277 test vitest |
| `npm run host:smoke` | qua (giao thức 34, file lưu phiên bản 11) |
| e2e | qua `smoke.mjs`, `boards.mjs`, `club.mjs`, `online.mjs`: 104 bước. Ảnh đã xem: `boards/09`, `11`, `12`, `13`, `15`, `16`, `17`, `19`, `20`, `22`, `23`, `24`, `club/18`, `65-four-two-people`, `online-09` |
| So với bản trước | 24 336 tổ hợp chế độ, bàn cũ, biến thể, seed ra giống hệt; khác duy nhất là 24 tổ hợp có Sông trên bàn shogi, trước đây bị từ chối |
| `npm run dist` | qua: `app/dist/FogChess-0.1.0-portable.exe`, 107,6 MB (chưa mở thử bản đóng gói) |

## Cách hiểu của Claude (đổi được)

- **Roadmap 40, cách hiểu của Claude** (đổi được; `docs/roadmap/40-viec-con-lai-4.md`):
  - "Vành khuyên" là bàn ô vuông có lỗ ở giữa, không phải bàn tròn thật. Tốt đứng trước lỗ không phong cấp, phải ăn chéo để đi vòng.
  - Quân có kỹ năng, Pháo, Tốt trên bàn Cờ Tư Lệnh không lên xe, tàu, máy bay. Tắc kè, quân lây, quân thu phục và vài loại tương tự vẫn không vào bàn này.
  - Tắt lựa chọn thì cổng dời như trước: 4 chỗ, mỗi 10 ply.

## Chơi thử bằng tay và việc chỉ user làm được

- **Chơi thử roadmap 40 bằng tay**: một ván trên `Vành khuyên 12` và một ván bốn người trên `Kim cương 16`; `scattered-gates` hai lần với seed khác nhau; bàn Cờ Tư Lệnh với "Quân đoàn"; phân tích một ván cờ vua và một ván cờ tướng.
