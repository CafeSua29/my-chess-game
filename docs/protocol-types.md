# Giao thức: các kiểu dữ liệu

## Các kiểu dữ liệu

```
Color          = "White" | "Black" | "Red" | "Blue" | "Green" | "Yellow"   // thứ tự lượt; Red.. chỉ ở ván hơn hai người
Square         = { file: number, rank: number }        // file 0 = cột a, rank 0 = hàng 1
Move           = { from: Square, to: Square, promotion?: string, action?: string, unit?: string }
                 // promotion = id quân; action = "ambush" | "stop" | "drop" | "pass" | "arrange" | "lift" | "duck" | "flip" (khi đó to = from; v39: flip = lật quân úp trên ô đó; v38: duck = dời con vịt tới ô đó; v36: lift = nhấc hai Tốt địch chặn đầu nhau, nêu ô của con đầu, rồi vẫn phải đi một nước; v22: arrange = xếp quân trước ván, promotion = id cách xếp; v21: pass = bỏ lượt, nêu ô quân royal của mình; v17: drop kèm promotion = quân thả xuống ô đó)
                 //          | "fire" (v18: ăn quân ở to mà không rời from; hành động duy nhất có to khác from)
                 // unit (v18) = id quân đi khi nhiều quân chung ô: quân chở đi một mình, hoặc một quân được chở; vắng = cả nhóm
                 //          (v20) hai quân đi cùng nhau, để lại quân thứ ba: hai id nối bằng "+", quân chở trước ("air_force+tank")
ViewCell       = { type: "Fog" } | { type: "Empty" }
               | { type: "Piece", color: Color, kind: string, hidden: boolean }   // hidden = đang mai phục
Outcome        = { type: "Win", winner: Color, reason: "royal_captured" | "checkmate" | "resignation" | "timeout" | "goal" | "adjudicated"
                                                   | "stalemate" | "extinction"    // v15: hết nước là thua; mất hết quân một loại
                                                   | "checks"         // v16: chiếu đủ số lần (checks_to_win)
                                                   | "all_captured"   // v17: ăn hết quân (win = "capture_all")
                                                   | "gave_away"      // v25: bên thắng mất hết quân hoặc hết nước đi (win = "lose_all")
                                                   | "group_lost"     // v18: bên thua mất hết một nhóm quân ([[losses]])
                                                   | "points"         // v20: hết số lượt (v22: hay ván đáng lẽ hòa), bên thắng nhiều điểm hơn ([points])
                                                   | "perpetual_check" | "perpetual_chase"     // v21: bên thua lặp thế bằng cách chiếu mãi, đuổi mãi
                                                   | "bare_king" }    // v36: bên thua chỉ còn Vua
               | { type: "Draw", reason: "no_moves" | "move_limit" | "fifty_moves" | "repetition" | "agreement"   // agreement: v13
                                    | "counting"     // v17: hết số đếm của makruk
                                    | "bikjang" | "passes"   // v21: bỏ lượt khi hai Tướng đối mặt; hai bên bỏ lượt liền nhau
                                    | "material"     // v31: không bên nào còn đủ quân để chiếu hết
                                    | "bare_kings"    // v36: hai bên chỉ còn Vua
                                    | "both_goals" }   // v38: hai bên cùng tới đích ([goal] reply)
Collision      = { landed: Square, blocker: Square }
PlayerView     = { variant, width, height, perspective: Color, to_move: Color, ply,
                   cells: ViewCell[], in_check: boolean, legal_moves: Move[],
                   tiles: number[], next_terrain_change?: number,   // v21: tính cả lần cổng dời chỗ kế tiếp
                   portals?: Portal[],           // v21: cổng đang ở đâu; vắng khi biến thể không có portal_cycle (dùng VariantInfo.portals)
                   facing: boolean,              // v21: hai quân royal đang đối mặt (chỉ ở biến thể bikjang)
                   my_last_move?: Move, my_last_landing?: Square, collision?: Collision,
                   opponent_last_move?: Move, outcome?: Outcome,
                   unmoved: Square[], en_passant?: EnPassant, halfmove_clock?: number,
                   lost: Square[], continuation?: Continuation, copying?: Copying,
                   out: Color[],    // v12: người đã bị loại (chỉ ván hơn hai người), thứ tự lượt
                   checks: number[],    // v16: số lần Trắng, Đen đã chiếu khi biến thể có checks_to_win (công khai: biến thể đó không có sương); rỗng ở biến thể khác
                   hand: HandPiece[],            // v17: tay quân của mình ([drops]), thứ tự quân của biến thể
                   opponent_hand?: HandPiece[],  // v17: tay đối thủ; vắng khi có gì có thể bị che
                   promoted: Promoted[],         // v17: quân đã phong cấp trong cells; của địch chỉ khi không gì bị che
                   count?: Count,                // v17: số đếm makruk đang chạy
                   carried: Carried[],           // v18: quân đang được chở trên các quân có trong cells; rỗng ở biến thể không có luật chở
                   shot_down?: Square,           // v18: máy bay của mình vừa bị phòng không bắn rơi trên ô này (chỉ chủ máy bay biết)
                   points: number[],             // v20: điểm của Trắng, Đen như perspective biết ([points]); counts = "kept": điểm quân còn lại, chưa cộng second_tenths; rỗng ở biến thể không tính điểm; v29: counts = "kept" khi có gì bị che thì rỗng tới khi hết ván
                   arranging: boolean,           // v22: bên tới lượt đang chọn cách xếp quân; ván chưa bắt đầu
                   passed: boolean,              // v22: đối thủ vừa bỏ lượt, bỏ lượt nữa là hết ván; luôn false khi có gì bị che
                   lineups?: string[],           // v29: id các cách xếp quân đã chọn, Đen trước; công khai cả trong sương; vắng khi chưa ai chọn
                   facedown?: FaceDown,          // v37: quân úp; chỉ có ở ván cờ úp (và cờ nửa bàn, v39)
                   hands?: PlayerHand[],         // v39: tay của cả bốn người theo thứ tự lượt; chỉ ở ván hai đội có thả quân, khi đó opponent_hand vắng
                   items?: string[],             // v43: túi vật phẩm của người xem, mỗi món một id; vắng khi rỗng; túi của đối thủ không bao giờ có
                   earlier_points?: u32[] }      // v26: [Trắng, Đen] của ván này: điểm mang từ các ván trước, chỉ ở ván cuối của trận hai lượt
Carried        = { square: Square, pieces: string[] }   // v18: ai thấy quân chở thì thấy quân nó chở
HandPiece      = { kind: string, count: number }
PlayerHand     = { color: Color, pieces: HandPiece[] }   // v39
FaceDown       = { squares: Square[],         // v37: ô các quân đang úp mà mình thấy; cells ghi quân mà nó đi như
                   real: string[],            // các quân đó thật ra là gì, cùng thứ tự; rỗng tới khi hết ván
                   pools: FaceDownPool[],     // mỗi bên còn trong ván: những quân có thể còn nằm úp, theo những gì mình biết
                   taken: FaceDownPool[] }    // những quân úp chính mình đã ăn; chủ của chúng không được báo
FaceDownPool   = { color: Color, pieces: HandPiece[] }
Promoted       = { square: Square, from: string }   // bị ăn thì về tay địch là quân `from`
Count          = { color: Color, count: number, limit: number, bare: boolean }   // color: bên đang đếm; quá limit thì hòa; bare: bên đó chỉ còn vua
Continuation   = { square: Square, moves_left: number, may_stop: boolean, chain: boolean, any_piece: boolean, struck: Square[], deploy: boolean, spent: string[], again?: Square, duck?: boolean, spares_royals?: boolean }   // v50: spares_royals = lượt dài thêm vì vật phẩm `haste`: trong lượt này không nước nào ăn quân royal đang thấy. v38: duck = đi quân xong, còn phải dời con vịt. v21: again = quân đang ở giữa hai bước (Lion), ô bước đầu bắt đầu. v18: deploy = các quân chung ô square đang xuống từng quân một; spent = quân còn ở square nhưng đã đi trong lượt này. Lượt của mình chưa xong: quân ở square còn đi được; may_stop = có hành động dừng; chain = đang ăn liên tiếp; any_piece (v15) = nhiều nước mỗi lượt: quân nào cũng đi được nước tiếp, square chỉ là ô nước vừa rồi dừng; struck (v17, max_capture) = ô các quân chuỗi này đã ăn, còn chắn đường tới hết chuỗi
Copying        = { last_enemy?: string, enemy_kinds: string[] }   // thứ quân bắt chước của mình đang mượn; tắc kè (copies = "victims", v16) dùng enemy_kinds: loại quân nó ăn được, mỗi loại theo cách của loại đó
EnPassant      = { target: Square, victim: Square }   // target = ô tốt vừa nhảy qua, victim = ô tốt đang đứng
```

