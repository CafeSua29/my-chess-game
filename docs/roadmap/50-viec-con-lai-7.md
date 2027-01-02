# 50. Các việc còn lại, đợt 7

**Trạng thái: XONG** 30/12/2026. User yêu cầu "làm luôn các việc nhỏ và việc lớn đó đi" sau khi hỏi còn việc gì chưa làm, và để Claude chọn biểu tượng của app. Không có câu hỏi nào phải chốt. Giao thức vẫn v42; file lưu `version` 15, PGN `Edition` 50. Nhật ký và bảng kiểm tra: [history/50-viec-con-lai-7.md](../history/50-viec-con-lai-7.md).

## 1. Mai phục cùng chiếu hết

Để lại từ [roadmap 09](09-mai-phuc.md). Luật: [rules/ambush.md](../rules/ambush.md#cùng-luật-chiếu-hết).

- Luật chiếu xét trên bàn **bên tới lượt tin**: quân ẩn chiếu mà không báo, Vua bị bỏ mặc thì bị bắt.
- Ván kết thúc xét trên **bàn thật**: quân ẩn đứng chắn đường chiếu thì không phải chiếu hết, và lượt đó người chơi được đi mọi nước để tự đoán. Đây là ngoại lệ có chủ ý duy nhất của quy tắc không rò rỉ.
- Cách chơi "Mai phục" của menu đổi từ bắt Vua sang chiếu hết. Ván lưu cũ (`version` dưới 15) và PGN cũ giữ luật cũ (`Choices.legacy_ambush`).
- Vẫn từ chối: `checkmate` cùng sương; `no_checks` hay `[drops] no_mate` cùng `[ambush]`.

## 2. `alphabeta` nhanh hơn, nên mạnh hơn

Để lại từ lần làm 27/12/2026. Quân thường (chỉ `leap`, `slide`, `hop`, trên bàn không có gì đặc biệt) đi một **đường ngắn** trong core (`crates/core/src/quick.rs`), ra đúng các nước cũ theo đúng thứ tự cũ. Cùng số nút thì nhanh hơn khoảng 2,8 lần ở cờ vua, và nghĩ được nhiều hơn chừng đó thì thắng chính bản cũ 77,8% số điểm. Số đo: [rules/bots.md](../rules/bots-measured.md#core-nhanh-hơn-roadmap-50); cách làm: [architecture.md](../architecture.md).

## 3. Bot `fsf` ở ván ghép từ menu

`BrainInfo.variants` của `fsf` nay có cả id của các ván ghép mà Fairy-Stockfish chơi được (354 ván), nên giao diện mời nó ở cờ vua mở từ menu, cờ vua sương mù, thả quân, ba lần chiếu… ([rules/fsf.md](../rules/fsf.md#bot-chơi-thế-nào)).

## 4. Dò lại engine khi lần đầu quá chậm

Lần chạy đầu của mỗi engine nằm ở thread riêng, có 180 giây để trả lời; request đầu tiên chỉ chờ 10 giây. Sau đó mỗi lần mở ván, engine có 30 giây để khởi động (trước là 10). Giao diện hỏi lại danh sách bot mỗi khi mở trang Chơi hay Online.

## 5. Đóng gói: biểu tượng và `.deb`

- Biểu tượng riêng cho file `.exe`, bản cài đặt, cửa sổ và lối tắt trên Linux (`app/build/`).
- `npm run dist -- --linux` ra thêm `FogChess-<phiên bản>-amd64.deb`, ghép ngay trên Windows ([environment.md](../dev/environment.md)).
- **Ký số thì chưa**: cần chứng chỉ ký mã của user.

## 6. Dọn tài liệu và file tạm

`docs/progress.md` từ hơn 1 000 dòng còn khoảng 60; nhật ký của roadmap 10–49 chuyển nguyên văn sang `docs/history/`.

## Để lại

- `checkmate` cùng `fog`: không làm. Danh sách nước hợp lệ dưới luật chiếu nói ra quân đang chiếu từ trong sương, và "đoán" như ở mai phục thì gần như lượt nào cũng là đoán.
- `alphabeta`: các hướng tìm kiếm còn lại ở [bảng ý tưởng](README.md#ý-tưởng-chưa-xếp-lịch).
