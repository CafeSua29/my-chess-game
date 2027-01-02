---
name: roadmap
description: Mở, làm tiếp hoặc kết thúc một roadmap đánh số của Fog Chess (docs/roadmap/NN, docs/progress.md, docs/history/NN). Dùng khi bắt đầu một việc lớn mới, khi user nói "làm tiếp", "làm việc còn lại", hoặc khi vừa làm xong một roadmap.
---

# Roadmap

## Mở

1. `docs/progress.md`: có việc nào đang dở không. `docs/roadmap/README.md`: số tiếp theo, việc để lại, ý tưởng chưa xếp lịch.
2. **Có phiên agent khác đang làm trong repo** (`git status` đổi giữa hai lần xem, `docs/progress.md` ghi việc đang làm, hay `ListAgents` của Claude Code thấy phiên khác): nhắn phiên đó để thống nhất thứ tự ghi, không nhắn được thì hỏi user; đừng cùng sửa một lúc.
3. Viết `docs/roadmap/NN-<tên>.md`: yêu cầu của user (nguyên ý), thiết kế, ảnh hưởng tới code, test bắt buộc, câu hỏi **CẦN CHỐT VỚI USER** nếu có. Thêm dòng vào bảng của README và mục "Trạng thái" của progress.
4. Rà phần đã có mà việc này dựa vào, so với `docs/rules/`; chỗ lệch thì sửa luôn.

## Làm

- Chia thành các phần tự đứng được; xong phần nào thì test phần đó và ghi nhật ký vào `docs/progress.md`, để phiên khác làm tiếp được khi phiên này dừng giữa chừng.
- Mục CẦN CHỐT chưa có câu trả lời: làm hết phần không phụ thuộc vào nó, rồi dừng và báo.

## Kết thúc

1. `/finish`.
2. Luật chuyển vào `docs/rules/`; bẫy vào `.claude/rules/`.
3. Nhật ký, bảng kiểm tra, cách hiểu của Claude, việc chơi thử bằng tay: từ progress sang `docs/history/NN-<tên>.md`, để lại một dòng ở progress. Quyết định còn hiệu lực cho cả repo thì ở lại mục "Quyết định".
4. Bảng ở `docs/roadmap/README.md`: **XONG** kèm ngày. Việc để lại ghi vào "Ý tưởng chưa xếp lịch", kèm chờ gì.
5. Số quân, biến thể, phiên bản giao thức ở mục "Trạng thái" của progress khớp với thật.
