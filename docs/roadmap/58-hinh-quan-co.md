# 58. Vẽ lại hình quân cờ

**Trạng thái: XONG** 01/01/2027 (Claude Code). Nhật ký và bảng kiểm tra: [history/58-hinh-quan-co.md](../history/58-hinh-quan-co.md). User yêu cầu 31/12/2026: "hình ảnh các quân cờ của game nhiều quân đang xấu, chưa sắc nét, lẫn nền, viền… làm lại hình ảnh cho đẹp cho tôi (chọn hình ảnh nào đẹp nhất)".

Cách vẽ đã làm: [app-renderer.md](../app-renderer.md), mục "Bàn cờ". Ai vẽ hình nào: [credits.md](../credits.md).

## Vì sao hình cũ xấu

- Quân tùy biến là một hình đầu nhỏ (cao khoảng 40% ô) trên thân cột; trên bàn 12×12, 16×16 hình đầu chỉ còn khoảng 15 px.
- Chữ phân biệt các quân chung hình đầu cao khoảng 5 px, không đọc được.
- Nét bên trong hình mảnh và cùng độ đậm với viền; quân đen trên ô tối chỉ còn là một khối.
- Quân shogi không có viền, cùng màu gỗ với bàn.
- Các hình đầu do agent tự vẽ bằng vài đường cong, nhiều hình không ra con vật hay đồ vật nó tả.

## Thiết kế

- **Hình lấy từ bộ icon mở game-icons.net** (CC BY 3.0, dùng được cho bản thương mại, phải ghi công): 126 hình, cùng một kiểu bóng đặc có nét khoét. Một hình tự vẽ (hươu cao cổ, bộ icon không có). Bốn hình sửa từ hình gốc: Mã quay sang trái, mũ giám mục bỏ đế, ngựa vằn có vằn, ngựa đêm có trăng. Đây là hình của một thư viện icon, không phải của một game khác.
- **File nguồn là SVG trong `app/art/`**: `chess/<quân>.svg` cho 6 quân cờ vua, `heads/<icon>.svg` cho hình đầu, tên file là `icon` của file quân. Thêm hình = thêm một file SVG rồi chạy `npm run gen:art`.
- **`npm run gen:art`** (`scripts/gen-piece-art.mjs`) đặt mỗi hình vào khung của quân và tính **bóng** của nó (các đường bao ngoài, lỗ đã lấp), ghi ra `shared/board/glyphs.ts`. `npm run check` báo khi file này lệch với `app/art/`.
- **Cách vẽ một hình**: bóng tô màu nét (`--detail`) có viền đậm (`--stroke`), hình tô màu quân (`--fill`) đè lên; lỗ của hình thành nét bên trong. Quân đen có thêm viền sáng mảnh để tách khỏi ô tối. Ba biến màu giữ nguyên, nên các bộ quân "phẳng", "gỗ" và màu của bàn nhiều người vẫn chạy.
- **Quân tùy biến**: hình đứng trên một bệ ngang, chữ phân biệt viết trên bệ (cao gấp rưỡi trước). Hình cao khoảng 75% ô. Tốt nhỏ hơn, Vua có bệ rộng hơn (`bodyFor` giữ nguyên).
- **6 quân cờ vua**: hình mới cùng kiểu, không có bệ.
- **Quân shogi** có viền theo hình ngũ giác.
- **46 hình đầu mới** để 65 quân đang chung hình có hình riêng (gấu, tê giác, sói, hổ, cú, quạ, medusa, ma cà rồng…): chỉ đổi dòng `icon` của file quân.
- Không đổi: đĩa cờ tướng, janggi, cờ úp; huy hiệu Cờ Tư Lệnh; quân đam; bộ quân "hình khối" và "chữ cái".

## Ảnh hưởng tới code

- `app/art/` (mới), `scripts/gen-piece-art.mjs`, `scripts/lib/svg-path.mjs` (mới), `scripts/check.mjs`, `package.json`.
- `shared/board/glyphs.ts` (sinh ra), `PieceArt.tsx`, `PieceIcon.tsx`, `art.test.ts`; khối quân cờ của `styles/styles.css`, `features/club/club.css`.
- `data/pieces/*.toml`: dòng `icon` của 65 quân. Không đổi luật, giao thức, file lưu.

## Test bắt buộc

- `art.test.ts`: mọi `icon` của file quân có hình; không hình đầu nào không quân nào dùng; 6 quân cờ vua có hình.
- `npm run check` có bước so `glyphs.ts` với `app/art/`.
- e2e `smoke`, `club`, `play`, `boards`: xem ảnh bàn cờ, thư viện, quân úp, bộ quân.

## Cách hiểu của Claude (đổi được)

1. "Chọn hình nào đẹp nhất" hiểu là được chọn nguồn hình; tôi chọn một bộ icon mở thay vì tự vẽ lại.
2. Giữ chữ phân biệt trên bệ: vẫn còn nhiều quân chung hình đầu (11 quân hình chim trước đây nay còn 5).
3. Huy hiệu Cờ Tư Lệnh và đĩa cờ tướng đã rõ nét nên không vẽ lại.
