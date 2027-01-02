---
paths:
  - "crates/brain/**"
  - "crates/cli/**"
  - "docs/rules/bots*.md"
---

# Quy tắc khi sửa và đo bot

- **Tìm kiếm với một nước hợp lệ** trả ngay nước đó, điểm 0: cần **điểm** của thế thì gọi `search::weigh`, không gọi `search`.
- **Tìm kiếm chọn lọc của `alphabeta`** (`search::is_plain`, 27/12/2026): bỏ lượt thử, tìm nông nước muộn, cắt theo lượng giá và bỏ nước ăn lỗ chỉ đúng khi một nước đi không bao giờ hại bên đi, nước ăn chỉ lấy đúng quân bị ăn, và không có gì bị che. Luật mới phá một trong các điều đó (nổ, bắt buộc đi hay ăn, cách thắng khác, lượt nhiều nước, bí mật) phải thêm vào `is_plain`, nếu không bot cắt nhầm nhánh. `GameState::moves_to_try` trả cả nước để quân royal bị chiếu: chỉ dùng ở chỗ sẽ `apply` từng nước và bỏ qua nước bị từ chối; không đưa cho view, bot khác hay chỗ đếm nước. Đổi tìm kiếm thì đo bản mới đấu bản cũ (`selfplay --opening 6`), không chỉ đếm nút: history và LMP giảm nút mà không thắng thêm.
- **Đo nhiều cách cùng lúc** thì cách cao nhất phải đo lại bằng seed khác trước khi tin: roadmap 43 thấy 62,5% thành 51,7%.
- **`selfplay` mặc định chơi `fog`**: đo bot ở cờ không sương mà quên `--variant standard` thì trận vẫn chạy và ra số, nhưng là số của bot trong sương (27/12/2026 mất nửa giờ đo vì thế). Dòng kết quả có ghi tên biến thể: đọc nó.
- **Đo bot với giới hạn nút** thì thêm `selfplay --opening 6`: không có khai cuộc ngẫu nhiên, trăm ván chỉ là vài ván lặp lại, và roadmap 32 đã thấy "83%" thành 52% khi đo đúng.
- **Bot và vật phẩm** (roadmap 57): tìm kiếm không biết nước `use`. Bot mới muốn dùng vật phẩm thì trả `uses_items() = true` và tự lo; mọi bot khác phải tiếp tục nhận view qua `without_items` (chỗ gọi: `bots_move`, `replay` của `crates/host/src/game.rs`). `Alchemist` chấm bằng giá quân trên view của nó: sửa nó thì chạy `cargo test -p chess-brain --test alchemist` và `-p chess-data --test quest_more`.
- **Câu đố** (`data/puzzles`) do `chess-cli puzzles` sinh ra; đổi luật của một biến thể thì chạy test `every_puzzle_is_solved_by_its_line`, hỏng thì sinh lại file.
- **Bóng mai phục của bot** (`Ghost.lurks`, roadmap 39): không sương thì `Position::from_view` không có quân ẩn; code tìm kiếm mới của `alphabeta` dùng `AlphaBetaBrain::position`.
- **Bài học** (`data/lessons`): FEN và lời giải viết tay; test `every_lesson_is_solved_by_its_solution` chơi thử từng bước, chạy nó sau khi sửa.
- **Phối hợp ở bughouse** (roadmap 48, `partner.rs`): bot chỉ nghĩ được khoảng 2 nước ở 100 ms, nên việc gì lấy bớt giờ nghĩ đều làm nó yếu đi (30% giờ: còn 27% điểm). Việc thêm thì chạy ở thread riêng và phải đo. Người đi kế tiếp có khi là đối thủ của **đồng đội** (sau Trắng, Đỏ), có khi là đối thủ của mình (sau Đen, Lam): code xét "nước sau Vua bị bắt" phải hỏi bàn nào đi trước. `MateSolver` có test so với cách thử hết mọi nước, sửa nó thì chạy `tests/mate.rs`.
- **Câu đố cờ vịt** (roadmap 46): mỗi lượt là hai bước, `Puzzle.mate` là số **lượt** (field đọc lúc nạp), đừng tính lại từ `moves.len()`. `MateSolver` chỉ coi đi quân và đặt vịt là một nước khi được hỏi giải; tìm chiếu hết của bot (`checks_only`) bỏ qua các lượt đó.
- **`data/puzzles/xiangqi-gain.toml`, `data/endgames`** do `chess-cli finds` sinh ra với Pikafish: đổi luật cờ tướng thì sinh lại, đừng sửa tay. `data/openings` thì viết tay. Đổi cách nhận thế chiếu hết (`crates/brain/src/patterns.rs`) thì chạy `chess-cli retag data/puzzles/xiangqi.toml`.
- **`data/puzzles/xiangqi-master.toml`** (roadmap 61) do `chess-cli puzzles --variant xiangqi --games` sinh ra từ kho ván `data/games/xiangqi`: thế chiếu hết ở các nước cuối của ván đấu thật, mỗi câu có chủ đề `master` và `source` (hai kỳ thủ, giải). Làm lại kho ván hay đổi luật cờ tướng thì sinh lại file này; đổi cách nhận thế chiếu hết thì `retag` cả nó.
