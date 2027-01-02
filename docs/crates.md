# Các crate ngoài `chess-core`

## Các crate còn lại

**`chess-data`**: `Catalog::load(dir)` đọc `pieces/*.toml`, `tiles/*.toml` (thư mục này tùy chọn), `modes/*.toml` và `boards/*.toml` (tùy chọn, roadmap 14; ghép thử mọi chế độ × bàn với seed 0 khi nạp, chia cho mọi nhân CPU bằng `side_by_side`) rồi `variants/*.toml` theo thứ tự tên file không tính đuôi, và validate mọi file (id quân và id ô phải trùng tên file, tag của ô phải có quân khai báo, id biến thể không trùng, phải có ít nhất một biến thể). `Catalog::tiles()` trả các loại ô. `Catalog::load_default(Option<&Path>)` chọn thư mục theo thứ tự: tham số, `CHESS_DATA_DIR`, `find_data_dir()`. `summaries()` trả danh sách cho giao diện. `modes()`/`boards()` (loại cờ rồi cách chơi, mỗi lớp theo `order`; bàn theo diện tích), `mode_infos()`, `board_infos()`, `mode(choice) -> Result<ModeDef, String>` (roadmap 18: đọc `army+rule+…` theo thứ tự bất kỳ, xếp cách chơi theo danh sách, thiếu loại cờ thì lấy loại cờ đầu; `LEGACY_MODES` giữ `chaos` của roadmap 14 đúng như cũ), `compose(mode, board, seed) -> Result<Variant, String>` (nhận chuỗi như `mode`). `variant(id)` là biến thể viết tay như file ghi; `variant_for(id, seed)` (roadmap 33) là biến thể của ván có seed đó, với bản đồ `[scatter]` đã rải (host dùng nó cho mọi ván của biến thể viết tay); biến thể có `[scatter]` được thử với seed `0, 1, 2, u64::MAX` khi nạp.

