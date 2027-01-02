# Giao thức: kiểu của biến thể, quân, bản đồ

## Kiểu của biến thể, quân, bản đồ

```
VariantInfo    = { id, name, width, height, fog, win: "capture_royal" | "checkmate" | "capture_all" | "lose_all",   // capture_all: v17, lose_all: v25
                   players: number, geometry: "square" | "hex" | "kingdoms" | "round", frames: FrameInfo[],   // v12; kingdoms: v14; round: v35
                   max_hidden: number, pieces: PieceInfo[],
                   tiles: TileInfo[], portals: Portal[], zones: ZoneInfo[], events: TerrainEvent[],
                   goal?: GoalInfo,      // vắng = không có luật đích
                   atomic: number,       // bán kính nổ của mỗi lần ăn quân; 0 = không
                   forced_capture: boolean,   // có nước ăn thì phải ăn
                   chain_captures: boolean,   // quân vừa nhảy ăn còn ăn được thì phải ăn tiếp
                   annex: boolean,            // v14: ai bắt quân royal cuối của một người thì nhận quân còn lại của người đó
                   stalemate_loses: boolean,  // v15: hết nước mà không bị chiếu là thua
                   extinction: boolean,       // v15: mất hết quân một loại có từ đầu là thua
                   bare_king: boolean,        // v36: chỉ còn Vua là thua, trừ khi ngay lượt sau gỡ hòa được
                   blocked_pair: string[],    // v36: hai loại Tốt; chặn đầu nhau thì đối thủ được nhấc cả hai; [] khi không có luật này
                   facedown: boolean,         // v37: cờ úp: quân xáo và đặt úp lúc đầu
                   no_checks?: boolean,       // v38 (bốn field này vắng khi không có luật): không nước nào được chiếu
                   kingless?: Color,          // v38: bên không có Vua, thua khi mất hết quân
                   stalemate_wins?: boolean,  // v38: hết nước là thắng
                   duck?: boolean,            // v38: cuối mỗi lượt dời con vịt (loại ô `duck`)
                   covered?: string,          // v39: id quân bìa của cờ nửa bàn; vắng = không
                   items?: ItemDef[],         // v43: vật phẩm dùng được trong ván này; vắng = không có
                   synergy?: Synergy,         // v44: tộc hệ của các đội và mốc đạt được; vắng = ván không tính
                   quiet_limit?: number,      // v39: hòa sau bấy nhiêu ply không ăn, không lật; vắng = 100
                   partners?: Color[],        // v39: đồng đội của từng người, theo thứ tự lượt; vắng = ai chơi một mình
                   counted_files?: boolean,   // v52: mọi nước của ván cũng viết theo cột đếm từ tay phải mỗi bên ("P2-5"), nên bàn ghi số cột; host đặt (`notation::info`), vắng = không
                   moves_per_turn: number,    // v15: số nước mỗi lượt (1 = thường)
                   rifle: boolean,            // v15: ăn quân mà không di chuyển
                   andernach: boolean,        // v16: quân ăn quân thì đổi phe
                   circe: boolean,            // v16: quân bị ăn sống lại ở ô xuất phát
                   moves_by_side: number[],   // v16: [Trắng, Đen] số nước mỗi lượt từ lượt đầu (cờ Quái vật); rỗng = không
                   progressive: number,       // v16: lượt thứ k có min(k, n) nước; 0 = không
                   checks_to_win: number,     // v16: chiếu đủ n lần thì thắng; 0 = không
                   drops?: DropInfo,          // v17: thả quân; vắng = không
                   benedict: boolean,         // v17: không ăn quân, quân bị tấn công đổi phe
                   max_capture: boolean,      // v17: phải chọn chuỗi ăn nhiều quân nhất
                   counting: number,          // v17: giới hạn đếm nước khi hai bên còn quân (makruk: 64); 0 = không
                   losses: string[][],        // v18: mất hết quân của một nhóm là thua; rỗng = không
                   points?: PointsInfo,       // v20: điểm quyết định ván khi hết số lượt; vắng = không
                   repetition: number,        // v21: thế lặp đủ số lần này thì ván hết; 0 = không đếm
                   perpetual?: PerpetualInfo, // v21: bên ép lặp thế thì thua; vắng = lặp thế là hòa
                   trade?: TradeInfo,         // v21: quân không được đổi lấy nhau (Lion); vắng = không
                   promotes_on_entry: boolean,// v21: chỉ phong cấp khi đi vào vùng hay ăn quân ở đó
                   pass: boolean,             // v21: được bỏ lượt khi không bị chiếu
                   bikjang: boolean,          // v21: hai quân royal đối mặt thì phải tránh, hoặc bỏ lượt để hòa
                   portal_cycle?: PortalCycle,   // v21: cổng dời chỗ theo lịch; vắng = cổng đứng yên
                   lineups: LineupInfo[] }       // v22: các cách xếp quân mỗi bên chọn trước ván; rỗng = không chọn gì
PerpetualInfo  = { chase: boolean, free: string[], times: number, by_sight: boolean }   // chase: đuổi mãi cũng thua; free: id quân được đuổi thoải mái; v22: times = lặp mấy lần, by_sight = xét theo cảnh mỗi người thấy (ván có gì bị che)
LineupInfo     = { id: string, name: string, name_en: string, pieces: string[] }   // v22: pieces = id quân, từ trái sang phải khi người chọn nhìn bàn
TradeInfo      = { piece: string, small: string[] }     // small: ăn quân này trước không đủ để được đổi
PortalCycle    = { every: number, stops: Portal[][] }   // cổng ở stops[(ply / every) mod số chặng]; stops[0] = VariantInfo.portals
PointsInfo     = { values: number[], bonus: number, at_ply: number, counts: "taken" | "kept", second_tenths: number }   // values theo thứ tự pieces; taken: điểm bên kia được khi quân đó mất, kept (v22): điểm mỗi bên có khi quân đó còn; second_tenths (v22): Đen được cộng, tính bằng phần mười; bonus cho bên thắng trên bàn; at_ply = ply tính điểm
DropInfo       = { one_per_file: string[], no_mate: string[], not_first_rank: string[] }   // id các quân bị mỗi luật thả hạn chế
GoalInfo       = { zone: string, pieces: string[], reply?: boolean }   // id vùng trong zones; id các quân tính (đã điền quân royal khi file để trống)
PieceInfo      = { id, name, symbol, value, royal, detect, glyph, icon, family, tags: string[],
                   moves: RuleInfo[], promotes_to: string[], promotes_in: string,
                   castling: boolean, castle_partner: boolean, en_passant: boolean,
                   becomes: string, promotes_on_capture: string, only_royal_captures: boolean,
                   infects: boolean, moves_again: boolean, steps: number,
                   copies?: "last_enemy_mover" | "enemy_kinds" | "victims", sight: number, teleports: boolean,   // victims: v16
                   immobile: boolean, spares_royal: boolean, warded: boolean, respawns: boolean,
                   mirrors: boolean, returns: boolean, leaves: string, leaves_tile: string, kills_captor: boolean,
                   explodes: number, bomb_proof: boolean, grants: string, freezes: boolean, shields: number,
                   stealth: boolean, withdraws: boolean, pinches: boolean, paralyzes: boolean,   // v15
                   guards: number, converts: boolean, perishes: boolean,
                   approaches: boolean, coordinates: boolean, pushes: boolean, cloaks: boolean,   // v16
                   carries: number, carries_tags: string[],   // v18: chở tối đa mấy quân, mang tag nào
                   flak: [number, number],    // v18: phòng không: mấy ô ngang dọc, mấy ô chéo; [0, 0] = không
                   airborne: boolean,         // v18: bị phòng không bắn rơi
                   hero: string,              // v18: id quân anh hùng nó trở thành; rỗng = không
                   prey?: string[],           // v39: chỉ ăn được các loại này; vắng = mọi quân
                   traits?: string[],         // v44: tộc rồi hệ (id); vắng = không có
                   made_of?: string,          // v44: loại quân làm riêng cho ván này (`knight__s1`) thì là id quân gốc
                   letter?: string,           // v44: chữ dùng để viết nước đi, khi khác `symbol`
                   revives_as?: string }      // v44: chết thì trở lại một lần thành quân này
RuleInfo       = { kind: MoveKind, vectors: [number, number][], mode: "both" | "move" | "capture",
                   max: number, min: number, turn?: Turn, only_unmoved: boolean, lame: boolean,
                   royal_only: boolean, same_color: boolean, multi: boolean, from_zone: string, to_zone: string,   // multi: v16, nhảy dài
                   remote?: "optional" | "when_barred",   // v18: ăn mà không rời chỗ: tùy chọn, hay chỉ khi không đứng được ở ô đích
                   targets: string[], blocked_by: string[],   // v18: chỉ ăn / chỉ bị chặn bởi quân mang một trong các tag; rỗng = mọi quân
                   again?: "any" | "line",   // v21: đi xong bước này được đi thêm một bước; "line" = cùng hướng hoặc quay lại
                   shuns: string[] }          // v21: hop: không nhảy qua và không ăn quân mang tag này
                   // một rule nước đi; vectors theo phía Trắng, đã áp đối xứng
PieceCard      = { info: PieceInfo, related: PieceInfo[], tiles: TileInfo[] }
                   // related: quân nó nhắc tới (phong cấp, biến thành, để lại, ban nước), tiles: ô nó để lại
PieceSheet     = { card: PieceCard, size: number, origin: Square, moves: Square[], first_moves: Square[],
                   captures: Square[], screen_moves: Square[], screen_captures: Square[], landings: Square[] }
Access         = "all" | "none" | "tags"
TileInfo       = { id, name, symbol, enter: Access, enter_tags: string[], pass: Access, pass_tags: string[],
                   explodes: number,    // bán kính nổ; 0 = không phải bom
                   broken_by: string[], // tag của quân phá được ô này khi dừng lên nó
                   sight: number, conceals: boolean, sanctuary: boolean, slows: boolean,
                   drift?: [number, number],   // hướng trôi của dòng chảy; vắng = không trôi
                   transforms_to: string,      // id quân của kho báu; rỗng = không
                   switch: boolean,            // cần gạt
                   flips_to: string,           // id loại ô khi cần gạt được gạt; rỗng = không đổi
                   fatal: boolean,             // v21: bẫy: quân không royal đầu tiên dừng ở đây thì mất, bẫy thành ô thường
                   trodden_to: string,         // v21: id loại ô khi có quân dừng ở đây; rỗng = không đổi
                   crumbles_to: string }       // v21: id loại ô khi quân đứng ở đây rời đi; rỗng = không đổi
Portal         = { a: Square, b: Square, one_way: boolean }   // one_way: chỉ a là lối vào
ModeInfo       = { id, layer: "army" | "rule",   // v14: loại cờ hay cách chơi
                   name, name_en, description, description_en, win: "checkmate" | "capture_royal",
                   fog: boolean, ambush: boolean, custom_pieces: boolean, terrain: boolean, objects: boolean }
                   boards: string[],    // v12: id các bàn chơi được
                   arranges: boolean,   // v30: phần này tự bốc hay xáo quân (shuffle, uneven, front): không ai mang bộ quân hay thế cờ
                   front: boolean,      // v30: hàng Tốt bốc thăm
                   ranks: number,       // v30: số hàng quân mỗi bên; 0 = không nói
                   tiles: ModeTile[],   // v30: các loại ô phần này đặt lên bàn, cho thẻ chọn
                   portals: number,     // v30, v32: số cặp cổng mỗi bên; 0 = không có
                   portal_stops: number,  // v34 (thay portals_move của v32): số chỗ cổng lần lượt đứng, nên phải còn ít nhất một cặp; 0 = đứng yên
                   portal_every: number,  // v34: cứ mấy ply thì cổng dời; 0 = đứng yên
                   clashes: ModeClash[],   // v16, v30: các phần không đi cùng phần này, kèm lý do (giao diện khóa ô của chúng)
                   includes: string[] }    // v30: id các cách chơi đã có sẵn trong phần này (forest gồm fog)
ModeClash      = { id: string, reason: string, reason_en: string }   // v30
ModeTile       = { id: string, name: string, name_en: string, symbol: string,   // v30
                   part: "object" | "terrain" | "river",   // v32: đặt theo số lượng, theo phần trăm, hay là sông
                   needs: "nothing" | "fog" | "flipped" | "lever" }   // v32: thứ phải có cùng nó thì nó mới có tác dụng
                   // roadmap 14: ambush = có mai phục; terrain, objects = có rải địa hình, vật thể
BoardInfo      = { id, name, name_en, width: number, height: number,
                   shape: "rectangle" | "cross" | "hexagon" | "octagon" | "diamond" | "ring" | "round", players: number }   // v12, v34, v35
ZoneInfo       = { id, squares: Square[][] }   // v12: ô của vùng cho từng người, thứ tự lượt
FrameInfo      = { m: [[number, number], [number, number]], t: [number, number] }
                 // v12: ô bàn = m · ô riêng + t của một người; giao diện dùng để xoay bàn
TerrainEvent   = { first: number, every: number, set: TileChange[] }     // every = 0: chỉ một lần
TileChange     = { square: Square, tile: number }
VariantSummary = { id, name, name_en, description, description_en, fog, width, height, players, geometry, win,
                   ambush: boolean, map: boolean,
                   facedown: boolean,         // v37: cờ úp
                   covered?: boolean,         // v39: cờ nửa bàn: quân úp, nhưng lật trước mắt mọi người
                   partners?: Color[],        // v39: như VariantInfo.partners
                   points: boolean }         // v23: tính điểm quân đã ăn ([points] counts = "taken"): đánh được trận hai lượt
BrainInfo      = { id, description, description_en, levels: boolean, variants?: string[] }
                 // levels = bot đổi cách chơi theo độ khó; variants vắng = chơi mọi biến thể

Snapshot       = { view: PlayerView, moves: MoveRecord[], clock?: ClockView,
                   players: PlayerInfo[],    // v12: mọi người chơi, thứ tự lượt
                   draw_offer?: OfferInfo,       // v14 (v13: Color; trước v19 tên DrawOfferInfo): lời đề nghị hòa đang đứng
                   takeback_offer?: OfferInfo,   // v19 (v14: Color): lời xin đi lại đang đứng (phòng)
                   analysis: boolean,            // v14: AnalyzeGame và bàn phân tích mở được
                   series?: SeriesView,          // v23: ván này thuộc một trận hai lượt; vắng = ván lẻ
                   calls?: PartnerCalls }        // v41: ván hai đội: người nhận và đồng đội đang nhờ nhau gì; vắng ở ván khác và với người xem
PartnerCalls   = { own: PartnerCall, partner: PartnerCall }   // v41
PartnerCall    = { wants: string[], keep: string[] }          // v41: id loại quân
SeriesView     = { game: number, games: number,  // v23: đang đánh ván thứ mấy (từ 1) trong games (2)
                   earlier: number[],        // điểm mang từ ván trước, theo màu ở ván này (Trắng, Đen)
                   total: number[],          // earlier cộng điểm ván này, theo phần người nhận biết; ván xong thì đủ
                   decided: boolean,         // ván cuối đã xong
                   winner?: Color }          // người thắng cả trận, theo màu ở ván cuối; vắng khi hòa hay chưa xong
OfferInfo      = { by: Color, agreed: Color[] }  // ai đề nghị, ai đã đồng ý (người còn lại chưa trả lời)
TurnAnalysis   = { turn: number, color: Color, before: number, after: number, verdict: Verdict,
                   best?: string, best_move?: Move, mark?: TurnMark, phase: Phase }
                 // turn: chỉ số trong danh sách nước, từ 1; before/after: điểm (centipawn) theo người đi
                 // trước và sau lượt; best, best_move: nước tìm kiếm thích, khi người chơi đi nước khác
                 // mark (v52): điều đáng nói thêm về lượt, chỉ ở ván hai người và lượt một nước;
                 // phase (v52): giai đoạn của ván lúc đi lượt đó
TurnMark       = "brilliant" | "great" | "miss"      // v52: thí quân mà đúng; nước duy nhất giữ được thế; bỏ lỡ cơ hội
Phase          = "opening" | "middlegame" | "endgame" // v52
Verdict        = "best" | "good" | "inaccuracy" | "mistake" | "blunder"
                 // best: đúng nước tìm kiếm chọn; mất ≤ 50: good; ≤ 100: inaccuracy; ≤ 300: mistake; hơn: blunder
StudyAt        = { variant: string, fen?: string, moves?: Move[] }   // v40: biến thể, thế bắt đầu (vắng = của biến thể), các nước từ đó
WrittenMove    = { mv: Move, notation: string, traditional?: string }   // v40
StudyView      = { moves: WrittenMove[], fen: string, view: PlayerView }   // v40: cùng thế thì hai trường đầu của fen giống nhau
StudyLine      = { moves: WrittenMove[], score: number, mate?: number, depth: number }
                 // v40: nước và cách đi tiếp hay nhất; điểm theo bên tới lượt; mate > 0: thắng sau bấy nhiêu nước, < 0: thua
TriedMove      = { mv: WrittenMove, verdict: Verdict, points: number, score: number, best: StudyLine,
                   reply?: StudyLine }   // v40: points 0 tới 100. v42: reply vắng khi mv là nước tốt nhất hay làm hết ván
OpeningInfo    = { id, variant, name, name_en, about, about_en: string, moves: WrittenMove[], mirrored: WrittenMove[] }   // v40
EndgameInfo    = { id, variant, theme: string, goal: "win" | "draw", color: Color, rating: number, position: PositionDef }   // v40
GameRecord     = { tags: { name, value: string }[], variant: string, fen?: string, comment?: string, nodes: RecordNode[], problem?: string }   // v40
LibraryHead    = { white, black, event, date, result: string, moves: number, start: string,
                   white_elo?: number, black_elo?: number }   // Elo: thêm ở roadmap 66 (field tùy chọn, không tăng phiên bản), chỉ có khi ván ghi
                 // v49: đầu một ván của kho đi kèm game; result là "1-0", "0-1", "1/2-1/2" hay "*"; start là 20 nước đầu
                 // như file viết, cách nhau một dấu cách, để giao diện gọi tên khai cuộc mà không mở ván
RecordNode     = { parent?: number, mv: WrittenMove, comment?: string, mark?: "!" | "?" | "!!" | "??" | "!?" | "?!" }
                 // v40: parent là chỗ của nước trước trong nodes (vắng = nước đầu); con đầu tiên của mỗi nước là biến chính
SandboxView    = { from_turn: number, moves: string[], view: PlayerView }
                 // bàn phân tích: lượt bắt đầu, các nước đã thử (theo cách danh sách nước viết),
                 // view lộ hết của bên tới lượt, có legal_moves
MoveRecord     = { color: Color, notation?: string, piece?: string,   // một lượt; vắng = người nhận không được biết
                   traditional?: string }   // v40: nước cờ tướng viết kiểu Việt Nam ("P2-5"), cạnh notation; chỉ ở ván không che gì (không sương, mai phục, cờ úp)
TimeControl    = { initial_ms: number, increment_ms: number, delay_ms?: number, byoyomi_ms?: number, periods?: number,   // v38
                   odds?: { color: Color, initial_ms: number } }   // v38: chấp giờ, bên này bắt đầu với thời gian khác
ClockView      = { control: TimeControl, left_ms: number[], running?: Color,   // v19: left_ms theo thứ tự players, mọi số người
                   periods?: number[], delay_ms?: number, paused?: boolean,   // v38: số kỳ byoyomi còn lại; trễ còn lại của lượt này; đang tạm dừng
                   waits_ms?: number }   // v31: người tới lượt đang mất mạng; đồng hồ của họ còn đứng lại bấy lâu
PlayerInfo     = { color: Color, name: string, bot?: string, level?: number, you: boolean, connected: boolean }
SaveInfo       = { file, name, variant, variant_name, variant_name_en, human: Color, guests: string[], people: Color[], bot, level,
                   ply, finished: boolean, saved_at: number,               // saved_at: giây từ 1970 (UTC)
                   origin?: GameOrigin }   // v38: ván được bày từ gì; vắng ở ván phòng, ván nhập từ thế cờ, file cũ, ván có bộ quân, cấm quân hay thế cờ riêng
GameOrigin     = { seed: number, mode?: string, board?: string, handicap?: Square[] }
                   // people (v19): mọi màu do người cầm; bot rỗng khi không ghế nào là bot
                   // guests (v31): tên các khách khi là ván của một phòng online; rỗng ở ván của máy này
BotSeat        = { color: Color, bot: string, level: number }                     // v19: bot của một ghế (NewGame.bots)
RoomView       = { variant: VariantSummary, color: Color, clock?: TimeControl,
                   people: RoomPerson[], free: number, playing: boolean,   // v19: people, free thay opponent, rematch_*
                   awaits: string[],   // v31: phòng mở lại từ ván đã lưu: các khách cũ chưa vào
                   series: boolean,    // v23: phòng đánh trận hai lượt
                   watching: boolean,  // v33: người nhận chỉ xem; color khi đó là phía họ đang nhìn
                   watchers: RoomWatcher[],                                // v33: những người đang xem
                   odds?: RoomOdds }                                       // v39: ai chấp ai những gì
RoomOdds       = { creator: boolean,                                      // v39: chủ phòng chấp; không thì khách chấp
                   white?: Square[], black?: Square[],   // ô bỏ quân khi người chấp cầm Trắng, cầm Đen; có cả hai hoặc không
                   initial_ms?: number }                 // thời gian ban đầu của người chấp
RoomPerson     = { color: Color, name: string, you: boolean, connected: boolean, rematch: boolean,
                   shows: boolean }    // v33: cho người xem thấy những gì mình thấy
RoomWatcher    = { id: number, name: string, you: boolean }                       // v33
```