### Snapshot (v8)

Mọi thứ một người chơi được xem về ván, làm riêng cho người đó. Response `Game`, `View`, `Joined` và sự kiện `View`, `Game` đều mang nó thay cho `PlayerView` trần của v7.

- `lineups` (v22): id các cách xếp quân đã chọn, của Đen trước, của Trắng sau (`["outer", "inner"]`); rỗng khi không có gì để chọn, hay ván dựng từ thế viết sẵn. PGN ghi lại bằng header `[Lineups "outer inner"]`, và `ImportGame` đọc header đó: phải đủ hai bên, id lạ thì trả `Error`; không có header thì dùng thế trong file biến thể.
- `moves`: danh sách nước, mỗi phần tử một **lượt** (lượt nhiều nước gộp các bước bằng " → "), Trắng trước. Ký hiệu đại số: `Nf3`, `exd5`, `O-O`, `e8=Q+`, `(Nb1)` cho hành động mai phục, `N@e4` cho nước thả (Tốt: `P@e4`); chữ cái là `symbol` của quân (tốt không có chữ). Hành động dừng lượt không được ghi.
  - Quân **ăn mà đứng yên** (luật súng trường, Người bắn cung…): từ v34 viết ô bị ăn, `Nxe5`; trước đó viết ô quân đứng (`Nd3`), không biết nó ăn gì. PGN cũ vẫn đọc được khi cách viết cũ chỉ khớp một nước.
  - Quân của cờ khác trên bàn Cờ Tư Lệnh (v34) viết như ở cờ của nó: `Nxe5`, `d12=Q`; quân thành anh hùng, phát bắn và nhóm quân viết như mọi nước hiệp đồng.
  - Quân úp lật lên (v37): chữ của quân thật trong ngoặc, sau ô đến: `Ra4(N)+` là quân úp đi như Xe, lật ra Mã. Bị ăn khi còn úp thì chỉ có `x`, không nói là quân gì. Khi nhập PGN, phần trong ngoặc được bỏ qua: cách xáo lấy từ header `[Seed]`, thiếu nó thì `ImportGame` trả `Error`.
  - Nước của chính mình: ghi theo những gì mình biết lúc đi. Ăn quân chỉ ghi `x` khi mình đã thấy quân đó; nước bị quân ẩn chặn vẫn ghi ô mình chọn.
  - Nước của đối thủ: chỉ có `notation` khi nước đó công khai (cùng quy tắc với `opponent_last_move`: không sương và không phải quân ẩn) hoặc ván đã kết thúc; khi đó ghi nước thật. Không thì `notation` và `piece` vắng mặt, giao diện hiện "?". Lượt đối thủ đang đi dở không có trong danh sách. Xem [rules/fog.md](rules/fog.md), mục "Danh sách nước".
  - `piece`: id quân đi bước đầu, chỉ có cùng `notation`. Giao diện dùng nó để vẽ hình quân cờ vua (♞) thay chữ khi id đúng là quân chuẩn.