**`chess-quest`** (roadmap 51, luật ở [rules/quest.md](rules/quest.md)): dữ liệu `QuestData` (`QuestModeDef`, `WarbandDef`, `RelicDef` với `RelicEffect`, `PotionDef`, `GearDef`, `EventDef`, `FoeDef`, `ArenaDef`; mọi struct `deny_unknown_fields`) do `chess-data` đọc từ `data/quest/*.toml` và kiểm lúc nạp (`Catalog::quest()`, `Catalog::quest_world()` cho `World`: túi quân, đấu trường đã ghép thử, giá). `Run::begin(world, mode, warband, seed)`, `Run::without_end(world)` (roadmap 55: không có hồi cuối; `Run::last_act` là chỗ duy nhất trả lời hồi cuối là hồi nào), `Run::act(world, &Action)` (mọi việc ngoài trận), `Run::battle()`, `Run::finish_battle(world, &Report)` (thắng, thua, hòa và quân nào còn), `Run::abandon()`, `Run::check(world)` (file lượt chơi đọc lại có còn hợp dữ liệu không). `battle::compose(world, run, battle) -> Composed { variant, satchel, bot, level, … }` dựng `Variant` của trận từ một cách chơi có sẵn trên bàn của đấu trường (chữ nhật hai người rộng từ 8 cột, hay chữ thập ba người), các đội quân, thuốc thành `items`, trang bị thành loại quân `<quân>__<trang bị>`. Roadmap 57: `Composed` có thêm `enemies` (số bot) và `enemy_satchel`; `World::ground(id, foe)` và `grounds_of(mode, foe, act)` trả đấu trường **theo kẻ địch** (luật riêng của nó đã ghép vào), `battle::ground_of(world, battle)` là đấu trường của một trận, `battle::square_on(ground, slot)` là ô của một chỗ đứng (bàn rộng thì lệch vào giữa), `battle::deepen` thêm hàng thứ ba; `Action::Merge`, `Action::Continue`; `Unlock` trên `QuestModeDef` và `WarbandDef`. `battle::draw_army` bốc đội địch theo ngân sách, `battle::hire_officers` thay lính bằng quân mạnh khi hành trình đi sâu. **Roadmap 60** (luật ở [rules/quest-modes.md](rules/quest-modes.md)): `Run::start(world, &Start { mode, warband, seed, level, perks })` (bậc và thiên phú; `begin` là bản không có gì), `Action::Raise`, `Run::effects` (di vật, lời nguyền, thiên phú qua một chỗ), `Run::cap`, `casualties_rule`, `rests`, `may_raise`, `shards`; `league.rs` (`Standing`, `table`, `play_round`, `leads`, `ranked`); `World::grounds_of(mode, foe, twist, act)`, `ground_under(id, rules)`, `rules_named(id)`, `world::added_rules(foe, twist)`; `Composed.auto`; dữ liệu `CurseDef`, `PerkDef`, `MissionDef` với `Goal`, `FoeDef.mirror`, `ArenaDef.named`. **Roadmap 63** (luật ở [rules/quest-trials.md](rules/quest-trials.md)): dữ liệu `TrialDef` với `TrialGoal`, `PuzzleRules`, `MarkDef`, `Who` (nhóm quân một `boon` của di vật áp vào), `PotionDef.drink` (`is_tonic`), `GearDef.boon`; `NodeKind::Trial`, `NodeKind::Puzzle`, `Stage::Puzzle`, `Battle.trial`, `Action::Drink`, `Loot::Mark`, `Unit.mark`; `Run::judge_trial(world, &taken)` (host gọi sau mỗi nước có quân địch mất: mục tiêu đạt chưa), `TrialGoal::is_judged_in_play`, `Ground::hides`, `Ground::takes_trial`, `World::offers_trial(mode, trial)` (thử thách đếm quân chỉ đánh ở đấu trường không che gì), `Run::answer_puzzle(world, solved)` (host báo một nước giải xong hay sai), `Run::puzzle_tries`; `outfit::fielded(world, run, unit, bans)` và `fielded_id` (loại quân một đơn vị mang vào trận, và id của nó). **Roadmap 67** (luật ở [rules/quest-growth.md](rules/quest-growth.md)): `medal.rs` (`MedalDef`, `Feat`, `FeatDef`; `Run::takes_medal`, vàng, chiến công, giữ mạng, tự luyện), `shop.rs` (`Run::restock_price`, `sale_price`; việc `Restock`, `Sell`), `detour.rs` (`DetourDef`, `Run::detour`; việc `Detour`), `outfit::bans_of` và `bans_now` (cấm chế đang có hiệu lực); dữ liệu `Ban`, `Count`, `Wild`, `RelicDef.drawback`, `RelicEffect::adds_up`, `MarkDef.{wild, brittle, fades}`, `FoeDef.bans`, `QuestModeDef.detours`; `Unit.{medal, marked_for, decorated_for}`, `Loot::Medal`, `Run.{allies, coupons, pledged}`, `Run::price`, `Run::renew(world)` (host gọi lúc nạp: dấu ấn cũ nay là huân chương thì chuyển sang ô huân chương); `Stage::Battle` giữ `Box<Battle>`. `Run::view(world) -> QuestView` là thứ duy nhất ra khỏi host: chặng `battle` chỉ nêu loại quân địch. Đường đi (`map::draw`) và mọi lần bốc dùng `chess_core::Rng` từ seed của lượt chơi.

**`chess-brain`**:

