# Bản đồ code và các điểm duy nhất

Đọc trước khi viết hàm mới: việc đó có thể đã có chỗ làm. API chi tiết: [core-api.md](core-api.md), [crates.md](crates.md), [app.md](app.md), [app-renderer.md](app-renderer.md). Bẫy của từng vùng: `.claude/rules/`.

## Điểm duy nhất

Mỗi việc dưới đây chỉ có **một** chỗ làm. Code mới gọi vào đó, thiếu thì mở rộng ở đó, không viết bản thứ hai bên cạnh.

### Luật (`crates/core/src`)

| Việc | Đi qua | Vì sao |
|---|---|---|
| Sinh nước của một quân | `movegen::walk` (tự rẽ sang `quick.rs` cho quân thường, `corps.rs` cho Cờ Tư Lệnh) | Tầm nhìn, tấn công, chiếu, nước hợp lệ và bot đều hỏi nó: kiểu nước mới tự có ở mọi nơi |
| Đi một bước trên bàn | `Variant::step`, hướng của từng bên: `Variant::frame`, `Variant::orient` | Bàn lục giác, bàn tròn, Tam Quốc, bàn nhiều người. Đừng tự cộng `file`, `rank` |
| Quân đứng ở đâu sau nước đi | `movegen::final_square`, `Candidate.landing` | Khác `to` khi qua cổng, khi quân quay về |
| Ô của quân bị ăn | `Candidate::taken_on` | Khác ô hạ cánh khi bắt tốt qua đường, nhảy qua để ăn |
| Thực hiện nước lên bàn | `movegen::execute` | Dùng chung cho ván thật, thử chiếu và tìm kiếm |
| Một quân chết | `GameState::settle` | Nổ dây chuyền, chết cùng, hồi sinh |
| Danh sách nước của lượt | `GameState::legal_moves` | Lượt nhiều nước, bắt buộc ăn, nước bị kỹ năng chặn |
| Đi một nước | `GameState::apply` (hành động: `apply_action`; vật phẩm: `items.rs`) | Kiểm lại trên bàn thật |
| Bàn mà một bên tin | `ambush::believed_board`; va chạm với quân ẩn: `ambush::collision` | Nước đi tính trên bàn tin, đối chiếu với bàn thật |
| Một bên được biết gì | `view_for` (hết ván: `revealed_view`) | Mọi thứ rời authority đều qua đây |
| Địa hình đổi theo ply | `terrain::advance` | Công khai, chỉ phụ thuộc ply |
| Lặp thế, chiếu mãi, đuổi mãi | `repetition.rs` | Một thế có nhiều cách đếm tùy luật |
| Vì sao không đi được | `explain.rs` | Giao diện chỉ dịch ra chữ |
| Ghép chế độ, bàn, seed thành ván | `compose`, `ModeDef::clash` khi hai phần đụng nhau | Ván lưu ghép lại đúng như cũ |
| Mốc tộc, hệ | `synergy::add_synergy` lúc bắt đầu ván; bàn nào có mốc gì, quân nào nhận được gì ở đó: `ground::Ground` | Movegen và bot không phải biết tới tộc, hệ |
| Số ngẫu nhiên | `Rng` với seed truyền vào | Cùng seed thì cùng kết quả |

### Bot, engine, host

| Việc | Đi qua |
|---|---|
| Tạo bot theo mức | `chess_brain::create_level`, `has_levels` |
| View đưa cho bot khi ván có vật phẩm | `Brain::uses_items`: bot không biết vật phẩm nhận `chess_brain::without_items(view)` |
| Đấu trường và ô đứng của một trận Phiêu lưu | `battle::ground_of`, `battle::square_on` (`chess-quest`): luật riêng của kẻ địch, luật của trận (`world::added_rules`) và bàn rộng nằm ở đó |
| Loại quân một đơn vị của hành trình mang vào trận (trang bị, dấu ấn, `boon` của di vật) và id của nó | `outfit::fielded`, `outfit::fielded_id` (`chess-quest`): `battle::compose` và việc đếm thương vong cùng dùng |
| Điều kẻ địch cấm người chơi trong một trận Phiêu lưu | `outfit::bans_of`, `outfit::bans_now` (`chess-quest`): rỗng khi hành trình có di vật hóa giải; `fielded`, `compose`, `Run::takebacks` cùng hỏi ở đó |
| Giá một món ở cửa hàng của hành trình | `Run::price` (giảm giá, lời nguyền, phiếu); giá gốc `price_of`, giá bán thuốc `shop::sale_price` |
| Hiệu ứng của di vật, lời nguyền, thiên phú trong một hành trình | `Run::effects` (`chess-quest`); giới hạn đội `Run::cap`, thương vong `Run::casualties_rule` |
| Tiến trình giữa các hành trình (tinh thạch, thiên phú, bậc, nhiệm vụ, nhật ký) | `features/quest/meta.ts` (giao diện, `localStorage`) |
| Dịch biến thể cho Fairy-Stockfish | `chess_fsf::fsf_variant`: dịch đúng hoặc từ chối kèm lý do |
| Nói chuyện UCI với engine | `Engine` của `crates/fsf/src/engine.rs`, dùng chung cho cả ba engine |
| Snapshot gửi cho một người | `Match::snapshot` (`crates/host/src/game.rs`) |
| Thứ người chơi tự suy được từ view của mình (ô bị quân địch đang thấy ăn tới, tầm đi của một quân địch, nước này sẽ thấy thêm gì, hở quân chủ) | `chess_brain::lookout` (`threats`, `reach`, `foresee`): chỉ nhận `PlayerView`, host gọi qua `Match::threats`, `Match::foresee` |
| Viết nước đi thành chữ | `notation::describe`; kiểu cờ tướng ở `wxf.rs` |
| `VariantInfo` gửi ra giao diện | `notation::info(variant)`, không gọi `variant.info()` thẳng: nó đặt `counted_files` (bàn ghi số cột) |
| Có được phân tích trên bàn thật không | `Match::analysis_open` |
| Cơ hội thắng của một điểm số, dấu và giai đoạn của một lượt đã chấm | `analysis::chance` (phòng học cũng dùng), `mark_of_best`, `lets_go`, `phase` (`crates/host/src/analysis.rs`); dấu và giai đoạn chỉ do `Match::analyze` ghi |
| Nạp ván lưu, nhập PGN | `Match::replay`: chơi lại từng nước |