- `clock`: vắng khi ván không tính giờ. `left_ms` (v19) là thời gian còn lại của từng người theo thứ tự `players` lúc host làm snapshot; `running` là bên đang chạy giờ (vắng trước nước đầu của Trắng và sau khi ván kết thúc). Giao diện tự đếm lùi từ các số này và gửi `GetView` khi một bên chạm 0: chỉ host quyết định hết giờ (xem [rules/match.md](rules/match.md), mục "Đồng hồ").
  - `waits_ms` (v31, chỉ trong phòng): có khi `running` là người đang mất kết nối và còn được chờ: giờ của họ không trừ trong bấy nhiêu mili giây nữa, rồi mới chạy. Giao diện đếm nó về 0 trước khi đếm `left_ms`.
- `draw_offer` (v14; v13 là `Color`): lời đề nghị hòa đang đứng: `by` là người đề nghị, `agreed` là những người đã đồng ý sau đó (người còn trong ván mà không có mặt ở `by` hay `agreed` là người chưa trả lời). Vắng khi không có, và luôn vắng sau khi ván kết thúc. Lời đề nghị mất đi khi một người chưa đồng ý đi xong một lượt hay từ chối.
- `takeback_offer` (v14; v19 cùng kiểu `draw_offer`): lời xin đi lại đang đứng trong phòng; bot luôn đồng ý. Ván ở máy này không bao giờ có (đi lại ngay).
- `analysis` (v14): `AnalyzeGame` và bàn phân tích (`Analysis*`) mở được: ván đã kết thúc hoặc là ván đấu bot không sương, không mai phục (không có gì bị che). Không có thì giao diện ẩn nút "Phân tích ván" và "Bàn phân tích".
- `players` (v12, thay `white`, `black`): mọi người chơi theo thứ tự lượt, `color` là màu của họ. `you` là bên của người nhận (nhiều người cùng máy: người đang ngồi ở màn hình). Người chơi tại máy khi đấu bot có `name` rỗng. Bot có `bot` (id) và `level` (chỉ khi bot có cấp). `connected = false` khi người chơi ở máy kia đang mất kết nối.