```rust
pub trait Brain: Send {
    fn id(&self) -> &'static str;
    fn choose_move(&mut self, &Variant, &PlayerView) -> Option<Move>;
}
// trait Brain còn có fn observe(&Variant, &PlayerView, played: &Move): nạp ván lưu thì bot nhớ lại như lúc chơi
// fn uses_items(&self) -> bool (mặc định false, roadmap 57): bot nhận cả nước `use` và túi đồ; bot khác nhận view đã qua without_items
pub fn without_items(view: &PlayerView) -> PlayerView;   // bỏ nước `use` và túi đồ, trừ khi đó là những nước duy nhất
pub struct Alchemist;   // new(Box<dyn Brain>): bọc một bot, dùng vật phẩm khi lợi từ 3 Tốt (rules/quest.md), còn lại để bot bên trong đi
pub const AVAILABLE: &[(&str, &str)];        // (id, mô tả tiếng Việt); DESCRIPTIONS_EN cùng thứ tự
pub fn create(id: &str, seed: u64) -> Option<Box<dyn Brain>>;
pub const LEVELS: u32 = 5; pub const DEFAULT_LEVEL: u32 = 4;   // roadmap 06
pub fn create_level(id, seed, level) -> Option<Box<dyn Brain>>; pub fn has_levels(id) -> bool;
pub fn alphabeta_level(level) -> (Limits, blunders_per_thousand);
pub mod arena { fn play_game(..); fn play_match(..);   // trọng tài cho bot đấu bot; roadmap 29: hơn hai người thì A ngồi ghế i % số người, B mọi ghế khác
    fn performance(games: &[(f64, f64)]) -> Option<(f64, f64)> }   // roadmap 24: Elo và sai số 95% từ (Elo đối thủ, điểm)
pub struct AlphaBetaBrain;  // new(seed): 500 ms/nước (PLAYER_TIME); with_limits(seed, Limits); with_level(seed, level); last_search(); last_fog(); belief(); with_judges(Vec<Box<dyn Judge>>) (roadmap 41)
pub mod position {          // dựng GameState chỉ từ PlayerView
    struct Position { state: GameState }  fn Position::from_view(&Variant, &PlayerView) -> Result<Position, PositionError>;
    fn Position::from_view_and_board(&Variant, &PlayerView, Board) -> Result<Position, PositionError>;  // view + một bàn đoán
    fn view_board(&Variant, &PlayerView) -> Result<Board, PositionError>;   // bàn chỉ có quân nhìn thấy
    enum PositionError { NoRoyalInSight(Color), Mismatch(String) }
    fn position_key(&Variant, &GameState) -> u64;   // khóa Zobrist cho bảng chuyển vị và lặp thế; tính cả pending, borrowed, ô bom
}
pub mod search {            // roadmap 03 dùng lại
    struct Limits { nodes: u64, depth: u32, time: Option<Duration> }  // Limits::nodes(n): tất định; Limits::time(d)
    struct SearchResult { best: Option<Move>, score: i32, depth: u32, nodes: u64 }   // score gần MATE = thắng/thua chắc
    fn search(&Variant, root: &GameState, moves: &[Move], history: &[u64], Limits) -> SearchResult;
    // nước mà sau đó cùng một bên đi tiếp (lượt nhiều nước) không đổi dấu điểm; mỗi bước tốn một ply độ sâu
    enum Eval { Full, Fog }   // lượng giá dùng trong cây
    fn score_moves(&Variant, root: &GameState, moves: &[Move], depth: u32, Eval, Limits) -> Option<Vec<Option<i32>>>;  // điểm từng nước, cửa sổ đầy
}
pub mod eval { fn evaluate(&Variant, &GameState) -> i32; fn evaluate_board(&Variant, &Board, to_move) -> i32;   // điểm của bên tới lượt
    fn evaluate_fog(&Variant, &GameState) -> i32; const ROYAL_THREAT: i32 }   // vật chất ± quân royal bị tấn công, cho các lần đoán
pub mod belief {            // roadmap 03: bot nhớ gì về quân địch trong sương
    struct Ghost { kind, square, seen_at, in_sight, gone, unmoved }
    struct Beliefs { … }   // roadmap 35: một Belief cho mỗi đối thủ (ván sương hơn hai người); fn update, chose, draw(.., count, &mut Rng) -> Vec<Board>
    struct Belief  fn update(&Variant, &PlayerView); fn chose(.., &Move); fn ghosts() -> &[Ghost]; fn sampler(.., &Board) -> Sampler
    struct Sampler  fn draw(&Variant, &mut Rng) -> Board   // một lần đoán bàn thật
}
pub mod fog {               // roadmap 03: chọn nước trên nhiều lần đoán, chạy trên vài thread, gộp theo thứ tự đoán
    struct FogChoice { best: Move, guesses: usize, judged: usize, scores: Vec<(Move, Option<i64>)> }   // scores: kỳ vọng thắng trung bình trừ phạt lặp, phần triệu
    fn choose(&Variant, &PlayerView, &Belief, moves: &[Move], repeats: &[u32], Limits, &mut Rng, judges: &mut [Box<dyn Judge>]) -> Option<FogChoice>;
    trait Judge: Send { fn judge(&mut self, &Variant, guess: &GameState, moves: &[Move]) -> Option<Vec<Option<i32>>>; }   // roadmap 41: chỉ nhận bàn đoán
    fn threads() -> usize;   // số bàn đoán chấm cùng lúc, tối đa 4
    // repeats[i]: số lần bot đã đi moves[i] từ đúng cảnh này (AlphaBetaBrain nhớ theo khóa cảnh của view)
}
// mod sight (riêng): dự phòng khi không đoán được thế nào, tìm nước ăn quân qua lại trên bàn nhìn thấy
```

