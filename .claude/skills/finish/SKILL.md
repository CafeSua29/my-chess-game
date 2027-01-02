---
name: finish
description: Danh sách kiểm tra bắt buộc trước khi báo xong một việc có sửa code, dữ liệu, script hoặc tài liệu trong Fog Chess (npm run check, host:smoke, e2e, rà rò rỉ sương, tài liệu, mẫu báo cáo). Dùng ở cuối mỗi lượt làm việc, hoặc khi user gõ /finish.
---

# Xong việc

Làm lần lượt; bước nào đỏ thì sửa rồi chạy lại từ bước đó. Không báo xong khi còn bước đỏ. Đã thử sửa 3 cách khác nhau mà vẫn đỏ thì dừng, ghi vào `docs/progress.md`, mục "Đang chờ user", và báo nguyên văn lỗi.

## 1. Kiểm tra

| Đã sửa | Chạy |
|---|---|
| Bất cứ thứ gì | `npm run check` |
| `crates/host`, giao thức, `scripts/host-smoke.mjs` | thêm `npm run host:smoke` |
| `app/`, chữ giao diện, dữ liệu hiện lên giao diện | thêm `npm run e2e -- <file>` của phần đó; đổi khung app hay bàn cờ thì `npm run e2e` |
| Đóng gói, engine kèm theo | thêm `npm run dist` |
| Chỉ tài liệu, `.claude/` | `npm run docs:check` là đủ |

- Trong lúc làm thì chạy phần nhỏ cho nhanh (`cargo test -p chess-core --test pieces`, vitest một file); cuối cùng vẫn chạy cả cổng.
- Test quá hạn khi máy đang 100% CPU: xem mục về quá hạn ở `.claude/rules/e2e.md`. Không nâng hạn, không bỏ test.

## 2. Tự rà

- Code mới có test: trường hợp đúng, bị từ chối (ván không đổi), biên. Sửa lỗi thì có test tái hiện.
- Đụng tới view, luật có quân bị che, `Response`: có test chứng minh **không rò rỉ** (`.claude/rules/protocol.md`).
- Kiểu nước, kỹ năng, luật mới: `chess_fsf::fsf_variant` dịch đúng hoặc từ chối kèm lý do; `notation.rs` viết được nước; `explain.rs` nói được vì sao không đi được.
- Không còn code chết, `dbg!`, `console.log`, import thừa; không rẽ nhánh theo id nội dung (`.claude/rules/clean-code.md`).
- Test cũ bị sửa hay xóa: ghi lại test nào, vì sao.
- Sửa giao diện: đã mở ảnh chụp trong `app/e2e/out/` ra xem.

## 3. Tài liệu

Ghi vào đâu: bảng ở `.claude/rules/docs.md`. Rồi:

- `docs/progress.md`: trạng thái, quyết định còn hiệu lực, việc chờ user.
- Xong một roadmap: làm theo `/roadmap`, mục "Kết thúc".
- Tìm tên hàm, field, con số vừa đổi trong `docs/` và `.claude/`, sửa chỗ còn tả cách cũ.

## 4. Báo cáo

Ngắn, tiếng Việt, theo mẫu dưới; mục trống thì bỏ, không liệt kê từng file:

- **Đã làm**: kết quả theo từng yêu cầu, kèm phần tự sửa thêm và vì sao.
- **Khác yêu cầu**: chỗ làm khác hay chưa làm, và lý do.
- **Tự chốt**: quyết định đã tự đưa ra thay vì hỏi.
- **Kiểm chứng**: lệnh nào đã chạy, kết quả; test cũ nào đổi; phần chưa kiểm được.
- **Cần bạn trả lời**: đánh số, mỗi câu đủ lý do và phương án đề xuất.