- `PlayerView.cells` đánh chỉ số như bàn cờ: `cells[rank * width + file]`, phần tử đầu là a1.
- `legal_moves` rỗng nếu không phải lượt của `perspective` hoặc ván đã kết thúc. Nước đi thường đứng trước, hành động (mai phục) đứng cuối. Nhập thành là nước của vua sang ngang 2 ô, hoặc vào ô của Xe mình khi `VariantInfo.fischer_castling` (v28); bắt tốt qua đường là nước chéo của tốt vào ô trống: giao diện không cần xử lý riêng, chỉ vẽ lại `cells`.
- Field tùy chọn (`promotion`, `action`, `next_terrain_change`, `goal`, `drift`, `my_last_move`, `my_last_landing`, `collision`, `opponent_last_move`, `outcome`, `en_passant`, `halfmove_clock`, `continuation`, `copying`, `opponent_hand`, `count`, `drops`, `last_enemy`, `copies`, `variants` của `BrainInfo`, `unit`, `shot_down`, `points`, `perpetual`, `trade`, `portal_cycle` của `VariantInfo`, `portals` của `PlayerView`, `again`, `remote`, `peer`, `level`, `clock`, `color`, `people`, `bots`, `guests`, `series` của `Snapshot`, `earlier_points` của `PlayerView`, `winner` của `SeriesView`, `game` của `Joined`, `notation`, `piece`, `running`, `bot`) **bị bỏ hẳn** khỏi JSON khi không có giá trị, không bao giờ là `null`.
- `in_check`: bên tới lượt đang bị chiếu, theo điều người nhận view thấy: ở ván có mai phục (roadmap 50), bên bị quân ẩn chiếu nhận `false`, còn bên giấu quân nhận `true` trong view của mình. Chỉ có thể `true` ở biến thể `win = "checkmate"`.
- `hidden`: quân của mình đang mai phục, hoặc quân địch đang mai phục mà mình đã phát hiện. Quân địch ẩn chưa bị phát hiện không có mặt trong `cells`.
- `collision`: nước vừa rồi của mình đụng quân ẩn. `landed` là ô quân mình thật sự dừng (có thể chính là ô xuất phát), `blocker` là ô quân vừa lộ. `my_last_move` vẫn là nước đã yêu cầu.
- `tiles`: loại ô dưới mỗi ô bàn, đánh chỉ số như `cells`; giá trị là chỉ số trong `VariantInfo.tiles` (0 = ô thường `plain`, luôn có). Bản đồ công khai: hai bên nhận cùng một mảng và sương không che nó. Mảng đổi khi tới một sự kiện địa hình.
- `next_terrain_change`: ply của lần đổi địa hình kế tiếp, hoặc lần cổng dời chỗ kế tiếp (v21) nếu nó tới trước; vắng mặt khi không còn gì đổi. `VariantInfo.events` là toàn bộ lịch: sự kiện xảy ra khi ván đạt ply `first`, rồi mỗi `every` ply.
- `portals`: `Move.to` của nước vào cổng là **ô cổng**; quân hạ xuống đầu kia. `my_last_landing` là ô quân mình thật sự đứng sau `my_last_move` (đầu ra của cổng, ô bị quân ẩn chặn, hoặc chính `to`). Giao diện không tự suy ra ô hạ cánh.
- `zones`: các vùng của biến thể với ô của từng người (`squares[i]` là của người thứ i theo thứ tự lượt), chỉ để vẽ (cung, sông, vùng phong cấp, đích). Luật theo vùng do host áp dụng.
- Nhiều người, bàn nhiều hình (v12, roadmap 15): `players` là số người (2..6), màu là 6 màu đầu của `Color` theo thứ tự đó. `frames[i]` nói người thứ i ngồi đâu: giao diện xoay bàn để người nhận ngồi dưới (ván hai người vẫn vẽ như cũ). `geometry = "hex"`: bàn lục giác lưu trong lưới vuông bằng tọa độ trục ([rules/game.md](rules/players.md#nhiều-người-chơi-bàn-nhiều-hình)), giao diện vẽ ô lục giác. Ô ngoài bàn là loại ô `void` trong `tiles` (không vẽ). `out` công khai (lượt bỏ qua họ trước mắt mọi người).
- Cờ Tam Quốc (v14, roadmap 19): `geometry = "kingdoms"`: bàn 9×15 gồm ba nửa bàn 9×5 (hàng 1–5 của Trắng, 6–10 của Đen, 11–15 của Đỏ), giao điểm là ô; nửa bàn của người `h` nối với nửa bàn hai người kia ở hàng 5 qua "bờ sông" ([rules/game.md](rules/players.md#cờ-tam-quốc)). Giao diện vẽ ba nửa bàn quanh tâm (`kingdomsLayout`), giao điểm tròn, đường kẻ và cung; tên các bên là Thục, Ngụy, Ngô. `annex = true`: bắt quân royal cuối cùng của một người thì người bắt nhận mọi quân còn lại của người đó (`out` vẫn ghi người bị loại).
- Bàn tròn (v35, roadmap 41): `geometry = "round"`: `width` là số múi (chẵn, tới 22, cột a–v), `height` là số vòng, hàng 1 ở mép; múi cuối kề múi a. Nước từ vòng trong cùng đi tiếp qua tâm sang múi đối diện ([rules/game.md](rules/players.md#bàn-tròn)). Giao diện vẽ mỗi ô là một mảnh vành khuyên (`roundLayout`), phần của người nhận ở dưới; vòng trong cùng toàn ô `void` thì bàn là vành khăn, không ai qua tâm.
- Giao thức 10 (roadmap 10, 11, 12): các field hiệu ứng của `TileInfo`, `goal`, `atomic`, `forced_capture`, `chain_captures`, `leaves_tile` chỉ để vẽ và chú giải; luật do host áp dụng (khi bắt buộc ăn, `legal_moves` đã chỉ còn nước ăn). Thay đổi bản đồ do quân gây ra (kho báu mất, cửa đóng mở, ô quân để lại) đi trong `PlayerView.tiles`, giống nhau cho hai bên. Quân trong rừng mà mình chưa dò ra không có trong `cells`, như quân ẩn chưa bị phát hiện, nhưng `hidden` không bao giờ đánh dấu nó (nó không mai phục). Quân bị dòng chảy đẩy không được báo: chỉ thấy kết quả qua `cells`.
- `glyph`: thứ vẽ trên quân thay cho `symbol` (rỗng nếu không có). `family`, `tags`: để phân nhóm và chú giải. `icon` (v11): khóa hình đầu quân trong thư viện hình của giao diện (rỗng: giao diện tự đoán từ cách đi).
- `moves`, `promotes_to`, `promotes_in`, `castling`, `castle_partner`, `en_passant` (v11): luật của quân để giao diện viết thành lời (thư viện, chú giải). `RuleInfo.from_zone`, `to_zone` là id vùng; ở thẻ thư viện chúng vẫn giữ dù sơ đồ không có vùng.
- `PieceSheet` (v11): sơ đồ nước đi do host tính bằng chính movegen trên bàn trống `size × size` (lẻ, 9 tới 15: quân nhảy xa có bàn lớn hơn), quân Trắng đứng ở `origin` (giữa bàn), đi lên phía trên. `moves`: ô trống tới được; `first_moves`: chỉ tới được ở nước đầu; `captures`: ô có quân địch thì ăn được; `screen_moves`, `screen_captures`: chỉ đi hoặc ăn được khi có một quân làm ngòi ở ô ngay trước (Pháo); `landings`: ô hạ cánh sau khi nhảy ăn (cờ đam). Vùng (cung, sông) không có trên sơ đồ: giao diện ghi chúng thành lời.
- Phong cấp tùy chọn (quân shogi): `legal_moves` chứa cả nước không có `promotion` lẫn nước có `promotion` giữa cùng hai ô.
- `max_hidden`: số quân mỗi bên được giấu cùng lúc; 0 nghĩa là biến thể không có mai phục. `detect`: tầm dò quân ẩn của loại quân đó.
- Bản đồ là tin công khai, nên bẫy đã sập, băng đã vỡ và chỗ cổng đang đứng (`tiles`, `portals`) hiện cho mọi người kể cả trong sương (xem [rules/map.md](rules/map.md)). Người khác thấy một ô bẫy thành ô thường thì biết có quân vừa mất ở đó, không biết quân nào.
- `opponent_last_move` chỉ xuất hiện khi không có sương hoặc ván đã kết thúc, và không bao giờ là nước của một quân đang ẩn với mình (xem [rules/fog.md](rules/fog.md), [rules/ambush.md](rules/ambush.md)). Nó ghi nước đi thật: nếu đối thủ bị quân ẩn của mình chặn thì `to` là ô nó dừng lại.
- `unmoved`, `en_passant`, `halfmove_clock`: sổ sách để bot dựng lại thế cờ từ view (nhập thành, nước đầu của tốt, bắt tốt qua đường, luật 50 nước). `unmoved` là ô các quân trong `cells` chưa từng đi; `en_passant` là nước bắt qua đường bên tới lượt được đi; `halfmove_clock` là số nửa nước từ lần ăn quân hay đi tốt gần nhất. Ở biến thể có sương hoặc mai phục, `unmoved` chỉ có quân của mình và hai field kia vắng mặt (xem [rules/fog.md](rules/fog.md)). Giao diện hiện không dùng ba field này.
- `lost` (roadmap 03): các ô mà quân của `perspective` vừa bị địch ăn hoặc làm nổ trong lượt gần nhất của địch (tính cả các bước đã đi của lượt địch đang dở), theo thứ tự xảy ra; rỗng khi không mất quân nào. Đang giữa lượt nhiều nước của mình thì vẫn là những gì mất trong lượt trước của địch. Bắt tốt qua đường thì là ô con tốt bị bắt đứng. Đây là tin công khai: chủ quân luôn biết quân mình biến mất ở đâu, kể cả khi ô đó nằm trong sương; view **không** nói quân nào đã ăn, và ô vẫn là `Fog` nếu mình không còn thấy nó. Giao diện tô đỏ các ô này; bot trong sương dùng nó để đoán quân địch đang đứng đâu.
- `continuation` (roadmap 04): chỉ có khi tới lượt mình và lượt chưa xong (quân `steps`, `moves_again` vừa đi, hoặc quân đang ăn liên tiếp: `chain = true`, `may_stop = false`, `legal_moves` chỉ gồm các nước nhảy ăn của nó). `legal_moves` khi đó chỉ gồm nước của quân ở `square`, cộng hành động dừng `{from: square, to: square, action: "stop"}` ở cuối khi `may_stop` (nước thêm sau khi ăn của quân `moves_again` là bắt buộc: `may_stop = false`, không có hành động dừng, gửi `stop` bị trả `Error`); `to_move` và `ply` chưa đổi. Bên kia không nhận `continuation`. `my_last_move` và `opponent_last_move` bỏ qua hành động dừng: chúng là nước đi thật cuối cùng.
- `copying` (roadmap 04): chỉ có ở biến thể có quân bắt chước, và chỉ nói về quân của chính `perspective`. `last_enemy` là id quân địch vừa đi mà mình thấy (vắng mặt khi không thấy hoặc đối thủ chưa đi); `enemy_kinds` là id các loại quân địch mình đang thấy. Quân bắt chước, quân đội lốt hay quân dịch chuyển có thể nằm trong đó nhưng không được bắt chước (quân đó đi theo cách riêng). Xem [rules/abilities.md](rules/abilities.md), mục "Kỹ năng".
- Thả quân (v17, roadmap 22): nước thả là `{from: ô, to: ô, promotion: "knight", action: "drop"}`, nằm trong `legal_moves` như mọi hành động (giao diện lọc theo `promotion`). `hand` luôn là tay của `perspective`. `opponent_hand` chỉ có khi biến thể không có sương, mai phục, rừng, màn khói, hoặc ván đã xong: số quân trong tay địch giảm đi sẽ lộ rằng nó vừa thả ngoài tầm nhìn. Nước thả bị quân che chặn báo bằng `collision` như mọi va chạm; quân đó vẫn ở trong `hand`.
- Cờ nửa bàn (v39, [rules/facedown.md](rules/facedown.md#cờ-nửa-bàn-banqi)): lật là `{from: ô, to: ô, action: "flip"}`, một lượt trọn vẹn. Quân úp trong `cells` có `kind = VariantInfo.covered` và màu `Yellow`, màu không ai cầm: đừng tra màu đó trong `players`. `facedown.squares` là mọi ô còn úp, `pools` là các quân còn úp của mỗi phe, `taken` luôn rỗng.
- Hai đội (v39, `bughouse`): `Outcome.winner` là **một** người của đội thắng; đồng đội cũng thắng, tra ở `partners`. `cells` có cả hai bàn; `legal_moves` chỉ gồm nước ở bàn của người đó, kể cả nước thả.
- Lời nhờ đồng đội (v41): `calls.partner` của người có đồng đội là bot thì host tự tính sau mỗi nước, chỉ gồm quân chắc chắn làm thắng hay thua ở bàn của bot đó ([rules/bots.md](rules/bots-fog.md#phối-hợp-ở-bughouse-roadmap-48)). Một loại quân trong `wants` tự mất khi người nhờ đã nhận được quân đó. Đối thủ và người xem không nhận `calls`, và không có sự kiện nào cho biết có lời nhờ.
- Nhấc Tốt (v36, cờ Byzantine): `{from: ô, to: ô, action: "lift"}` với ô là ô của Tốt địch loại đầu trong `blocked_pair`. Sau đó `to_move` và `ply` không đổi, `continuation` nêu còn một nước phải đi (`may_stop = false`); chủ của hai Tốt thấy hai ô trong `lost`. Danh sách nước và PGN viết `~j2k2` trước nước đi của lượt đó.
- Quân úp (v37, cờ úp, [rules/facedown.md](rules/facedown.md)): `cells` ghi quân mà nó **đi như**, không phải quân thật; ô của nó nằm trong `facedown.squares`. Người chơi, chủ của quân và người xem đều nhận như nhau, trừ `taken` (và `pools`, trừ đi những quân mình đã ăn). `points` rỗng tới khi hết ván.
- Bỏ lượt (v21, janggi): `{from: ô, to: ô, action: "pass"}` với ô là ô quân royal của mình, chỉ có trong `legal_moves` khi được bỏ lượt. Giao diện có nút riêng; danh sách nước và PGN viết `--`.
- Xếp quân (v22, janggi): khi `arranging`, `legal_moves` chỉ có các hành động `{from: ô, to: ô, action: "arrange", promotion: "outer"}` (ô là ô quân royal), mỗi `VariantInfo.lineups` một cái. Gửi bằng `MakeMove`. Đen chọn trước rồi tới Trắng, sau đó `arranging = false` và Trắng đi. Nó không vào `moves`, không tính `ply`, đồng hồ không chạy, `Takeback` không xóa nó; trong lúc chọn thì không có gợi ý và phân tích. Bot chọn ngay trong `NewGame` hoặc trong `PlayBots` như một lượt của nó.
- Hai bước một lượt (v21, Lion): bước đầu là một nước thường, rồi `continuation` có `again` (ô xuất phát), `moves_left = 1`, `may_stop = true`; `legal_moves` là các bước thứ hai cộng `*stop`.
- `perpetual`, `trade`, `repetition`, `promotes_on_entry` chỉ để giao diện viết luật của biến thể ra chữ; nước bị luật đổi quân cấm đã không có trong `legal_moves`.
- Cờ Tư Lệnh (v18, roadmap 23; luật ở [rules/game.md](rules/commander.md#cờ-tư-lệnh)):
  - Quân chở và các quân trên nó là **một** phần tử của `cells` (quân chở); `carried` liệt kê phần còn lại. Nước của cả nhóm không có `unit`; nước của một quân trong nhóm có `unit` là id của nó (`c4c5@infantry`). Giữa hai ô có thể có nhiều nước (cả nhóm, từng quân, ăn hay bắn): giao diện hỏi người chơi.
  - `action: "fire"` (`i2i6*fire`) **có ô đích**: code lọc "hành động = nước không có đích" phải loại `fire` ra (giao diện: `hasTarget`; Rust: `Move::is_fire`).
  - Khi một phần nhóm đã đi, `continuation.deploy = true`, `square` là ô nhóm, `spent` là các quân còn ở đó nhưng đã đi (máy bay ném bom rồi bay về); `legal_moves` là nước của các quân còn lại trong nhóm và `*stop`.
  - `my_last_landing` của nước bắn hay nước bị bắn rơi là ô xuất phát. `shot_down` chỉ có trong view của chủ máy bay; đối thủ **không** được báo rằng súng của mình vừa bắn trúng.
  - (v20) Nhóm ba quân: `unit` có thể là hai id nối bằng `+`, quân chở trước (`c4c5@navy+infantry`): hai quân đó đi, quân thứ ba ở lại. Giao diện tách bằng `unitKinds`, không tự ghép: chỉ gửi lại `unit` lấy từ `legal_moves`.
  - (v20) `points` là `[Trắng, Đen]`. Trong sương, điểm của chính `perspective` không gồm máy bay địch bị súng của nó bắn rơi (nó không được báo); hết ván thì đủ. Lý do thắng `points` chỉ có ở biến thể có `VariantInfo.points`; bằng điểm thì là hòa `move_limit`.
  - (v23) Trận hai lượt: `NewGame`, `OpenRoom` có `series: true` (vắng = `false`) chỉ nhận biến thể có `VariantSummary.points` và hai người chơi, còn lại → `Error`. Lượt đi xong thì `Rematch` mở lượt về, hai bên đổi màu; đồng hồ đặt lại từ đầu. Đầu hàng, hết giờ hay rời phòng thì bên kia được cộng điểm như bắt được Tư lệnh (giá trị Tư lệnh + `bonus` = 200): `SeriesView.total` có khoản này, `PlayerView.points` thì không. Trong sương, khi ván đang chơi thì `total` chỉ cộng `points` của chính người nhận; ván xong mới đủ. Trong phòng, `Rematch` sau lượt về mở một trận mới; ghế khách đổi người thì trận bắt đầu lại từ lượt đi.
  - (v26) Ở lượt về, `PlayerView.earlier_points` là điểm `SeriesView.earlier` xếp theo màu của ván này (`[Trắng, Đen]`), giống nhau ở mọi view; ván lẻ và lượt đi không có field này. Host điền nó vào view của ván đó (gửi cho giao diện, cho bot, cho gợi ý); `chess_core::view_for` để trống. Không có gì mới bị lộ: điểm lượt đi đã công khai khi lượt đi xong.
  - Danh sách nước viết mỗi quân một chữ: `Ic5`, `NIFc7` (cả nhóm), `Fxi6` ăn và chiếm ô, `F_i6` bắn không rời chỗ, `I&c4` lên chung ô, `Fe10†` máy bay bị bắn rơi, `^` ở cuối: có quân của mình vừa thành anh hùng (chỉ trong danh sách của chủ quân).
- Tộc hệ (v44, roadmap 52; v46, roadmap 56; [rules/synergy.md](rules/synergy.md)):

  ```
  type Synergy = { traits: TraitInfo[]; armies: TraitCount[][] };   // armies: mỗi người chơi một danh sách, theo thứ tự lượt, mốc cao trước
  type TraitInfo = { id: string; axis: 'race' | 'class'; name: string; name_en: string; description: string; description_en: string; icon: string; tiers: TierInfo[]; elsewhere?: GroundTiers[] };
  type GroundTiers = { ground: Ground; tiers: TierInfo[] };   // v46
  type Ground = 'square' | 'hexagon' | 'kingdoms' | 'commander';   // v46
  type TierInfo = { count: number; description: string; description_en: string };
  type TraitCount = { id: string; pieces: string[]; reached: number };   // pieces: các loại quân được đếm (id quân gốc); reached: đạt mấy mốc
  ```

  `tiers` là các mốc của bàn đang chơi. `elsewhere` (v46) chỉ có trong `Pieces.traits` của thư viện: `tiers` ở đó là mốc của bàn ô vuông, `elsewhere` là các bàn có bảng mốc riêng.

  Bộ quân lúc đầu là công khai kể cả trong sương, nên `synergy` giống nhau ở mọi người nhận và không đổi suốt ván. Hai loại quân có thể chung `letter` (hai bên khác mốc): giao diện tìm quân theo `kind`, không theo chữ.
- Vật phẩm (v43, roadmap 51, [rules/quest.md](rules/quest.md#vật-phẩm-trong-ván-core)):
  - `PlayerView.items?: string[]` (v43): túi vật phẩm **của người xem**, mỗi id một lần cho mỗi món còn lại; vắng khi rỗng. Túi của đối thủ không bao giờ có trong view. Nước dùng vật phẩm nằm trong `legal_moves`: `from == to` = ô dùng, `action = "use"`, `promotion` = id vật phẩm.
  - `VariantInfo.items?: ItemDef[]` (v43): các vật phẩm ván này biết tới (tên, mô tả, hình, tác dụng); vắng khi ván không có vật phẩm.
  - `MoveRecord.notation` của nước dùng vật phẩm: `<id>@<ô>` (`rock_wall@e4`).

  ```
  type ItemDef = { id: string; name: string; name_en: string; description: string; description_en: string; icon: string; effect: ItemEffect };
  type ItemEffect =
    | { kind: 'summon'; piece: string }                      // đặt một quân của mình lên ô trống
    | { kind: 'strike'; max_value: number }                  // loại một quân địch không royal, giá trị tối đa
    | { kind: 'tile'; tile: string }                         // đổi ô trống thành loại ô này
    | { kind: 'transform'; piece: string; max_value: number } // biến một quân của mình thành quân khác
    | { kind: 'charm'; max_value: number }                   // đổi phe một quân địch không royal
    | { kind: 'haste'; moves: number }                       // v50: dùng trên ô quân royal của mình; lượt này đi `moves` nước, không nước nào ăn quân royal đang thấy
    | { kind: 'blast'; radius: number; max_value: number }   // v50: nổ quanh một ô đang thấy; quân royal, quân chống nổ và quân quá giá trị thì sống
    | { kind: 'hex'; piece: string; max_value: number }      // v50: biến một quân địch không royal thành quân `piece`
    | { kind: 'swap' };                                      // v50: quân royal của mình đổi chỗ với một quân mình không royal
  ```
- Các field kỹ năng của `PieceInfo` chỉ để chú giải; luật do host áp dụng. `becomes`, `promotes_on_capture`, `leaves`, `grants` rỗng nghĩa là không có. Nước đổi chỗ (`swap`) là một `Move` thường có `to` là ô quân mình: giao diện vẽ ô đó bằng vòng nét đứt (class `swap`).
- `BrainInfo.variants` (roadmap 05, thêm vào v7 vì là field tùy chọn): id các biến thể bot đó chơi được; vắng mặt nghĩa là chơi mọi biến thể. `fsf`, `stockfish`, `pikafish` có field này; hai bot đầu nêu cả id của ván ghép (`<các phần>-<bàn>`). Giao diện làm mờ bot ở biến thể khác và không cho bắt đầu ván; host vẫn tự kiểm khi `NewGame`.
- Mọi số nguyên nằm trong `u32`/`i32`. `u64` qua ts-rs thành `bigint`, không khớp với JSON number.