```rust
pub const UNFAIR_LEVEL: u32 = LEVELS + 1; pub const UNFAIR_TIME: Duration;   // roadmap 14: mức 6
pub mod seer {              // bot nhìn xuyên sương, chỉ host dùng, chỉ ván offline
    trait Seer: Send { fn id(&self) -> &'static str; fn choose_move(&mut self, &Variant, &GameState) -> Option<Move>; }
    struct SeeingSearch;    // new(seed): SEER_TIME 1,5 s/nước; with_limits(seed, Limits); id() = "alphabeta"
}
```

`trait Brain` không bao giờ nhận `GameState`. Bot nhìn xuyên sương là trait riêng `Seer` (trên), không bao giờ là `Brain`. `fog` là chỗ duy nhất của `chess-brain` dùng thread (`std::thread::scope`); kết quả gộp theo thứ tự lần đoán nên giới hạn theo số nút vẫn tất định.

**`chess-fsf`** (roadmap 05, chi tiết ở [rules/fsf.md](rules/fsf.md)):

```rust
pub fn fsf_variant(&Variant) -> Result<FsfVariant, Vec<String>>;   // một mục [fc-<id>] của variants.ini, hoặc mọi lý do không dịch được (tiếng Việt)
pub fn fsf_section(&Variant) -> Result<FsfVariant, Vec<String>>;   // như trên nhưng luôn là mục ini, kể cả khi fsf_variant chọn `xiangqi` có sẵn của engine
pub fn is_xiangqi(&Variant) -> bool;   // bản dịch trùng hẳn cờ tướng của engine (Pikafish hỏi hàm này)
pub fn is_chess(&Variant) -> bool;     // bản dịch trùng các dòng của cờ vua, không kể chỗ quân đứng (Stockfish hỏi hàm này; Chess960 cũng là cờ vua)
pub struct FsfVariant { name, ini, builtin: bool, … }  fn letter(KindId) -> char; fn promotion_style(KindId) -> PromotionStyle
    // builtin (roadmap 29): name là biến thể có sẵn của engine (janggi, xiangqi…), ini rỗng, chỉ cần select_variant
pub fn view_fen(&FsfVariant, &Variant, &PlayerView) -> Result<String, String>;   // từ chối view có sương hoặc quân ẩn
pub fn before_the_pass(&FsfVariant, &Variant, &PlayerView) -> Result<Option<(String, String)>, String>;   // roadmap 29: đối thủ vừa bỏ lượt → (FEN trước đó, nước bỏ lượt)
pub fn uci_move(&FsfVariant, &Variant, &PlayerView, &Move) -> Result<String, String>;
pub fn find_move(&FsfVariant, &Variant, &PlayerView, uci: &str) -> Option<Move>;    // tìm trong view.legal_moves
pub mod betza { struct Moves; fn from_betza(&str) -> Moves; fn to_betza(&Moves) -> Result<String, String> }  // chép đúng bộ đọc của FSF 14
pub mod engine { enum Budget { Time(Duration), Nodes(u64) }
    struct Engine  fn start(binary, work_dir); fn load_variants(file_name); fn select_variant(name);
        fn set_option(..); fn legal_moves(fen) -> Vec<String> /* go perft 1 */; fn best_move(fen, Budget) -> Option<String>;
        fn best_move_after(fen, played: &[String], Budget, only) /* position fen … moves …, roadmap 29 */ }
pub struct FsfSetup { pub binary: PathBuf, pub work_dir: PathBuf }
pub struct Session;   // start(&FsfSetup, &Variant): nạp biến thể và so perft 1 ở thế ban đầu với core; choose(..)
pub struct FsfBrain;  // impl Brain; trong sương là AlphaBetaBrain có FsfJudge (guesser()); new(setup, seed): 500 ms/nước; with_budget(..); with_level(setup, seed, level); with_rating(setup, seed, elo, time) (UCI_Elo trong RATINGS = 500..=2850, thước đo Elo); prepare(&Variant); fell_back()
pub fn fsf_level(level) -> (Duration, skill_level);   // roadmap 06
pub struct FsfJudge;  // impl Judge (roadmap 41); start(&FsfSetup, &Variant); start_all(..): một cho mỗi thread
pub fn plays(&Variant) -> Result<(), Vec<String>>;   // bot fsf chơi được không: fsf_variant, hoặc trong sương là chấm bàn đoán
pub const FSF_ID: &str = "fsf"; pub const FSF_DESCRIPTION: &str; pub const FSF_DESCRIPTION_EN: &str; pub const BINARY_ENV: &str = "FOG_CHESS_FSF";
pub fn find_binary() -> Option<PathBuf>;
```

