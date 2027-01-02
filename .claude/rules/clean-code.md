---
paths:
  - "crates/**/*.rs"
  - "app/**/*.{ts,tsx,mts,mjs,css}"
  - "scripts/**/*.mjs"
---

# Quy tắc code sạch (bắt buộc)

Mục tiêu: thêm nội dung hay tính năng mà không phải sửa nhiều chỗ, và vài tháng sau đọc lại vẫn hiểu. Luật nào kiểm tra tự động được thì đưa vào clippy hay ESLint; phần còn lại tự rà trước khi báo xong.

**Tối thiểu, tái sử dụng trước, viết mới sau**

- **Lượng code tối thiểu giải quyết đúng yêu cầu, không viết phỏng đoán** (tham số, nhánh, cấu hình chưa ai cần). Viết xong tự hỏi "có rút gọn được không?"; 200 dòng mà 50 dòng đủ thì viết lại.
- **Không phòng thủ thừa**: kiểm dữ liệu ở biên (TOML, request, IPC, file lưu, mạng) và trả lỗi rõ; bên trong thì tin kiểu dữ liệu. Không kiểm lại điều trình biên dịch hay nơi gọi đã bảo đảm, không bắt lỗi chỉ để nuốt nó.
- **Tối thiểu là về lời giải, không về phạm vi**: vẫn làm hết mọi chỗ thay đổi chạm tới (nơi gọi, test, dữ liệu, tài liệu). Hai cách dài ngang nhau thì chọn cách đúng ở trường hợp biên.
- Trước khi viết hàm mới, tìm xem đã có chưa: `docs/core-map.md`, mục "Điểm duy nhất". Có thì dùng, thiếu chút thì mở rộng, không viết bản thứ hai. Thứ tự chọn: code sẵn trong repo → thư viện chuẩn → dependency đã có → viết mới. Không thêm dependency cho vài dòng code.
- Logic lặp **lần 2** thì cân nhắc, **lần 3** bắt buộc tách hàm chung. Không trừu tượng "để dành" khi mới có một chỗ dùng.

**Dễ mở rộng**

- Thêm một quân, ô, biến thể, cách chơi, bàn chỉ cần thêm TOML. Phải sửa code thì đó là một *kiểu* mới (kiểu nước, kỹ năng, hiệu ứng), và nó phải dùng được cho mọi dữ liệu sau này.
- Loại có nhiều biến thể: `enum` và `match` đủ nhánh ở Rust (không dùng `_ =>` để né nhánh mới); bảng `Record<Loại, …>` hay `switch` đủ nhánh ở TypeScript, để trình biên dịch báo chỗ còn thiếu.
- **Không rẽ nhánh theo id nội dung** (`if kind == "dragon"`): hỏi field của dữ liệu.
- Tính năng chưa cài thì dữ liệu dùng nó phải bị từ chối với lời báo rõ, không bỏ qua im lặng.

**Kiểu dữ liệu**

- Rust: `unwrap`/`expect` chỉ cho bất biến đã chứng minh, kèm thông điệp. Lỗi từ ngoài vào trả `Result`.
- TypeScript: không `any` (chưa rõ kiểu thì `unknown` rồi kiểm), không `!`, hạn chế `as` (chỉ khi đã kiểm, kèm comment vì sao). Type đi qua giao thức lấy từ `src/shared/protocol`, không viết lại tay.

**Hàm và file**

- Mỗi hàm một việc, tên nói rõ việc đó. Quá ~50 dòng hay lồng quá 3 cấp thì xem lại; quá ~3 tham số thì gom thành struct hay object. Ưu tiên return sớm.
- **Tách file theo trách nhiệm, không theo số dòng.** File mới đặt đúng thư mục của nó (`docs/architecture.md`, mục "Cây thư mục"). Đừng thêm vào các file đã quá lớn (`compose.rs`, `variant.rs`, `App.tsx`, `logic.ts`) thứ có thể đứng riêng.
- Không code chết, code comment lại, lệnh in để gỡ lỗi. Thay đổi của mình làm import, hàm, export nào hết chỗ dùng thì xóa luôn.

**Không viết cứng**

- Không số "ma thuật": hằng có tên ở đầu file, số của nội dung ở TOML.
- Chữ hiện lên giao diện nằm ở `shared/i18n`, đủ hai ngôn ngữ; tên và mô tả của quân, biến thể nằm trong TOML (`name`, `name_en`).

**Đặt tên, comment**: tiếng Anh, đầy đủ nghĩa. Hàm bắt đầu bằng động từ; boolean đọc lên thành câu hỏi (`is_`, `has_`, `may_`). Một khái niệm một tên trong cả repo. Comment nói **vì sao**, không kể lại code; hàm công khai có một dòng mô tả.

**Khi sửa code**

- Code cũ không phải khuôn bắt buộc: chỗ đang đụng mà nên sửa thì sửa, cập nhật test và tài liệu cùng lượt, báo ngắn đã sửa gì.
- **Sửa lỗi**: viết test tái hiện (đỏ trước, xanh sau), tìm mọi nơi gọi hàm sắp sửa, sửa tận gốc một lần ở chỗ chung.
- Tái cấu trúc lớn là một bước riêng: test cũ pass nguyên vẹn rồi mới thêm tính năng. Test cũ nào phải đổi thì nói rõ test nào và vì sao.
- Đổi luật hay dữ liệu mà ván lưu cũ ra kết quả khác: xem `/change-protocol`, mục "File lưu".
