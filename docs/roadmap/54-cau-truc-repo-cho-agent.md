# 54. Cấu trúc repo cho việc code cùng agent

**Trạng thái: XONG** 31/12/2026. User yêu cầu: "project này chưa đc setup chuẩn chỉ như project game creature collector, xem/kế thừa cấu trúc, kiến trúc, các setup, ... của nó và làm theo ở project này nhằm tối ưu agent/coding/... (ví dụ như Tách md, viết skill, hook, ..., coding convention, architecture, ...)".

Tham khảo (chỉ đọc) project `my-creature-collector-monster-catching-game` của user. Không đổi luật chơi, giao thức hay file lưu.

## Có gì mới

| Phần | Nội dung |
|---|---|
| Tài liệu | Các file quá dài tách theo chủ đề, mỗi file dưới 45 KB; mục lục ở [index.md](../index.md); bản đồ module và các điểm duy nhất ở [core-map.md](../core-map.md) |
| Quy tắc tự nạp | `.claude/rules/` tách nhỏ theo vùng code, thêm `clean-code.md`, `react.md`, `docs.md`, `design-principles.md` |
| Skill | `/finish`, `/add-content`, `/change-protocol`, `/measure-bot`, `/roadmap` |
| Hook | Chặn sửa tay type sinh tự động, chặn chạy lệnh không tự kết thúc, định dạng file vừa sửa |
| Quyền | `.claude/settings.json`: lệnh kiểm tra chạy không cần hỏi, `git commit` và `git push` luôn hỏi |
| Giao diện | `app/src/renderer/src` chia thành `app/`, `features/<tên>/`, `shared/`, `styles/` |
| Lint, định dạng | ESLint và Prettier cho TypeScript, script, hook (`npm run lint`, `npm run format`); clippy kiểm tính thuần của `chess-core` và `chess-quest` |
| Cổng `check` | Thêm bước tài liệu, định dạng và lint; các bước chỉ đọc chạy cùng lúc |

Cây thư mục và việc của từng phần trong `.claude/`: [architecture.md](../architecture.md), mục "Cây thư mục". Nhật ký, bảng file đã dời: [history](../history/54-cau-truc-repo-cho-agent.md).

## Cách hiểu của Claude (đổi được)

1. **Chỉ lấy những gì hợp với project này.** Không lấy các nguyên tắc riêng của game bắt thú (thiết kế cho nội dung tăng không giới hạn, mọi con đều bắt được); thay bằng nguyên tắc của game cờ: giống luật gốc, không rò rỉ sương.
2. **Prettier dùng 120 cột**, bằng `max_width` của rustfmt ở đây.
3. **Luật cấm `!` của TypeScript không áp cho file test.** Ở đó giá trị thiếu thì test fail, đúng việc của test.
4. **Chưa chia nhỏ các file code lớn nhất.** `compose.rs`, `variant.rs`, `game.rs`, `App.tsx`, `logic.ts` dài 3 000–5 000 dòng. Chia chúng là tái cấu trúc có rủi ro, nên là một việc riêng: xem mục "Ý tưởng chưa xếp lịch" của [README.md](README.md).
