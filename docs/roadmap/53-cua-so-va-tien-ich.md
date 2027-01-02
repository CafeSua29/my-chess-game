# 53. Cửa sổ: không viền, toàn màn hình, menu Esc và các tiện ích của app

**Trạng thái: XONG** 31/12/2026. User yêu cầu: "game chưa có borderless, full screen mode… và nhiều tiện ích/ux khác, có thể tham khảo project creature collector game để xem các UX này". Không có câu hỏi nào phải chốt; những chỗ Claude tự hiểu nằm ở cuối file. Giao thức host và file lưu không đổi.

Tham khảo (chỉ đọc) project `my-creature-collector-monster-catching-game` của user: ba chế độ cửa sổ, thanh tiêu đề tự vẽ, F11 và Alt+Enter, menu Esc. Code ở đây viết riêng cho app này.

## Người chơi có gì

| Việc | Cách dùng |
|---|---|
| Ba chế độ màn hình | Cài đặt → "Màn hình", hoặc menu Esc: **Cửa sổ** (mặc định), **Không viền** (phủ cả màn hình, chuyển qua app khác không chớp), **Toàn màn hình** |
| Đổi nhanh | **F11** hay **Alt+Enter**, hoặc nút ở cuối thanh trái: qua lại giữa cửa sổ và kiểu phủ màn hình dùng lần trước |
| Thanh tiêu đề | Trên Windows app tự vẽ, cùng màu với game: kéo để dời, bấm đúp để phóng to, có nút thu nhỏ, phóng to, đóng |
| Nhớ cửa sổ | Mở lại đúng chỗ, đúng cỡ, đúng chế độ. Màn hình phụ đã rút ra thì cửa sổ về giữa màn hình chính |
| Menu Esc trong ván | Tiếp tục, Lưu ván, Cài đặt, Về menu chính, chế độ màn hình, thu nhỏ, Thoát game. Ván với bot có đồng hồ thì đồng hồ dừng khi menu mở và chạy lại khi bấm "Tiếp tục" |
| Phím Esc | Bỏ thứ đang cầm trước (quân đang chọn, premove, mũi tên, bàn phân tích…); không còn gì để bỏ mới mở menu |
| Thoát game | Nút ở menu chính và ở menu Esc. Đang chơi online hay xếp hạng thì hỏi trước và nói rõ mất gì; ván ở máy này tự lưu nên không hỏi |
| Cỡ giao diện | Cài đặt, hay **Ctrl +**, **Ctrl −**, **Ctrl 0**: 80–200%. Cửa sổ không đủ chỗ thì tự dừng ở mức vừa nhất |
| Báo tới lượt | Đang ở cửa sổ khác mà tới lượt mình, ván kết thúc, tìm được đối thủ hay có người thách đấu thì nút ở thanh tác vụ nhấp nháy. Tắt được |
| Tắt tiếng khi rời app | Tùy chọn, mặc định tắt |

## Chia việc

- **main giữ cửa sổ** (`app/src/main/window/`): chế độ, chỗ đứng, cỡ giao diện, chặn đóng. Chỗ đứng ở `userData/window.json`.
- **Giao diện giữ lựa chọn** (`localStorage`, cùng các cài đặt khác) và gửi lệnh qua kênh `window:command`. Chi tiết: [app.md](../app.md), mục "App Electron".

## Cách hiểu của Claude (đổi được)

1. **Lần đầu mở là cửa sổ**, không phải không viền như creature collector: game cờ hay mở cạnh thứ khác. Đổi ở `DEFAULT_SETTINGS.windowMode`.
2. **"Không viền" chỉ có trên Windows.** Trên Linux, trình quản lý cửa sổ quyết định chỗ và viền, nên ở đó chỉ có cửa sổ và toàn màn hình.
3. **Menu Esc không dừng ván online**: đồng hồ của phòng là của mọi người. Menu nói rõ điều đó.
4. **Rời menu Esc sang Cài đặt hay menu chính thì đồng hồ vẫn đứng**, tới khi bấm chạy tiếp ở bàn cờ.
5. **Bản đóng gói không còn menu của Electron** (File, Edit, View…, trước đây hiện khi bấm Alt): Ctrl+R và Ctrl+W ở đó làm mất trang hay đóng app giữa ván.
6. **Chưa làm giao diện sáng/tối** (creature collector có): cả app viết theo nền tối, đổi là một việc riêng.