### Chuẩn bị ván (v24)

```
Preparation   = { bans?: string[], budget?: number, armies?: { color: Color, army: ArmySlot[] }[],
                  others?: "same" | "random" | "ordinary", position?: PositionDef,
                  map?: MapChoices,                                // v32
                  handicap?: Square[] }                            // v38: chấp quân, các ô bị bỏ quân
MapChoices    = { terrain?: { [tile: string]: number },            // 0, 50, 100, 200: phần trăm so với thường
                  objects?: { [tile: string]: number },            // 0..3 ô cho mỗi người; 1 là thường
                  portals?: number,                                // 0..3 cặp cho mỗi người; 1 là thường
                  portal_stops?: number,                           // v34: 2, 3, 4, 6 chỗ cổng ghé qua
                  portal_every?: number }                          // v34: dời sau 4, 6, 10, 16, 24 ply; cả hai chỉ khi cổng của ván dời chỗ
ArmySlot      = { square: Square, piece: string }                  // ô viết theo phía Trắng
PositionDef   = { pieces: { square, color, piece }[], to_move: Color, tiles?: { square, tile }[] }
Obstacle      = { kind: "frozen" | "slowed" | "guarded" | "shielded" | "sanctuary" | "royal_only" | "spares_royal" | "not_prey" | "covered"   // hai cái cuối: v39
                        | "check" | "must_capture" | "go_on" | "trade" | "turn_spares_royals" | "no_move", by?: Square }   // turn_spares_royals: v50
PuzzleView    = { id, variant, rating, mate, gain?: boolean, solver: Color, themes: string[], source?: string, found, state: "solving" | "wrong" | "solved", board: SandboxView }
                // v40: gain = giành ưu thế, không chiếu hết; mate khi đó là số nước phải tìm
LessonInfo    = { id, group: "pieces" | "rules" | "mates" | "xiangqi" | "special", title, title_en, piece, variant, steps: number }   // v38
LessonView    = { id, step, steps, text, text_en, targets: Square[], moves_left?: number, student: Color,   // v38: targets = ô còn phải tới
                  state: "solving" | "wrong" | "solved", board: SandboxView }
```

