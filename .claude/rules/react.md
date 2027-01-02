---
paths:
  - "app/src/renderer/**"
---

# Quy tắc React và cấu trúc giao diện (bắt buộc)

- **Component chỉ hiển thị và gửi yêu cầu, không chứa luật chơi.** Phép tính của giao diện là hàm thuần có test, đặt cạnh tính năng hoặc ở `shared/lib`.
- **Chỗ đặt file** trong `app/src/renderer/src/`:
  - `app/`: khung app (điều hướng, trạng thái ván). Chỉ `main.tsx` import từ đây.
  - `features/<tên>/`: một màn hay một tính năng: component, hàm, test, CSS của riêng nó.
  - `shared/board/` (bàn cờ, quân), `shared/lib/` (hàm dùng chung), `shared/i18n/` (chữ). Thứ hai tính năng trở lên cùng dùng thì vào đây. `shared/` không import từ `features/` hay `app/` (ESLint chặn).
- Tính năng mới là một thư mục mới trong `features/`, không phải thêm vào `App.tsx`: `App` chỉ giữ trạng thái chung và truyền xuống.
- Component nhỏ; logic phức tạp tách thành custom hook cạnh component. Không đặt tên hàm thường bắt đầu bằng `use`.
- Mọi file CSS chung một không gian tên: class của tính năng mới có tiền tố của nó. Màu, khoảng cách dùng biến CSS trong `styles/`.
- Sửa giao diện thì chạy file `e2e` của phần đó và **xem ảnh chụp** trong `app/e2e/out/`.
