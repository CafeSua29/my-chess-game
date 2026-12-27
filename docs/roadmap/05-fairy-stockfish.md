# 05 — Fairy-Stockfish

**XONG** 15/12/2026. Việc đã làm, quyết định và số đo: [docs/history/05-fairy-stockfish.md](../history/05-fairy-stockfish.md). Cách bot `fsf` chạy, biến thể và quân dịch được: [docs/rules/fsf.md](../rules/fsf.md).

## Đặc tả gốc

**05 — Fairy-Stockfish.** Chạy như sidecar UCI (GPL-3: giữ process riêng và ghi rõ giấy phép). Sinh `variants.ini` từ TOML (Betza). Quân nào không biểu diễn được thì báo lý do. Không có binary thì ẩn brain `fsf`. Dùng cho chế độ không sương, hoặc làm engine bên trong determinization. Test so khớp tập nước đi giữa FSF và core trên 1000 thế cờ ngẫu nhiên (skip nếu không có binary).

## Để lại

- **FSF bên trong determinization** (engine cho các lần đoán của bot trong sương): chưa làm. Bot trong sương cần khoảng 48 lần đoán mỗi nước, mỗi lần khoảng 2 ms; gọi FSF qua process cho từng lần đoán tốn hơn nhiều. Lý do đầy đủ ở `docs/rules/fsf.md`, mục "Chưa làm".
- **Lịch sử nước** không gửi cho FSF: nó không biết thế nào sắp lặp ba lần.
- **15 biến thể không dịch được** (số ngày 15/12/2026) vì có sương, mai phục, bản đồ hoặc bàn lớn hơn 12×10; 58 / 181 quân không biểu diễn được (kỹ năng, `path`, `edge`, `bent`, `min`, bước quá xa, rider lạ, không đối xứng).
- Test "skip nếu không có binary": test in "skipped" rồi pass. `npm run check` tự tải binary và bật `FOG_CHESS_FSF_REQUIRED=1`, nên khi đã có mạng thì test **không** được skip.
