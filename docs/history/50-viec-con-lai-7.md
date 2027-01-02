# Roadmap 50 — nhật ký

Các việc còn lại, đợt 7: mai phục cùng chiếu hết, core nhanh hơn nên `alphabeta` mạnh hơn, `fsf` cho ván ghép từ menu, dò lại engine khởi động chậm, biểu tượng riêng và gói `.deb`, dọn tài liệu và file tạm.

Đặc tả và việc để lại: [docs/roadmap/50-viec-con-lai-7.md](../roadmap/50-viec-con-lai-7.md).

## Nhật ký

- **Roadmap 50 — các việc còn lại, đợt 7** (27–30/12/2026, user yêu cầu "làm luôn các việc nhỏ và việc lớn đó đi, biểu tượng của app thì bạn chọn cái nào đẹp/hợp nhất là đc… xong nhớ dọn dẹp hết các file tạm", không cần chốt), giao thức vẫn v42, file lưu `version` 15, PGN `Edition` 50:
  - **Mai phục cùng chiếu hết**: luật chiếu xét trên bàn bên tới lượt tin, kết thúc ván xét trên bàn thật. Cách chơi "Mai phục" của menu đổi từ bắt Vua sang chiếu hết; ván lưu và PGN cũ giữ luật cũ. Danh sách nước ghi `+`, `#` theo điều người đọc thấy.
  - **`alphabeta`**: core có đường ngắn cho quân thường (`quick.rs`), nhanh hơn khoảng 2,8 lần ở cờ vua với đúng những nước cũ. `selfplay` có `--nodes-b`.
  - **Bot `fsf`** có mặt ở 354 ván ghép từ menu (trước đây chỉ ở biến thể có sẵn).
  - **Engine khởi động chậm** được đợi ở thread riêng tới 180 giây thay vì bị bỏ sau 10 giây; khi mở ván thì engine có 30 giây để khởi động (trước là 10).
  - **Đóng gói**: biểu tượng riêng (quân Mã trắng trên nền xanh, sương dưới chân), gói `.deb` cho Linux.
  - **Tài liệu**: `docs/progress.md` rút còn khoảng 60 dòng, nhật ký của roadmap 10–49 về `docs/history/`.
  - → `docs/rules/ambush.md`, `docs/rules/bots.md`, `docs/rules/fsf.md`, `docs/architecture.md`, `docs/dev/environment.md`

## Quyết định

- **"Mai phục" của menu đổi luật thắng** sang chiếu hết, vì mọi cách chơi khác trên cờ vua cũng vậy và đó là chỗ duy nhất buộc cờ vua thường thành bắt Vua. Muốn trở lại: `win = "capture_royal"` trong `data/modes/ambush.toml` (và tăng `version`, `Edition` như lần này). `ambush-fog` và mọi ván có sương vẫn là bắt Vua.
- **Vua bị quân ẩn chiếu thì không được báo**, và bị bắt nếu bỏ mặc. Cách khác là báo "đang bị chiếu" mà không nói từ đâu, nhưng khi đó mai phục mất một nửa ý nghĩa và danh sách nước (đã lọc) chỉ ra chỗ quân ẩn.
- **Một ngoại lệ của quy tắc không rò rỉ**: tưởng là hết nước mà thật ra quân ẩn đang chắn đường chiếu thì ván đi tiếp, nên người đó biết có gì đó đang ẩn. Cho thua ở đó thì sai luật; cách nào cũng nói ra điều này.
- **Đường ngắn phải ra đúng nước cũ, đúng thứ tự cũ**: nhờ vậy ván lưu, câu đố, số đo cũ và mọi test cũ vẫn đúng, và test chỉ việc so hai đường. Không làm bitboard riêng cho bot (quyết định của roadmap 02 vẫn giữ).
- **`fsf` chỉ được mời ở cách chơi không bốc gì từ seed** (trừ `shuffle`): danh sách tính một lần lúc mở app, không biết seed của ván sắp mở.
- **`.deb` tự viết, không dùng fpm**: fpm cần Ruby và không chạy trên Windows; định dạng đủ đơn giản để ghép bằng Node và đọc lại.

## Kiểm tra khi xong

| Lệnh | Kết quả (30/12/2026) |
|---|---|
| `npm run check` | qua cả 7 bước trong 1 189,9 giây (chạy cùng lúc với `dist`): 1 372 test Rust (kể cả 114 test sinh type), không test nào bị bỏ qua; 517 test vitest |
| `npm run host:smoke` | qua trong 21 giây (giao thức 42) |
| `npm run e2e` | qua cả tám file (164 bước) trong khoảng 5 phút; đã xem ảnh thẻ mức với Elo mới và ván với `fsf` |
| `npm run dist -- --win --linux` | qua: `FogChess-0.1.0-setup.exe` 235,5 MB, `FogChess-0.1.0.AppImage` 248,3 MB, `FogChess-0.1.0-amd64.deb` 259,4 MB. `packaged.mjs` trên `win-unpacked` qua (ba engine đều đi một nước). Biểu tượng lấy ra từ `Fog Chess.exe` đúng là biểu tượng mới |
| Gói `.deb` | máy ảo Ubuntu 24.04.5 (giả lập phần mềm): `apt install ./FogChess-0.1.0-amd64.deb` cài được, `dpkg -V` không báo gì, lệnh `fog-chess` mở app có sandbox (`chrome-sandbox` 4755, máy bật `apparmor_restrict_unprivileged_userns`), menu hiện, host trả lời, `alphabeta` đi một nước trong sương, Fairy-Stockfish trả lời 1. e4; `apt remove` không để lại file nào trong `/opt`, `/usr`. File AppImage lần này không mở thử lại: nó ghép từ cùng thư mục `linux-unpacked` với `.deb`, bằng cách ghép đã thử ngày 26–27/12/2026 |
| Đo tốc độ, sức bot | [rules/bots.md](../rules/bots-measured.md#core-nhanh-hơn-roadmap-50), [Elo của các mức](../rules/bots.md#elo-của-các-mức) |

- Lần thử `.deb` đầu tiên lộ ra một lỗi: engine đã qua lần dò 180 giây nhưng lúc mở ván chỉ được 10 giây để khởi động, trong khi máy ảo cần 8 tới 10,5 giây. Nay là 30 giây; bảng trên là của bản đã sửa.
- **Máy của user bị màn hình xanh ba lần tối 28/12/2026** (18:51, 19:26, khoảng 20:17), nghi do RAM hỏng (một phiên khác phân tích dump). Mọi kiểm tra ở bảng trên chạy lại ngày 30/12; đã soát mọi file text của repo, không file nào bị ghi hỏng (byte 0, rỗng, sai UTF-8), `git fsck` sạch.

## Chơi thử bằng tay và việc chỉ user làm được

- **Mai phục cùng chiếu hết**: menu, cờ vua, cách chơi "Mai phục". Thử giấu một quân đang nhắm vào Vua địch (đối phương không được báo chiếu), và thử thắng bằng chiếu hết khi còn quân đang ẩn.
- **Bot `fsf` ở ván ghép từ menu**: cờ vua mở từ menu nay có Fairy-Stockfish trong danh sách bot.
- **Biểu tượng mới**: không thích thì đưa ảnh khác, thay các file trong `app/build/`.
- **Cài `.deb` trên máy Ubuntu thật**, và ký số cho bản Windows (cần chứng chỉ).
