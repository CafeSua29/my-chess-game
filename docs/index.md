# Mục lục tài liệu

Tìm file ở đây (hay tìm từ khóa trong file này) rồi **chỉ đọc file cần**. "Mục X" trong tài liệu và comment là tên một tiêu đề. File mới trong `docs/` phải có dòng ở đây: `npm run docs:check` kiểm.

## Bắt đầu

| File | Nội dung |
|---|---|
| [progress.md](progress.md) | Trạng thái, việc đang làm, quyết định còn hiệu lực, việc chờ user |
| [roadmap/README.md](roadmap/README.md) | Bảng mọi roadmap, ý tưởng chưa xếp lịch. Nhật ký của việc đã xong ở `history/` |

## Kiến trúc và code

| File | Nội dung | Code |
|---|---|---|
| [architecture.md](architecture.md) | Tổng quan, cây thư mục, các crate, bảng script | cả repo |
| [core-map.md](core-map.md) | **Đọc trước khi viết code**: module nào làm gì, các điểm duy nhất phải đi qua | `crates/core`, `crates/host`, giao diện |
| [core-api.md](core-api.md) | API của `chess-core`, theo module | `crates/core/src` |
| [crates.md](crates.md) | API của các crate khác: data, quest, brain, fsf, pikafish, stockfish, host, embed, cli | `crates/*` |
| [app.md](app.md) | App Electron: process, IPC, cửa sổ, đường dẫn, đóng gói | `app/src/main`, `app/src/preload` |
| [app-mobile.md](app-mobile.md) | App cho Android và iOS: trang tự làm phần của main, plugin gốc, màn hình hẹp | `app/src/mobile`, `app/android`, `app/ios`, `crates/embed` |
| [app-renderer.md](app-renderer.md) | Giao diện: từng phần, file nào vẽ gì | `app/src/renderer/src` |
| [credits.md](credits.md) | Nguồn, tác giả, giấy phép của từng hình quân cờ và của kho ván; cách thêm hình mới | `app/art`, `scripts/gen-piece-art.mjs`, `data/games`, `scripts/games-library.mjs` |

## Giao thức

| File | Nội dung |
|---|---|
| [protocol.md](protocol.md) | Truyền tải, chạy host, ví dụ, cách sửa giao thức |
| [protocol-messages.md](protocol-messages.md) | Từng request, response, sự kiện |
| [protocol-types.md](protocol-types.md) | Kiểu dữ liệu: nước đi, view, snapshot, chuẩn bị ván, phòng, đồng hồ |
| [protocol-types-variant.md](protocol-types-variant.md) | Kiểu của biến thể, quân, ô, bản đồ, bot |
| [protocol-online.md](protocol-online.md) | Mã phòng, tín hiệu, TURN, kênh dữ liệu, relay |
| [protocol-history.md](protocol-history.md) | Phiên bản nào thêm gì |

## Luật chơi

| File | Nội dung | Code |
|---|---|---|
| [rules/game.md](rules/game.md) | Luật chung của mọi ván: lượt, thắng và hòa, nhập thành, phong cấp, ký hiệu | `game.rs`, `movegen.rs` |
| [rules/rules-special.md](rules/rules-special.md) | Luật chỉ có ở vài biến thể: đích, nổ, bắt buộc ăn, nhiều nước mỗi lượt, thả quân, lặp thế, đuổi mãi, con vịt, hai bàn… | `game.rs`, `repetition.rs` |
| [rules/fog.md](rules/fog.md) | Tầm nhìn, ai thấy gì, người xem, xem lại | `view.rs`, `watch.rs` |
| [rules/fog-leaks.md](rules/fog-leaks.md) | Các đường rò rỉ đã chặn và test của chúng | `view.rs` |
| [rules/ambush.md](rules/ambush.md) | Mai phục, bàn mỗi bên tin, va chạm với quân ẩn | `ambush.rs` |
| [rules/facedown.md](rules/facedown.md) | Cờ úp, cờ nửa bàn | `facedown.rs` |
| [rules/players.md](rules/players.md) | Nhiều người chơi, bàn nhiều hình, bàn tròn, Cờ Tam Quốc, nhiều người một máy | `players.rs`, `zatrikion.rs` |
| [rules/commander.md](rules/commander.md) | Cờ Tư Lệnh | `corps.rs`, `flip.rs` |
| [rules/match.md](rules/match.md) | Đồng hồ, đề nghị hòa, đi lại, phân tích, nhập PGN/FEN, lưu ván | `crates/host/src` |

## Dữ liệu: quân, ô, biến thể, chế độ

| File | Nội dung | Code |
|---|---|---|
| [rules/pieces.md](rules/pieces.md) | Định dạng file quân, validate, cách sinh nước, phong cấp, điểm `cost` | `piece.rs`, `data/pieces` |
| [rules/abilities.md](rules/abilities.md) | Kỹ năng của quân | `piece.rs`, `game.rs` |
| [rules/pieces-list.md](rules/pieces-list.md) | Mọi quân có sẵn, theo họ | `data/pieces` |
| [rules/pieces-sources.md](rules/pieces-sources.md) | Quân lấy từ game khác, tên gốc | `data/pieces` |
| [rules/variants.md](rules/variants.md) | Định dạng file biến thể, validate | `variant.rs`, `data/variants` |
| [rules/variants-list.md](rules/variants-list.md) | Mọi biến thể có sẵn, số nước mở đầu | `data/variants` |
| [rules/modes.md](rules/modes.md) | Loại cờ, cách chơi, bàn, cách ghép thành ván | `compose.rs`, `data/modes`, `data/boards` |
| [rules/map.md](rules/map.md) | Loại ô, cổng, vùng, địa hình động | `tile.rs`, `terrain.rs`, `data/tiles` |
| [rules/map-boards.md](rules/map-boards.md) | Rải địa hình theo seed, bản đồ trên bàn Tam Quốc, lục giác | `scatter.rs`, `lay.rs` |
| [rules/prepare.md](rules/prepare.md) | Bộ quân theo điểm, cấm quân, chấp quân, thế cờ, vì sao không đi được | `choices.rs`, `explain.rs` |

