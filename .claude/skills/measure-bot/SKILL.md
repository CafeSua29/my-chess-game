---
name: measure-bot
description: Đo sức bot của Fog Chess bằng selfplay, elo hay arena, so bản mới với bản cũ và ghi kết quả. Dùng sau khi sửa tìm kiếm, lượng giá, cách đoán trong sương, mức độ khó, hoặc khi core nhanh hay chậm đi; hoặc khi user yêu cầu đo bot, gõ /measure-bot. Không dùng cho thay đổi không đụng tới nước bot chọn.
---

# Đo sức bot

Chi tiết và số cũ: `docs/rules/bots-measured.md`; Elo của các mức: `docs/rules/bots.md`, mục "Elo của các mức". Bẫy: `.claude/rules/bots.md`.

1. **Viết ra trước khi chạy**: đo điều gì, ở biến thể nào, bao nhiêu ván, thắng bao nhiêu thì giữ thay đổi.
2. **Giữ bản cũ để so**: build bản cũ rồi chép `chess-cli` ra chỗ khác trong `target/` trước khi sửa. So hai bản trong cùng điều kiện, không so với số của hôm khác.
3. **Đo theo số nút** (`--nodes 96000`), không theo thời gian: máy của user thường bận. Đo theo thời gian chỉ khi thay đổi là về tốc độ, và ghi tải của máy.
4. **Lệnh**: luôn nêu `--variant` (mặc định là `fog`), `--seed`, và `--opening 6` khi giới hạn theo nút:

   ```
   cargo run --release -p chess-cli -- selfplay --a alphabeta --b greedy --variant standard --nodes 96000 --opening 6 --games 200 --seed 7
   ```

5. Chạy nền; chia ván thành vài phần khác `--seed` chạy song song, nhưng chừa CPU cho user và cho phiên khác. Không chạy cùng lúc với `check` hay `e2e`.
6. **Đọc kết quả**: 100 ván sai số khoảng ±10%, 400 ván khoảng ±5%. Thử nhiều cách cùng lúc thì cách cao nhất phải **đo lại bằng seed khác** trước khi tin.
7. **Thay đổi không hơn thì bỏ**, và ghi lại là đã thử (tên, số đo), để phiên sau không thử lại.
8. **Ghi**: số trước và sau, lệnh, seed, ngày, tải máy vào `docs/rules/bots-measured.md`. Mức độ khó đổi sức thì đo lại bằng `chess-cli elo`, sửa `LEVEL_ELO` của giao diện và bảng ở `docs/rules/bots.md`.
