# Roadmap 55 — nhật ký

Vô tận cho mọi chế độ Phiêu lưu.

Đặc tả: [docs/roadmap/55-vo-tan-moi-che-do.md](../roadmap/55-vo-tan-moi-che-do.md). Luật: [docs/rules/quest.md](../rules/quest.md#vô-tận).

## Nhật ký

- **Roadmap 55** (30–31/12/2026, user yêu cầu, không cần chốt; làm sau roadmap 50–54 theo lời user "đợi nó xong thì bạn làm bổ sung"). Giao thức **v45**; file lưu `version` 15, PGN `Edition` 50 và `quest.json` `version` 1 không đổi:
  - **quest**: `Run.endless`, `Run::without_end`, `Run::last_act`; sức địch từ bước 21 (`DEEP`), `battle::hire_officers`; hết di vật thì phần thưởng là một túi vàng.
  - **host**: `QuestBegin.endless`, `QuestView.endless`.
  - **Giao diện**: mục "Đi tới đâu" ở trang Phiêu lưu, tên hành trình kèm "Vô tận", kỷ lục riêng kèm số bước đi xa nhất.
  - → `docs/rules/quest.md`, `docs/protocol-types.md`, `docs/protocol-messages.md`, `docs/crates.md`

## Quyết định

- **Cờ của lượt chơi, không phải chế độ mới.** Thêm 8 file TOML "vô tận" thì mỗi lần sửa một chế độ phải sửa hai chỗ. Mọi nơi cần biết hồi cuối hỏi `Run::last_act`.
- **Chỉ đổi sức địch từ bước 21.** Chế độ có hồi cuối dài nhất là 21 bước (chỉ số 0–20), nên cân bằng và mọi hành trình thường ra y như cũ với cùng seed.
- **`quest.json` không tăng `version`**: file cũ không có `endless` thì đọc là hành trình có hồi cuối.

## Số đo

Đo ngày 31/12/2026 bằng test tạm (đã xóa), giá trị quân của địch tính bằng phần trăm Tốt, 60 đội mỗi ô.

**Trước khi sửa** đi càng sâu địch càng yếu, vì ngân sách vượt giá quân mạnh nhất thì đội quân được bốc ngẫu nhiên: Chúa rồng 8 443 ở bước 60, còn 5 952 ở bước 120; Quân vây thành 6 282 ở bước 28, còn 4 229 ở bước 120.

**Sau khi sửa** sức địch tăng đều, trùm đuổi kịp đội của một người chơi giỏi (khoảng 17 000) ở khoảng bước 45–60, và dừng ở 12 000–16 000 từ khoảng bước 60–70 vì hết ô để thay quân. Bước 1–15 ra đúng số cũ.

Chơi giả 9 chế độ × 2 đội quân × 130 bước: trận nào cũng dựng được.

## Kiểm tra khi xong

| Lệnh | Kết quả (31/12/2026, Windows 10) |
|---|---|
| `npm run check` | qua cả 7 bước trong 673 giây: 1 452 test Rust, không test nào bị bỏ qua; 558 test vitest (43 file) |
| `npm run host:smoke` | qua (giao thức 45), có bước bắt đầu một hành trình vô tận |
| e2e | cả 10 file qua. Đã xem bốn ảnh của phần vô tận trong `app/e2e/out/quest/` (15–18) |
| Test mới | data `quest.rs` 1, `quest_rules.rs` 3, host `quest.rs` 1, `quest.test.ts` 2, một bước trong `quest.mjs` |

Test cũ phải sửa: `quest.test.ts` (kỷ lục có thêm số bước đi xa nhất), `crates/host/tests/quest.rs` (request `QuestBegin` có thêm field). Không test nào bị bỏ hay nới ngưỡng.

Sửa kèm ngoài phần Phiêu lưu: bỏ một dòng `eprintln!` gỡ lỗi còn sót trong `crates/core/tests/corps_map.rs`. Luật cấm in của `crates/core/clippy.toml` (roadmap 54) làm `npm run check` dừng ở clippy vì nó; hai `assert!` ngay dưới giữ nguyên.

**Chưa chạy**: Linux; đóng gói (`app/dist/` là của ngày 30/12/2026, chưa có Phiêu lưu).

## Chơi thử bằng tay và việc chỉ user làm được

- Phiêu lưu → Đột kích → "Đi tới đâu" → **Vô tận**: hạ trùm của hồi 1 rồi xem hành trình sang hồi 2.
- **Độ khó ở sâu chưa có người thật thử**: số đo ở trên là giá trị quân, không phải tỉ lệ thắng.

## Cách hiểu của Claude (đổi được)

Bảy điều ở cuối [đặc tả](../roadmap/55-vo-tan-moi-che-do.md#cách-hiểu-của-claude-đổi-được).

## Để lại

Cả hai việc đã làm ở [roadmap 57](57-phieu-luu-viec-de-lai.md): nút "Đi tiếp vô tận" ở trang thắng; địch có hàng quân thứ ba từ bước 41, đầy ở bước 70. Sau đó sức địch lại có trần mới (24 ô quân mạnh nhất).
