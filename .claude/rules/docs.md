---
paths:
  - "docs/**"
  - "AGENTS.md"
  - "CLAUDE.md"
  - "README.md"
  - ".claude/**"
---

# Quy tắc viết tài liệu (bắt buộc)

`npm run docs:check` (một bước của `npm run check`) kiểm liên kết, neo, mục lục và kích thước.

- **Ghi vào đâu**:

| Nội dung | File |
|---|---|
| Luật chơi, định dạng dữ liệu đã làm | `docs/rules/<chủ đề>.md` |
| Kiến trúc, cây thư mục | `docs/architecture.md` |
| Điểm duy nhất, module nào làm gì | `docs/core-map.md` |
| Giao thức | `docs/protocol*.md` |
| Bẫy của một vùng code | `.claude/rules/<vùng>.md`, mỗi bẫy một gạch đầu dòng, tên in đậm ở đầu |
| Quy trình nhiều bước | `.claude/skills/<tên>/SKILL.md` |
| Thiết kế của việc đang và sắp làm | `docs/roadmap/NN-<tên>.md` |
| Việc đang làm, quyết định còn hiệu lực, việc chờ user | `docs/progress.md` |
| Nhật ký của việc đã xong | `docs/history/NN-<tên>.md` |
| Ý tưởng chưa làm | `docs/roadmap/README.md`, mục "Ý tưởng chưa xếp lịch" |

- **`AGENTS.md` nạp vào mọi phiên của mọi agent, `.claude/rules` nạp theo file đang sửa**: chỉ giữ thứ phiên nào cũng cần. `AGENTS.md` dưới 12 KB, mỗi rule dưới 16 KB. `CLAUDE.md` chỉ có dòng `@AGENTS.md` (Claude Code nhập file kia qua nó): hướng dẫn mới viết vào `AGENTS.md`.
- **Thêm rule, đổi `paths` hay tiêu đề của rule thì chạy `npm run gen:rules`**: `.cursor/rules/` sinh từ đó cho Cursor, không sửa tay. Rule nào cũng phải có `paths` và một tiêu đề `# `.
- **Viết cho mọi agent**: rule và skill là file Markdown thường, agent nào cũng đọc được. Thứ chỉ Claude Code có (lệnh `/tên`, hook, `ListAgents`) thì ghi rõ là của Claude Code và kèm cách làm cho agent khác.
- **Cơ chế mới đủ dài thì viết file riêng**, file chung giữ một dòng trỏ tới. File trong `docs/` quá 45 KB thì tách theo chủ đề con, không nén chữ cho vừa.
- File mới trong `docs/` phải có dòng ở `docs/index.md`: tên, nội dung, code liên quan.
- Tài liệu luôn khớp code, sửa ngay trong lượt. Trước khi báo xong, tìm tên hàm, field, con số vừa đổi trong `docs/` và `.claude/`. Đoạn lỗi thời thì sửa hay xóa, không viết thêm đoạn đính chính bên cạnh.
- Quyết định của user ghi kết luận, ngày và "user chốt". Cách hiểu của agent mà user chưa duyệt thì ghi rõ là của agent nào (Claude, Codex…).
- Việc chưa làm ghi kèm **chờ cái gì** và **vì sao**.
- Không emoji trong tài liệu, comment, thông báo của script. Biểu tượng trên giao diện game là nội dung, không tính.