Chỉ `engine.rs` chạy process và thread (một thread đọc stdout của engine). `FsfBrain` không nằm trong `chess_brain::AVAILABLE`: host thêm nó khi có binary, vì `chess-brain` không biết gì về process ngoài.

**`chess-pikafish`** (roadmap 47, chi tiết ở [rules/pikafish.md](rules/pikafish.md)):

```rust
pub fn plays(&Variant) -> Result<(), String>;   // đúng luật cờ tướng, không sương
pub struct PikafishSetup { pub binary: PathBuf }
pub struct Strength { budget, lines, chance, careless }  fn pikafish_level(level) -> Strength;
pub struct PikafishBrain;   // impl Brain; with_level(setup, seed, level), prepare(&Variant)
pub struct Session;         // start(&PikafishSetup, &Variant); judge(view, nodes, count): cùng thế cùng điểm; glance(..): nhanh, còn nhớ bộ đệm
pub fn view_fen(&PlayerView) -> Result<String, String>;  fn uci_move(&Move);  fn find_move(&PlayerView, uci)
pub fn install(archive: &Path, into: &Path) -> Result<PathBuf, String>;   // .7z đã kiểm SHA-256 → năm file cần dùng
pub fn find_binary() -> Option<PathBuf>;   pub const BINARY_ENV: &str = "FOG_CHESS_PIKAFISH";
```

**`chess-stockfish`** (chi tiết ở [rules/stockfish.md](rules/stockfish.md)):

```rust
pub fn plays(&Variant) -> Result<(), String>;   // đúng luật cờ vua (cả Chess960), không sương
pub struct StockfishSetup { pub binary: PathBuf }
pub struct Strength { budget, rating: Option<u32> }  fn stockfish_level(level) -> Strength;   // RATINGS = 1320..=3190 (UCI_Elo)
pub struct StockfishBrain;  // impl Brain; with_level(setup, seed, level), prepare(&Variant), fell_back()
pub struct Session;         // start(&StockfishSetup, &Variant); choose(view, budget); judge(view, nodes, count): cùng thế cùng điểm; glance(..)
pub fn view_fen(&Variant, &PlayerView) -> Result<String, String>;  fn uci_move(&Move);  fn find_move(&PlayerView, uci)
    // FEN của cờ vua; quyền nhập thành kiểu Shredder khi fischer_castling; từ chối thế mà cờ vua không có
pub fn install(archive: &Path, into: &Path) -> Result<PathBuf, String>;   // .zip hay .tar.gz đã kiểm SHA-256 → ba file cần dùng
pub fn find_binary() -> Option<PathBuf>;   pub const BINARY_ENV: &str = "FOG_CHESS_STOCKFISH";
```

**`chess-host`**: không phụ thuộc kiểu truyền tải.