## Bot và engine

| File | Nội dung | Code |
|---|---|---|
| [rules/bots.md](rules/bots.md) | Danh sách bot, độ khó, Elo, đề nghị hòa, gợi ý, nhiều người | `crates/brain` |
| [rules/bots-fog.md](rules/bots-fog.md) | `alphabeta` trong sương, mai phục, cờ úp, cờ vịt, hai bàn | `belief.rs`, `fog.rs` |
| [rules/bots-search.md](rules/bots-search.md) | Tìm kiếm, lượng giá, tốc độ | `search.rs`, `eval.rs` |
| [rules/bots-measured.md](rules/bots-measured.md) | Mọi số đo, và những hướng đã thử mà không dùng | `chess-cli selfplay`, `elo` |
| [rules/fsf.md](rules/fsf.md) | Fairy-Stockfish: binary, cách chơi, lỗi đã gặp | `crates/fsf` |
| [rules/fsf-variants.md](rules/fsf-variants.md) | Fairy-Stockfish dịch được biến thể và quân nào | `config.rs`, `betza.rs` |
| [rules/pikafish.md](rules/pikafish.md) | Pikafish (cờ tướng) | `crates/pikafish` |
| [rules/stockfish.md](rules/stockfish.md) | Stockfish (cờ vua) | `crates/stockfish` |

## Quanh ván cờ

| File | Nội dung | Code |
|---|---|---|
| [rules/club.md](rules/club.md) | Câu đố, luyện tập, bài học, thống kê, xem lại ván | `features/club`, `data/puzzles`, `data/lessons` |
| [rules/study.md](rules/study.md) | Phòng học, khai cuộc, kỳ phổ, kho ván đi kèm game | `features/study`, `data/openings`, `data/endgames`, `data/games`, `crates/host/src/library.rs` |
| [rules/quest-modes.md](rules/quest-modes.md) | Phiêu lưu, roadmap 60: mười chế độ mới (hạn lượt, giải đấu, cờ tự hành, nâng cược…), lời nguyền và bậc, tinh thạch và thiên phú, nhiệm vụ, nhật ký | `crates/quest` (`league.rs`), `data/quest/{curses,perks,missions}.toml`, `features/quest/meta.ts` |
| [rules/quest-growth.md](rules/quest-growth.md) | Phiêu lưu, roadmap 67: huân chương (lớp nâng cấp thứ ba của quân), dấu ấn `wild`, `brittle`, `fades`, di vật đếm việc và `drawback`, đổi hàng và bán thuốc, cấm chế của kẻ địch, lối vòng, bộ sưu tập | `crates/quest` (`medal.rs`, `shop.rs`, `detour.rs`, `outfit.rs`), `data/quest/{medals,detours,marks,relics,foes}.toml`, `features/quest/{QuestTerms,QuestCollection}.tsx`, `collection.ts` |
| [rules/quest-trials.md](rules/quest-trials.md) | Phiêu lưu, roadmap 63: chặng thử thách (trận có mục tiêu riêng), chặng cờ thế, thuốc uống, di vật và trang bị cho sức mạnh của quân, dấu ấn | `crates/quest` (`outfit.rs`), `data/quest/{trials,marks}.toml`, `features/quest/{QuestPuzzleStage,QuestTrialCard}.tsx` |
| [rules/quest.md](rules/quest.md) | Phiêu lưu (PvE): hành trình, di vật, thuốc và vật phẩm trong ván, trang bị, kẻ địch | `crates/quest`, `items.rs`, `features/quest`, `data/quest` |
| [rules/synergy.md](rules/synergy.md) | Tộc, hệ, mốc của bộ quân, ấn, số đo | `synergy.rs`, `data/traits` |
| [rules/ladder.md](rules/ladder.md) | Tài khoản, xếp hạng, ghép trận, thách đấu, bạn bè | `app/src/main/ladder` |

## Phát triển

| File | Nội dung |
|---|---|
| [dev/environment.md](dev/environment.md) | Cài công cụ, phiên bản, đóng gói, lỗi build |
| [dev/packaging.md](dev/packaging.md) | Đóng gói cho macOS, Android, iOS: công cụ, ký, cài lên máy |
| [dev/testing.md](dev/testing.md) | Các lớp kiểm tra, cổng `npm run check` |
| [dev/testing-core.md](dev/testing-core.md) | Test bắt buộc: luật lõi, quân, bản đồ, các con số perft |
| [dev/testing-games.md](dev/testing-games.md) | Test bắt buộc: luật của từng loại cờ |
| [dev/testing-data.md](dev/testing-data.md) | Test bắt buộc: dữ liệu, chế độ chơi |
| [dev/testing-brain.md](dev/testing-brain.md) | Test bắt buộc: bot, ba engine |
| [dev/testing-host.md](dev/testing-host.md) | Test bắt buộc: host, online |
| [dev/testing-ui.md](dev/testing-ui.md) | Test bắt buộc: giao diện (vitest, cửa sổ, hành trình) |
