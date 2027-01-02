# Roadmap 14 — nhật ký

Chế độ chơi × bàn × độ khó, mức "Bất công"

Đặc tả và việc để lại: [docs/roadmap/14-che-do-choi.md](../roadmap/14-che-do-choi.md).

## Nhật ký

- **Roadmap 14 — chế độ chơi, bàn, độ khó** (17/12/2026, user yêu cầu): 7 chế độ (`data/modes/`: cổ điển, quân tùy biến, sương mù, địa hình, vật thể, mai phục, hỗn loạn) × 5 bàn vuông (`data/boards/`: 8 tới 16), ghép thành biến thể theo seed bằng hàm thuần `chess_core::compose`; tab "Ván mới" thành 3 bước Chế độ → Bàn → Độ khó (thẻ mức có Elo ước lượng); mức 6 "Bất công" dùng bot mạnh nhất, trong sương là bot nhìn xuyên sương (`chess_brain::seer::Seer`, trait riêng, chỉ ván offline, giao diện không nói ra); phòng online chọn được chế độ và bàn; giao thức v11 (`ListModes`, `mode`/`board` trong `NewGame`, `OpenRoom`, file lưu). → `docs/roadmap/14-che-do-choi.md`

## Kiểm tra khi xong

Kiểm tra khi xong roadmap 13 + 14 (17/12/2026):

| Lệnh | Kết quả |
|---|---|
| `npm run check` | pass 7 bước (328 s): 387 test Rust (FSF bắt buộc chạy), 107 test vitest, 49 file type đồng bộ |
| `npm run host:smoke` | pass; giao thức 11, thư viện (226 quân, 18 ô), `ListModes` 7 chế độ 5 bàn, `fog` trên `square-10`, mức 6 đi trước |
| `npm run e2e` | pass: `smoke.mjs` 36 ảnh (đã xem `21`–`32`: thư viện, hướng dẫn, wizard chế độ/bàn/độ khó, ván địa hình 10x10), `online.mjs` |

## Cách hiểu của Claude (đổi được)

- **Roadmap 14, cách hiểu của Claude** (đổi được; bảng đầy đủ ở `docs/roadmap/14-che-do-choi.md`): Elo của các mức nay là số đo (roadmap 24); mức 6 "Bất công" bỏ qua bot đã chọn, trong sương dùng bot nhìn xuyên sương, ngoài sương dùng `fsf` mức 5 hoặc `alphabeta` 3 s/nước; thẻ mức 6 chỉ ghi "Không nương tay, cũng chẳng công bằng" và Elo "???"; chế độ có sương, mai phục, vật thể thắng bằng bắt vua (core chưa cho chiếu hết đi cùng chúng); quân tùy biến bốc trong khoảng 3/5 tới 3/2 giá trị quân cũ, hai bên cùng bộ; bản đồ chỉ đặt giữa bàn, đối xứng gương.