- `lib.rs`: `Host::new(catalog)`, `with_fsf(FsfSetup)`, `with_saves(dir)`, `with_time(now)` (đồng hồ giả cho test); `handle(Request) -> Response` (giao diện của máy này), `handle_from(Client, Request) -> (Response, Vec<(Client, Event)>)` với `Client::Local | Client::Peer(u32)`, `handle_line(&str) -> Vec<String>` (một response rồi các dòng sự kiện). Phiên hiện tại là `Session::Idle | Solo { game, setup } | Room(Room)` (`Setup` có `mode`, `board` khi ván là một chế độ: `resolve_variant` ghép biến thể từ chúng và seed); `Room` giữ biến thể, đồng hồ, màu và tên chủ phòng, các ghế khách (`Vec<Option<Guest>>`: `name`, `token`, `peer`), ván và ai đã xin đấu lại. Roadmap 24: `Setup.people` (người ở máy này; `human` là người đang ngồi, `seat_next` tự đổi người khi ván không che gì), `Setup.bots`; `take_seat`, `start_room`, `remove_guest`.
- `game.rs`: `Match` = một ván, mỗi màu một ghế (`Seat::Local | Bot { mind, id, level } | Remote`; `Mind::Brain(Box<dyn Brain>) | Seer(Box<dyn Seer>)`, `Seer` chỉ ở mức 6 của ván offline), giữ `GameState`, đồng hồ, danh sách lượt (mỗi nước ghi hai bản: người đi biết và sự thật) và mọi nước đã đi (để lưu). `snapshot(color, now)` là thứ duy nhất đi ra ngoài.
- `notation.rs` (ký hiệu đại số), `clock.rs` (đồng hồ của mọi người chơi, giới hạn thời gian; roadmap 35: chờ người mất kết nối tối đa `MAX_AWAY_MS`), `saves.rs` (file lưu, tên file an toàn; `fen` cho ván nhập từ FEN; roadmap 35: `room` cho ván của phòng online, mở lại bằng `ResumeRoom`), `series.rs` (roadmap 27: trận hai lượt đi – về, `Series { game, earlier }`: `check`, `next` đổi màu, `view` theo phần người nhận biết; điểm của ván đã xong là `GameState::match_points`; roadmap 30: `earlier_points` cho `PlayerView` ở ván cuối, để bot chơi cho tổng điểm).
- Roadmap 17: `analysis.rs` (`judge`: tìm kiếm `ANALYSIS_NODES` nút trên thế thật; roadmap 40: `Analyst` chọn Fairy-Stockfish hay tìm kiếm của mình, một lần cho cả ván, `Host::offer_analyst` đưa engine cho ván trước khi chấm; `verdict`; `Sandbox`: bàn phân tích của một người, `view` lộ hết, `play`, `undo`, `best`), `import.rs` (`read(text) -> ImportText`: FEN hay PGN và các header (`Variant`, `VariantId`, `Game`…); `play(variant, start, moves)`: so từng nước với ký hiệu của nước hợp lệ, rồi với nước viết bằng ô (`e2e4`, `g1f3`, `f1-c4`), rồi ký hiệu WXF trên bàn 9×10; roadmap 29: `other_name(name)` tra tên biến thể của chương trình khác ("Chinese Chess", "King of the Hill"…), `plain_fen(variant, fen)` đổi chữ quân lạ (`h e` của cờ tướng) và quyền nhập thành kiểu Shredder sang FEN của biến thể). `Match` giữ thêm lời đề nghị hòa (`by` và những người đã đồng ý), lời xin đi lại, các thế đã chấm (`judged`, theo số nước) và bàn phân tích của từng người (`sandboxes`); `analysis_open()` quyết định khi nào phân tích được. Roadmap 32: `judge` chấm cho mấy người cũng được (`search::weigh`, `eval::standing`); `import::is_chess960` nhận ra thế Chess960 và `Variant::with_fischer_castling` dựng biến thể cho nó; nhập thành Chess960 nằm ở `movegen::fischer_castle`, `castle_path`, quyền nhập thành trong FEN ở `fen::grant_castling`, `fischer_rights`.
- Roadmap 40, `notation.rs`: quân ăn mà đứng yên viết ô bị ăn (`in_place`, cách cũ là `old_shot`, chỉ để đọc PGN cũ); quân của cờ khác trên bàn Cờ Tư Lệnh (`!Variant::moves_as_a_unit`) viết như ở cờ của nó.
- Roadmap 28: `prepare.rs` (`Preparation` → `Choices`: bốc quân, kiểm luật, `rules`, `draw`, `ban`), `puzzles.rs` (câu đang giải, chạy bên cạnh ván). Câu chuyện trong phòng (`Say`) nằm ở `lib.rs`.
- Roadmap 39: `watch.rs` (`Watchers`: người xem của phòng, không có ghế; `watch_room`, `watch_from`, `show_watchers`, `remove_watcher`; `Room::tell_watchers` gửi view sau mỗi lần ván đổi). View của họ là `chess_core::watched_view`, danh sách nước là `Match::watched_records`.
- Roadmap 31: `room_draft.rs` (`RoomDraft`: phần chuẩn bị của phòng, lượt cấm theo thứ tự màu, `preparation` ghép bộ quân của từng người thành `Preparation`, `view` chỉ có bộ quân của người nhận). Luồng (`open_match`, `bot_bans`, `try_start`, `bring_army`, `room_ban`) nằm ở `lib.rs`.
- Roadmap 46: `RoomOdds` (ai chấp ai những gì trong phòng) nằm ở `Room.odds`; `settle_odds` bỏ quân và đặt giờ cho đúng màu của người chấp trước mỗi ván.
- Roadmap 45: `lessons.rs` (bài học đang mở, chạy cạnh ván như câu đố; bài đọc từ `data/lessons`, `Catalog::lessons`); ván dở tự lưu (`Host::keep_current` sau mỗi request làm ván đổi, `saves.rs`); ván chỉ có bot (`Match.watched`, mỗi `PlayBots` một lượt); `clock.rs` có trễ, byoyomi, chấp giờ, tạm dừng.
- Roadmap 47: `engines.rs` (tìm Pikafish, và từ 27/12/2026 cả Stockfish, lại mỗi lần cần, vì người chơi có thể cài trong lúc app chạy: `Installed`), `study.rs` (thế cờ không thuộc ván nào: nước tốt nhất, so một nước, khai cuộc và tàn cuộc), `records.rs` (đọc PGN nhiều ván có biến phụ, ghi chú), `wxf.rs` (đọc, viết nước cờ tướng kiểu WXF, Việt Nam, chữ Hán). Chi tiết: [rules/study.md](rules/study.md).
- Engine của `fsf` được thử một lần, lúc `ListBrains` hay `NewGame` đầu tiên cần tới (`Fsf::Unchecked` → `Starting` → `Ready { variants }` hoặc `Broken`). Lần chạy đầu của mọi engine ngoài nằm ở thread riêng (`engines::Trial`, roadmap 50): request đầu tiên chờ tối đa 10 giây, các request sau không chờ, engine có 180 giây để trả lời. Engine đã qua lần thử thì mỗi lần mở ván có 30 giây để khởi động (`START_TIME` trong `crates/fsf/src/engine.rs`; máy ảo giả lập cần 8 tới 10,5 giây). `offers.rs`: ván nào ghép từ menu thì một engine chơi được (`composed_games`).
- `main.rs` chỉ đưa tham số cho `stdio::run`, nơi đọc `--data`, `--fsf`, `--saves` rồi chạy vòng lặp: đọc từng dòng, gọi `handle_line`, ghi các dòng trả về, flush; thoát êm khi stdin hoặc stdout đóng. Chi tiết: [protocol.md](protocol.md).

