# Roadmap 58 — nhật ký

Vẽ lại hình quân cờ.

Đặc tả: [docs/roadmap/58-hinh-quan-co.md](../roadmap/58-hinh-quan-co.md). Cách vẽ: [docs/app-renderer.md](../app-renderer.md). Nguồn từng hình: [docs/credits.md](../credits.md).

## Nhật ký

- **Roadmap 58** (01/01/2027, user yêu cầu 31/12/2026: "hình ảnh các quân cờ của game nhiều quân đang xấu, chưa sắc nét, lẫn nền, viền… làm lại hình ảnh cho đẹp cho tôi (chọn hình ảnh nào đẹp nhất)"; làm sau khi phiên roadmap 57 và phiên thêm câu đố báo xong, theo lời user "đợi nó làm xong rồi làm tiếp"). Không đổi luật, giao thức, file lưu:
  - **Hình**: `app/art/chess/` (6 quân cờ vua) và `app/art/heads/` (121 hình của quân tùy biến), 126 hình từ game-icons.net (CC BY 3.0), một hình tự vẽ (hươu cao cổ). Bốn file khác bản gốc: Mã cờ vua lật sang trái, mũ giám mục bỏ đế, ngựa đêm có trăng, ngựa vằn có vằn.
  - **Script**: `npm run gen:art` (`scripts/gen-piece-art.mjs`, `scripts/lib/svg-path.mjs`) co hình vào khung, tính bóng ngoài, ghi `shared/board/glyphs.ts`; `npm run check` có thêm bước "piece art in sync" (8 bước).
  - **Giao diện**: `GlyphArt` vẽ bóng ngoài rồi hình; quân tùy biến đứng trên bệ mang chữ (`PLINTHS`), hình cao khoảng 75% ô (trước là 40%); chữ trên bệ 12,5 px trong khung 100 (trước 9,5); quân đen có quầng sáng; quân shogi có viền theo hình ngũ giác; cuối trang Thư viện quân có dòng ghi công.
  - **Dữ liệu**: 46 khóa `icon` mới, 65 file quân đổi dòng `icon` để có hình riêng (gấu, tê giác, bò rừng, hổ, sói, cú, quạ, hạc, medusa, ma cà rồng, nhân mã…).
  - **Bỏ**: `HEADS` (77 hình tự vẽ), `BODIES` (thân kiểu Staunton) trong `PieceArt.tsx`; sáu hình cờ vua tự vẽ trong `PieceIcon.tsx`.
  - → `docs/app-renderer.md`, `docs/credits.md` (mới), `docs/rules/pieces.md`, `docs/architecture.md`, `docs/dev/testing.md`, `.claude/rules/app-board.md`

## Quyết định

- **Lấy hình từ một bộ icon mở thay vì tự vẽ lại** (Claude chọn, user bảo "chọn hình ảnh nào đẹp nhất"). Hình cũ do agent vẽ bằng vài đường cong, nhiều hình không ra con vật nó tả; bộ game-icons.net có hơn 4000 hình cùng một kiểu, đủ cho gần hết 121 khóa. Giá phải trả: giấy phép CC BY 3.0 buộc ghi công (mục "Quyết định" của `docs/progress.md`).
- **Hình nguồn là SVG trong repo, `glyphs.ts` sinh ra**: thêm hình không phải sửa code, và `check` bắt được file sinh ra bị lệch.
- **Hai lớp thay vì nét vẽ**: hình của bộ icon là một khối đặc có chỗ khoét. Tô bóng ngoài bằng màu nét rồi đè hình lên thì chỗ khoét thành nét trong, và ba biến màu `--fill`, `--stroke`, `--detail` của mọi bộ quân, mọi màu bên giữ nguyên.
- **Chữ phân biệt chuyển xuống bệ**: vẫn còn quân chung hình (5 quân hình chim, trước là 11), nên chữ phải giữ; đặt trên bệ thì không đè lên hình và đủ to để đọc trên bàn 16×16.
- **Không vẽ lại** đĩa cờ tướng, janggi, cờ úp, quân đam, huy hiệu Cờ Tư Lệnh, bộ quân "hình khối" và "chữ cái": chúng đã rõ nét.
- **`glyphs.ts` nằm trong `.prettierignore`**: file sinh ra, 328 KB.

## Cách hiểu của Claude (đổi được)

1. "Chọn hình nào đẹp nhất" hiểu là được chọn nguồn hình; Claude chọn bộ icon mở game-icons.net. Muốn một kiểu khác (nét mảnh, hình màu, kiểu quân gỗ) thì nói: đổi các file trong `app/art/` rồi chạy `npm run gen:art`, code không phải sửa.
2. Hình nào gắn với quân nào (65 quân đổi hình) do Claude chọn theo tên và cách đi của quân. Quân nào hình không hợp thì đổi dòng `icon` của file quân.
3. Huy hiệu Cờ Tư Lệnh, đĩa cờ tướng và quân đam giữ nguyên.

## Chơi thử bằng tay và việc chỉ user làm được

- Mở Thư viện quân, kéo hết trang: quân nào hình chưa đẹp hay không hợp thì ghi tên quân.
- Chơi một ván "Quân tùy biến" trên bàn 12×12 và 16×16, một ván shogi, một ván bốn người: xem quân có lẫn vào ô không, nhất là quân đen trên ô tối và bộ quân "gỗ".
- Phát hành game thì giữ dòng ghi công ở cuối Thư viện quân và file `docs/credits.md`.

## Kiểm tra khi xong

| Lệnh | Kết quả (01/01/2027, Windows 10) |
|---|---|
| `npm run check` | qua cả 8 bước trong 924 giây: 1 484 test Rust, không test nào bị bỏ qua; 572 test vitest (44 file) |
| `npm run e2e` | cả 10 file qua (`smoke`, `club`, `boards`, `play`, `study`, `learn`, `online`, `ladder`, `quest`, `window`) |
| Ảnh đã xem trong `app/e2e/out/` | bàn 8×8 bốn màu quân (`play/04-handicap`), bộ quân gỗ (`play/09-pieces-wood`, `42-settings`), bàn 12×12 và 16×16 (`12-bestiary-12`, `08-mega-16`), shogi (`10-shogi`), lục giác (`36b-hex-arcane`), quân úp (`boards/40-facedown-chess`), thư viện và thẻ quân (`21-library`, `23-piece-knight`) |
| Test mới | `art.test.ts`: sáu quân cờ vua đều có hình; bước "piece art in sync" của `check` |

Không test cũ nào phải sửa, bỏ hay nới ngưỡng. e2e không đổi: nó chỉ dựa vào class `.piece.svg.figure`, `.piece.token`.

Chưa kiểm: bản đóng gói (chưa chạy lại `npm run dist`), và mắt người: ảnh chụp do Claude xem, chưa ai chơi thử.