- `prepare` cần `mode` và `board`; ở biến thể có sẵn → `Error`. `position` đi một mình, trừ `map`.
- `map` (v32) chỉnh lượng của những thứ các cách chơi đặt lên bàn ([rules/map.md](rules/map.md#chỉnh-lượng-từng-thứ)); đi được cùng mọi field khác, trong `NewGame`, `OpenRoom`, `PreviewGame`. Thứ không nêu thì như thường. `Error` khi nêu thứ ván không đặt, lượng không mời, hay một cách chơi không còn đặt gì.
- Trong phòng, bộ quân chủ phòng mang là bộ của mọi người không tự mang. Khách không gửi `NewGame` hay `GetArmyRules` lên phòng: máy khách hỏi luật xếp quân ở host của chính nó (cùng `mode`, `board`, `budget` trong `RoomPrepare`), rồi gửi bộ quân bằng `BringArmy` (v27).

```
RoomPrepare   = { mode, board, budget: number,          // phần trăm của bộ quân thường
                  own_armies: boolean, ban_turns: number,
                  bans: (string | null)[],               // các lượt cấm theo thứ tự; null = bỏ lượt
                  drafting: boolean,                     // phòng đang chờ cấm quân và bộ quân
                  banning?: Color,                       // ai đang tới lượt cấm
                  army: ArmySlot[],                      // bộ quân của chính người nhận
                  problem?: string }                     // vì sao ván vừa rồi chưa bắt đầu được
```
- Header PGN `[Prepare "…"]` là JSON của `Preparation` với bộ quân đã bốc xong; `ImportGame` đọc lại.
- `BoardInfo.base` là id biến thể mà bàn lấy quân và luật ([rules/prepare.md](rules/prepare.md#bàn-của-cờ-khác)); vắng ở bàn của cờ vua.

### Hành trình (v43, v44, v45, v47, v48, v50, v53)

Luật của hành trình: `docs/rules/quest.md`, `docs/rules/quest-modes.md` (v48). Host giữ lượt chơi (`Run`); giao diện chỉ nhận `QuestView`.

```
type QuestView = {
  mode: string; warband: string; seed: number;
  endless: boolean;                   // v45: đi tiếp quá hồi cuối của chế độ; chế độ vốn không có hồi cuối thì là false
  act: number; acts: number;          // acts 0 = không có hồi cuối
  floor: number; at?: number;         // bước đang đứng trên tầng `floor`; vắng = chưa bước vào hồi
  layout: 'branch' | 'line';
  map: QuestNode[][];                 // đường đi của hồi này, tầng dưới trước
  reachable: number[];                // các bước của tầng kế đi được lúc này
  roster: QuestUnit[];
  relics: string[]; potions: string[]; potion_slots: number;
  gold: number; lives: number; max_lives: number;
  casualties: 'none' | 'wound' | 'death';
  worth: number;                      // giá đội quân, phần trăm Tốt
  traits: TraitCount[];               // v44: tộc hệ của các quân khỏe, mốc cao trước
  merges: string[];                   // v47: các loại quân đang có đủ ba quân để ghép (chế độ cho ghép)
  level: number;                      // v48: bậc thử thách của hành trình (số lời nguyền đầu tiên nó mang)
  curses: string[]; perks: string[];  // v48: lời nguyền (của bậc, rồi của chế độ) và thiên phú mang theo
  heat: number;                       // v48: phần trăm các lời nguyền cộng vào điểm
  shards: number;                     // v48: tinh thạch hành trình để lại; 0 khi chưa tới chặng `over`
  table: QuestStanding[];             // v48: bảng của giải đấu, đã xếp hạng; rỗng ở chế độ khác
  roster_cap: number;                 // v48: số quân tối đa của đội, tính cả thủ lĩnh
  auto: boolean;                      // v48: bot đánh thay người chơi trong trận
  allies: string[];                   // v53: tộc, hệ thủ lĩnh đã kết minh, ngoài tộc hệ của chính nó
  coupons: number;                    // v53: số món kế tiếp mua ở cửa hàng không mất vàng
  pledged: number;                    // v53: vàng nhận sau khi hạ trùm kế tiếp
  bans: QuestBan[];                   // v53: điều kẻ địch của trận đang chờ cấm người chơi; rỗng ở chặng khác
  detour?: string;                    // v53: lối vòng của trận đang chờ (`QuestCodex.detours`); vắng = phải đánh
  stage: QuestStage;
  notes: QuestNote[];                 // những gì vừa xảy ra, hai ngôn ngữ
  stats: QuestStats; score: number;
};
type QuestNode = { kind: QuestNodeKind; next: number[]; foe?: string };
type QuestNodeKind = 'battle' | 'elite' | 'boss' | 'shop' | 'camp' | 'event' | 'treasure'
  | 'trial' | 'puzzle';               // v50: chặng thử thách, chặng cờ thế
type QuestUnit = { id: number; piece: string; gear?: string;
  mark?: string;                      // v50: dấu ấn khắc trên quân (`QuestCodex.marks`)
  medal?: string;                     // v53: huân chương quân mang (`QuestCodex.medals`)
  fades_in: number;                   // v53: số trận thắng nữa thì dấu ấn phai; 0 = dấu ấn ở lại
  trains_in: number;                  // v53: số trận thắng nữa thì huân chương luyện quân lên; 0 = không
  slot: number; wounded: boolean; leader: boolean; trains: boolean };
type QuestBan = 'potions' | 'gear' | 'marks' | 'blessings' | 'tiers' | 'takebacks';   // v53
type QuestStage =
  | { at: 'path' }
  | { at: 'battle'; kind: QuestNodeKind; foe: string; arena: string; level: number; tries: number;
      survive: number; started: boolean; takebacks: number; enemy: string[]; enemy_traits: TraitCount[];
      enemy_potions: string[];        // v47: các loại thuốc địch mang; lúc nào dùng thì không báo
      sides: number;                  // v47: 2, hoặc 3 khi hai đội địch cũng đánh nhau
      deadline: number;               // v48: số lượt mỗi bên để thắng trận; 0 = không có hạn
      stake: number; raises: boolean; // v48: mức cược đã nâng (0–2), và còn nâng được nữa không
      twist: string;                  // v48: id của luật thêm vào trận (`QuestCodex.twists`); rỗng = không có
      trial?: string;                 // v50: trận này là thử thách nào (`QuestCodex.trials`); vắng = trận thường
      quarry?: string }               // v50: loại quân thử thách `hunt` phải ăn, một trong `enemy`
  | { at: 'reward'; gold: number; groups: QuestGroup[] }
  | { at: 'shop'; stock: QuestWare[];
      restock: number;                // v53: giá của lần đổi hàng kế tiếp (`restock`)
      sells: number[] }               // v53: vàng cửa hàng trả cho từng bình trong `potions`, cùng thứ tự
  | { at: 'camp'; rest: boolean; brew: boolean; muster: boolean }
  | { at: 'event'; id: string; affordable: boolean[] }
  | { at: 'upgrade'; unit: number; options: string[] }
  | { at: 'puzzle'; variant: string; rating: number;    // v50: chặng cờ thế; bàn lấy bằng `QuestPuzzle`
      wrong: number; tries: number;   // số nước sai đã đi, và số nước sai được tha (đã tính di vật)
      gold: number }                  // vàng khi giải được
  | { at: 'over'; won: boolean; continues: boolean };   // v47: continues = đi tiếp vô tận được (`continue`)
type QuestGroup = { loot: QuestLoot[]; taken: boolean };
type QuestWare = { loot: QuestLoot; price: number; sold: boolean };
type QuestLoot =
  | { kind: 'unit'; piece: string } | { kind: 'relic'; id: string } | { kind: 'potion'; id: string }
  | { kind: 'gear'; id: string } | { kind: 'gold'; amount: number } | { kind: 'life' }
  | { kind: 'mark'; id: string }                                      // v50: dấu ấn, nhận thì phải nêu `unit` như trang bị
  | { kind: 'medal'; id: string };                                    // v53: huân chương, cũng nêu `unit`; thủ lĩnh không nhận
type QuestAction =
  | { kind: 'go'; node: number }
  | { kind: 'take'; group: number; index: number; unit?: number }   // unit: quân nhận trang bị
  | { kind: 'buy'; index: number; unit?: number }
  | { kind: 'camp'; option: string; unit?: number }                  // 'rest' | 'train' | 'brew' | 'muster'
  | { kind: 'answer'; option: number }
  | { kind: 'promote'; index: number }
  | { kind: 'next' }
  | { kind: 'dismiss'; unit: number } | { kind: 'discard'; potion: number }
  | { kind: 'drink'; potion: number }                                 // v50: uống thuốc thứ `potion` trong `potions`; chỉ thuốc uống (`QuestCodex.tonics`)
  | { kind: 'place'; unit: number; slot: number }
  | { kind: 'merge'; piece: string }                                  // v47: ba quân loại đó thành một quân mạnh hơn
  | { kind: 'continue' }                                              // v47: hành trình đã thắng thành vô tận
  | { kind: 'raise' }                                                 // v48: nâng cược của trận chưa bắt đầu
  | { kind: 'restock' }                                               // v53: ở cửa hàng, bày lại hàng với giá `stage.restock`
  | { kind: 'sell'; potion: number }                                  // v53: ở cửa hàng, bán bình thứ `potion` lấy `stage.sells[potion]`
  | { kind: 'detour' };                                               // v53: bỏ trận đang chờ, nhận quà của `detour`
type QuestStanding = { foe: string; won: number; drawn: number; lost: number; points: number };  // v48: foe rỗng = người chơi
type QuestGoal = { kind: 'battles' | 'elites' | 'bosses' | 'steps' | 'runs' | 'wins' | 'score'; count: number };  // v48
type QuestUnlock =                                                    // v47: điều kiện mở một chế độ hay đội quân
  | { kind: 'wins'; count: number; mode?: string }
  | { kind: 'bosses'; count: number } | { kind: 'steps'; count: number };
type QuestTrial = { entry: QuestEntry; goal: QuestTrialGoal; turns: number; gold: number };   // v50
type QuestTrialGoal =                                                 // v50: điều một thử thách đòi
  | { kind: 'take'; count: number }                                   // ăn chừng ấy quân
  | { kind: 'worth'; value: number }                                  // ăn quân đáng chừng ấy (phần trăm Tốt)
  | { kind: 'hunt' }                                                  // ăn quân `stage.quarry`
  | { kind: 'hold'; losses: number }                                  // hết hạn mà mất không quá chừng ấy quân
  | { kind: 'slay' };                                                 // ăn thủ lĩnh địch
type QuestNote = { text: string; text_en: string };
type QuestStats = { battles: number; elites: number; bosses: number; steps: number; lost: number; gold: number;
  trials: number; puzzles: number;    // v50: thử thách đã đạt, cờ thế đã giải
  detours: number };                  // v53: lối vòng đã đi
```

- `stage.enemy` của chặng `battle` chỉ nêu **các loại quân** địch mang theo, mạnh nhất trước (ở trận ba đạo quân là của cả hai đội địch); không nêu số lượng hay vị trí (đấu trường có thể có sương, mai phục). `enemy_potions` cũng chỉ nêu loại; trong trận, túi của địch không có trong `PlayerView` của người chơi. Bàn thật của trận chỉ tới giao diện qua `PlayerView` của ván.
- `level` 0 = bot `greedy`; 1–5 = `alphabeta` mức đó. `survive` > 0: trận "cầm cự", thắng khi còn Vua sau `survive` lượt của mỗi bên.
- `QuestCodex` (`modes`, `warbands`, `relics`, `potions`, `gear`, `events`, `foes`, `arenas`, `pieces`, `traits` (v44)) dùng `QuestEntry { id, name, name_en, description, description_en, icon, rarity?, emblem? }` (`emblem`, v44: trang bị là ấn của tộc, hệ nào) cho mọi thứ có tên; `QuestModeInfo { entry, acts, layout, lives, casualties, daily, draft, merge, warbands, unlock? }`, `QuestWarband { entry, leader, units, relics, potions, unlock? }` (`merge`, `unlock`: v47; host không khóa gì, giao diện so `unlock` với kỷ lục ở máy), `QuestEvent { id, name, name_en, text, text_en, icon, options: QuestAnswer[] }`, `QuestFoe { entry, kind, leader, potions, ranks, rules? }` (v47: thuốc nó mang, số hàng quân, `QuestRules { name, name_en, description, description_en }` của luật nó thêm vào trận), `QuestArena { entry, fog, ambush, width, height, players }` (v47: cỡ bàn và số đạo quân), `QuestPiece { id, name, name_en, symbol, glyph, icon, family, cost, rarity, royal, front, traits }`.
- v48: `QuestCodex` thêm `curses: QuestCurse[]` (`{ entry, heat }`, theo thứ tự của bậc), `perks: QuestPerk[]` (`{ entry, cost }`), `missions: QuestMission[]` (`{ entry, goal: QuestGoal, shards }`), `twists: QuestEntry[]` (các luật một trận có thể bốc). `QuestModeInfo` thêm `deadline`, `horde`, `roster`, `auto`, `twists` (id), `league`, `stakes`, `weekly`, `curses` (số lời nguyền bốc từ seed), `levels` (chọn được bậc và mang được thiên phú: `false` ở chế độ theo lịch). Ví tinh thạch, thiên phú đã mua, bậc đã mở và nhiệm vụ đã nhận nằm ở máy người chơi, không đi qua giao thức; host chỉ từ chối bậc quá cao, thiên phú lạ hay lặp, và mọi bậc, thiên phú ở chế độ theo lịch.
- v50 (roadmap 63, [rules/quest-trials.md](rules/quest-trials.md)): `QuestCodex` thêm `trials: QuestTrial[]`, `marks: QuestEntry[]` và `tonics: string[]` (id các bình trong `potions` được uống trên đường bằng `drink`, không mang vào trận). Chặng thử thách là một chặng `battle` có `trial`: hạn lượt của nó nằm ở `deadline` (đã cộng di vật), trận tự kết thúc khi đạt mục tiêu hay hết hạn, và không đạt thì không mất mạng. `quarry` chỉ nêu **loại** quân phải săn, không nêu nó đứng đâu. Chặng `puzzle` không nêu câu đố nào: bàn chỉ tới giao diện qua `QuestPuzzle`.
- v53 (roadmap 67, [rules/quest-growth.md](rules/quest-growth.md)): `QuestCodex` thêm `medals: QuestEntry[]` và `detours: QuestEntry[]`; `QuestFoe` thêm `bans: QuestBan[]` (điều kẻ địch đó cấm, công khai như tên của nó). `QuestView.bans` là cấm chế **đang có hiệu lực** (rỗng khi hành trình có di vật hóa giải); `detour` chỉ có khi trận chưa đánh lần nào. Giá ở `stock` đã tính phiếu (`coupons` > 0 thì mọi món giá 0). Cả hai field nói về kẻ địch là điều của **loại** kẻ địch, không nói gì về số quân hay chỗ đứng.
- Trận của chế độ `auto` là ván chỉ có bot xem từ phía Trắng: người nhận vẫn chỉ có `PlayerView` của Trắng, và `TakeSeat` sang màu khác bị từ chối khi ván là trận của hành trình.

### Phòng (v8)

- `RoomView.color`: màu của người nhận trong ván hiện tại (hoặc ván đầu khi chưa bắt đầu). Đấu lại thì mỗi người dịch một màu theo thứ tự lượt.
- `people` (v19): những người trong phòng, chủ phòng trước, rồi các khách theo thứ tự ghế. `you` là người nhận; `connected` là khách còn kết nối (chủ phòng luôn `true`: mất chủ phòng là mất phòng); `rematch` là đã xin đấu lại sau ván vừa rồi. Bot không có trong danh sách này (xem `Snapshot.players`; seed của chúng không đi ra ngoài).
- `prepare` (v27): có khi phòng có cấm quân hay bộ quân riêng. Lượt cấm theo thứ tự màu của ván (Trắng trước), bot cũng cấm. Quân cấm là công khai; **bộ quân chỉ người mang biết** cho tới khi ván bắt đầu (`army` là của người nhận, không ai nhận bộ của người khác; `info` trước ván đầu là biến thể trơn). `ready` (v27) của mỗi người: đã chốt bộ quân cho trận sắp tới (luôn `true` khi phòng không chuẩn bị). Ai rời phòng giữa phần chuẩn bị thì phần đó dừng, quân cấm bỏ hết, làm lại khi đủ người.
- `free` (v19): số ghế khách còn trống. Phòng còn ghế trống và chưa có ván thì chủ phòng thấy mã phòng và nút bắt đầu sớm.
- `playing`: phòng đã có ván (có thể đã kết thúc).
- `odds` (v39): đi theo người chứ không theo màu: đấu lại đổi màu thì host bỏ quân ở phía mới của người chấp. `clock` là đồng hồ chung; thời gian thật của mỗi bên xem ở `Snapshot.clock`.
- `awaits` (v31): phòng mở bằng `ResumeRoom` mà chưa đủ người: tên các khách của ván cũ chưa vào. Rỗng ở mọi phòng khác và khi ván đã chạy tiếp.
- Tên người chơi: bỏ khoảng trắng đầu cuối và ký tự điều khiển, tối đa 24 ký tự. Tên rỗng thì giao diện hiện "Bạn" hoặc "Đối thủ".
- `Joined.token`: 32 chữ số hex ngẫu nhiên, chỉ khách đang ngồi biết. Seed ngẫu nhiên của host không bao giờ đi ra ngoài (bot của phòng chỉ chạy trên host).

### Người xem (v33)

- Tối đa 8 người (`MAX_WATCHERS`), không chiếm ghế, không ai phải chờ: vào và ra lúc nào cũng được, mất kết nối thì ván vẫn đi. Họ dùng cùng mã phòng với khách. Người xem không đi được nước nào (`legal_moves` luôn rỗng), không đề nghị hay trả lời gì; họ xem lại được các nước đã đi (`GetPosition`).
- **Ván có gì bị che** (sương, mai phục): người xem chỉ thấy những gì **mọi người chơi đều tự biết** (`chess_core::watched_view`): bản đồ, tới lượt ai, số nước đã đi; ở ván không sương thì thêm các quân không mai phục. Lý do: người xem có thể là bạn của một người chơi và mách nước. Danh sách nước không có tên quân và ký hiệu.
- Người chơi nào bật `ShowWatchers` thì ai đang nhìn từ phía người đó thấy đúng view của người đó, không hơn. Bot không bao giờ cho xem. `RoomPerson.shows` cho mọi người trong phòng biết ai đang cho xem.
- Ván hết thì người xem thấy hết như người chơi. Ván không che gì thì thấy hết từ đầu.
- Người xem nói trong lúc ván đang chơi thì chỉ những người xem khác nghe được; hết ván thì cả phòng nghe.
- Bộ quân của phần chuẩn bị (`RoomPrepare.army`) không bao giờ gửi cho người xem; quân cấm là công khai.

### Thời gian

`TimeControl`: `initial_ms` từ 10 000 (10 giây) tới 10 800 000 (3 giờ), `increment_ms` và `delay_ms` tối đa 60 000. Có byoyomi (`byoyomi_ms` từ 5 000 tới 600 000, `periods` từ 1 tới 10) thì `initial_ms` được bằng 0. Ngoài khoảng đó → `Error`. `odds` chỉ ở ván trên một máy; phòng dùng `RoomOdds` (v39). Cách đồng hồ chạy: [rules/game.md](rules/match.md#đồng-hồ).