**`chess-cli`**: `play` chạy qua chính `Host` và chỉ in `PlayerView` của người chơi (`?` = sương, `.` = trống, chữ HOA = Trắng; lệnh phụ `moves`, `resign`, `quit`). `selfplay --a --b --games --seed --variant --verbose [--movetime <ms> | --nodes <n>] [--level-a <1..5>] [--level-b <1..5>] [--nodes-b <n>]` đổi màu luân phiên (`--movetime`, `--nodes` chỉ áp cho `alphabeta`; `--nodes-b` cho bot B số nút khác bot A, để đo tốc độ đáng giá bao nhiêu; `--level-a/-b` đặt độ khó của bot có cấp, thay cho hai tham số kia), in `+thắng -thua =hòa`, tỉ lệ điểm và số ply trung bình. `perft --variant --depth [--fen "<fen>"]`. `fsf [--variant <id>]`: bảng biến thể Fairy-Stockfish chơi được kèm lý do, hoặc mục `variants.ini` của một biến thể. `elo --bot <id> --level <n> --games N [--start R] [--movetime ms] [--seed S] [--variant standard]` (roadmap 24): đấu bot với Fairy-Stockfish ở các mức `UCI_Elo` bám theo kết quả, in Elo và sai số. `selfplay` nhận `fsf` làm bot (`--movetime` hoặc `--fsf-nodes <n>`); `list` ghi đường dẫn Fairy-Stockfish hay "not installed". Trong `play`, hành động mai phục gõ `d1d1*ambush`, dừng lượt nhiều nước gõ `d5d5*stop`; quân đang mai phục và va chạm được in dưới bàn cờ. Ô trống hiện ký hiệu loại ô (`#`, `~`…) và số của cổng (hai đầu cùng số); dưới bàn có chú giải bản đồ, ô ra của nước vừa vào cổng và ply đổi địa hình kế tiếp. `show` in thêm kỹ năng của quân, loại ô (kể cả bán kính nổ của bom), cổng, vùng, lịch địa hình; `list` ghi cỡ bàn và các đặc điểm (`fog`, `ambush`, `map`).