### Giao diện (`app/src/renderer/src`)

| Việc | Đi qua |
|---|---|
| Gửi một nước đi | `submit` trong `app/App.tsx`: hỏi xác nhận, cảnh báo hở Vua (`hold`), thử lại nước sai, bàn phân tích đều rẽ ở đó |
| Trợ giúp trong sương (bóng mờ, ô bị đe dọa, xem trước tầm nhìn) | `useFogAids` (`features/match/useFogAids.ts`) giữ trạng thái và hỏi host; `fogAids.ts` là hàm thuần; `Board` chỉ vẽ `aids` (`shared/board/Aids.tsx`) |
| Loại của một lượt đã chấm (dấu của host thắng mức đánh giá) | `turnKind`, `verdictMark` (`shared/lib/logic.ts`) |
| Ván còn tính hạng không, đã nhờ máy mấy lần | `offTheBooks`, `countHelp` trong `app/App.tsx` |
| Tên màu, tên và mô tả của dữ liệu | `colorName` (`shared/lib/logic.ts`), `localName`, `localDescription` (`shared/i18n/strings.ts`) |
| Id và chữ của loại quân | `baseKind`, `letterOf` (`shared/board/pieces.ts`): id có thể mang phần `__…` của ván |
| Chữ trên màn hình | `strings` (`shared/i18n`), đủ hai ngôn ngữ |
| Kênh giữa các process | `app/src/shared/ipc.ts` |

### Script

`scripts/lib/proc.mjs`: `repoRoot`, `toolEnv`, `run` (một lệnh, lấy đầu ra), `runTogether` (nhiều lệnh chỉ đọc chạy cùng lúc).

## Module của `chess-core`

| Nhóm | File |
|---|---|
| Kiểu cơ bản | `types.rs`, `board.rs`, `error.rs`, `rng.rs` |
| Dữ liệu | `piece.rs` (quân), `tile.rs` (ô), `variant.rs` (biến thể: đọc, validate, biên dịch) |
| Nước đi | `movegen.rs`, `quick.rs` (đường ngắn cho quân thường), `corps.rs` (Cờ Tư Lệnh), `flip.rs`, `players.rs` (hướng, hình bàn) |
| Ván | `game.rs` (`GameState`), `repetition.rs`, `terrain.rs`, `items.rs`, `zatrikion.rs`, `facedown.rs` (cờ úp) |
| Che giấu | `view.rs`, `ambush.rs` |
| Ghép ván | `compose.rs`, `choices.rs` (bộ quân, cấm quân, thế cờ), `lay.rs`, `scatter.rs`, `amounts.rs` (bản đồ), `synergy.rs`, `ground.rs` |
| Cho người đọc | `explain.rs`, `sheet.rs` (thư viện quân), `fen.rs` |

## Module của các crate khác

| Crate | File |
|---|---|
| `chess-brain` | `alphabeta.rs`, `search.rs`, `eval.rs` (tìm kiếm); `belief.rs`, `fog.rs`, `sight.rs`, `position.rs` (trong sương); `facedown.rs`, `duck.rs`, `partner.rs` (loại cờ riêng); `seer.rs` (mức "Bất công"); `draw.rs`; `lookout.rs` (trợ giúp cho người chơi, roadmap 64); `mate.rs`, `patterns.rs` (câu đố); `alchemist.rs` (bot dùng vật phẩm); `arena.rs` |
| `chess-host` | `lib.rs` (`Host`, phân request), `game.rs` (`Match`), `protocol.rs`, `stdio.rs` (vòng lặp dòng), `main.rs` (tham số); `clock.rs`, `saves.rs`, `import.rs`, `records.rs`, `library.rs` (kho ván đi kèm game), `notation.rs`, `wxf.rs`; `analysis.rs`, `study.rs`, `puzzles.rs`, `lessons.rs`; `prepare.rs`, `room_draft.rs`, `series.rs`, `watch.rs`, `offers.rs`; `engines.rs`; `quest.rs` |
| `chess-quest` | `run.rs` (lượt chơi), `battle.rs` (ván của một trận), `league.rs` (bảng của giải đấu), `outfit.rs` (quân ra trận là quân gì, cấm chế), `medal.rs` (huân chương), `shop.rs` (cửa hàng: bày hàng, đổi hàng, bán thuốc), `detour.rs` (lối vòng), `map.rs`, `data.rs`, `world.rs`, `view.rs` |
| `chess-fsf` | `config.rs`, `betza.rs` (dịch luật), `notation.rs`, `engine.rs`, `brain.rs`, `judge.rs` (trong sương) |

## Test ở đâu

`crates/core/tests` chia theo luật, `crates/host/tests` theo request, `crates/data/tests` theo dữ liệu; hàm dựng thế cờ dùng chung ở `crates/core/tests/common`. Test giao diện đứng cạnh file nó kiểm; e2e ở `app/e2e`. Test nào bắt buộc: [dev/testing.md](dev/testing.md).
