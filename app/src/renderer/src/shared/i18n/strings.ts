// Every user-facing string of the UI lives here, in Vietnamese and English. `strings` is a live
// binding: `setLanguage` swaps it and the next render uses the other language.
import type { Ground } from '../../../../shared/protocol/index';
import { CLUB_STRINGS } from './clubStrings';
import { EXTRA_STRINGS } from './extraStrings';
import { LADDER_STRINGS } from './ladderStrings';
import { PLAY_STRINGS } from './playStrings';
import { QUEST_META_STRINGS } from './questMetaStrings';
import { QUEST_STRINGS } from './questStrings';
import { GAME_NAMES, GAME_NOTES, SETUP_STRINGS } from './setupStrings';
import { STUDY_STRINGS } from './studyStrings';
import { WINDOW_STRINGS } from './windowStrings';

export type Language = 'vi' | 'en';

const TAG_NAMES: Record<Language, Record<string, string>> = {
  vi: {
    flying: 'bay',
    phasing: 'xuyên vật cản',
    swimming: 'quân biết bơi',
    breaker: 'phá đá',
    land: 'quân trên bộ',
    ship: 'tàu',
    aircraft: 'máy bay',
    foot: 'lính',
    tank: 'xe tăng',
    heavy: 'khí tài nặng',
    engineer: 'công binh',
    commander: 'tư lệnh',
    base: 'căn cứ',
    cannon: 'Pháo',
  },
  en: {
    flying: 'flying',
    phasing: 'phasing',
    swimming: 'swimming',
    breaker: 'breaker',
    land: 'land units',
    ship: 'ships',
    aircraft: 'aircraft',
    foot: 'foot soldiers',
    tank: 'tanks',
    heavy: 'heavy weapons',
    engineer: 'engineers',
    commander: 'the commander',
    base: 'base',
    cannon: 'cannons',
  },
};

const ZONE_NAMES: Record<Language, Record<string, string>> = {
  vi: {
    palace: 'Cung (viền đỏ): Tướng và Sĩ không ra ngoài.',
    home_side: 'Sông (vạch xanh): Tượng không qua sông.',
    far_side: 'Bên kia sông: Tốt đi ngang được.',
    far_line: 'Hai múi quân đối thủ đứng lúc đầu: Tốt vòng tới đây thì được phong cấp.',
    promotion_zone: 'Vùng phong cấp (nền nhạt): đi vào hoặc đi ra thì được chọn phong cấp.',
    home: 'Bờ bên mình: từ hàng đầu của mỗi bên tới sông (vạch xanh).',
    far: 'Bờ bên kia: phần còn lại. Pháo binh, cao xạ và tên lửa không đi từ bờ này sang bờ kia được, nhưng vẫn bắn và ăn qua sông.',
    palace_lines: 'Đường chéo trong cung (vạch đỏ): Tướng, Sĩ, Xe, Pháo và Tốt đi chéo được từ điểm này sang điểm kia.',
    ford: 'Ngầm (vạch nâu trên sông, cột f và h): pháo binh, cao xạ và tên lửa đi thẳng qua sông ở đây, hoặc nhờ công binh chở qua chỗ khác.',
  },
  en: {
    palace: 'Palace (red frame): the general and the advisors stay inside.',
    home_side: 'River (blue line): elephants do not cross it.',
    far_side: 'Across the river: soldiers may also step sideways.',
    far_line: 'The two sectors where the opponent starts: ring pawns may promote on reaching them.',
    promotion_zone: 'Promotion zone (light squares): moving in or out of it may promote.',
    home: 'The near bank: from the first rank of each side to the river (blue line).',
    far: 'The far bank: the rest. Artillery, anti-air guns and missiles do not move from one bank to the other, but they still fire and take across the river.',
    palace_lines:
      'The diagonals of the palaces (red lines): generals, guards, chariots, cannons and soldiers may move diagonally from one of these points to another.',
    ford: 'Fords (brown line on the river, files f and h): artillery, anti-air guns and missiles cross here, going straight; an engineer carries them over anywhere else.',
  },
};

/** How a game was won, after the winner's name (roadmap 24), by `WinReason`. */
const WIN_REASONS: Record<Language, Record<string, string>> = {
  vi: {
    royal_captured: 'bắt được Vua',
    checkmate: 'chiếu hết',
    resignation: 'đối thủ đầu hàng',
    timeout: 'đối thủ hết giờ',
    goal: 'quân đã tới đích',
    stalemate: 'đối thủ không còn nước đi',
    extinction: 'đối thủ mất hết quân của một loại',
    checks: 'đã chiếu Vua đủ số lần',
    all_captured: 'đã ăn hết quân đối thủ',
    gave_away: 'mất hết quân hoặc hết nước đi',
    group_lost: 'đối thủ mất hết một quân chủng',
    points: 'nhiều điểm hơn',
    perpetual_check: 'đối thủ chiếu mãi',
    perpetual_chase: 'đối thủ đuổi mãi một quân',
    bare_king: 'đối thủ chỉ còn lại Vua',
    adjudicated: 'nhiều quân nhất',
  },
  en: {
    royal_captured: 'took the king',
    checkmate: 'checkmate',
    resignation: 'resignation',
    timeout: 'on time',
    goal: 'reached the goal',
    stalemate: 'stalemate',
    extinction: 'took every piece of one kind',
    checks: 'gave enough checks',
    all_captured: 'took every piece',
    gave_away: 'lost every piece or had no move',
    group_lost: 'destroyed an arm of service',
    points: 'on points',
    perpetual_check: 'perpetual check by the opponent',
    perpetual_chase: 'perpetual chase by the opponent',
    bare_king: 'the opponent has only the king left',
    adjudicated: 'had the most material',
  },
};

/** The verdicts of the analysis after a game (roadmap 17), by `Verdict`. */
const VERDICT_NAMES: Record<Language, Record<string, string>> = {
  vi: {
    best: 'Nước tốt nhất',
    good: 'Nước tốt',
    inaccuracy: 'Thiếu chính xác',
    mistake: 'Sai lầm',
    blunder: 'Sai lầm nghiêm trọng',
    brilliant: 'Nước xuất sắc: thí quân mà vẫn là nước tốt nhất',
    great: 'Nước rất hay: nước duy nhất giữ được thế',
    miss: 'Bỏ lỡ cơ hội đối thủ vừa cho',
  },
  en: {
    best: 'Best move',
    good: 'Good move',
    inaccuracy: 'Inaccuracy',
    mistake: 'Mistake',
    blunder: 'Blunder',
    brilliant: 'Brilliant move: a sacrifice that is still the best move',
    great: 'Great move: the only one that holds',
    miss: 'A chance the other side gave, let go',
  },
};

const LEVEL_NAMES: Record<Language, string[]> = {
  vi: ['Mới học', 'Dễ', 'Vừa', 'Khó', 'Rất khó', 'Bất công'],
  en: ['Beginner', 'Easy', 'Medium', 'Hard', 'Very hard', 'Unfair'],
};

/** Names of the board colours of the settings (`settings.ts`, `BOARD_THEMES`). */
const THEME_NAMES: Record<Language, Record<string, string>> = {
  vi: {
    green: 'Xanh lá',
    brown: 'Nâu gỗ',
    blue: 'Xanh dương',
    gray: 'Xám',
    purple: 'Tím',
    walnut: 'Óc chó',
    sea: 'Biển',
    coral: 'San hô',
    night: 'Đêm',
    paper: 'Giấy',
  },
  en: {
    green: 'Green',
    brown: 'Brown',
    blue: 'Blue',
    gray: 'Gray',
    purple: 'Purple',
    walnut: 'Walnut',
    sea: 'Sea',
    coral: 'Coral',
    night: 'Night',
    paper: 'Paper',
  },
};

/** One line about each level, on its card in the setup. */
const LEVEL_TIPS: Record<Language, string[]> = {
  vi: [
    'Hay đi bừa và bỏ quân. Hợp người vừa biết luật.',
    'Biết ăn quân nhưng vẫn hớ khá thường.',
    'Tính được vài nước, thỉnh thoảng sơ suất.',
    'Không đi bừa, tính kỹ từng nước.',
    'Nghĩ lâu gấp ba mức Khó, rất khó bắt lỗi.',
    'Bot mạnh nhất game có, nghĩ lâu nhất. Không nương tay, cũng chẳng công bằng.',
  ],
  en: [
    'Often plays at random and drops pieces. For players who just learned the rules.',
    'Takes what it can, still blunders quite often.',
    'Sees a few moves ahead, slips now and then.',
    'Never plays at random, thinks every move through.',
    'Thinks three times longer than Hard; mistakes are rare.',
    'The strongest bot in the game, thinking the longest. No mercy, and no fairness either.',
  ],
};

const FAMILY_NAMES: Record<Language, Record<string, string>> = {
  vi: {
    chess: 'Cờ vua',
    xiangqi: 'Cờ tướng',
    banqi: 'Cờ nửa bàn',
    janggi: 'Cờ Triều Tiên',
    shogi: 'Shogi',
    makruk: 'Makruk (cờ Thái)',
    historic: 'Cờ cổ',
    draughts: 'Cờ đam',
    fairy: 'Fairy chess',
    rogue: 'Hầm ngục',
    original: 'Fog Chess',
    arcane: 'Huyền thuật',
    legion: 'Quân đoàn',
    commander: 'Cờ Tư Lệnh',
    circular: 'Cờ vòng',
    hex: 'Cờ lục giác',
    hex_fairy: 'Quân tiên lục giác',
    hex_arcane: 'Huyền thuật lục giác',
    hex_legion: 'Quân đoàn lục giác',
    hex_eastern: 'Cờ phương Đông lục giác',
    hex_light: 'Quân nhẹ lục giác',
  },
  en: {
    chess: 'Chess',
    xiangqi: 'Xiangqi',
    banqi: 'Banqi',
    janggi: 'Janggi',
    shogi: 'Shogi',
    makruk: 'Makruk',
    historic: 'Historic',
    draughts: 'Draughts',
    fairy: 'Fairy chess',
    rogue: 'Dungeon',
    original: 'Fog Chess',
    arcane: 'Arcane',
    legion: 'Legion',
    commander: 'Commander Chess',
    circular: 'Circular chess',
    hex: 'Hexagonal chess',
    hex_fairy: 'Hexagonal fairy pieces',
    hex_arcane: 'Hexagonal arcane',
    hex_legion: 'Hexagonal legion',
    hex_eastern: 'Hexagonal eastern pieces',
    hex_light: 'Hexagonal light pieces',
  },
};

const FAMILY_NOTES: Record<Language, Record<string, string>> = {
  vi: {
    chess: 'Quân của cờ vua quốc tế.',
    xiangqi: 'Quân của cờ tướng Trung Quốc, vẽ bằng đĩa tròn khắc chữ Hán như quân gốc.',
    banqi: 'Quân của cờ nửa bàn (Banqi): đi một ô, ăn quân ngang bậc hoặc thấp hơn. Úp kín cho tới khi có người lật.',
    janggi: 'Quân của cờ Triều Tiên (janggi), vẽ bằng đĩa như quân gốc.',
    shogi: 'Quân của shogi (cờ Nhật) và các biến thể lớn, vẽ bằng quân ngũ giác khắc chữ như quân gốc.',
    makruk: 'Quân của makruk, cờ Thái Lan.',
    commander:
      'Quân của Cờ Tư Lệnh, môn cờ hải quân, lục quân và không quân của Việt Nam; vẽ bằng đĩa tròn có hình binh chủng như quân gốc. Quân có sao vàng là anh hùng.',
    circular: 'Tốt của cờ vòng và cờ Byzantine: đi vòng quanh bàn vành khăn, không đi vào giữa.',
    hex: 'Quân của cờ vua lục giác: chỉ dùng trên bàn có ô lục giác.',
    hex_fairy:
      'Quân tiên (fairy) riêng của Fog Chess cho bàn lục giác: "Quân tùy biến" bốc chúng thay cho Hậu, Xe, Tượng, Mã lục giác.',
    hex_arcane:
      'Quân huyền thuật của Fog Chess trên bàn lục giác: cùng kỹ năng với quân ở bàn vuông, đi theo sáu hướng cạnh và sáu hướng chéo của ô lục giác.',
    hex_legion:
      'Quân đoàn của Fog Chess trên bàn lục giác: cùng cách ăn lạ với quân ở bàn vuông, đi theo các hướng của ô lục giác.',
    hex_eastern:
      'Quân lấy ý từ cờ tướng, janggi và shogi, chuyển sang ô lục giác: Mã bị cản chân, Pháo, Kim, Ngân, Sư.',
    hex_light:
      'Quân yếu của Fog Chess cho bàn lục giác, để hàng đầu không chỉ có Tốt: "Hàng Tốt ngẫu nhiên" bốc chúng.',
    historic: 'Quân của các bộ cờ cổ (shatranj, Grande Acedrex, cờ Tamerlane).',
    draughts: 'Quân của cờ đam (checkers) quốc tế và cờ đam Anh: đi chéo, ăn bằng cách nhảy qua.',
    fairy: 'Quân cờ tiên (fairy chess) cổ điển, do các nhà soạn cờ nghĩ ra.',
    rogue: 'Lấy cảm hứng từ một game cờ roguelike; cách đi và luật viết lại, hình vẽ riêng của Fog Chess.',
    original: 'Quân riêng của Fog Chess.',
    arcane:
      'Quân riêng của Fog Chess với kỹ năng huyền thuật: ẩn thân, ăn bằng cách rút lui hay kẹp, làm tê liệt, hộ vệ, thu phục quân bị ăn, ăn xong thì chết.',
    legion:
      'Quân riêng của Fog Chess với cách ăn lạ, lấy ý từ cờ Ultima và Rococo: áp sát, phối hợp với Vua, nhảy dài qua nhiều quân, đẩy lùi quân bị ăn, tắc kè ăn mỗi quân theo cách của quân đó, tung màn khói che quân mình.',
  },
  en: {
    chess: 'A piece of international chess.',
    xiangqi: 'A piece of Chinese chess, drawn as a disc carved with its character like the real piece.',
    banqi:
      'A piece of Banqi, half chess: it goes one square, and takes pieces of its own rank or lower. Covered until somebody turns it up.',
    janggi: 'A piece of Korean chess (janggi), drawn as a disc like the real piece.',
    shogi: 'A piece of shogi (Japanese chess) and its large variants, drawn as a pentagonal koma like the real piece.',
    makruk: 'A piece of makruk, Thai chess.',
    commander:
      'A piece of Commander Chess (Cờ Tư Lệnh), the Vietnamese game of navy, army and air force, drawn as a disc with its arm of service like the real piece. A gold star marks a hero.',
    circular: 'A pawn of circular and Byzantine chess: it goes round the ring, never towards the middle.',
    hex: 'A piece of hexagonal chess: only used on a board of hexagonal cells.',
    hex_fairy:
      "A fairy piece of Fog Chess's own for hexagonal boards: the custom army draws them in place of the hex queen, rooks, bishops and knights.",
    hex_arcane:
      'An arcane piece of Fog Chess on a hexagonal board: the same abilities as on squares, along the six sides and six corners of a cell.',
    hex_legion:
      'A legion piece of Fog Chess on a hexagonal board: the same odd ways of taking as on squares, along the directions of the cells.',
    hex_eastern:
      'After a piece of xiangqi, janggi or shogi, moved to hexagonal cells: a horse with a leg to block, cannons, generals, a lion.',
    hex_light:
      'A weak piece of Fog Chess for hexagonal boards, so that the front rank is not only pawns: the random front rank draws them.',
    historic: 'A piece of an old game (shatranj, Grande Acedrex, Tamerlane chess).',
    draughts: 'A piece of international draughts or of checkers: it moves diagonally and takes by jumping over.',
    fairy: 'A classic fairy chess piece, invented by chess composers.',
    rogue: 'Inspired by a roguelike chess game; moves and rules rewritten, drawn by Fog Chess.',
    original: "A piece of Fog Chess's own.",
    arcane:
      "A piece of Fog Chess's own with an arcane skill: stealth, capturing by withdrawing or pinching, paralyzing, guarding, winning over the pieces it takes, dying after a capture.",
    legion:
      "A piece of Fog Chess's own with an odd way of capturing, after Ultima and Rococo: advancing, coordinating with the king, long leaps over several pieces, pushing back what it takes, chameleons that take each piece its own way, smoke that hides friendly pieces.",
  },
};

const ZONE_SHORT: Record<Language, Record<string, string>> = {
  vi: {
    palace: 'cung',
    home_side: 'nửa bàn bên mình',
    far_side: 'bên kia sông',
    promotion_zone: 'vùng phong cấp',
    home: 'bờ bên mình',
    far: 'bờ bên kia',
    ford: 'cột có ngầm qua sông',
    palace_lines: 'đường chéo trong cung',
    far_line: 'hai múi quân đối thủ đứng lúc đầu',
  },
  en: {
    palace: 'the palace',
    home_side: 'its own half',
    far_side: 'the far side of the river',
    promotion_zone: 'the promotion zone',
    home: 'the near bank',
    far: 'the far bank',
    ford: 'a file with a ford',
    palace_lines: 'the diagonals of a palace',
    far_line: 'the two sectors where the opponent starts',
  },
};

const TILE_TIPS: Record<Language, Record<string, string>> = {
  vi: {
    bomb: 'Quân nào dừng trên bom thì bom nổ, xóa mọi quân xung quanh của cả hai bên, kể cả Vua. Dụ quân địch dừng cạnh bom, rồi bước lên bom bằng một quân rẻ. Trượt ngang qua bom thì không sao.',
    chasm:
      'Không quân nào dừng được trên vực, nhưng quân trượt và quân nhảy vẫn bay qua. Vực chia bàn thành các lối đi hẹp.',
    current_north:
      'Cuối lượt của bạn, quân của bạn đứng trên dòng chảy trôi thêm một ô theo mũi tên (nếu ô đó trống). Dùng nó để tiến nhanh, và đừng để Vua trôi vào chỗ nguy hiểm.',
    current_south: 'Cuối lượt của bạn, quân của bạn đứng trên dòng chảy trôi thêm một ô theo mũi tên (nếu ô đó trống).',
    current_east: 'Cuối lượt của bạn, quân của bạn đứng trên dòng chảy trôi thêm một ô theo mũi tên (nếu ô đó trống).',
    current_west: 'Cuối lượt của bạn, quân của bạn đứng trên dòng chảy trôi thêm một ô theo mũi tên (nếu ô đó trống).',
    ground:
      'Đất liền: quân trên bộ và máy bay đứng được, tàu thì không. Tàu chỉ đi trên biển và dọc bờ biển (nền cát).',
    sea: 'Chỉ tàu đi trên biển. Máy bay bay qua và ném bom tàu được nhưng không đậu lại; lính, xe tăng và máy bay ra biển bằng cách lên tàu. Quân trên bộ bắn tàu từ bờ mà không rời chỗ.',
    forest:
      'Quân (trừ Vua) đứng trong rừng thì đối thủ không thấy, trừ khi có quân của họ đứng sát bên. Quân địch đi vào rừng có thể đâm phải quân bạn giấu ở đó và mất lượt.',
    gate: 'Cửa đóng chặn mọi quân. Đứng lên cần gạt để mở mọi cửa trên bàn; gạt lại thì cửa đóng, và quân đang đứng ở cửa bị đẩy ra.',
    gate_open:
      'Cửa mở là ô thường. Ai đó gạt cần gạt thì cửa đóng lại và quân đứng trên đó bị đẩy sang ô trống gần nhất.',
    lever:
      'Quân dừng trên cần gạt thì mọi cửa trên bàn đổi trạng thái (đóng thành mở, mở thành đóng). Cần gạt không mất, gạt bao nhiêu lần cũng được.',
    duck: 'Con vịt chặn đường: không quân nào dừng ở đó, trượt qua đó hay ăn được nó; Mã vẫn nhảy qua. Sau mỗi nước đi, người đi phải dời vịt sang một ô trống khác.',
    mud: 'Quân đứng trong bùn chỉ đi được sang ô kề bên: Xe chỉ đi một ô, Mã kẹt hẳn. Kéo quân địch mạnh vào bùn để làm chậm nó.',
    rock: 'Đá chặn đường như một quân không bao giờ bị ăn. Mã vẫn nhảy qua; quân bay (Dragon) đậu được trên đá; quân xuyên vật cản đi xuyên qua; quân phá đá dừng lên đá để đập nó.',
    sanctuary:
      'Không nước nào ăn được quân (trừ Vua) đứng trên thánh địa, nhưng bom và vụ nổ vẫn giết nó. Đặt quân quý ở đây để giữ, hoặc dùng nó làm tiền đồn chặn đường.',
    shrine:
      'Quân đầu tiên (trừ Vua) dừng ở đền thiêng biến thành quân được ghi trong chú giải, rồi đền biến mất. Chạy đua tới đó bằng một quân rẻ.',
    treasure:
      'Quân đầu tiên (trừ Vua) dừng ở kho báu biến thành quân được ghi trong chú giải, rồi kho báu biến mất. Chạy đua tới đó bằng một quân rẻ.',
    trap: 'Bẫy nuốt quân đầu tiên dừng ở đó rồi biến mất. Vua bước lên không sao. Đi vòng, hoặc hy sinh một Tốt để mở đường; trượt ngang qua thì vô sự.',
    thin_ice:
      'Băng mỏng chịu được một lần: quân rời đi thì băng nứt. Mã nhảy qua lại nhiều sẽ mở ra mặt nước chặn đường quân trượt.',
    cracked_ice: 'Băng nứt vẫn đứng được, nhưng quân rời đi là tan thành nước. Nước thì vào phải dừng lại.',
    soft_ground:
      'Đất lún thành bùn ngay dưới chân quân đầu tiên dừng ở đó: quân ấy chỉ còn đi được từng ô một. Để quân địch giẫm vào trước.',
    sapling:
      'Mầm cây mọc thành rừng quanh quân đầu tiên dừng ở đó, nên quân ấy bị che khỏi mắt đối thủ ngay. Đối thủ vẫn thấy khu rừng vừa mọc.',
    wall: 'Tường chặn mọi quân, kể cả quân bay. Chỉ quân nhảy (như Mã) mới vượt qua được.',
    watchtower:
      'Khi có sương, quân đứng trên tháp canh thấy mọi ô xung quanh trong bán kính ghi trong chú giải. Chiếm tháp sớm để thấy quân địch tới.',
    water:
      'Mọi quân đứng được trên nước, nhưng chỉ quân bay hoặc biết bơi mới trượt xuyên qua: quân trượt khác dừng lại ở mép nước.',
    river_east:
      'Sông là nước chảy: quân trượt vào phải dừng lại (trừ quân bay hay biết bơi), và cuối lượt của bạn, quân của bạn dưới sông trôi một ô theo mũi tên. Qua sông ở chỗ cạn thì không bị giữ lại.',
    river_west:
      'Sông là nước chảy: quân trượt vào phải dừng lại (trừ quân bay hay biết bơi), và cuối lượt của bạn, quân của bạn dưới sông trôi một ô theo mũi tên. Qua sông ở chỗ cạn thì không bị giữ lại.',
    void: 'Không phải ô của bàn: góc bị cắt của bàn chữ thập, bát giác hay kim cương, lỗ giữa bàn vành khuyên, khoảng trống giữa các đội trên bàn tròn hay giữa hai bàn của cờ hai đội, phần ngoài của bàn lục giác. Không quân nào đứng hay đi qua đó; Tốt đứng trước nó thì phong cấp như ở mép bàn.',
  },
  en: {
    bomb: 'A piece that stops on a bomb sets it off: every piece around it dies, on both sides, kings included. Lure enemies next to it, then step on it with a cheap piece. Sliding over a bomb is safe.',
    chasm:
      'No piece can stop on a chasm, but sliders and leapers still cross it. Chasms cut the board into narrow lanes.',
    current_north:
      'At the end of your turn, your pieces standing on a current drift one square along the arrow (when that square is free). Ride it forward, and keep your king out of it.',
    current_south:
      'At the end of your turn, your pieces standing on a current drift one square along the arrow (when that square is free).',
    current_east:
      'At the end of your turn, your pieces standing on a current drift one square along the arrow (when that square is free).',
    current_west:
      'At the end of your turn, your pieces standing on a current drift one square along the arrow (when that square is free).',
    ground:
      'The mainland: land units and aircraft stand here, ships do not. Ships keep to the sea and the coast (sand).',
    sea: 'Only ships sail the sea. Aircraft fly over it and bomb ships, but do not land; soldiers, tanks and aircraft go to sea on board of a ship. Land units shoot at ships from the shore without leaving it.',
    forest:
      'Pieces (but kings) in a forest are hidden from the opponent unless one of their pieces stands next to them. An enemy moving into the forest may run into a piece you hid there and lose its turn.',
    gate: 'A closed gate stops every piece. Stop on a lever to open every gate of the board; pull it again and they close, pushing out any piece standing in them.',
    gate_open:
      'An open gate is an ordinary square. When someone pulls a lever it closes, and a piece on it is pushed to the nearest free square.',
    lever:
      'A piece that stops on a lever flips every gate of the board (closed to open, open to closed). The lever stays: pull it as often as you like.',
    duck: 'The duck is in the way: nothing stops on it, slides through it or captures it; knights still jump over. After every move the player must move the duck to another empty square.',
    mud: 'A piece in the mud only moves to the squares next to it: a rook moves one square, a knight is stuck. Draw strong enemy pieces into the mud to slow them down.',
    rock: 'A rock blocks like a piece that can never be taken. Knights still jump over it; flying pieces (Dragon) land on it; phasing pieces go through; breakers stop on it to smash it.',
    sanctuary:
      'No move can take a piece (but a king) standing on a sanctuary, though bombs and blasts still kill it. Keep a precious piece here, or use it as an outpost that blocks a lane.',
    shrine:
      'The first piece (but a king) that stops on the shrine turns into the piece named in the legend, and the shrine is gone. Race there with a cheap piece.',
    treasure:
      'The first piece (but a king) that stops on the treasure turns into the piece named in the legend, and the treasure is gone. Race there with a cheap piece.',
    trap: 'A trap swallows the first piece to stop on it, then it is gone. A king may step on it. Go around, or give up a pawn to clear the way; sliding across is safe.',
    thin_ice:
      'Thin ice holds once: when the piece leaves, the ice cracks. Traffic here opens water that stops sliding pieces.',
    cracked_ice:
      'Cracked ice still holds a piece, but melts into water when it leaves. A piece that enters water has to stop there.',
    soft_ground:
      'Soft ground turns to mud under the first piece to stop on it, which then only moves one square at a time. Let the enemy step there first.',
    sapling:
      'A sapling grows into a forest around the first piece to stop on it, and hides that piece from the enemy at once. They still see the new forest.',
    wall: 'Walls stop every piece, flying ones included. Only leapers (like the knight) get past them.',
    watchtower:
      'Under fog, a piece on a watchtower sees every square within the radius given in the legend. Take it early to see the enemy coming.',
    water:
      "Every piece may stand in water, but only flying or swimming pieces slide through it: other sliders stop at the water's edge.",
    river_east:
      'The river is flowing water: a slider that enters it has to stop (unless it flies or swims), and at the end of your turn your pieces in it drift one square along the arrow. Cross at a ford to keep going.',
    river_west:
      'The river is flowing water: a slider that enters it has to stop (unless it flies or swims), and at the end of your turn your pieces in it drift one square along the arrow. Cross at a ford to keep going.',
    void: 'Not part of the board: the cut corners of a cross, an octagon or a diamond, the hole in a ring, the gaps between the armies on a round board or between the two boards of bughouse, the outside of a hexagon. No piece stands on it or crosses it; a pawn in front of it promotes as at the edge.',
  },
};

/** What a tile does, in a few words (roadmap 34): on the card of a rule, in the tip on the board and
 * in the list beside it. `TILE_TIPS` says it in full. */
const TILE_BRIEFS: Record<Language, Record<string, string>> = {
  vi: {
    bomb: 'quân dừng ở đây làm bom nổ: mọi quân sát cạnh đều mất, của cả hai bên',
    chasm: 'không quân nào dừng được, nhưng đi ngang qua được',
    cracked_ice: 'quân đứng đây rời đi thì tan thành nước',
    current_east: 'cuối lượt cuốn quân đi một ô theo mũi tên',
    current_north: 'cuối lượt cuốn quân đi một ô theo mũi tên',
    current_south: 'cuối lượt cuốn quân đi một ô theo mũi tên',
    current_west: 'cuối lượt cuốn quân đi một ô theo mũi tên',
    forest: 'giấu quân đứng trong rừng khỏi mắt đối thủ (trừ Vua)',
    gate: 'đang đóng, chặn mọi quân; gạt cần thì mở',
    gate_open: 'đang mở, đi như ô thường; gạt cần thì đóng',
    ground: 'đất liền, tàu không lên được',
    lever: 'quân dừng ở đây gạt cần: cửa đóng mở ra, cửa mở đóng lại',
    duck: 'chặn đường, không ăn được; đi quân xong phải dời nó sang ô khác',
    mud: 'quân đứng đây chỉ đi được sang ô kề bên',
    river_east: 'quân trượt vào phải dừng; cuối lượt trôi một ô theo mũi tên',
    river_west: 'quân trượt vào phải dừng; cuối lượt trôi một ô theo mũi tên',
    rock: 'chặn đường, không đứng lên được; Mã nhảy qua được',
    sanctuary: 'quân đứng đây không bị ăn (trừ Vua)',
    sapling: 'mọc thành rừng quanh quân đầu tiên dừng ở đây',
    sea: 'chỉ tàu đi được, máy bay bay qua được',
    shrine: 'quân đầu tiên dừng ở đây (trừ Vua) biến thành quân khác',
    soft_ground: 'lún thành bùn khi có quân dừng ở đây',
    thin_ice: 'quân đứng đây rời đi thì nứt, lần sau tan thành nước',
    trap: 'nuốt mất quân đầu tiên dừng ở đây (trừ Vua)',
    treasure: 'quân đầu tiên dừng ở đây (trừ Vua) biến thành quân mạnh',
    void: 'không phải ô của bàn',
    wall: 'chặn mọi quân, kể cả quân bay; Mã nhảy qua được',
    watchtower: 'khi có sương, quân đứng đây thấy xa hơn',
    water: 'đứng được, nhưng quân trượt không đi xuyên qua (trừ quân bay hay biết bơi)',
  },
  en: {
    bomb: 'a piece that stops here sets it off: every piece next to it dies, on both sides',
    chasm: 'nobody stops here, but pieces may cross it',
    cracked_ice: 'melts into water when the piece on it leaves',
    current_east: 'carries a piece one square along the arrow at the end of its turn',
    current_north: 'carries a piece one square along the arrow at the end of its turn',
    current_south: 'carries a piece one square along the arrow at the end of its turn',
    current_west: 'carries a piece one square along the arrow at the end of its turn',
    forest: 'hides the piece standing in it from the opponent (but a king)',
    gate: 'closed, stops every piece; a lever opens it',
    gate_open: 'open, like an ordinary square; a lever closes it',
    ground: 'the mainland: ships stay off it',
    lever: 'a piece that stops here flips every gate, open or closed',
    duck: 'in the way and never captured; after each move it must be moved elsewhere',
    mud: 'a piece standing here only moves to the squares next to it',
    river_east: 'a slider has to stop in it; pieces drift one square along the arrow each turn',
    river_west: 'a slider has to stop in it; pieces drift one square along the arrow each turn',
    rock: 'in the way: nobody stands here; knights jump over it',
    sanctuary: 'the piece standing here cannot be taken (but a king can)',
    sapling: 'grows into a forest around the first piece to stop here',
    sea: 'ships only; aircraft fly over it',
    shrine: 'the first piece to stop here (but a king) turns into another',
    soft_ground: 'turns to mud when a piece stops here',
    thin_ice: 'cracks when the piece on it leaves, and melts the next time',
    trap: 'swallows the first piece to stop here (but a king)',
    treasure: 'the first piece to stop here (but a king) turns into a strong one',
    void: 'not part of the board',
    wall: 'stops every piece, flying ones too; knights jump over it',
    watchtower: 'in the fog, the piece standing here sees further',
    water: 'any piece may stand in it, but sliders do not go through (unless they fly or swim)',
  },
};

interface GuideSection {
  id: string;
  title: string;
  lines: string[];
}

const GUIDE_SECTIONS: Record<Language, GuideSection[]> = {
  vi: [
    {
      id: 'win',
      title: 'Thắng ván',
      lines: [
        'Phần lớn các ván thắng bằng cách **bắt Vua** của đối thủ. Không có chiếu: bạn được đi vào ô bị khống chế và được để Vua bị tấn công, nên hãy tự canh Vua.',
        'Ván "Cờ vua chuẩn" và các biến thể ghi "chiếu hết" chơi đúng luật cờ vua: chiếu, chiếu hết, hòa do hết nước, lặp thế 3 lần, luật 50 nước.',
        'Ván hòa khi đạt giới hạn số nước của biến thể, khi bên tới lượt không còn nước nào, hoặc khi hai bên đồng ý hòa (nút “Đề nghị hòa”; bot chỉ nhận hòa khi nó thấy mình yếu thế). Hết giờ hay đầu hàng là thua.',
      ],
    },
    {
      id: 'fog',
      title: 'Sương mù',
      lines: [
        'Bạn chỉ thấy ô có quân mình và những ô quân mình đi tới được. Mọi ô khác phủ sương: không biết trống hay có quân gì.',
        'Ô sau quân chặn đường bị che; quân địch chặn đường thì thấy vì ăn được nó. Ô thẳng trước tốt bị chặn là sương, ô chéo trước tốt chỉ thấy khi có quân địch đứng đó.',
        'Bản đồ (ô địa hình, cổng, lịch đổi địa hình) không bị sương che: hai bên luôn thấy như nhau.',
        'Ô tô đỏ là nơi quân bạn vừa bị ăn: bạn biết đối thủ đã tới đó dù không thấy quân nào.',
      ],
    },
    {
      id: 'ambush',
      title: 'Mai phục',
      lines: [
        'Thay cho một nước đi, bạn có thể **giấu** một quân (không phải Vua): nó biến mất khỏi bàn trong mắt đối thủ, nhưng vẫn đi và ăn như thường. Mỗi bên chỉ giấu được một số quân cùng lúc.',
        'Quân ẩn lộ ra khi nó ăn quân hoặc khi quân địch đụng phải nó. Quân địch đứng sát bên (Scout: cách 2 ô) thì thấy nó, dù nó vẫn đang ẩn.',
        'Đụng quân ẩn: nếu nước đi ăn được thì ăn luôn; nếu không thì quân dừng ở ô trống cuối cùng trước nó (tốt, đường trượt) hoặc đứng yên, và lượt đã mất.',
      ],
    },
    {
      id: 'turns',
      title: 'Lượt nhiều nước và kỹ năng',
      lines: [
        'Vài quân đi được nhiều nước trong một lượt (Marauder), hoặc phải đi thêm một nước sau khi ăn (Reaver). Khi được dừng, nút "Dừng lượt" hiện ra dưới bàn.',
        'Mỗi quân có thể có kỹ năng riêng: biến đổi, nổ, hồi sinh, đóng băng quân bên cạnh, bắt chước… Xem từng quân trong Thư viện quân, hoặc bảng chú giải bên phải khi đang chơi.',
      ],
    },
    {
      id: 'portals',
      title: 'Cổng',
      lines: [
        'Cổng đi theo cặp cùng màu, cùng số. Quân đi vào một đầu thì ra ở đầu kia, và nước đi kết thúc ở đó (quân trượt không trượt tiếp).',
        'Đầu ra có quân địch thì ăn nó (nếu nước đi đó ăn được); có quân mình thì không vào được. Cổng đang có quân đứng là ô thường.',
        'Cổng một chiều: đầu ra vẽ vòng nét đứt, chỉ đi ra, không đi vào.',
      ],
    },
    {
      id: 'terrain',
      title: 'Địa hình đổi giữa ván',
      lines: [
        'Một số bản đồ đổi địa hình theo lịch biết trước (đá mọc lên, cửa đóng…). Ô sắp đổi có viền cam đứt nét, và dòng trạng thái nói còn bao nhiêu nước.',
        'Quân đang đứng trên ô vừa đóng lại bị đẩy sang ô trống gần nhất, ưu tiên lùi về phía nhà.',
      ],
    },
    {
      id: 'goal',
      title: 'Vùng và đích',
      lines: [
        'Vùng là nhóm ô có luật riêng: cung và sông của cờ tướng, vùng phong cấp của shogi.',
        'Biến thể có đích (viền vàng): cuối lượt mà quân được ghi (thường là Vua) đứng trong vùng đích của bạn thì bạn thắng ngay.',
      ],
    },
    {
      id: 'drops',
      title: 'Thả quân',
      lines: [
        'Crazyhouse, shogi: quân bạn ăn được đổi sang màu của bạn và nằm **trong tay**, trên thanh tên người chơi. Thay cho một nước đi, bấm hoặc kéo một quân trong tay xuống ô trống.',
        'Quân đã phong cấp (có chấm nhỏ ở góc) khi bị ăn thì về lại loại ban đầu. Mỗi biến thể cấm vài kiểu thả: xem bảng chú giải bên phải.',
        'Trong sương bạn chỉ thả được vào ô đang thấy, và không biết đối thủ cầm quân gì trong tay.',
      ],
    },
    {
      id: 'blasts',
      title: 'Nổ, bắt buộc ăn, ăn liên tiếp',
      lines: [
        'Atomic: mỗi lần ăn quân gây nổ ở ô đó, giết mọi quân xung quanh của cả hai bên (kể cả quân vừa ăn và Vua).',
        'Bắt buộc ăn: khi có nước ăn quân thì phải ăn. Ăn liên tiếp (cờ đam): quân vừa nhảy ăn mà còn nhảy ăn được thì phải ăn tiếp trong cùng lượt. Cờ đam quốc tế còn bắt chọn chuỗi ăn nhiều quân nhất.',
        'Benedict: không ai ăn ai. Quân vừa đi tới đâu thì mọi quân địch nó tấn công từ đó đổi sang phe nó, kể cả Vua.',
      ],
    },
    {
      id: 'arms',
      title: 'Cờ Tư Lệnh: hải, lục, không quân',
      lines: [
        'Thắng bằng cách **bắt Tư lệnh** địch, hoặc tiêu diệt hết hải quân, hết không quân, hay hết lục quân (bộ binh, xe tăng, pháo binh) của địch.',
        '**Chở quân**: kéo một quân vào ô của quân chở được nó (tàu, xe tăng, máy bay, công binh, sở chỉ huy); quân được chở hiện thành đĩa nhỏ ở góc ô. Khi đi, game hỏi cả nhóm đi, hai quân cùng đi (máy bay chở xe tăng rời tàu) hay chỉ một quân đi. Các quân còn lại được đi tiếp trong cùng lượt; bấm “Dừng lượt” khi đủ.',
        '**Bắn không rời chỗ** (dấu ngắm đỏ): quân trên bộ bắn tàu ngoài biển, tàu bắn vào đất liền. Máy bay ném bom xong được chọn bay về hay chiếm ô đó.',
        '**Phòng không**: cao xạ, tên lửa và tàu không cho máy bay địch bay qua vùng quanh chúng. Đánh một mục tiêu trong vùng đó thì máy bay mất cùng mục tiêu. Trong sương, súng bạn không thấy sẽ bắn rơi máy bay của bạn.',
        '**Anh hùng** (sao vàng): cuối lượt, quân nào của bạn đang tấn công được Tư lệnh địch thì thành anh hùng, đi xa thêm một ô và đi được cả đường chéo.',
        '**Tổng lực**: cách chơi chỉ kết thúc khi một bên mất Tư lệnh. Sau 90 lượt mỗi bên mà chưa ai thắng thì bên nhiều điểm hơn thắng; điểm và số lượt còn lại hiện ngay trong ván.',
        '**Trận hai lượt** (chọn lúc tạo ván Tổng lực): đánh lượt đi rồi đổi màu đánh lượt về, cộng điểm hai lượt, ai nhiều hơn thắng cả trận. Đầu hàng hoặc hết giờ thì đối thủ được điểm như bắt được Tư lệnh của bạn.',
        'Hai Tư lệnh nhìn thẳng thấy nhau trên cùng hàng hay cột mà không có quân chắn giữa thì bên tới lượt bắt được Tư lệnh kia.',
      ],
    },
  ],
  en: [
    {
      id: 'win',
      title: 'Winning',
      lines: [
        'Most games are won by **capturing the king** of the opponent. There is no check: you may move into attacked squares and leave your king attacked, so guard it yourself.',
        '"Standard chess" and the variants marked "checkmate" follow the rules of chess: check, checkmate, stalemate, threefold repetition, the fifty-move rule.',
        'A game is drawn when it reaches the move limit of its variant, when the side to move has no move at all, or when both players agree (the “Offer a draw” button; a bot only accepts when it sees itself behind). Running out of time or resigning loses.',
      ],
    },
    {
      id: 'fog',
      title: 'Fog of war',
      lines: [
        'You only see the squares of your pieces and the squares they can move to. Every other square is fog: empty or not, you cannot tell.',
        'Squares behind a blocker are hidden; an enemy blocker is seen, since it can be taken. The square in front of a blocked pawn is fog, and the squares diagonally in front of a pawn only show when an enemy stands there.',
        'Fog never covers the map (tiles, portals, the terrain schedule): both sides see the same map.',
        'A red square marks where a piece of yours was just taken: the enemy was there, even if you see no one.',
      ],
    },
    {
      id: 'ambush',
      title: 'Ambush',
      lines: [
        'Instead of a move, you may **hide** a piece (not a king): it disappears from the board for the opponent, but moves and takes as usual. Each side may only hide a few pieces at once.',
        'A hidden piece is revealed when it takes a piece or when an enemy runs into it. An enemy standing next to it (Scout: two squares away) sees it, though it stays hidden.',
        'Running into a hidden piece: if your move can take, it takes it; otherwise your piece stops on the last free square before it (pawns, sliders) or stays put, and your turn is over.',
      ],
    },
    {
      id: 'turns',
      title: 'Turns of several moves, abilities',
      lines: [
        'Some pieces move several times in one turn (Marauder), or must move again after a capture (Reaver). When you may stop, an "End turn" button shows under the board.',
        'Pieces may have abilities of their own: turning into other pieces, exploding, coming back to life, freezing neighbours, copying… Look each piece up in the Piece library, or in the legend beside the board during a game.',
      ],
    },
    {
      id: 'portals',
      title: 'Portals',
      lines: [
        'Portals come in pairs of the same colour and number. A piece that enters one end comes out of the other, and its move ends there (sliders do not slide on).',
        'An enemy on the exit is taken (if that move can take); your own piece on it blocks the portal. A portal with a piece standing on it is an ordinary square.',
        'One-way portals: the exit has a dashed ring, pieces only come out of it.',
      ],
    },
    {
      id: 'terrain',
      title: 'Terrain that changes',
      lines: [
        'Some maps change on a schedule both sides know (rocks rising, gates closing…). Squares about to change have a dashed orange frame, and the status line says how many moves are left.',
        'A piece on a square that just closed is pushed to the nearest free square, back towards its own side first.',
      ],
    },
    {
      id: 'goal',
      title: 'Zones and goals',
      lines: [
        'Zones are groups of squares with rules of their own: the palace and the river of xiangqi, the promotion zone of shogi.',
        'Variants with a goal (gold frame): when your turn ends with the listed piece (usually the king) inside your goal zone, you win at once.',
      ],
    },
    {
      id: 'drops',
      title: 'Drops',
      lines: [
        'Crazyhouse, shogi: the pieces you take turn to your colour and go to your **hand**, on the player bar. Instead of moving, click or drag a piece from your hand to an empty square.',
        'A promoted piece (small dot in its corner) goes back to what it was when it is taken. Each variant forbids a few drops: see the legend beside the board.',
        'In the fog you may only drop on squares you see, and you are not told what your opponent holds.',
      ],
    },
    {
      id: 'blasts',
      title: 'Blasts, forced and chain captures',
      lines: [
        'Atomic: every capture sets off a blast on that square, killing every piece around it on both sides (the capturer and kings included).',
        'Forced capture: when you can take, you must. Chain captures (draughts): a piece that has just jumped must keep jumping in the same turn while it can take. International draughts also makes you choose the longest chain.',
        'Benedict: nothing is ever taken. Every enemy piece attacked by the piece that has just moved changes sides, the king included.',
      ],
    },
    {
      id: 'arms',
      title: 'Commander Chess: navy, army, air force',
      lines: [
        'Win by **taking the enemy Commander**, or by destroying the whole enemy navy, air force or army (infantry, tanks, artillery).',
        '**Carrying**: drag a piece onto one that can carry it (ships, tanks, aircraft, engineers, headquarters); what is on board shows as small discs in the corner of the square. When you move, the game asks whether everything goes, two pieces together (an aircraft taking a tank off a ship) or a single one. The others may still move in the same turn; press “End turn” when you are done.',
        '**Firing without moving** (red crosshair): land units at ships on the sea, ships at the mainland. An aircraft may fly back after bombing, or take the square.',
        '**Anti-air fire**: anti-air guns, missiles and ships close the squares around them to enemy aircraft. Striking a target inside costs the aircraft along with it. Under fog, guns you do not see shoot your aircraft down.',
        '**Heroes** (gold star): at the end of your turn, each of your pieces that attacks the enemy Commander becomes a hero: one square more reach, and diagonals too.',
        '**Total War**: this form only ends when a side loses its Commander. When nobody has won after 90 turns each, more points win; the points and the turns left are shown during the game.',
        '**A match of two games** (an option when you start Total War): you swap colours after the first game, and the points of both games are added up; more points win the match. Whoever resigns or runs out of time gives the other side what taking their Commander would have.',
        'When two Commanders face each other along a rank or file with nothing in between, the side to move takes the other one.',
      ],
    },
  ],
};

const vi = {
  ...SETUP_STRINGS.vi,
  ...CLUB_STRINGS.vi,
  ...EXTRA_STRINGS.vi,
  ...LADDER_STRINGS.vi,
  ...PLAY_STRINGS.vi,
  ...QUEST_STRINGS.vi,
  ...QUEST_META_STRINGS.vi,
  ...STUDY_STRINGS.vi,
  ...WINDOW_STRINGS.vi,
  /** The cards of the first setup step (`games.ts`). */
  gameName: (id: string): string => GAME_NAMES[current][id] ?? id,
  gameNote: (id: string): string => GAME_NOTES[current][id] ?? '',
  appTitle: 'Fog Chess',

  languageLabel: 'Ngôn ngữ',

  tabMoves: 'Nước đi',
  tabNewGame: 'Ván mới',
  tabPieces: 'Quân cờ',
  tabPiecesMap: 'Quân & bản đồ',

  variantLabel: 'Biến thể',
  colorLabel: 'Bạn cầm quân',
  botLabel: 'Bot',
  levelLabel: 'Độ khó',
  levelName: (level: number) => `${level} · ${LEVEL_NAMES.vi[level - 1] ?? ''}`,
  levelShort: (level: number) => `cấp ${level}`,
  clockLabel: 'Thời gian',
  clockNone: 'Không giới hạn',
  clockOption: (minutes: number, increment: number) =>
    increment > 0 ? `${minutes} phút + ${increment} giây` : `${minutes} phút`,
  botOptionUnavailable: (id: string) => `${id} (không chơi biến thể này)`,
  botNotForVariant: 'Bot này không chơi được biến thể đang chọn. Hãy chọn bot khác hoặc biến thể khác.',
  advanced: 'Nâng cao',
  seedLabel: 'Seed',
  seedPlaceholder: 'ngẫu nhiên',
  seedHint: 'Để trống để lấy seed ngẫu nhiên. Nhập lại seed cũ để bot chơi y như ván đó.',
  /** The side of a game not read yet: White, or Red where the game is xiangqi. */
  importFirst: 'Trắng / Đỏ',
  colorNames: ['Trắng', 'Đen', 'Đỏ', 'Lam', 'Lục', 'Vàng'],
  colorWins: (color: string) => `${color} thắng`,
  randomColor: 'Ngẫu nhiên',
  fogOn: 'có sương',
  fogOff: 'không sương',
  traitAmbush: 'mai phục',
  traitFacedown: 'quân úp',
  traitMap: 'bản đồ',
  traitCheckmate: 'chiếu hết',
  traitCaptureAll: 'ăn hết quân',
  traitGiveaway: 'cho hết quân',
  boardSize: (size: string) => `Bàn ${size}`,
  setupStepMode: 'Chế độ',
  setupStepBoard: 'Bàn cờ',
  setupStepLevel: 'Đối thủ',
  setupStepsLabel: 'Các bước tạo ván',
  setupModeIntro: 'Chọn luật chơi. Chế độ nào cũng chơi được trên mọi cỡ bàn.',
  setupPreset: 'Biến thể có sẵn',
  setupPresetDescription: (count: number) =>
    `${count} biến thể làm sẵn: cờ tướng, Cờ Tư Lệnh, makruk, shogi, các bản đồ mê cung, đầm lầy, núi lửa…`,
  setupPresetIntro: 'Chọn một biến thể làm sẵn; bàn cờ đi theo biến thể.',
  setupBoardIntro: 'Bàn càng lớn ván càng dài. Hàng quân và bản đồ được xếp lại cho vừa bàn.',
  setupShuffled: 'Quân và bản đồ được xếp ngẫu nhiên theo seed, mỗi ván một kiểu.',
  setupNext: 'Tiếp',
  setupBoardName: (width: number, height: number) => `${width} × ${height}`,
  setupNoBot: 'Bot này không có mức độ khó.',
  setupPlayers: (count: number) => `${count} bên`,
  setupShapeCross: 'Chữ thập',
  setupShapeHexagon: 'Lục giác',
  setupBoardsMore: 'Bàn khác hình',
  setupBoardsMoreIntro:
    'Mỗi người ngồi một cạnh hoặc một góc; lượt đi vòng theo thứ tự màu. Người mất vua (hoặc hết nước, đầu hàng, hết giờ) bị loại, quân rời bàn; người cuối cùng thắng. Các bàn này luôn thắng bằng ăn vua.',
  setupBoardUnavailable: 'Loại quân và luật đang chọn không chơi được trên bàn này.',
  modeTraitFog: 'Sương mù',
  modeTraitAmbush: 'Mai phục',
  modeTraitCustom: 'Quân tùy biến',
  modeTraitTerrain: 'Địa hình',
  modeTraitObjects: 'Vật thể',
  modeTraitCheckmate: 'Chiếu hết',
  modeTraitCapture: 'Ăn vua',
  modeTraitGiveaway: 'Cho hết quân',
  levelTip: (level: number) => LEVEL_TIPS.vi[level - 1] ?? '',
  levelElo: (elo: string) => `Elo ${elo}`,
  levelEloHint:
    'Đo bằng các ván cờ vua thường với Fairy-Stockfish, chưa đo với người. Ở luật khác bot có thể mạnh hoặc yếu hơn.',

  newGame: 'Ván mới',
  startGame: 'Chơi',
  resign: 'Đầu hàng',
  confirmResign: 'Bấm lần nữa để đầu hàng',
  saveGame: 'Lưu ván',
  saveNameLabel: 'Tên ván lưu',
  saveConfirm: 'Lưu',
  savedNotice: (name: string) => `Đã lưu “${name}”.`,
  defaultSaveName: (variant: string, when: string) => `${variant} – ${when}`,

  you: 'Bạn',
  opponent: 'Đối thủ',
  botPlayer: (id: string, level?: number) => (level ? `Bot ${id} · cấp ${level}` : `Bot ${id}`),
  offline: 'mất kết nối',
  clockWaits: 'Đồng hồ đứng lại chờ người này kết nối lại (tối đa 2 phút mỗi ván)',

  statusConnecting: 'Đang kết nối engine…',
  statusNoGame: 'Chọn biến thể, màu quân và bot rồi bấm “Chơi”.',
  statusThinking: 'Bot đang nghĩ…',
  statusYourTurn: 'Tới lượt bạn.',
  statusYourTurnCheck: 'Tới lượt bạn. Vua của bạn đang bị chiếu!',
  statusOpponentTurn: 'Tới lượt đối thủ.',
  statusTurnOf: (name: string, check: boolean) =>
    check ? `Tới lượt ${name}. Vua đang bị chiếu!` : `Tới lượt ${name}.`,
  handOver: (name: string) => `Xem xong nước vừa đi thì đưa máy cho ${name}.`,
  handOverButton: (name: string) => `Đưa máy cho ${name}`,
  curtainTitle: (name: string) => `Tới lượt ${name}`,
  curtainHint: 'Màn hình đang được che. Chỉ người tới lượt mở ra, để không ai thấy phần bị giấu của người khác.',
  curtainOpen: (name: string) => `Tôi là ${name}, mở bàn cờ`,
  statusWaitingGuest: 'Đang chờ đối thủ vào phòng…',
  statusContinue: (square: string, left: number) =>
    `Lượt của bạn chưa xong: quân ở ${square} còn đi được ${left} nước nữa, hoặc bấm “Dừng lượt”.`,
  statusMustContinue: (square: string) =>
    `Lượt của bạn chưa xong: quân ở ${square} vừa ăn quân nên phải đi thêm một nước.`,
  statusMustCaptureAgain: (square: string) =>
    `Lượt của bạn chưa xong: quân ở ${square} còn ăn được nên phải nhảy ăn tiếp.`,
  statusNextMove: (left: number) => `Lượt của bạn chưa xong: đi thêm ${left} nước nữa, bằng quân nào cũng được.`,
  stopTurn: 'Dừng lượt',
  stopHint: 'Kết thúc lượt ngay, không đi thêm.',

  movesEmpty: 'Chưa có nước nào.',
  moveHidden: 'Nước đi trong sương: bạn không biết đối thủ đã đi gì.',
  moveNumber: (move: number) => `Nước thứ ${move}`,
  seedValue: (seed: number) => `Seed ${seed}`,
  myLastAmbush: (square: string) => `Bạn vừa mai phục quân ở ${square}.`,
  dropFailed: (square: string) =>
    `Không thả được: có quân ẩn ở ${square}. Quân đó đã lộ ra, quân của bạn vẫn ở trong tay.`,
  collision: (blocker: string, landed: string) =>
    `Bị phục kích: quân ẩn ở ${blocker} chặn đường, quân bạn dừng ở ${landed}.`,

  ambushAt: (square: string) => `Mai phục quân ở ${square}`,
  ambushHint: 'Tốn một nước: giấu quân đang chọn khỏi mắt đối thủ.',
  ambushRule: (max: number) =>
    `Mai phục: mỗi bên giấu được tối đa ${max} quân. Quân ẩn vẫn đi như thường; nó lộ ra khi ăn quân, khi bị đụng phải, hoặc khi quân địch đứng kề.`,
  hiddenPiece: 'đang mai phục',
  facedownPiece: (name: string) => `Quân úp, đi như ${name}`,
  facedownMayBe: (names: string) => `Lật lên có thể là: ${names}. Đi xong nước đầu thì lật.`,
  facedownWas: (name: string) => `quân úp, là ${name}`,
  facedownWasMark: 'Quân này còn úp khi ván kết thúc.',
  facedownLeft: (side: string) => `${side} còn úp`,
  facedownTaken: (side: string) => `Bạn đã ăn úp của ${side}`,
  facedownTakenTitle: 'Chỉ bạn biết những quân này: bên bị ăn không được xem.',
  legendDetect: (range: number) => `dò quân ẩn ${range} ô`,

  legendTitle: 'Quân cờ',
  legendRoyal: 'vua',

  mapTitle: 'Bản đồ: ô địa hình, vật thể, cổng',
  portalLegend:
    'Cổng: quân đi vào một đầu sẽ ra ở đầu kia (cùng màu, cùng số). Cổng đang có quân đứng thì như ô thường.',
  portalName: (number: number) => `Cổng ${number}`,
  portalSquare: (number: number) => `cổng ${number}`,
  portalUsed: (portal: string, landing: string) => `Quân của bạn vào cổng ở ${portal} và ra ở ${landing}.`,
  terrainIn: (plies: number) =>
    plies === 0 ? 'Bản đồ đổi ngay bây giờ.' : `Bản đồ đổi sau ${plies} nước đi nữa (các ô viền cam đứt nét).`,
  terrainChanged: 'Địa hình vừa thay đổi. Quân đứng trên ô bị chặn đã bị đẩy sang ô trống gần nhất.',
  tileEnterAll: 'quân nào cũng đứng được',
  tileEnterNone: 'không quân nào đứng được',
  tileEnterTags: (tags: string) => `chỉ ${tags.startsWith('quân ') ? '' : 'quân '}${tags} đứng được`,
  tilePassAll: 'đi xuyên qua được',
  tilePassNone: 'chặn đường mọi quân',
  tilePassTags: (tags: string) => `chỉ ${tags.startsWith('quân ') ? '' : 'quân '}${tags} đi xuyên qua được`,
  tileExplodes: (radius: number) =>
    `quân dừng ở đây thì bom nổ, xóa mọi quân cách nó tối đa ${radius} ô (cả quân vừa tới, trừ quân chịu được bom), rồi thành ô thường`,
  tileBrokenBy: (tags: string) => `quân ${tags} đứng lên thì làm vỡ nó, thành ô thường`,
  tileSight: (range: number) => `trong sương, quân đứng đây thấy mọi ô cách nó ${range} ô`,
  tileConceals: 'quân đứng đây (trừ vua) bị che khỏi mắt đối thủ, trừ khi quân địch đứng đủ gần để dò ra',
  tileSanctuary: 'không nước nào ăn được quân đứng đây (trừ vua); vụ nổ vẫn giết được',
  tileSlows: 'quân đứng đây chỉ đi được sang ô kề bên',
  tileDrift: (direction: string) => `cuối lượt của bên có quân đứng đây, quân đó trôi 1 ô ${direction} nếu ô đó trống`,
  tileTransforms: (name: string) => `quân đầu tiên (trừ vua) dừng ở đây thì thành ${name}, rồi ô thành ô thường`,
  tileSwitch: (names: string) => `quân dừng ở đây thì gạt cần: đổi mọi ô ${names}`,
  tileFlips: (name: string) => `khi cần gạt được gạt thì thành ${name}`,
  tileFatal: 'bẫy: quân đầu tiên dừng ở đây (trừ vua và quân chịu được bom) bị mất, rồi ô thành ô thường',
  tileTrodden: (name: string) => `có quân dừng ở đây thì thành ${name}`,
  tileCrumbles: (name: string) => `quân đứng đây rời đi thì thành ${name}`,
  plainTile: 'ô thường',
  portalCycle: (every: number, stops: string) =>
    `Cổng dời chỗ sau mỗi ${every} lượt đi, lần lượt: ${stops}; rồi quay lại chỗ đầu.`,
  portalsClosed: 'đóng',
  portalsMoved: 'Cổng vừa dời sang chỗ khác.',
  // Roadmap 43: the rules of Byzantine chess
  liftPawns: (squares: readonly string[]) =>
    `Nhấc hai Tốt ${squares.length > 1 ? squares.join(', ') : `ở ${squares.join('')}`}`,
  liftHint: 'Hai Tốt này của đối thủ chặn đầu nhau. Nhấc chúng khỏi bàn không mất lượt: xong bạn vẫn đi một nước.',
  bareKingRule:
    'Bên chỉ còn lại Vua thì thua, trừ khi ngay nước sau bên đó cũng làm đối thủ chỉ còn Vua: khi đó ván hòa.',
  blockedPairRule:
    'Hai Tốt cùng phe đi ngược chiều mà chặn đầu nhau thì đối thủ được nhấc cả hai khỏi bàn trước khi đi, không mất lượt (danh sách nước ghi là ~, như ~d4e4).',
  winByBareKing: 'Bạn thắng: đối thủ chỉ còn lại Vua.',
  lossByBareKing: 'Bạn thua: bạn chỉ còn lại Vua.',
  drawByBareKings: 'Hòa: hai bên đều chỉ còn lại Vua.',
  passTurn: 'Bỏ lượt',
  passHint: (points: boolean) =>
    `Không đi quân nào, nhường lượt. Hai bên bỏ lượt liền nhau thì ${points ? 'ván dừng và tính điểm' : 'hòa'}.`,
  passDraws: (points: boolean) =>
    `Hai Tướng đang đối mặt: bỏ lượt là ${points ? 'ván dừng và tính điểm' : 'hòa'} (bikjang), không thì phải đi nước cho hai Tướng hết đối mặt.`,
  passRule: (points: boolean) =>
    `Được bỏ lượt khi không bị chiếu; hai bên bỏ lượt liền nhau thì ${points ? 'ván dừng và tính điểm' : 'hòa'}.`,
  bikjangRule: (points: boolean) =>
    `Bikjang: khi hai Tướng đối mặt trên một đường trống, bên tới lượt phải làm chúng hết đối mặt, hoặc bỏ lượt để ${points ? 'dừng ván và tính điểm' : 'hòa'}.`,
  // Roadmap 26: setting the pieces out
  lineupTitle: 'Chọn cách xếp quân',
  lineupHint: 'Thứ tự từ trái sang phải, nhìn từ phía người đang chọn. Bên đi sau chọn trước.',
  lineupRule: (names: string) =>
    `Trước nước đầu tiên, mỗi bên chọn một cách xếp quân, bên đi sau chọn trước: ${names}.`,
  statusArrange: 'Chọn cách xếp quân của bạn.',
  statusArrangeOf: (name: string) => `${name} chọn cách xếp quân.`,
  statusOpponentArranges: 'Đối thủ đang chọn cách xếp quân.',
  tradeRule: (piece: string, small: string) =>
    `Không đổi ${piece} lấy ${piece}: ${piece} chỉ ăn ${piece} đứng cách xa khi không quân nào ăn lại được, hoặc khi vừa ăn trên đường một quân khác (${small} không tính). ${piece} bị quân khác ăn thì lượt sau đối thủ không được ăn ${piece} ở chỗ khác, trừ khi dùng ${piece}.`,
  tradeRuleFog:
    'Trong sương, luật này chỉ xét những quân bạn thấy: quân ẩn canh giữ ô đó thì không ai báo cho bạn biết.',
  promotesOnEntryRule:
    'Phong cấp: chỉ khi quân đi vào vùng phong cấp, hoặc ăn quân từ hay trong vùng đó; mỗi quân phong một lần.',
  promotesOnEntryRuleFog:
    'Phong cấp: chỉ khi quân đi vào vùng phong cấp, hoặc ăn một quân bạn thấy từ hay trong vùng đó; mỗi quân phong một lần.',
  driftDirection: (dx: number, dy: number) =>
    [
      dy > 0 ? 'về phía hàng cuối của Trắng (hàng trên cùng)' : dy < 0 ? 'về phía hàng 1' : '',
      dx > 0 ? 'về phía cột cuối' : dx < 0 ? 'về phía cột a' : '',
    ]
      .filter(Boolean)
      .join(' và '),
  driftDirectionAtHome: (dx: number, dy: number) =>
    `${[dy > 0 ? 'về phía sông giữa' : dy < 0 ? 'về phía hàng sau' : '', dx > 0 ? 'sang phải' : dx < 0 ? 'sang trái' : ''].filter(Boolean).join(' và ')} (theo mắt của nước giữ nửa bàn đó)`,
  driftDirectionRound: (dx: number, dy: number) =>
    `${[dy > 0 ? 'vào tâm' : dy < 0 ? 'ra mép' : '', dx > 0 ? 'sang múi bên phải' : dx < 0 ? 'sang múi bên trái' : ''].filter(Boolean).join(' và ')} (nhìn từ mép vào)`,
  portalOneWay: 'một chiều',
  // What lies on the board, explained (roadmap 34).
  portals: 'Cổng dịch chuyển',
  portalBrief: 'quân dừng ở một đầu thì ra ở đầu kia, cùng màu và cùng số',
  portalTo: (square: string) => `quân dừng ở đây thì ra ở ${square}`,
  portalOutBrief: (square: string) => `cổng một chiều: chỉ là chỗ ra của cổng ở ${square}`,
  portalTip:
    'Quân dừng ở một đầu cổng thì hiện ra ngay ở đầu kia (cùng màu, cùng số) và hết nước đi. Quân địch đứng ở đầu ra thì bị ăn; quân của bạn đứng ở đó thì không vào cổng được. Cổng đang có quân đứng lên thì như ô thường.',
  portalMoves: (every: number) => `cổng dời sang chỗ khác sau mỗi ${every} lượt đi`,
  tileBrief: (id: string) => TILE_BRIEFS.vi[id] ?? '',
  tileBecomes: (piece: string) => `quân đầu tiên dừng ở đây (trừ Vua) biến thành ${piece}`,
  tileSees: (range: number) => `khi có sương, quân đứng đây thấy xa ${range} ô quanh nó`,
  mapNotesTitle: 'Trên bàn có gì',
  mapNotesHint: 'Rê chuột vào một ô trên bàn (hoặc chạm giữ) để xem ô đó làm gì.',
  standingOn: (name: string) => `Đang đứng trên: ${name}`,
  goalRule: (pieces: string) =>
    `Đích (viền vàng): cuối lượt mà ${pieces} của bạn đứng trong vùng đích của bạn thì bạn thắng.`,
  atomicRule: (radius: number) =>
    `Nguyên tử: mỗi lần ăn quân gây nổ, giết mọi quân cách ô bị ăn tối đa ${radius} ô (cả quân vừa ăn, trừ quân chịu được bom).`,
  forcedCaptureRule: (free: boolean) =>
    `Bắt buộc ăn: khi có nước ăn quân thì phải ăn${free ? ' (chọn nước ăn nào cũng được)' : ''}.`,
  chainCaptureRule:
    'Ăn liên tiếp: quân vừa nhảy ăn mà còn nhảy ăn được thì phải ăn tiếp trong cùng lượt; phong cấp thì hết lượt.',
  fischerCastlingRule:
    'Nhập thành kiểu Chess960: chọn Vua rồi bấm vào quân Xe của mình (cả hai chưa đi). Vua và Xe về đúng ô như nhập thành thường dù xuất phát từ đâu; các ô hai quân đi qua phải trống, Vua không đi qua ô bị tấn công.',
  stalemateLosesRule: 'Hết nước là thua: bên tới lượt không còn nước đi nào (dù không bị chiếu) thì thua.',
  extinctionRule: 'Tuyệt chủng: bên nào mất hết quân của một loại có từ đầu ván (Vua, Hậu, mọi Tốt…) thì thua.',
  movesPerTurnRule: (count: number, first: string) =>
    `Mỗi lượt đi ${count} nước liền nhau, bằng quân nào cũng được; lượt đầu tiên của ${first} chỉ một nước.`,
  rifleRule: 'Súng trường: quân ăn quân thì đứng nguyên tại chỗ; Tốt ăn ở hàng cuối thì không phong cấp.',
  andernachRule:
    'Đổi phe (Andernach): quân ăn được quân thì sang phe của quân vừa bị ăn (trừ Vua). Ăn phụ (rút lui, kẹp, áp sát…) không đổi phe.',
  circeRule:
    'Tái sinh (Circe): quân bị ăn (trừ Vua) sống lại ở ô xuất phát cùng loại gần nhất nếu ô đó trống; không thì chết hẳn. Quân tái sinh coi như chưa đi: Xe nhập thành lại được, Tốt lại đi được 2 ô.',
  facedownRule:
    'Cờ úp: quân của mỗi bên (trừ Vua, Tướng) được xáo rồi đặt úp. Quân úp đi như quân vốn đứng ở ô đó, hình mờ trên lưng quân cho biết là quân gì. Đi xong nước đầu thì nó lật lên và từ đó là chính nó. Không ai biết trước dưới quân úp là gì, kể cả chủ của nó.',
  facedownTakenRule:
    'Ăn một quân úp: chỉ người ăn được xem đó là quân gì, bên bị ăn thì không. Tốt lật lên ở chỗ phải phong cấp thì phong ngay. Quân vừa lật có thể làm hở Vua của mình, và khi đó Vua bị ăn là thua.',
  facedownZoneRule: (names: string) =>
    `Đã lật lên thì ${names} đi được khắp bàn, không còn bị giữ trong vùng của mình.`,
  dropsRule:
    'Thả quân: quân bạn ăn đổi phe và vào tay bạn (quân đã phong cấp thì về lại quân cũ). Thay cho một nước đi, bấm hoặc kéo một quân trong tay xuống ô trống; thả để che chiếu hay chiếu hết đều được.',
  dropsRuleFog:
    'Thả quân: quân bạn ăn đổi phe và vào tay bạn (quân đã phong cấp thì về lại quân cũ). Thay cho một nước đi, bấm hoặc kéo một quân trong tay xuống ô trống bạn đang thấy. Bạn không biết đối thủ cầm gì. Ô có quân ẩn thì không thả được: quân đó lộ ra, quân của bạn vẫn ở trong tay và bạn mất lượt.',
  dropsNotFirstRank: (pieces: string) => `Không thả ${pieces} ở hàng đầu của bạn.`,
  dropsOnePerFile: (pieces: string) => `Không thả ${pieces} vào cột đã có quân cùng loại chưa phong cấp của bạn.`,
  dropsNoMate: (pieces: string) => `Không chiếu hết bằng ${pieces} vừa thả.`,
  benedictRule:
    'Không ăn quân (Benedict): sau mỗi nước, mọi quân địch mà quân vừa đi tấn công được từ ô mới đổi sang phe người đi. Không có chiếu; làm Vua đối thủ đổi phe thì thắng.',
  captureAllRule: 'Không có Vua: ăn hết quân đối thủ thì thắng.',
  giveawayRule:
    'Ăn hết để thắng: Vua chỉ là quân thường (không chiếu, không nhập thành); bên nào mất hết quân, hoặc tới lượt mà không còn nước đi, là thắng.',
  maxCaptureRule:
    'Phải chọn chuỗi ăn được nhiều quân nhất. Quân đã bị ăn trong chuỗi vẫn chắn đường cho tới khi hết chuỗi.',
  countingRule: (board: number) =>
    `Đếm nước: khi không còn quân phong cấp được (Tốt), bên yếu hơn đếm nước của mình; tới ${board} mà chưa bị chiếu hết thì hòa. Chỉ còn một Vua thì số đếm ngắn hơn, tùy quân mạnh nhất của bên kia, và tính cả số quân trên bàn.`,
  repetitionRule: (times: number) => `Lặp thế: một thế cờ xuất hiện ${times} lần thì hòa.`,
  perpetualRule: (times: number, chase: boolean, points: boolean, many: boolean) =>
    `Lặp thế: một thế cờ xuất hiện ${times} lần thì ${points ? 'ván dừng và tính điểm' : 'hòa'}, trừ khi một bên chiếu ở mọi nước của vòng lặp (chiếu mãi): bên đó ${many ? 'bị loại, những người còn lại chơi tiếp' : 'thua'}.${
      chase
        ? ` Đuổi mãi cũng ${many ? 'bị loại' : 'thua'}: nước nào cũng dọa ăn đúng một quân của đối thủ (Tướng và Tốt được đuổi).`
        : ''
    }`,
  perpetualSightRule: (times: number, chase: boolean, many: boolean) =>
    `Đi lặp trong sương: thế cờ lặp lại không làm ván hòa. Nhưng ai thấy lại đúng một cảnh lần thứ ${times} sau nước của mình, mà nước nào ở giữa cũng là chiếu (chiếu mãi)${
      chase ? ' hoặc cũng dọa ăn đúng một quân (đuổi mãi; Tướng và Tốt được đuổi)' : ''
    }, thì ${many ? 'bị loại' : 'thua'}. Chỉ xét những gì người đó thấy.`,
  movesBySideRule: (white: number, black: number, first: string, second: string) =>
    `${first} đi ${white} nước mỗi lượt, ${second} đi ${black} nước, ngay từ lượt đầu, bằng quân nào cũng được.`,
  progressiveRule: (most: number, first: string, second: string) =>
    `Lũy tiến: lượt thứ k có k nước (${first} 1, ${second} 2, ${first} 3…), tối đa ${most} nước mỗi lượt, bằng quân nào cũng được.`,
  checksRule: (count: number) => `Chiếu ${count} lần: bên nào chiếu Vua đối thủ đủ ${count} lần thì thắng.`,

  traitBecomes: (name: string) => `đi xong thành ${name}`,
  traitPromotesOnCapture: (name: string) => `ăn quân thì thành ${name}`,
  traitOnlyRoyalCaptures: 'chỉ quân vua ăn được',
  traitInfects: 'quân nào ăn nó thì thành nó (trừ vua)',
  traitMovesAgain: 'lần đầu ăn quân trong lượt thì phải đi thêm một nước',
  traitSteps: (steps: number) => `đi tối đa ${steps} bước mỗi lượt, ăn được quân trên đường`,
  traitCopiesLastMover: 'đi như quân địch vừa đi, nếu bạn thấy nước đó',
  traitCopiesEnemyKinds: 'đi như mọi loại quân địch bạn đang thấy',
  traitTeleports: 'dịch chuyển (tới ô xa mà không cần đường đi)',
  traitImmobile: 'không bao giờ đi',
  traitSparesRoyal: 'không ăn quân vua',
  traitWarded: 'quân dịch chuyển không ăn được nó',
  traitRespawns: 'chết thì sống lại ở góc bàn bên mình',
  traitMirrors: 'ăn quân nào thì thành quân đó (trừ vua)',
  traitReturns: 'ăn quân xong thì về chỗ cũ',
  traitLeaves: (name: string) => `đi xong để lại một ${name} ở ô cũ`,
  traitKillsCaptor: 'quân nào ăn nó thì chết theo',
  traitExplodes: (radius: number) => `chết thì nổ, giết mọi quân cách nó tối đa ${radius} ô`,
  traitBombProof: 'bom không làm hại nó',
  traitGrants: (name: string) => `quân mình đứng cạnh nó đi thêm được như ${name}`,
  traitFreezes: 'quân đứng cạnh nó (cả hai bên) không đi được',
  traitShields: (range: number) => `vua bên mình cách nó tối đa ${range} ô thì không bị ăn`,
  traitStealth: 'ẩn thân: trong sương, đối thủ chỉ thấy nó khi có quân đứng sát nó',
  traitWithdraws: 'đi thẳng ra xa quân địch đứng sát sau lưng thì ăn quân đó',
  traitPinches: 'quân địch kề ngang/dọc ô nó dừng mà phía bên kia có quân mình thì bị kẹp chết',
  traitParalyzes: 'quân địch đứng cạnh nó không đi được',
  traitGuards: (range: number) => `quân thường bên mình cách nó tối đa ${range} ô (trừ chính nó) thì không bị ăn`,
  traitConverts: 'ăn quân nào (trừ vua) thì quân đó sang phe mình, đứng ở ô nó vừa rời',
  traitPerishes: 'ăn quân xong thì chết',
  traitSight: (range: number) => `thấy mọi ô cách nó ${range} ô`,
  traitLeavesTile: (name: string) => `đi xong biến ô cũ thành ${name}`,
  traitApproaches: 'áp sát: đi thẳng rồi dừng thì ăn quân địch đứng ngay phía trước ô dừng',
  traitCoordinates: 'phối hợp: ăn quân địch ở hai góc còn lại của hình chữ nhật tạo bởi nó và Vua mình',
  traitPushes: 'ăn bằng nước thẳng thì đẩy lùi quân bị ăn (trừ vua) thêm một ô thay vì giết, nếu còn chỗ',
  traitCloaks: 'màn khói: trong sương, quân thường bên mình đứng cạnh nó bị che như trong rừng',
  traitCopiesVictims: 'tắc kè: ăn mỗi quân địch theo đúng cách quân đó ăn',
  lostPieces: (squares: string) => `Quân của bạn vừa bị ăn ở ${squares}.`,
  turnedPieces: (squares: string) => `Quân của bạn vừa đổi phe ở ${squares}.`,
  lostSquare: 'quân của bạn vừa bị ăn ở đây',
  copyingLast: (name: string) => `Quân bắt chước đang đi như: ${name}.`,
  copyingLastNone: 'Quân bắt chước đang đi theo cách riêng (bạn không thấy nước vừa rồi của đối thủ).',
  copyingLastUncopyable: (name: string) =>
    `Quân bắt chước đang đi theo cách riêng (đối thủ vừa đi ${name}, quân này không bắt chước được).`,
  copyingKinds: (names: string) => `Quân đội lốt đang đi như: ${names}.`,
  copyingKindsNone: 'Quân đội lốt đang đi theo cách riêng (không thấy quân địch nào bắt chước được).',
  copyingVictims: (names: string) => `Tắc kè đang ăn được: ${names}, mỗi loại theo cách của nó.`,
  copyingVictimsNone: 'Tắc kè chưa ăn được quân nào (không thấy quân địch nào để bắt chước).',
  /** Tags are data; the ones shipped with the game get a translated name. */
  tagName: (tag: string) => TAG_NAMES.vi[tag] ?? tag,
  zoneName: (zone: string) => ZONE_NAMES.vi[zone] ?? zone,

  // Roadmap 23: combined arms (Cờ Tư Lệnh)
  carryRule:
    'Chở quân: đưa một quân vào ô của quân chở được nó (hoặc ngược lại) thì hai quân đứng chung ô và đi cùng nhau; việc đó tốn một nước. Quân trong nhóm xuống một mình, hay hai quân cùng xuống, thì các quân còn lại được đi tiếp trong cùng lượt.',
  remoteRule:
    'Bắn không rời chỗ (dấu ngắm): khi không đứng được ở ô đích, như quân trên bộ bắn tàu ngoài biển, quân ăn từ xa và ở yên. Máy bay ném bom xong được chọn bay về hoặc chiếm ô đó.',
  flakRule:
    'Phòng không: cao xạ, tên lửa và tàu đóng các ô quanh chúng với máy bay địch. Đánh một mục tiêu trong vùng đó thì máy bay mất cùng mục tiêu. Không quân anh hùng không sợ phòng không.',
  flakRuleFog:
    'Phòng không: cao xạ, tên lửa và tàu đóng các ô quanh chúng với máy bay địch. Đánh một mục tiêu trong vùng đó thì máy bay mất cùng mục tiêu. Súng khuất trong sương thì không báo trước: máy bay bay vào sẽ bị bắn rơi. Không quân anh hùng không sợ phòng không.',
  heroRule:
    'Anh hùng (sao vàng): cuối lượt của bạn, quân nào đang tấn công được Tư lệnh địch thì thành anh hùng, tầm xa thêm một ô và đi được cả đường chéo. Quân cuối cùng còn lại bên cạnh Tư lệnh cũng thành anh hùng.',
  lossesRule: (groups: string[]) =>
    `Mất Tư lệnh là thua. Mất hết một trong các nhóm sau cũng thua: ${groups.join('; ')} (quân anh hùng và quân đang được chở vẫn tính).`,
  armsNotation:
    'Ký hiệu trong danh sách nước đi: mỗi quân là một chữ (ghi trong ngoặc sau tên quân ở bảng Quân cờ), nhiều chữ là cả nhóm cùng đi; x ăn và chiếm ô, _ bắn không rời chỗ, & lên chung ô, † máy bay bị bắn rơi, ^ có quân thành anh hùng.',
  // Roadmap 25: points
  onlyRoyalRule: 'Tổng lực: chỉ mất Tư lệnh mới thua, mất hết tàu, máy bay hay lục quân vẫn chơi tiếp.',
  pointsRule: (turns: number, worth: string, bonus: number) =>
    `Sau ${turns} lượt mỗi bên mà chưa ai thắng thì tính điểm: bên nhiều điểm hơn thắng, bằng điểm thì hòa. Diệt một quân địch được: ${worth}; quân nó đang chở tính riêng.${bonus > 0 ? ` Thắng trước hạn được thưởng thêm ${bonus}.` : ''}`,
  pointsRuleFog:
    'Trong sương, điểm hiện trong ván là phần bạn biết: máy bay địch bị phòng không của bạn bắn rơi tới cuối ván mới được cộng.',
  pointsShown: (points: number) => `${String(points).replace('.', ',')} điểm`,
  pointsTitle: 'Điểm của các quân địch bên này đã diệt; hết lượt mà chưa ai thắng thì bên nhiều điểm hơn thắng.',
  pointsIn: (turns: number) => `Còn ${turns} lượt nữa thì tính điểm.`,
  // Roadmap 27: a match of two games for points
  seriesOption: 'Trận hai lượt đi – về, cộng điểm',
  seriesHint:
    'Xong lượt đi thì đổi màu đánh lượt về. Cộng điểm hai lượt, ai nhiều hơn thắng cả trận. Đầu hàng hoặc hết giờ thì đối thủ được điểm như bắt được Tư lệnh.',
  seriesTotal: (total: number) => ` (cả trận ${total})`,
  seriesStanding: (game: number, sides: string) =>
    `${game === 1 ? 'Trận hai lượt, đang đánh lượt đi' : 'Trận hai lượt, đang đánh lượt về'}. Điểm cả trận: ${sides}.`,
  seriesHalf: (sides: string) => `Xong lượt đi: ${sides}. Đánh lượt về để phân thắng bại cả trận.`,
  seriesSide: (name: string, total: number) => `${name} ${total}`,
  seriesWon: (sides: string) => `Bạn thắng cả trận: ${sides}.`,
  seriesLost: (sides: string) => `Bạn thua cả trận: ${sides}.`,
  seriesWinner: (name: string, sides: string) => `${name} thắng cả trận: ${sides}.`,
  seriesDrawn: (sides: string) => `Cả trận hòa điểm: ${sides}.`,
  seriesNext: 'Đánh lượt về',
  seriesNew: 'Đánh trận mới',
  pointsKeptRule: (turns: number, worth: string, second: number) =>
    `Tính điểm thay cho hòa: khi hai Tướng đối mặt và một bên bỏ lượt, hai bên bỏ lượt liền nhau, thế cờ lặp lại, hoặc hết ${turns} lượt mỗi bên, thì cộng điểm các quân còn lại: ${worth}.${second > 0 ? ` Bên đi sau được cộng thêm ${String(second).replace('.', ',')}.` : ''} Bên nhiều điểm hơn thắng. Chỉ hòa khi hai bên cùng đồng ý.`,
  pointsKeptTitle: (second: number) =>
    `Điểm các quân bên này còn trên bàn${second > 0 ? ` (bên đi sau được cộng ${String(second).replace('.', ',')})` : ''}; ván đáng lẽ hòa thì bên nhiều điểm hơn thắng.`,
  winByPoints: 'Bạn thắng khi tính điểm: bạn nhiều điểm hơn.',
  lossByPoints: 'Bạn thua khi tính điểm: đối thủ nhiều điểm hơn.',
  winByGroupLost: 'Bạn thắng: đối thủ đã mất hết hải quân, không quân hoặc lục quân.',
  lossByGroupLost: 'Bạn thua: bạn đã mất hết hải quân, không quân hoặc lục quân.',
  traitCarries: (count: number, tags: string) => `chở được ${count} quân (${tags})`,
  traitAirborne: 'bay trên đầu mọi quân, nhưng phòng không bắn rơi được',
  traitFlak: (straight: number, diagonal: number) =>
    `phòng không: máy bay địch không vào được ô cách nó ${straight} ô ngang dọc${diagonal > 0 ? ` hoặc ${diagonal} ô chéo` : ''}`,
  traitHero: (name: string) => `tấn công được Tư lệnh địch thì thành ${name}`,
  ruleTargets: (tags: string) => `, nhắm vào ${tags}`,
  ruleBlockedBy: (tags: string) => `, chỉ bị ${tags} chặn đường`,
  ruleRemoteOptional: '; ăn xong được chọn chiếm ô đó hoặc về lại chỗ cũ',
  ruleRemoteBarred: '; ô đích không đứng được thì bắn từ xa, không rời chỗ',
  ruleWithin: (zones: string[]) => ` — không ra khỏi ${zones.join(' hay ')}`,
  unitTitle: 'Quân nào đi?',
  unitAll: (names: string) => `Cả nhóm (${names})`,
  unitOnly: (name: string) => `Chỉ ${name}`,
  unitSome: (names: string) => `${names} cùng đi`,
  unitTakes: 'ăn và chiếm ô',
  unitFires: 'bắn, không rời chỗ',
  unitBombs: 'ném bom rồi bay về',
  unitBoards: (name: string) => `đứng chung ô với ${name}`,
  unitSwaps: (name: string) => `đổi chỗ với ${name}`,
  unitReselect: (name: string) => `Không: chọn ${name}`,
  carrying: (names: string) => `đang chở ${names}`,
  fireSquare: 'bắn tới được mà không rời chỗ',
  statusDeploy: (square: string, names: string) =>
    `Lượt của bạn chưa xong: ${names} ở ${square} còn đi được trong lượt này, hoặc bấm “Dừng lượt”.`,
  shotDown: (square: string) => `Phòng không địch đã bắn rơi máy bay của bạn ở ${square}.`,
  hintUnit: (name: string, move: string) => `${name} ${move}`,
  hintFire: (move: string) => `${move}, bắn không rời chỗ`,

  promotionTitle: 'Phong cấp thành',
  noPromotion: 'Không phong cấp',
  cancel: 'Hủy',
  close: 'Đóng',

  boardLabel: 'Bàn cờ',
  fogSquare: 'sương mù',
  emptySquare: 'trống',

  winByCapture: 'Bạn thắng: đã bắt được vua đối thủ.',
  winByCheckmate: 'Bạn thắng: chiếu hết.',
  lossByCheckmate: 'Bạn thua: bạn đã bị chiếu hết.',
  drawByFiftyMoves: 'Hòa: 50 nước liền không ăn quân và không đi tốt.',
  drawByRepetition: 'Hòa: một thế cờ lặp lại đủ số lần.',
  winByPerpetualCheck: 'Bạn thắng: đối thủ chiếu mãi, thế cờ cứ lặp lại.',
  lossByPerpetualCheck: 'Bạn thua: bạn chiếu mãi, thế cờ cứ lặp lại.',
  winByPerpetualChase: 'Bạn thắng: đối thủ đuổi mãi một quân, thế cờ cứ lặp lại.',
  lossByPerpetualChase: 'Bạn thua: bạn đuổi mãi một quân, thế cờ cứ lặp lại.',
  winByResignation: 'Bạn thắng: đối thủ đầu hàng.',
  lossByCapture: 'Bạn thua: vua của bạn đã bị bắt.',
  lossByResignation: 'Bạn thua: bạn đã đầu hàng.',
  winByTimeout: 'Bạn thắng: đối thủ hết giờ.',
  lossByTimeout: 'Bạn thua: bạn đã hết giờ.',
  winByGoal: 'Bạn thắng: quân của bạn đã tới đích.',
  lossByGoal: 'Bạn thua: quân đối thủ đã tới đích.',
  winByStalemate: 'Bạn thắng: đối thủ không còn nước đi nào.',
  lossByStalemate: 'Bạn thua: bạn không còn nước đi nào.',
  winByExtinction: 'Bạn thắng: đối thủ đã mất hết quân của một loại.',
  lossByExtinction: 'Bạn thua: bạn đã mất hết quân của một loại.',
  winByChecks: 'Bạn thắng: bạn đã chiếu Vua đối thủ đủ số lần.',
  winByCaptureAll: 'Bạn thắng: đối thủ không còn quân nào.',
  lossByCaptureAll: 'Bạn thua: bạn không còn quân nào.',
  winByGiveaway: 'Bạn thắng: bạn đã mất hết quân hoặc không còn nước đi.',
  lossByGiveaway: 'Bạn thua: đối thủ đã mất hết quân hoặc không còn nước đi.',
  winByTurning: 'Bạn thắng: Vua đối thủ đã đổi sang phe bạn.',
  lossByTurning: 'Bạn thua: Vua của bạn đã đổi sang phe đối thủ.',
  lossByChecks: 'Bạn thua: đối thủ đã chiếu Vua bạn đủ số lần.',
  winnerIs: (name: string, how: string) => `${name} thắng: ${how}.`,
  winReason: (reason: string) => WIN_REASONS.vi[reason] ?? reason,
  winByAdjudication: 'Bạn thắng: không còn người chơi nào, bạn nhiều quân nhất.',
  lossByAdjudication: (winner: string) => `Ván kết thúc khi không còn người chơi: ${winner} nhiều quân nhất và thắng.`,
  playerOut: 'đã bị loại',
  drawByMoveLimit: 'Hòa: ván cờ đã đạt giới hạn số nước.',
  drawByNoMoves: 'Hòa: bên tới lượt không còn nước đi nào.',
  resultWin: 'Thắng',
  resultLoss: 'Thua',
  resultDraw: 'Hòa',

  drawByAgreement: 'Hòa: hai bên đồng ý hòa.',
  drawByMaterial: 'Hòa: không còn đủ quân để chiếu hết.',
  drawByCounting: 'Hòa: hết số nước đếm mà chưa chiếu hết.',
  drawByBikjang: 'Hòa: hai Tướng đối mặt và bên tới lượt bỏ lượt (bikjang).',
  drawByPasses: 'Hòa: hai bên bỏ lượt liền nhau.',

  takeback: 'Đi lại',
  takebackHint: 'Rút lại nước vừa đi của bạn (và nước bot đáp lại).',
  offerDraw: 'Đề nghị hòa',
  acceptDraw: 'Đồng ý hòa',
  declineDraw: 'Từ chối',
  drawOffered: 'Bạn đã đề nghị hòa. Đang chờ đối thủ trả lời…',
  drawOfferedToYou: 'Đối thủ đề nghị hòa.',
  drawRefusedByBot: 'Bot từ chối hòa: nó chưa thấy mình yếu thế.',
  hint: 'Gợi ý',
  hintThinking: 'Đang tìm nước gợi ý…',
  hintMove: (move: string) => `Gợi ý: ${move} (mũi tên trên bàn).`,
  hintChance: (percent: number) => `Cơ hội thắng khoảng ${percent}%.`,
  hintOthers: 'Cũng đáng xem (mũi tên nhạt):',
  hintChanceHidden: (percent: number) => `Theo những gì bạn thấy, cơ hội thắng khoảng ${percent}%.`,
  hintDrop: (piece: string, square: string) => `thả ${piece} xuống ${square}`,
  flipBoard: 'Xoay bàn',
  copyPgn: 'Chép PGN',
  pgnCopied: 'Đã chép ván cờ (PGN) vào clipboard.',
  pgnCopyFailed: 'Không chép được vào clipboard.',
  pgnEvent: 'Ván với bot',
  pgnEventOnline: 'Ván online',
  reviewFirst: 'Về đầu ván',
  reviewPrevious: 'Nước trước',
  reviewNext: 'Nước sau',
  reviewLast: 'Về thế hiện tại',
  reviewing: (turn: number, total: number) => `Đang xem lại: sau lượt ${turn}/${total}. Bấm ⏭ hoặc End để về ván.`,
  reviewingStart: (total: number) => `Đang xem lại: thế ban đầu (${total} lượt đã đi). Bấm ⏭ hoặc End để về ván.`,
  premoveSet: (moves: string[]) =>
    `Đi trước${moves.length > 1 ? ` ${moves.length} nước` : ''}: ${moves.join(', ')} (mỗi lượt tự đi một nước nếu hợp lệ; chuột phải hoặc Esc để bỏ).`,
  gameOverTitle: 'Ván cờ kết thúc',
  closeDialog: 'Đóng',
  reviewGame: 'Xem lại ván',
  materialLead: (lead: number) => `+${lead}`,
  checksGiven: (given: number, needed: number) => `Chiếu ${given}/${needed}`,
  checksGivenTitle: 'Số lần bên này đã chiếu Vua đối thủ; đủ thì thắng.',
  countShown: (count: number, limit: number) => `Đếm ${count}/${limit}`,
  countTitle: 'Bên này đang đếm nước của mình: đếm quá số này mà chưa bị chiếu hết thì hòa.',
  handLabel: (color: string) => `Quân trong tay (${color})`,
  handEmpty: 'Tay trống',
  handHidden: 'Tay: ?',
  handHiddenTitle: 'Bạn không biết đối thủ đang cầm quân gì trong tay.',
  handPiece: (piece: string, count: number) => `${piece}: ${count} quân trong tay`,
  handPieceDrop: (piece: string, count: number) => `${piece}: ${count} quân trong tay. Bấm hoặc kéo để thả xuống bàn`,
  dropChosen: (piece: string) => `Đang thả ${piece}: bấm một ô có chấm. Bấm lại quân trong tay hoặc Esc để thôi.`,
  promotedMark: (piece: string) => `phong cấp từ ${piece}, bị ăn thì về lại ${piece}`,
  struckSquare: 'quân vừa bị ăn trong chuỗi này, vẫn chắn đường',

  settingsTitle: 'Cài đặt',
  settingsSections: {
    screen: 'Màn hình',
    board: 'Bàn cờ',
    play: 'Khi chơi',
    sound: 'Âm thanh',
    more: 'Engine, mạng',
    keys: 'Phím tắt',
  },
  settingSound: 'Âm thanh',
  settingSoundHint: 'Tiếng đi quân, ăn quân, chiếu, hết ván.',
  settingVolume: (percent: number) => `Âm lượng: ${percent}%`,
  settingAnimation: 'Hiệu ứng quân trượt',
  settingAnimationHint: 'Quân trượt từ ô đi tới ô đến.',
  settingShowLegal: 'Hiện ô đi được',
  settingShowLegalHint: 'Chấm và vòng tròn trên các ô quân đang chọn đi tới được; ô có quân ăn được tô đỏ.',
  settingTileTips: 'Giải thích ô trên bàn',
  settingTileTipsHint:
    'Rê chuột (hoặc chạm giữ) vào ô địa hình, vật thể hay cổng thì hiện tên và tác dụng của ô ngay trên bàn.',
  settingCoordinates: 'Hiện tọa độ',
  settingCoordinatesHint: 'Chữ cột và số hàng ở mép bàn.',
  settingPremove: 'Cho đi trước (premove)',
  settingPremoveHint:
    'Trong lượt đối thủ, chọn sẵn một hay nhiều nước: mỗi lượt tự đi một nước nếu hợp lệ, gặp nước không hợp lệ thì bỏ cả hàng.',
  settingAutoPromote: 'Tự phong cấp quân mạnh nhất',
  settingAutoPromoteHint: 'Không hỏi chọn quân khi phong cấp.',
  settingTurnBoard: 'Xoay bàn theo người đang đi',
  settingTurnBoardHint:
    'Khi nhiều người chơi chung một máy, ván không có sương hay mai phục. Ván có phần bị giấu luôn xoay.',
  settingsOnline: 'Máy chủ TURN (không bắt buộc)',
  turnHint:
    'Chỉ cần khi mạng của bạn chặn kết nối thẳng và bạn có máy chủ TURN riêng: ván online đi qua đó, nhanh hơn máy chủ trung gian công khai. Một trong hai người có là đủ. Địa chỉ và mật khẩu chỉ lưu trên máy này.',
  turnAddress: 'Địa chỉ',
  turnUser: 'Tên đăng nhập',
  turnPassword: 'Mật khẩu',
  turnBadAddress: 'Địa chỉ không đúng. Ví dụ: turn.example.com:3478 hoặc turns:turn.example.com:443.',
  turnNoAccount: 'Cần cả tên đăng nhập và mật khẩu của máy chủ TURN.',
  turnCheck: 'Thử máy chủ',
  turnChecking: 'Đang thử…',
  turnWorks: 'Máy chủ TURN hoạt động. Phòng bạn tạo hoặc vào từ giờ sẽ dùng nó khi hai máy không nối thẳng được.',
  turnRefused: 'Máy chủ TURN không nhận tên đăng nhập hoặc mật khẩu này.',
  turnSilent: 'Máy chủ TURN không trả lời: kiểm tra địa chỉ, cổng và Internet.',
  turnFailed: (message: string) => `Máy chủ TURN báo lỗi: ${message}`,
  turnUnusable:
    'Máy chủ TURN trong Cài đặt chưa khai đủ hoặc sai địa chỉ. Sửa lại, hoặc xóa trống ô địa chỉ để không dùng.',
  turnNotice: 'Hai máy không nối thẳng được nên ván đang đi qua máy chủ TURN.',
  settingTheme: 'Màu bàn',
  themeName: (id: string) => THEME_NAMES.vi[id] ?? id,
  shortcuts: [
    [['←', '→'], 'Xem lại nước trước / nước sau'],
    [['Home', 'End'], 'Về đầu ván / về thế hiện tại'],
    [[EXTRA_STRINGS.vi.shortcutWheel], EXTRA_STRINGS.vi.shortcutWheelWhat],
    [['F'], 'Xoay bàn'],
    [['I'], 'Thẻ của quân đang chọn hay vừa trỏ vào'],
    [['B'], 'Bật / tắt cờ tưởng'],
    [['X'], PLAY_STRINGS.vi.shortcutDanger],
    [['Z'], EXTRA_STRINGS.vi.shortcutFocus],
    [['?'], EXTRA_STRINGS.vi.shortcutKeys],
    [['Enter', 'Esc'], 'Đi / thôi, khi phần mềm hỏi lại nước đi'],
    [['Esc'], 'Bỏ chọn quân, các nước đi trước, mũi tên, ô tô màu'],
    [
      ['Chuột phải'],
      'Vẽ mũi tên (kéo) hoặc tô màu ô (bấm); giữ Shift, Alt, Ctrl để đổi màu; đang có nước đi trước thì bỏ chúng',
    ],
    [['Esc'], WINDOW_STRINGS.vi.shortcutMenu],
    [['F11', 'Alt+Enter'], WINDOW_STRINGS.vi.shortcutScreen],
    [['Ctrl +', 'Ctrl −'], WINDOW_STRINGS.vi.shortcutZoom],
    [['Ctrl 0'], WINDOW_STRINGS.vi.shortcutZoomReset],
  ] as [string[], string][],

  savesTitle: 'Ván đã lưu',
  savesEmpty: 'Chưa có ván nào được lưu. Trong ván với bot, hay ván online trong phòng bạn mở, bấm “Lưu ván”.',
  loadSave: 'Mở',
  resumeSave: 'Mở phòng chơi tiếp',
  resumeSaveHint: 'Mở phòng mới từ ván này rồi gửi mã cho những người đã chơi. Ai vào bằng đúng tên cũ sẽ về chỗ cũ.',
  saveOnline: (names: string) => `online với ${names}`,
  deleteSave: 'Xóa',
  confirmDelete: 'Xóa?',
  saveDetails: (variant: string, color: string, bot: string, ply: number) =>
    `${variant} · cầm ${color}${bot ? ` · ${bot}` : ''} · ${ply} nửa nước`,
  saveFinished: 'đã kết thúc',

  onlineTitle: 'Chơi với bạn',
  onlineIntro:
    'Không cần tài khoản: một người tạo phòng và gửi mã cho người kia. Hai máy nối thẳng với nhau; mạng chặn thì ván tự đi qua máy chủ trung gian (vẫn mã hóa).',
  playerNameLabel: 'Tên của bạn',
  playerNamePlaceholder: 'Người chơi',
  createRoomTitle: 'Tạo phòng',
  createRoom: 'Tạo phòng',
  creatingRoom: 'Đang tạo phòng…',
  joinRoomTitle: 'Vào phòng',
  roomCodeLabel: 'Mã phòng',
  roomCodePlaceholder: 'VD: K7P-2QX',
  joinRoom: 'Vào phòng',
  joiningRoom: 'Đang kết nối…',
  invalidRoomCode: 'Mã phòng gồm 6 ký tự, chỉ có chữ và số.',
  roomCodeTitle: 'Mã phòng của bạn',
  roomCodeHint: (free: number) =>
    free > 1
      ? `Gửi mã này cho mọi người. Ván bắt đầu khi đủ ${free} người nữa.`
      : 'Gửi mã này cho đối thủ. Ván bắt đầu ngay khi họ vào phòng.',
  roomGuests: 'Số khách vào phòng',
  roomSeats: (guests: number, bots: number) =>
    bots === 0 ? `Bạn và ${guests} khách, không có bot.` : `Bạn, ${guests} khách và ${bots} bot.`,
  roomBot: 'Bot của các ghế còn lại',
  roomPeople: 'Trong phòng',
  watchRoom: 'Vào xem',
  watchRoomHint: 'Vào xem thì không giữ chỗ chơi, và vào được cả khi ván đang diễn ra.',
  watchingTitle: 'Bạn đang xem',
  watchersTitle: (count: number) => (count > 0 ? `Người xem (${count})` : 'Mời người xem bằng mã'),
  watchCodeHint: 'Sao chép mã phòng để gửi cho người muốn xem',
  watcherUnnamed: 'Người xem',
  watchFrom: 'Nhìn từ phía',
  watchHidden: (name: string) =>
    `Ván có phần bị che. Bạn thấy cả bàn khi ván kết thúc, hoặc khi ${name} cho người xem nhìn cùng.`,
  watchShown: (name: string) => `Bạn đang thấy đúng những gì ${name} thấy.`,
  watchAllow: 'Cho người xem thấy bàn cờ như tôi đang thấy',
  watchDraft: 'Hai bên đang cấm quân và chọn bộ quân. Ván bắt đầu thì bạn thấy ngay.',
  watchSitDown: 'Ngồi vào chỗ trống để chơi',
  chatWatcher: (name: string) => (name ? `${name} (xem)` : 'Người xem'),
  roomYou: 'bạn',
  roomFree: (free: number) => `Còn ${free} chỗ trống.`,
  roomAwaits: (names: string) => `Chơi tiếp ván đã lưu, đang chờ ${names}. Vào bằng đúng tên cũ thì về đúng chỗ cũ.`,
  roomStart: 'Bắt đầu luôn',
  roomStartHint: 'Các chỗ còn trống sẽ là bot.',
  roomRemove: (name: string) => `Mời ${name} ra khỏi phòng`,
  roomRemoveConfirm: 'Mời ra?',
  roomWaitingHost: 'Bạn đã vào phòng. Ván bắt đầu khi đủ người, hoặc khi chủ phòng bấm bắt đầu.',
  copyCode: 'Sao chép',
  copied: 'Đã chép',
  closeRoom: 'Đóng phòng',
  leaveRoom: 'Rời phòng',
  rematch: 'Đấu lại',
  rematchWaiting: (names: string) => `Đã mời đấu lại. Còn chờ: ${names}.`,
  rematchOffered: (names: string) => `${names} muốn đấu lại.`,
  opponentDisconnected: (names: string) => `${names} mất kết nối. Ván vẫn giữ, họ có thể kết nối lại.`,
  connectionLost: 'Mất kết nối với phòng.',
  reconnect: 'Kết nối lại',
  reconnecting: 'Đang kết nối lại…',
  roomClosed: 'Phòng đã đóng.',
  crashedTitle: 'Giao diện gặp lỗi',
  crashedText: 'Mở lại giao diện thì chơi tiếp được. Nếu bạn đang ở trong phòng online thì bạn sẽ rời phòng.',
  crashedReload: 'Mở lại giao diện',
  roomUnreachable:
    'Không còn máy chủ trung gian nào trả lời: người mới chưa vào được phòng. Người đã vào vẫn chơi tiếp bình thường.',
  relayNotice:
    'Hai máy không nối thẳng được nên ván đang đi qua máy chủ trung gian (vẫn mã hóa). Nước đi có thể tới chậm hơn một chút.',
  onlineHelpTitle: 'Không vào được phòng? Chơi qua Radmin VPN',
  onlineHelp: [
    'Hai máy cần có Internet. Mã phòng chỉ dùng được khi người tạo phòng còn mở nó.',
    'Một số mạng (công ty, trường học, 4G của vài nhà mạng) chặn kết nối thẳng giữa hai máy. Khi đó, sau khoảng 15 giây, ván tự đi qua máy chủ trung gian: vẫn mã hóa, chỉ chậm hơn một chút.',
    'Muốn nối thẳng (nhanh hơn), hoặc khi cả máy chủ trung gian cũng không qua được, hai người dùng chung Radmin VPN (miễn phí, cho Windows):',
    '1. Cả hai tải Radmin VPN ở radmin-vpn.com, cài rồi mở.',
    '2. Một người bấm “Create network”, đặt tên mạng và mật khẩu, rồi gửi hai thứ đó cho người kia.',
    '3. Người kia bấm “Join network” và nhập đúng tên, mật khẩu đó. Khi máy của người kia hiện chấm xanh trong mạng là hai máy đã thấy nhau.',
    '4. Giữ Radmin VPN chạy, rồi tạo phòng và nhập mã trong Fog Chess như bình thường: app tự nối qua mạng Radmin. Nếu Windows hỏi quyền tường lửa cho Fog Chess, chọn “Allow access”.',
    'Bạn có máy chủ TURN riêng thì khai nó ở Cài đặt: ván đi qua đó thay cho máy chủ trung gian công khai.',
    'Máy Linux, hoặc không dùng được Radmin VPN: ZeroTier hay Tailscale làm được việc tương tự (hai người vào cùng một mạng).',
    'Người tạo phòng giữ ván: nếu họ thoát, ván kết thúc. Muốn chơi tiếp lúc khác, họ bấm “Lưu ván”, rồi mở lại từ mục “Ván đã lưu” và gửi mã phòng mới.',
    'Người đang tới lượt mà mất kết nối thì đồng hồ đứng lại chờ, tối đa 2 phút mỗi ván.',
  ],
  onlineErrorNoServer:
    'Không kết nối được máy chủ trung gian (MQTT công khai). Kiểm tra Internet hoặc tường lửa rồi thử lại.',
  onlineErrorNoAnswer: 'Phòng không trả lời: kiểm tra lại mã, và người tạo phòng vẫn đang mở phòng.',
  onlineErrorNoDirect:
    'Không nối thẳng được hai máy, và máy tạo phòng chạy bản cũ chưa biết chuyển ván qua máy chủ trung gian. Hai người cùng dùng bản mới, hoặc cùng vào một mạng Radmin VPN (xem “Không vào được phòng?”).',
  onlineErrorNoRelay:
    'Không nối thẳng được hai máy, và qua máy chủ trung gian cũng không được. Thử lại sau ít phút, hoặc cùng vào một mạng Radmin VPN (xem “Không vào được phòng?”).',
  onlineErrorRoomFull: 'Phòng đã đủ người. Bấm “Vào xem” để xem ván.',
  onlineErrorRoomPlaying: 'Phòng đang chơi dở một ván. Bấm “Vào xem” để xem, hoặc thử lại khi ván xong.',
  onlineErrorManyWatch: 'Phòng đã có đủ 8 người xem.',
  roomRemoved: 'Chủ phòng đã mời bạn ra khỏi phòng.',
  onlineErrorSeatLost: 'Ghế của bạn trong phòng không còn nữa (chủ phòng đã đóng hoặc mở lại phòng).',
  onlineErrorOtherVersion: (theirs: number, ours: number) =>
    `Máy tạo phòng chạy phiên bản game khác (giao thức ${theirs}, máy này ${ours}). Hai người cần cùng một phiên bản.`,

  libraryTitle: 'Thư viện quân cờ',
  libraryIntro: (count: number) => `${count} quân cờ. Bấm vào một quân để xem cách đi, kỹ năng và hiệu ứng.`,
  libraryCredits:
    'Hình quân: Lorc, Delapouite, Skoll và các tác giả khác của game-icons.net, giấy phép CC BY 3.0; đã đổi màu và thêm viền.',
  librarySearch: 'Tìm quân…',
  libraryAll: 'Mọi họ quân',
  libraryFamily: 'Họ quân',
  libraryEmpty: 'Không có quân nào khớp.',
  libraryLoading: 'Đang tải thư viện…',
  libraryBack: '← Thư viện',
  libraryValue: (value: number) => `Giá trị ${value}`,
  libraryRoyal: 'Quân vua: mất nó là thua',
  libraryMovesTitle: 'Cách đi',
  libraryDiagramTitle: 'Sơ đồ nước đi',
  libraryDiagramNote: 'Quân Trắng đứng giữa bàn trống, đi lên phía trên.',
  libraryAbilitiesTitle: 'Kỹ năng và hiệu ứng',
  libraryNoAbilities: 'Không có kỹ năng đặc biệt.',
  libraryTagsTitle: 'Đặc tính',
  libraryVariantsTitle: 'Có trong các biến thể',
  libraryNoVariants: 'Chưa có biến thể nào dùng quân này (vẫn xuất hiện ở chế độ Quân tùy biến).',
  libraryOpen: 'Xem trong thư viện',
  legendMove: 'Đi tới (ô trống)',
  legendFirst: 'Chỉ ở nước đầu tiên',
  legendCapture: 'Ăn quân ở ô này',
  legendScreen: 'Cần một quân chắn đường làm ngòi',
  legendLanding: 'Đáp xuống sau khi nhảy ăn',
  familyName: (family: string) => FAMILY_NAMES.vi[family] ?? family,
  familyNote: (family: string) => FAMILY_NOTES.vi[family] ?? '',

  dirAll: 'theo mọi hướng',
  dirOrthogonal: 'theo hàng và cột',
  dirDiagonal: 'theo đường chéo',
  dirForward: 'tiến thẳng',
  dirBack: 'lùi thẳng',
  dirSideways: 'sang ngang',
  dirLeft: 'sang trái',
  dirRight: 'sang phải',
  dirDiagForward: 'chéo lên',
  dirDiagBack: 'chéo xuống',
  dirForwardLeft: 'chéo lên bên trái',
  dirForwardRight: 'chéo lên bên phải',
  dirBackLeft: 'chéo xuống bên trái',
  dirBackRight: 'chéo xuống bên phải',
  shapeStraight: (n: number) => `${n} ô theo hàng hoặc cột`,
  shapeDiagonal: (n: number) => `${n} ô chéo`,
  shapeOblique: (a: number, b: number) =>
    a === 1 && b === 2 ? 'hình chữ L (như Mã)' : `${a}×${b} ô (${a} ô một chiều, ${b} ô chiều kia)`,
  shapeForward: (shape: string) => `${shape}, chỉ về phía trước`,
  shapeBack: (shape: string) => `${shape}, chỉ về phía sau`,
  shapeSome: (shape: string) => `${shape}, một số hướng`,
  joinList: (items: string[]) =>
    items.length <= 1 ? (items[0] ?? '') : `${items.slice(0, -1).join(', ')} và ${items[items.length - 1]}`,
  ruleStep: (dirs: string) => `Đi 1 ô ${dirs}`,
  ruleLeap: (shapes: string) => `Nhảy ${shapes}, bỏ qua quân trên đường`,
  reachWithin: (n: number, dirs: string) => `tối đa ${n} ô ${dirs}`,
  ruleReach: (ways: string) => `Đi ${ways}, vượt qua mọi quân trên đường`,
  ruleLeapLame: (shapes: string) =>
    `Đi ${shapes}, thẳng trước rồi chéo; bị cản nếu ô trên đường có quân (như Mã cờ tướng)`,
  ruleSlide: (dirs: string, max: number) =>
    max > 0 ? `Trượt ${dirs}, tối đa ${max} ô` : `Trượt ${dirs}, xa bao nhiêu cũng được, tới khi gặp quân chặn`,
  ruleRider: (shapes: string, max: number) =>
    max > 0
      ? `Nhảy liên tiếp ${shapes} theo một đường thẳng, tối đa ${max} lần`
      : `Nhảy liên tiếp ${shapes} theo một đường thẳng, tới khi gặp quân chặn`,
  ruleMin: (min: number) => `, ít nhất ${min} ô`,
  ruleHop: (dirs: string, max: number) =>
    max === 1
      ? `Nhảy qua đúng một quân (ngòi) ${dirs}, đáp ngay sau ngòi`
      : max > 1
        ? `Nhảy qua đúng một quân (ngòi) ${dirs}, đi tiếp tối đa ${max} ô sau ngòi`
        : `Nhảy qua đúng một quân (ngòi) ${dirs}, rồi đi tiếp sau ngòi`,
  ruleBent: (dirs: string, turn: string, max: number) =>
    `Đi 1 bước ${dirs} rồi rẽ, trượt tiếp ${turn}${max > 0 ? `, tối đa ${max} ô cả thảy` : ''}`,
  turnOrthogonal: 'theo hàng hoặc cột',
  turnDiagonal: 'theo đường chéo',
  ruleTeleportMove: 'Dịch chuyển tới bất kỳ ô trống nào trên bàn',
  ruleTeleportCapture: (sameColor: boolean) =>
    `Ăn bất kỳ quân địch nào nó thấy trên bàn${sameColor ? ' đứng trên ô cùng màu với nó' : ''}`,
  rulePath: (dirs: string, max: number, fan: boolean) =>
    fan
      ? `Đi tối đa ${max} bước ${dirs}, mỗi bước đi thẳng hoặc lệch một ô, qua các ô trống`
      : `Đi tối đa ${max} bước liền nhau ${dirs}, được rẽ, qua các ô trống`,
  ruleEdge: 'Khi đứng ở mép bàn: chạy dọc mép theo cả hai chiều, vòng qua góc, tới khi gặp quân chặn',
  ruleSwap: 'Đổi chỗ với một quân bất kỳ cùng phe',
  ruleJump: (dirs: string, max: number) =>
    `Ăn kiểu cờ đam: nhảy qua quân địch ${dirs}${max > 1 ? ` cách tối đa ${max} ô` : ' ngay cạnh'} xuống ô trống ngay sau, bỏ quân đó`,
  ruleLongLeap: (dirs: string) =>
    `Nhảy dài ${dirs}: đi qua ô trống tới quân địch, nhảy qua nó xuống ô trống bất kỳ phía sau, rồi có thể nhảy tiếp qua quân địch khác có ô trống ngay sau; mọi quân bị nhảy qua bị ăn`,
  modeMoveOnly: ' (chỉ đi, không ăn)',
  modeCaptureOnly: ' (chỉ để ăn)',
  ruleOnlyUnmoved: ' — chỉ ở nước đầu tiên của quân',
  ruleAgainAny: ', rồi được đi thêm một bước nữa theo hướng bất kỳ, kể cả quay lại; bước nào cũng ăn được quân',
  ruleAgainLine: ', rồi được đi thêm một bước nữa trên đường đó, tới hoặc lui; bước nào cũng ăn được quân',
  ruleShuns: (tags: string) => `, không nhảy qua ${tags} và không ăn ${tags}`,
  ruleRoyalOnly: ' — chỉ để ăn quân vua',
  ruleFromZone: (zone: string) => ` — khi đứng trong ${zone}`,
  ruleToZone: (zone: string) => ` — chỉ tới ô trong ${zone}`,
  ruleFischerCastling: 'Nhập thành kiểu Chess960: khi cả nó và quân Xe đều chưa đi, đi vào ô của quân Xe đó',
  ruleCastling: 'Nhập thành: khi cả nó và quân Xe đều chưa đi, đi 2 ô về phía Xe, Xe nhảy sang bên kia',
  ruleEnPassant: 'Bắt tốt qua đường: ăn quân vừa tiến 2 ô đi ngang qua ô nó có thể ăn',
  rulePromotes: (names: string) => `Tới hàng cuối thì phong cấp thành ${names}`,
  rulePromotesIn: (names: string, zone: string) => `Đi vào hoặc ra khỏi ${zone} thì được chọn phong cấp thành ${names}`,
  ruleNone: 'Không có nước đi riêng.',
  zoneShort: (id: string) => ZONE_SHORT.vi[id] ?? `vùng "${id}"`,

  guideTitle: 'Hướng dẫn',
  guideIntro: 'Luật chung của Fog Chess, các loại ô và vật thể trên bản đồ, và từng bản đồ đặc biệt.',
  guideTabRules: 'Luật chơi',
  guideTabTiles: 'Ô và vật thể',
  guideTabMaps: 'Bản đồ',
  guideSections: () => GUIDE_SECTIONS.vi,
  guideTilesIntro: 'Mỗi loại ô: ai đứng được, ai đi qua được, hiệu ứng, và mẹo dùng nó.',
  guideTileUsedIn: 'Có trong',
  guideTileUnused: 'Chưa bản đồ nào dùng (có thể xuất hiện qua quân để lại ô).',
  tileTip: (id: string) => TILE_TIPS.vi[id] ?? '',
  guideMapsIntro:
    'Các bản đồ có ô địa hình, vật thể, cổng hay địa hình đổi giữa ván. Chọn một bản đồ để xem bàn ban đầu và luật riêng của nó.',
  guideMapsEmpty: 'Không có bản đồ đặc biệt nào.',
  guideMapSize: (width: number, height: number) => `Bàn ${width}×${height}`,
  guideRoundSize: (sectors: number) => `Bàn tròn ${sectors} múi`,
  guideMapTiles: 'Ô và vật thể trên bản đồ',
  guideMapPortals: 'Cổng',
  guideMapEvents: 'Địa hình đổi giữa ván',
  guideEvent: (first: number, every: number, count: number) =>
    every > 0
      ? `Từ nửa nước thứ ${first}, cứ mỗi ${every} nửa nước: ${count} ô đổi.`
      : `Ở nửa nước thứ ${first}: ${count} ô đổi.`,
  guideMapRules: 'Luật riêng',
  guideMapPieces: 'Quân trong ván',
  guideFogRule: 'Sương mù: chỉ thấy ô quân mình đi tới được.',
  guideNoMapRules: 'Không có luật riêng ngoài bản đồ.',
  guidePlay: 'Chơi bản đồ này',
  guidePreviewFailed: (message: string) => `Không xem trước được bản đồ: ${message}`,
  errorNoBridge: 'Không tìm thấy cầu nối tới engine (window.chess). Hãy mở ứng dụng bằng Electron.',
  errorHostOutdated: (host: number, ui: number) =>
    `Host cũ, cần build lại: host dùng giao thức ${host}, giao diện cần ${ui}. Chạy "npm run build:engine" rồi mở lại ứng dụng.`,
  errorUnexpectedReply: 'Engine trả lời không đúng định dạng.',
  errorPrefix: 'Lỗi',

  // Roadmap 17, 18, 19
  /** The pages and groups of the menu, the game that is going on (`board`) and the online room (`room`). */
  navNames: {
    home: 'Trang chủ',
    board: 'Ván cờ',
    room: 'Phòng chơi',
    games: 'Chơi',
    play: 'Chơi với máy',
    online: 'Chơi với bạn',
    ladder: 'Đấu xếp hạng',
    saves: 'Ván đã lưu',
    quest: 'Phiêu lưu',
    learn: 'Học cờ',
    lessons: 'Bài học',
    puzzles: 'Câu đố',
    practice: 'Luyện tập',
    study: 'Phòng học',
    library: 'Thư viện quân',
    guide: 'Hướng dẫn',
    stats: 'Thống kê',
    settings: 'Cài đặt',
  },
  navHints: {
    play: 'Chọn loại cờ, cách chơi, bàn cờ và bot.',
    online: 'Mở phòng hoặc vào phòng của bạn bè bằng mã.',
    ladder: 'App tự tìm đối thủ lạ. Thắng thua được tính điểm.',
    saves: 'Mở lại ván đã lưu, hay nhập một ván PGN, một thế cờ FEN.',
    quest: 'Leo tháp, săn trùm, thủ thành: đánh từng trận với máy, gom quân, di vật và thuốc.',
    lessons: 'Từng bước cho người mới: cách đi quân, luật, chiếu hết.',
    puzzles: 'Chiếu hết trong vài nước; câu đố ngày, tốc độ.',
    practice: 'Các thế tàn cuộc phải biết và tập nhớ ô.',
    study: 'Cờ tướng và cờ vua: sách khai cuộc, tinh luyện, kỳ phổ, đoán nước.',
    library: 'Hơn 400 quân cờ và cách chúng đi.',
    guide: 'Luật sương mù, mai phục, bản đồ và từng biến thể.',
  },
  menuTagline: 'Cờ vua, cờ tướng, Cờ Tư Lệnh và hơn 400 quân cờ, trong sương mù.',
  menuContinue: 'Tiếp tục ván',
  menuContinueHint: (name: string) => `Ván ${name} đang chơi dở.`,
  menuImport: 'Nhập ván PGN/FEN',
  setupStepArmy: 'Loại cờ',
  setupStepRules: 'Cách chơi',
  setupStepVariant: 'Biến thể',
  setupArmyIntro: 'Lớp 1: chọn loại cờ. Tích nhiều loại để trộn quân của chúng trong cùng một ván.',
  setupArmyNext: 'Chọn cách chơi',
  setupArmyLast: 'Ván nào cũng cần ít nhất một loại quân.',
  setupArmyMixed: 'Hàng quân sẽ chia đều cho các loại đã chọn, xếp ngẫu nhiên theo seed, hai bên giống nhau.',
  setupArmyAlone: 'Hoặc chơi riêng một loại (không trộn được)',
  setupKingdoms: 'Cờ Tam Quốc',
  setupKingdomsDescription:
    'Cờ tướng ba người: Thục, Ngụy, Ngô trên bàn ghép ba nửa bàn cờ tướng. Qua sông sang nước bên trái hoặc bên phải, đường giữa rẽ đôi; bắt Chúa công thì thu phục quân.',
  setupRulesIntro: 'Lớp 2: thêm các cách chơi mới. Chọn bao nhiêu cũng được, hoặc không chọn gì để chơi luật gốc.',
  setupRulesKingdoms:
    'Cờ Tam Quốc chỉ thêm được những cách chơi hợp với ba người và ba nửa bàn: ô địa hình nằm ngẫu nhiên, nửa bàn của mỗi nước được chia số ô bằng nhau. Muốn mỗi nước một bộ quân khác, mang bộ quân tự xếp, bày một thế cờ hay cấm quân thì chọn “Tùy chỉnh”, 3 người, rồi bàn “Bàn Cờ Tam Quốc”.',
  setupRulesNone: 'Luật gốc',
  setupRuleImplied: (rule: string) => `đi kèm ${rule}`,
  setupRuleClashReason: (rule: string, reason: string) => `Không chọn được cùng «${rule}»: ${reason}.`,
  setupRuleNoBoard: 'không còn bàn nào chơi được',
  setupRuleNoBoardReason: 'Không có bàn nào chơi được luật này cùng những gì đã chọn.',
  setupRuleBoard: (board: string) => `Bàn đang chọn không chơi được luật này: chọn nó thì đổi sang ${board}.`,
  setupRuleImpliedReason: (rule: string) => `«${rule}» đã gồm luật này.`,
  setupRanks: 'Số hàng quân',
  setupRanksHint:
    'Mỗi bên có bao nhiêu hàng quân (cờ vua thường: 2). Hàng đầu luôn là Tốt, hay Binh, Lính của loại cờ đó (trừ khi chọn Hàng Tốt ngẫu nhiên); mỗi hàng thêm có đủ quân như hàng sau, chỗ của Vua là quân mạnh nhất. Chọn được trên bàn vuông, các bàn hình khác (chữ thập, bát giác, kim cương, vành khuyên, lục giác, tròn) và bàn của các loại cờ khác, miễn là đủ sâu.',
  setupRanksUsual: 'Số hàng thường của loại cờ (cờ vua: 2)',
  setupRanksUsualShort: 'Thường',
  setupRanksBoards: (ranks: number, boards: readonly string[]) =>
    `${ranks} hàng quân cần bàn đủ sâu. Chơi được trên ${boards.length} bàn: ${boards.join(', ')}.`,
  setupRulesNext: 'Chọn người chơi',
  setupStepPlayers: 'Người chơi',
  setupPlayersIntro: 'Chọn ván có mấy bên, và mấy bên là người. Các bên còn lại là bot.',
  setupSides: 'Số bên trong ván',
  setupSidesFixed: (count: number) => `Ván này luôn có ${count} bên.`,
  setupPeople: 'Số người chơi trên máy này',
  setupSeats: (people: number, bots: number) =>
    bots === 0 ? `${people} người, không có bot.` : `${people} người và ${bots} bot.`,
  setupSeatsShort: (people: number, bots: number) => (bots === 0 ? `${people} người` : `${people} người, ${bots} bot`),
  setupPersonSeats: 'Bên nào là người (bấm để đổi giữa người và bot)',
  setupSharedScreen:
    'Nhiều người thay nhau đi trên máy này. Ván có sương mù, mai phục hoặc quân úp thì màn hình được che lại mỗi khi đổi người. Muốn mỗi người một máy, hãy vào “Chơi với bạn”.',
  setupPlayersNext: 'Chọn bàn cờ',
  setupPlayersNextLevel: 'Tiếp',
  setupBoardsOther: 'Muốn bàn cho số bên khác? Đổi số bên ở bước “Người chơi”.',
  setupAllBots: 'Bot (dùng cho mọi bên là bot)',
  setupSeatBots: 'Đặt riêng từng bot',
  setupSeatBotsHint: 'Mỗi bên có thể dùng một bot và độ khó khác. Bên nào không đặt thì dùng bot chung ở trên.',
  setupSeatSame: 'như bot chung',
  setupNoBots: 'không có bot',
  setupAllPeople: 'Mọi bên đều là người: không cần bot.',
  setupNoBoards: 'Tổ hợp này chưa chơi được trên bàn nào: bỏ bớt một cách chơi.',
  setupKingdomsBoard: 'Bàn Tam Quốc (135 điểm, 3 người)',
  kingdomNames: ['Thục', 'Ngụy', 'Ngô'],
  annexRule: 'Thu phục quân: bắt Chúa công của một nước thì mọi quân còn lại của nước đó thành quân của bạn.',
  roundRule:
    'Bàn tròn: các múi nối vòng nhau, múi cuối kề múi a; vòng 1 ở mép. Tiến là đi vào tâm. Quân đi tiếp từ vòng trong cùng thì qua tâm, sang múi đối diện rồi đi ra (đi chéo thì sang ô bên cạnh múi đó); ở phần bàn của người khác, tiến là đi ra mép. Tốt tới mép bên đó thì phong cấp.',
  kingdomsRule:
    'Bàn Tam Quốc: qua sông, đường bên trái dẫn sang nước bên trái, đường bên phải sang nước bên phải, đường giữa rẽ sang cả hai. Ở nước người khác, quân đi ngược về phía hàng cuối của nước đó.',
  drawOfferedBy: (name: string) => `${name} đề nghị hòa.`,
  drawAgreedSoFar: (names: string) => `Đã đồng ý: ${names}.`,
  drawWaitingFor: (names: string) => `Bạn đã đề nghị hòa. Còn chờ: ${names}.`,
  drawYouAgreed: 'Bạn đã đồng ý hòa. Đang chờ những người còn lại…',
  takebackAsk: 'Xin đi lại',
  takebackAskHint: 'Xin đối thủ cho rút lại lượt vừa đi của bạn.',
  takebackAsked: 'Bạn đã xin đi lại. Đang chờ đối thủ trả lời…',
  takebackWaitingFor: (names: string) => `Bạn đã xin đi lại. Còn chờ: ${names}.`,
  takebackYouAgreed: 'Bạn đã đồng ý cho đi lại. Đang chờ những người còn lại…',
  takebackOfferedToYou: (name: string) => `${name} xin đi lại lượt vừa đi.`,
  acceptTakeback: 'Cho đi lại',
  declineTakeback: 'Không cho',
  analyze: 'Phân tích ván',
  analyzeHint: 'Bot chấm từng lượt: nước tốt nhất, thiếu chính xác, sai lầm, sai lầm nghiêm trọng.',
  analysisClosed: 'Phân tích mở khi ván đã xong (ván với bot không có sương, mai phục thì mở ngay).',
  analyzing: (done: number, total: number) => `Đang phân tích… ${done}/${total} lượt`,
  analysisDone: (total: number) => `Đã phân tích ${total} lượt. Bấm một nước để xem nước tốt nhất.`,
  verdictName: (verdict: string) => VERDICT_NAMES.vi[verdict] ?? verdict,
  analysisTurn: (move: string, verdict: string, before: string, after: string) =>
    `${move}: ${verdict} (${before} → ${after}).`,
  analysisByFsf: 'Máy chấm: Fairy-Stockfish.',
  analysisMany:
    'Điểm của mỗi lượt là của người vừa đi, so với trung bình các đối thủ còn lại, khi tất cả cùng chống người đó.',
  analysisBestWas: (played: string, best: string) => `Nước sau là ${played}; tốt hơn là ${best} (mũi tên trên bàn).`,
  analysisBoard: 'Bàn phân tích',
  analysisBoardHint: 'Thử nước khác từ thế đang xem; ván thật không đổi.',
  analysisBoardFrom: (turn: number) => (turn === 0 ? 'Bàn phân tích từ thế ban đầu' : `Bàn phân tích sau lượt ${turn}`),
  analysisUndo: 'Lùi',
  analysisBest: 'Bot gợi ý',
  analysisExit: 'Thoát',
  analysisBestLine: (move: string, score: string) => `Bot chọn ${move} (${score}).`,
  analysisNoMove: 'Không còn nước nào.',
  analysisNoMoves: 'Chưa thử nước nào: bấm quân để đi.',
  importTitle: 'Nhập ván PGN/FEN',
  importIntro:
    'Dán PGN (cả ván) hoặc FEN (một thế cờ). Ván Fog Chess đã sao chép mở lại đúng biến thể, bàn và seed. Ván của chương trình khác mở theo thẻ Variant (Chess960, King of the Hill, Chinese Chess…), không có thì là cờ vua thường; nước viết theo ô (g1f3) và ký hiệu WXF của cờ tướng (C2.5) cũng đọc được.',
  importText: 'PGN hoặc FEN',
  importSide: 'Bạn cầm',
  importSideToMove: 'Bên tới lượt',
  importStart: 'Mở ván',
  importDetectedFen: 'Nhận ra: FEN (một thế cờ).',
  importDetectedPgn: 'Nhận ra: PGN (một ván).',
  importEmpty: 'Hãy dán PGN hoặc FEN trước.',
  importBot: (bot: string, level: string) =>
    `Đối thủ: ${bot}${level ? `, ${level}` : ''} (đổi ở bước Đối thủ của ván mới).`,
  pieceInfoTitle: 'Xem quân',
  pieceInfoHint:
    'Rê chuột lên một quân hay một ô địa hình để xem nó làm gì; nhấn I hoặc "Chi tiết" để xem đầy đủ về quân.',
  pieceInfoDetails: 'Chi tiết',
  pieceInfoClose: 'Đóng',
  pieceInfoOwner: (name: string) => `Quân của ${name}`,
  pieceInfoMoves: 'Cách đi',
  pieceInfoAbilities: 'Khả năng',

  // Races and classes (roadmap 52): their names and what their tiers do come from `data/traits`.
  synergyTitle: 'Tộc và hệ',
  synergyAxis: { race: 'Tộc', class: 'Hệ' } as Record<'race' | 'class', string>,
  synergyGround: {
    square: 'Bàn ô vuông, bàn tròn',
    hexagon: 'Bàn lục giác',
    kingdoms: 'Bàn Cờ Tam Quốc',
    commander: 'Bàn Cờ Tư Lệnh',
  } as Record<Ground, string>,
  synergyHint:
    'Đếm số loại quân khác nhau lúc bắt đầu ván: hai Mã tính một. Quân chết giữa ván không làm mất mốc. Vua được đếm nhưng không nhận sức mạnh.',
  synergyOf: (side: string) => `Mốc của ${side}`,
  synergyEnemySide: 'địch',
  synergyDetails: 'Xem từng mốc',
  synergyWhere: 'Chỉ có tác dụng trong hành trình và ở ván có cách chơi “Tộc hệ”.',
  synergyQuestHint:
    'Mỗi loại quân tính một lần, quân bị thương không tính. Ấn là trang bị cho một quân thêm một tộc hay hệ.',
  synergyNoTier: 'Chưa đạt mốc nào.',
  synergyEmpty: 'Chưa có tộc hay hệ nào.',
  synergyCount: (count: number, next: number | null) => (next === null ? String(count) : `${count}/${next}`),
  synergyMissing: (missing: number) => `còn thiếu ${missing} loại quân`,
  synergyTop: 'đã đạt mốc cao nhất',
  synergyTier: (count: number, text: string) => `${count} loại: ${text}`,
  synergyPieces: (names: string[]) => `Đang có: ${names.join(', ')}.`,
  synergyLifts: (names: string[]) => `Lên mốc ${names.join(', ')}`,
  synergyAll: 'Mọi tộc hệ',
  synergyFilter: 'Lọc theo tộc hay hệ',
  // "Long tộc" already says that it is one.
  synergyMember: (axis: string, name: string) =>
    name.toLowerCase().endsWith(axis.toLowerCase()) ? name : `${axis} ${name}`,
  traitRevivesAs: (piece: string) => `chết lần đầu thì trở lại ở góc bàn bên mình, thành ${piece}`,
  synergyMadeNote: 'Quân này mạnh hơn bình thường nhờ mốc tộc hệ của đội.',
};

export type Strings = typeof vi;

const en: Strings = {
  ...SETUP_STRINGS.en,
  ...CLUB_STRINGS.en,
  ...EXTRA_STRINGS.en,
  ...LADDER_STRINGS.en,
  ...PLAY_STRINGS.en,
  ...QUEST_STRINGS.en,
  ...QUEST_META_STRINGS.en,
  ...STUDY_STRINGS.en,
  ...WINDOW_STRINGS.en,
  gameName: vi.gameName,
  gameNote: vi.gameNote,
  appTitle: 'Fog Chess',

  languageLabel: 'Language',

  tabMoves: 'Moves',
  tabNewGame: 'New game',
  tabPieces: 'Pieces',
  tabPiecesMap: 'Pieces & map',

  variantLabel: 'Variant',
  colorLabel: 'You play',
  botLabel: 'Bot',
  levelLabel: 'Difficulty',
  levelName: (level: number) => `${level} · ${LEVEL_NAMES.en[level - 1] ?? ''}`,
  levelShort: (level: number) => `level ${level}`,
  clockLabel: 'Time',
  clockNone: 'Unlimited',
  clockOption: (minutes: number, increment: number) =>
    increment > 0 ? `${minutes} min + ${increment} s` : `${minutes} min`,
  botOptionUnavailable: (id: string) => `${id} (does not play this variant)`,
  botNotForVariant: 'This bot cannot play the selected variant. Pick another bot or another variant.',
  advanced: 'Advanced',
  seedLabel: 'Seed',
  seedPlaceholder: 'random',
  seedHint: 'Leave empty for a random seed. Enter an old seed to make the bot play exactly that game again.',
  importFirst: 'White / Red',
  colorNames: ['White', 'Black', 'Red', 'Blue', 'Green', 'Yellow'],
  colorWins: (color: string) => `${color} wins`,
  randomColor: 'Random',
  fogOn: 'fog',
  fogOff: 'no fog',
  traitAmbush: 'ambush',
  traitFacedown: 'pieces face down',
  traitMap: 'map',
  traitCheckmate: 'checkmate',
  traitCaptureAll: 'take everything',
  traitGiveaway: 'lose everything',
  boardSize: (size: string) => `${size} board`,
  setupStepMode: 'Mode',
  setupStepBoard: 'Board',
  setupStepLevel: 'Opponent',
  setupStepsLabel: 'Steps of a new game',
  setupModeIntro: 'Pick the rules. Every mode plays on every board size.',
  setupPreset: 'Ready-made variants',
  setupPresetDescription: (count: number) =>
    `${count} ready-made variants: xiangqi, Commander Chess, makruk, shogi, maze, marsh and volcano maps…`,
  setupPresetIntro: 'Pick a ready-made variant; the board comes with it.',
  setupBoardIntro: 'The larger the board, the longer the game. The pieces and the map are laid out to fit it.',
  setupShuffled: 'The pieces and the map are drawn from the seed: every game is different.',
  setupNext: 'Next',
  setupBoardName: (width: number, height: number) => `${width} × ${height}`,
  setupNoBot: 'This bot has no difficulty levels.',
  setupPlayers: (count: number) => `${count} players`,
  setupShapeCross: 'Cross',
  setupShapeHexagon: 'Hexagon',
  setupBoardsMore: 'Other shapes',
  setupBoardsMoreIntro:
    'Each player sits on a side or a corner; the turn goes round in the order of the colours. A player who loses their king (or has no move, resigns, or runs out of time) is out and their pieces leave the board; the last one left wins. These boards are always won by capturing the king.',
  setupBoardUnavailable: 'The pieces and rules chosen cannot be played on this board.',
  modeTraitFog: 'Fog',
  modeTraitAmbush: 'Ambush',
  modeTraitCustom: 'Custom pieces',
  modeTraitTerrain: 'Terrain',
  modeTraitObjects: 'Objects',
  modeTraitCheckmate: 'Checkmate',
  modeTraitCapture: 'Capture the king',
  modeTraitGiveaway: 'Lose every piece',
  levelTip: (level: number) => LEVEL_TIPS.en[level - 1] ?? '',
  levelElo: (elo: string) => `Elo ${elo}`,
  levelEloHint:
    'Measured in games of ordinary chess against Fairy-Stockfish, not against people. Under other rules the bot may be stronger or weaker.',

  newGame: 'New game',
  startGame: 'Play',
  resign: 'Resign',
  confirmResign: 'Click again to resign',
  saveGame: 'Save game',
  saveNameLabel: 'Name of the save',
  saveConfirm: 'Save',
  savedNotice: (name: string) => `Saved “${name}”.`,
  defaultSaveName: (variant: string, when: string) => `${variant} – ${when}`,

  you: 'You',
  opponent: 'Opponent',
  botPlayer: (id: string, level?: number) => (level ? `Bot ${id} · level ${level}` : `Bot ${id}`),
  offline: 'disconnected',
  clockWaits: 'The clock waits for this player to reconnect (2 minutes per game at most)',

  statusConnecting: 'Connecting to the engine…',
  statusNoGame: 'Pick a variant, a colour and a bot, then press “Play”.',
  statusThinking: 'The bot is thinking…',
  statusYourTurn: 'Your turn.',
  statusYourTurnCheck: 'Your turn. Your king is in check!',
  statusOpponentTurn: "Your opponent's turn.",
  statusTurnOf: (name: string, check: boolean) => (check ? `${name} to move, in check!` : `${name} to move.`),
  handOver: (name: string) => `When you have seen your move, pass the computer to ${name}.`,
  handOverButton: (name: string) => `Pass to ${name}`,
  curtainTitle: (name: string) => `${name} to move`,
  curtainHint: 'The screen is covered. Only the player to move opens it, so that nobody sees what is hidden from them.',
  curtainOpen: (name: string) => `I am ${name}, show the board`,
  statusWaitingGuest: 'Waiting for an opponent to join…',
  statusContinue: (square: string, left: number) =>
    `Your turn is not over: the piece on ${square} may still make ${left} more move${left === 1 ? '' : 's'}, or press “End turn”.`,
  statusMustContinue: (square: string) =>
    `Your turn is not over: the piece on ${square} has just captured and must move once more.`,
  statusMustCaptureAgain: (square: string) =>
    `Your turn is not over: the piece on ${square} can take again and must keep jumping.`,
  statusNextMove: (left: number) =>
    `Your turn is not over: make ${left} more move${left === 1 ? '' : 's'}, with any piece.`,
  stopTurn: 'End turn',
  stopHint: 'End the turn now without moving again.',

  movesEmpty: 'No moves yet.',
  moveHidden: 'A move in the fog: you do not know what your opponent played.',
  moveNumber: (move: number) => `Move ${move}`,
  seedValue: (seed: number) => `Seed ${seed}`,
  myLastAmbush: (square: string) => `You hid the piece on ${square}.`,
  dropFailed: (square: string) =>
    `The drop failed: a hidden piece stands on ${square}. It is revealed, and your piece is still in your hand.`,
  collision: (blocker: string, landed: string) =>
    `Ambushed: a hidden piece on ${blocker} blocked the way, your piece stopped on ${landed}.`,

  ambushAt: (square: string) => `Hide the piece on ${square}`,
  ambushHint: 'Costs a move: hides the selected piece from your opponent.',
  ambushRule: (max: number) =>
    `Ambush: each side may hide up to ${max} piece${max === 1 ? '' : 's'}. A hidden piece moves as usual; it shows when it captures, when something runs into it, or when an enemy piece stands next to it.`,
  hiddenPiece: 'hidden',
  facedownPiece: (name: string) => `Face down, moves like: ${name}`,
  facedownMayBe: (names: string) => `It may turn out to be: ${names}. Its first move turns it up.`,
  facedownWas: (name: string) => `face down, really: ${name}`,
  facedownWasMark: 'This piece still lay face down when the game ended.',
  facedownLeft: (side: string) => `${side}, still face down`,
  facedownTaken: (side: string) => `Taken face down from ${side}`,
  facedownTakenTitle: 'Only you know these pieces: the side that lost them is not told.',
  legendDetect: (range: number) => `detects hidden pieces ${range} squares away`,

  legendTitle: 'Pieces',
  legendRoyal: 'royal',

  mapTitle: 'The map: terrain, objects, portals',
  portalLegend:
    'Portals: a piece entering one end comes out of the other (same colour, same number). A portal with a piece on it is an ordinary square.',
  portalName: (number: number) => `Portal ${number}`,
  portalSquare: (number: number) => `portal ${number}`,
  portalUsed: (portal: string, landing: string) =>
    `Your piece entered the portal on ${portal} and came out on ${landing}.`,
  terrainIn: (plies: number) =>
    plies === 0
      ? 'The map changes now.'
      : `The map changes in ${plies} more move${plies === 1 ? '' : 's'} (squares with a dashed orange frame).`,
  terrainChanged: 'The terrain just changed. Pieces on blocked squares were pushed to the nearest free square.',
  tileEnterAll: 'any piece may stand here',
  tileEnterNone: 'no piece may stand here',
  tileEnterTags: (tags: string) => `only ${tags} pieces may stand here`,
  tilePassAll: 'pieces may pass through',
  tilePassNone: 'blocks every piece',
  tilePassTags: (tags: string) => `only ${tags} pieces pass through`,
  tileExplodes: (radius: number) =>
    `a piece stopping here sets the bomb off: every piece within ${radius} square${radius === 1 ? '' : 's'} is removed (the one that came too, unless bombs cannot hurt it), then the square turns plain`,
  tileBrokenBy: (tags: string) => `${tags} pieces that stand on it break it: it turns plain`,
  tileSight: (range: number) => `under fog, a piece standing here sees every square within ${range}`,
  tileConceals:
    'pieces standing here (except royal ones) are hidden from the opponent unless an enemy piece is close enough to detect them',
  tileSanctuary: 'no move may capture a piece standing here (except a royal one); blasts still kill',
  tileSlows: 'a piece standing here only moves to the squares next to it',
  tileDrift: (direction: string) =>
    `at the end of its side's turn, a piece standing here drifts one square ${direction} when that square is free`,
  tileTransforms: (name: string) =>
    `the first piece (not a royal one) to stop here becomes a ${name}, and the square turns plain`,
  tileSwitch: (names: string) => `a piece stopping here pulls the lever: every ${names} square flips`,
  tileFlips: (name: string) => `turns into ${name} when a lever is pulled`,
  tileFatal: 'a trap: the first piece to stop here (not a royal or bomb-proof one) is lost, and the square turns plain',
  tileTrodden: (name: string) => `turns into ${name} when a piece stops here`,
  tileCrumbles: (name: string) => `turns into ${name} when the piece on it leaves`,
  plainTile: 'a plain square',
  portalCycle: (every: number, stops: string) =>
    `The portals move every ${every} plies, in this order: ${stops}; then back to the start.`,
  portalsClosed: 'closed',
  portalsMoved: 'The portals just moved.',
  // Roadmap 43: the rules of Byzantine chess
  liftPawns: (squares: readonly string[]) =>
    `Lift the two pawns ${squares.length > 1 ? squares.join(', ') : `at ${squares.join('')}`}`,
  liftHint:
    'These two enemy pawns block each other. Lifting them off the board costs nothing: you still make your move.',
  bareKingRule:
    'A side with nothing left but its king loses, unless its very next move leaves the other side only a king as well: then the game is drawn.',
  blockedPairRule:
    'When two pawns of one side that go opposite ways meet head on, the other side may lift both off the board before it moves, at no cost (written ~ in the move list, as in ~d4e4).',
  winByBareKing: 'You won: your opponent has only the king left.',
  lossByBareKing: 'You lost: you have only the king left.',
  drawByBareKings: 'Draw: both sides have only the king left.',
  passTurn: 'Pass',
  passHint: (points: boolean) =>
    `Move nothing and give the turn away. Two passes in a row ${points ? 'end the game on points' : 'draw the game'}.`,
  passDraws: (points: boolean) =>
    `The two generals face each other: passing ${points ? 'ends the game on points' : 'draws the game'} (bikjang); otherwise your move must part them.`,
  passRule: (points: boolean) =>
    `You may pass when you are not in check; two passes in a row ${points ? 'end the game on points' : 'draw the game'}.`,
  bikjangRule: (points: boolean) =>
    `Bikjang: when the two generals face each other on an open line, the side to move must part them, or pass and ${points ? 'end the game on points' : 'draw'}.`,
  // Roadmap 26: setting the pieces out
  lineupTitle: 'Choose how your pieces stand',
  lineupHint: 'From left to right, as the player who is choosing sees them. The side that moves second chooses first.',
  lineupRule: (names: string) =>
    `Before the first move each side chooses how its pieces stand, the side that moves second first: ${names}.`,
  statusArrange: 'Choose how your pieces stand.',
  statusArrangeOf: (name: string) => `${name} chooses how its pieces stand.`,
  statusOpponentArranges: 'Your opponent is choosing how their pieces stand.',
  tradeRule: (piece: string, small: string) =>
    `No trading of ${piece}s: a ${piece} takes a distant ${piece} only when nothing can take back, or when it took another piece on the way (${small} do not count). When another piece takes a ${piece}, the next turn may not take a ${piece} elsewhere, except with a ${piece}.`,
  tradeRuleFog:
    'In the fog this goes by the pieces you see: nobody tells you of a hidden piece that protects the square.',
  promotesOnEntryRule:
    'Promotion: only when a piece enters the promotion zone, or captures from or inside it, and only once.',
  promotesOnEntryRuleFog:
    'Promotion: only when a piece enters the promotion zone, or captures a piece you see from or inside it, and only once.',
  driftDirection: (dx: number, dy: number) =>
    [
      dy > 0 ? "towards White's far rank (the top one)" : dy < 0 ? 'towards rank 1' : '',
      dx > 0 ? 'towards the last file' : dx < 0 ? 'towards the a-file' : '',
    ]
      .filter(Boolean)
      .join(' and '),
  driftDirectionAtHome: (dx: number, dy: number) =>
    `${[dy > 0 ? 'towards the river' : dy < 0 ? 'towards the back rank' : '', dx > 0 ? 'to the right' : dx < 0 ? 'to the left' : ''].filter(Boolean).join(' and ')} (as the kingdom of that half sees it)`,
  driftDirectionRound: (dx: number, dy: number) =>
    `${[dy > 0 ? 'towards the middle' : dy < 0 ? 'towards the rim' : '', dx > 0 ? 'to the sector on the right' : dx < 0 ? 'to the sector on the left' : ''].filter(Boolean).join(' and ')} (as seen from the rim)`,
  portalOneWay: 'one way',
  portals: 'Portals',
  portalBrief: 'a piece that stops on one end comes out of the other, of the same colour and number',
  portalTo: (square: string) => `a piece that stops here comes out on ${square}`,
  portalOutBrief: (square: string) => `a one-way portal: only the exit of the one on ${square}`,
  portalTip:
    'A piece that stops on one end of a portal comes out of the other (same colour, same number) at once, and its move ends there. An enemy on the exit is taken; your own piece on it blocks the portal. A portal with a piece standing on it is an ordinary square.',
  portalMoves: (every: number) => `the portals go somewhere else every ${every} moves`,
  tileBrief: (id: string) => TILE_BRIEFS.en[id] ?? '',
  tileBecomes: (piece: string) => `the first piece to stop here (but a king) turns into a ${piece}`,
  tileSees: (range: number) => `in the fog, the piece standing here sees ${range} squares around it`,
  mapNotesTitle: 'What is on the board',
  mapNotesHint: 'Point at a square of the board (or hold a finger on it) to see what it does.',
  standingOn: (name: string) => `Standing on: ${name}`,
  goalRule: (pieces: string) =>
    `Goal (gold frame): when a turn ends with your ${pieces} inside your goal zone, you win.`,
  atomicRule: (radius: number) =>
    `Atomic: every capture sets off a blast that kills every piece within ${radius} of the captured square (the capturing piece too, except bomb-proof pieces).`,
  forcedCaptureRule: (free: boolean) =>
    `Forced capture: when you can take a piece, you must${free ? ' (any capture will do)' : ''}.`,
  chainCaptureRule:
    'Chain captures: a piece that has just jumped must keep jumping in the same turn while it can take; promoting ends the turn.',
  fischerCastlingRule:
    'Castling as in Chess960: pick the king, then your own rook (neither has moved). They end on the usual squares wherever they started; the squares they cross must be empty, and the king may not cross an attacked one.',
  stalemateLosesRule: 'No move loses: a side to move with no move left (even when not in check) loses.',
  extinctionRule:
    'Extinction: a side that loses every piece of a kind it started with (the king, the queen, all its pawns…) loses.',
  movesPerTurnRule: (count: number, first: string) =>
    `Each turn is ${count} moves in a row, with any pieces; ${first}'s first turn is a single move.`,
  rifleRule: 'Rifle: a capturing piece stays where it is; a pawn capturing on the last rank does not promote.',
  andernachRule:
    'Andernach: a piece that captures goes over to the side of the piece it took (kings excepted). Side captures (withdrawing, pinching, advancing…) change no sides.',
  circeRule:
    'Circe: a captured piece (kings excepted) comes back on the nearest starting square of its kind when that square is free; otherwise it is gone. A reborn piece counts as unmoved: a rook may castle again, a pawn may advance two squares again.',
  facedownRule:
    'Face down: the pieces of every side (all but the king or General) are shuffled and set face down. A piece that is face down moves like the one that usually stands on its square; the faint picture on its back says which. Its first move turns it up, and from then on it is what it really is. Nobody knows beforehand what lies under a piece, not even its owner.',
  facedownTakenRule:
    'When a piece is taken face down, only who took it gets to see what it was. A pawn turned up where it has to promote does so at once. What turns up may leave your own king open, and a king that is taken loses the game.',
  facedownZoneRule: (names: string) =>
    `Once turned up, these go anywhere on the board and are no longer held in their zone: ${names}.`,
  dropsRule:
    'Drops: the pieces you take change sides and go to your hand (a promoted piece goes back to what it was). Instead of moving, click or drag a piece from your hand to an empty square; dropping to block a check or to give mate is fine.',
  dropsRuleFog:
    'Drops: the pieces you take change sides and go to your hand (a promoted piece goes back to what it was). Instead of moving, click or drag a piece from your hand to an empty square in your sight. You are not told what your opponent holds. A square with a hidden piece refuses the drop: that piece is revealed, yours stays in your hand and your turn is over.',
  dropsNotFirstRank: (pieces: string) => `No ${pieces} dropped on your first rank.`,
  dropsOnePerFile: (pieces: string) => `No ${pieces} dropped on a file where you already have an unpromoted one.`,
  dropsNoMate: (pieces: string) => `No checkmate by dropping a ${pieces}.`,
  benedictRule:
    'Nothing is captured (Benedict): after each move, every enemy piece the moved piece attacks from its new square joins the side that moved. There is no check; turning the enemy king wins.',
  captureAllRule: 'There is no king: take every enemy piece to win.',
  giveawayRule:
    'Losing chess: the king is an ordinary piece (no check, no castling); a side that loses every piece, or has no move on its turn, wins.',
  maxCaptureRule:
    'You must choose the chain that takes the most pieces. Pieces taken in a chain still stand in the way until it is over.',
  countingRule: (board: number) =>
    `Counting: once no piece that promotes (pawn) is left, the weaker side counts its own moves; at ${board} without a checkmate the game is drawn. Against a lone king the limit is shorter, depends on the strongest piece of the other side, and the count starts from the number of pieces on the board.`,
  repetitionRule: (times: number) => `Repetition: a position that comes up ${times} times is a draw.`,
  perpetualRule: (times: number, chase: boolean, points: boolean, many: boolean) =>
    `Repetition: a position that comes up ${times} times ${points ? 'ends the game on points' : 'is a draw'}, unless one side gave check with every move in between (perpetual check): that side ${many ? 'is out and the others play on' : 'loses'}.${
      chase
        ? ` So ${many ? 'is' : 'does'} a side that keeps chasing: threatening the same enemy piece with every move (Generals and Soldiers may).`
        : ''
    }`,
  perpetualSightRule: (times: number, chase: boolean, many: boolean) =>
    `Repeating in the fog: a position that comes back does not draw the game. But a player who sees the same scene for the ${times === 3 ? 'third' : `${times}th`} time after its own move, having given check with every move in between (perpetual check)${
      chase ? ' or threatened the same piece with every one of them (perpetual chase; Generals and Soldiers may)' : ''
    }, ${many ? 'is out' : 'loses'}. Only what that player sees counts.`,
  movesBySideRule: (white: number, black: number, first: string, second: string) =>
    `${first} makes ${white} moves a turn and ${second} ${black}, from the first turn, with any pieces.`,
  progressiveRule: (most: number, first: string, second: string) =>
    `Progressive: turn k has k moves (${first} 1, ${second} 2, ${first} 3…), at most ${most} a turn, with any pieces.`,
  checksRule: (count: number) => `${count}-check: a side that checks the enemy king ${count} times wins.`,

  traitBecomes: (name: string) => `turns into ${name} after moving`,
  traitPromotesOnCapture: (name: string) => `turns into ${name} after capturing`,
  traitOnlyRoyalCaptures: 'only royal pieces may capture it',
  traitInfects: 'whatever captures it turns into it (except royal pieces)',
  traitMovesAgain: 'must move once more after its first capture of a turn',
  traitSteps: (steps: number) => `up to ${steps} steps a turn, capturing on the way`,
  traitCopiesLastMover: 'moves like the enemy piece that just moved, if you saw that move',
  traitCopiesEnemyKinds: 'moves like every kind of enemy piece you can see',
  traitTeleports: 'teleports (reaches far squares without a path)',
  traitImmobile: 'never moves',
  traitSparesRoyal: 'never captures a royal piece',
  traitWarded: 'teleporting pieces cannot capture it',
  traitRespawns: 'comes back in its side’s corner when it dies',
  traitMirrors: 'turns into what it captures (except royal pieces)',
  traitReturns: 'goes back where it started after a capture',
  traitLeaves: (name: string) => `leaves a ${name} on the square it left`,
  traitKillsCaptor: 'whatever captures it dies too',
  traitExplodes: (radius: number) =>
    `blows up when it dies, killing every piece within ${radius} square${radius === 1 ? '' : 's'}`,
  traitBombProof: 'bombs cannot hurt it',
  traitGrants: (name: string) => `pieces of its side next to it may also move like a ${name}`,
  traitFreezes: 'pieces next to it (of either side) cannot move',
  traitShields: (range: number) =>
    `royal pieces of its side within ${range} square${range === 1 ? '' : 's'} cannot be captured`,
  traitStealth: 'stealth: in the fog the opponent only sees it with a piece right next to it',
  traitWithdraws: 'moving straight away from an enemy piece right behind it captures that piece',
  traitPinches: 'an enemy piece next to where it stops (straight) with a friendly piece on its far side is captured',
  traitParalyzes: 'enemy pieces next to it cannot move',
  traitGuards: (range: number) =>
    `other non-royal pieces of its side within ${range} square${range === 1 ? '' : 's'} cannot be captured`,
  traitConverts: 'a piece it captures (not a king) joins its side, on the square it left',
  traitPerishes: 'dies after capturing',
  traitSight: (range: number) => `sees every square within ${range}`,
  traitLeavesTile: (name: string) => `turns the square it leaves into ${name}`,
  traitApproaches: 'advancing: after a straight move it captures the enemy piece right in front of where it stops',
  traitCoordinates:
    'coordinating: captures the enemy pieces on the other two corners of the rectangle it forms with its king',
  traitPushes:
    'a piece it takes with a straight move (kings excepted) is pushed one square on instead of dying, when there is room',
  traitCloaks: 'smoke: in the fog, the ordinary pieces of its side next to it are hidden as in a forest',
  traitCopiesVictims: 'chameleon: captures each enemy piece the way that piece captures',
  lostPieces: (squares: string) => `You just lost a piece on ${squares}.`,
  turnedPieces: (squares: string) => `Your pieces just changed sides on ${squares}.`,
  lostSquare: 'your piece was just taken here',
  copyingLast: (name: string) => `Your mimic moves like: ${name}.`,
  copyingLastNone: 'Your mimic moves its own way (you did not see your opponent’s last move).',
  copyingLastUncopyable: (name: string) =>
    `Your mimic moves its own way (your opponent just moved a ${name}, which it cannot copy).`,
  copyingKinds: (names: string) => `Your shapeshifter moves like: ${names}.`,
  copyingKindsNone: 'Your shapeshifter moves its own way (no enemy piece it could copy is in sight).',
  copyingVictims: (names: string) => `Your chameleon can take: ${names}, each the way it captures.`,
  copyingVictimsNone: 'Your chameleon can take nothing yet (no enemy piece in sight to copy).',
  tagName: (tag: string) => TAG_NAMES.en[tag] ?? tag,
  zoneName: (zone: string) => ZONE_NAMES.en[zone] ?? zone,

  // Roadmap 23: combined arms (Cờ Tư Lệnh)
  carryRule:
    'Carrying: a piece that moves onto one that can carry it (or the other way round) shares its square and they move together; that takes a move. When a piece leaves, or two of them together, the others may still move in the same turn.',
  remoteRule:
    'Firing without moving (crosshair): when a piece cannot stand on the target square, like a land unit shooting at a ship on the sea, it takes from afar and stays. An aircraft may fly back after bombing, or take the square.',
  flakRule:
    'Anti-air fire: anti-air guns, missiles and ships close the squares around them to enemy aircraft. Striking a target inside costs the aircraft along with it. A heroic air force fears no guns.',
  flakRuleFog:
    'Anti-air fire: anti-air guns, missiles and ships close the squares around them to enemy aircraft. Striking a target inside costs the aircraft along with it. Guns hidden in the fog give no warning: an aircraft that flies in is shot down. A heroic air force fears no guns.',
  heroRule:
    'Heroes (gold star): at the end of your turn, each of your pieces that attacks the enemy Commander becomes a hero, with one square more reach and diagonals too. The last piece left beside the Commander becomes one as well.',
  lossesRule: (groups: string[]) =>
    `Losing the Commander loses the game. So does losing every piece of one of these groups: ${groups.join('; ')} (heroes and pieces on board still count).`,
  armsNotation:
    'Signs in the move list: each piece is a letter (in brackets after its name in the Pieces tab), several letters are a group moving together; x takes and occupies, _ fires without moving, & joins another piece, † an aircraft was shot down, ^ a piece became a hero.',
  // Roadmap 25: points
  onlyRoyalRule:
    'Total war: only losing the Commander loses the game. With the whole navy, air force or army gone you play on.',
  pointsRule: (turns: number, worth: string, bonus: number) =>
    `When nobody has won after ${turns} turns each, points decide: more points win, as many are a draw. Destroying an enemy piece brings: ${worth}; what it carries counts as well.${bonus > 0 ? ` Winning before that brings ${bonus} more.` : ''}`,
  pointsRuleFog:
    'Under the fog, the points shown are those you know of: enemy aircraft your guns shot down are added when the game is over.',
  pointsShown: (points: number) => `${points} ${points === 1 ? 'point' : 'points'}`,
  pointsKeptRule: (turns: number, worth: string, second: number) =>
    `Points instead of a draw: when the generals face each other and a side passes, when both sides pass in turn, when the position repeats, or after ${turns} turns each, the pieces left are counted: ${worth}.${second > 0 ? ` The side that moves second gets ${second} more.` : ''} More points win. Only an agreed draw is a draw.`,
  pointsKeptTitle: (second: number) =>
    `What the pieces this side has left are worth${second > 0 ? ` (the side that moves second gets ${second} more)` : ''}; a game that would be drawn goes to the side with more points.`,
  pointsTitle:
    'Points for the enemy pieces this side has destroyed; when time runs out before anybody wins, more points win.',
  pointsIn: (turns: number) => `${turns} ${turns === 1 ? 'turn' : 'turns'} left before points decide.`,
  // Roadmap 27: a match of two games for points
  seriesOption: 'Match of two games, points added up',
  seriesHint:
    'After the first game you swap colours and play the second. The points of both are added up; more points win the match. Whoever resigns or runs out of time gives the other side what taking the Commander would have.',
  seriesTotal: (total: number) => ` (match ${total})`,
  seriesStanding: (game: number, sides: string) =>
    `Match of two, ${game === 1 ? 'first' : 'second'} game. Points of the match: ${sides}.`,
  seriesHalf: (sides: string) => `First game over: ${sides}. The second one decides the match.`,
  seriesSide: (name: string, total: number) => `${name} ${total}`,
  seriesWon: (sides: string) => `You won the match: ${sides}.`,
  seriesLost: (sides: string) => `You lost the match: ${sides}.`,
  seriesWinner: (name: string, sides: string) => `${name} won the match: ${sides}.`,
  seriesDrawn: (sides: string) => `The match is drawn: ${sides}.`,
  seriesNext: 'Play the second game',
  seriesNew: 'New match',
  winByPoints: 'You won on points: you have more of them.',
  lossByPoints: 'You lost on points: your opponent has more of them.',
  winByGroupLost: 'You won: your opponent has lost their whole navy, air force or army.',
  lossByGroupLost: 'You lost: you have lost your whole navy, air force or army.',
  traitCarries: (count: number, tags: string) => `carries ${count} ${count === 1 ? 'piece' : 'pieces'} (${tags})`,
  traitAirborne: 'flies over every piece, but anti-air fire can shoot it down',
  traitFlak: (straight: number, diagonal: number) =>
    `anti-air: enemy aircraft cannot enter squares within ${straight} along ranks and files${diagonal > 0 ? ` or ${diagonal} along diagonals` : ''}`,
  traitHero: (name: string) => `becomes ${name} when it attacks the enemy Commander`,
  ruleTargets: (tags: string) => `, aimed at ${tags}`,
  ruleBlockedBy: (tags: string) => `, blocked only by ${tags}`,
  ruleRemoteOptional: '; after a capture it may take the square or go back where it was',
  ruleRemoteBarred: '; where it cannot stand, it fires from afar without moving',
  ruleWithin: (zones: string[]) => ` — without leaving ${zones.join(' or ')}`,
  unitTitle: 'Which piece goes?',
  unitAll: (names: string) => `All of them (${names})`,
  unitOnly: (name: string) => `Only ${name}`,
  unitSome: (names: string) => `${names} together`,
  unitTakes: 'take the square',
  unitFires: 'fire, without moving',
  unitBombs: 'bomb and fly back',
  unitBoards: (name: string) => `join ${name}`,
  unitSwaps: (name: string) => `change places with ${name}`,
  unitReselect: (name: string) => `No: pick ${name}`,
  carrying: (names: string) => `carrying ${names}`,
  fireSquare: 'within fire without moving',
  statusDeploy: (square: string, names: string) =>
    `Your turn is not over: ${names} on ${square} may still move this turn, or press “End turn”.`,
  shotDown: (square: string) => `Enemy anti-air fire shot down your aircraft over ${square}.`,
  hintUnit: (name: string, move: string) => `${name} ${move}`,
  hintFire: (move: string) => `${move}, firing without moving`,

  promotionTitle: 'Promote to',
  noPromotion: 'Do not promote',
  cancel: 'Cancel',
  close: 'Close',

  boardLabel: 'Chessboard',
  fogSquare: 'fog',
  emptySquare: 'empty',

  winByCapture: 'You won: you captured the enemy king.',
  winByCheckmate: 'You won by checkmate.',
  lossByCheckmate: 'You lost: you were checkmated.',
  drawByFiftyMoves: 'Draw: 50 moves without a capture or a pawn move.',
  drawByRepetition: 'Draw: the same position came up often enough.',
  winByPerpetualCheck: 'You won: your opponent kept giving check while the position repeated.',
  lossByPerpetualCheck: 'You lost: you kept giving check while the position repeated.',
  winByPerpetualChase: 'You won: your opponent kept chasing a piece while the position repeated.',
  lossByPerpetualChase: 'You lost: you kept chasing a piece while the position repeated.',
  winByResignation: 'You won: your opponent resigned.',
  lossByCapture: 'You lost: your king was captured.',
  lossByResignation: 'You lost: you resigned.',
  winByTimeout: 'You won: your opponent ran out of time.',
  lossByTimeout: 'You lost: you ran out of time.',
  winByGoal: 'You won: your piece reached the goal.',
  lossByGoal: "You lost: your opponent's piece reached the goal.",
  winByStalemate: 'You won: your opponent has no move left.',
  lossByStalemate: 'You lost: you have no move left.',
  winByExtinction: 'You won: your opponent lost every piece of a kind.',
  lossByExtinction: 'You lost: you lost every piece of a kind.',
  winByChecks: 'You won: you checked the enemy king as many times as needed.',
  winByCaptureAll: 'You won: your opponent has no piece left.',
  lossByCaptureAll: 'You lost: you have no piece left.',
  winByGiveaway: 'You won: you lost every piece or had no move left.',
  lossByGiveaway: 'You lost: your opponent lost every piece or had no move left.',
  winByTurning: 'You won: the enemy king joined your side.',
  lossByTurning: 'You lost: your king joined the enemy side.',
  lossByChecks: 'You lost: your opponent checked your king as many times as needed.',
  winnerIs: (name: string, how: string) => `${name} won: ${how}.`,
  winReason: (reason: string) => WIN_REASONS.en[reason] ?? reason,
  winByAdjudication: 'You won: no person was left in the game and you had the most material.',
  lossByAdjudication: (winner: string) =>
    `The game ended with no person left in it: ${winner} had the most material and won.`,
  playerOut: 'out',
  drawByMoveLimit: 'Draw: the game reached its move limit.',
  drawByNoMoves: 'Draw: the side to move has no move.',
  resultWin: 'Won',
  resultLoss: 'Lost',
  resultDraw: 'Draw',

  drawByAgreement: 'Draw: both players agreed.',
  drawByMaterial: 'Draw: not enough pieces left to checkmate.',
  drawByCounting: 'Draw: the counted moves ran out without a checkmate.',
  drawByBikjang: 'Draw: the two generals face each other and the side to move passed (bikjang).',
  drawByPasses: 'Draw: both sides passed.',

  takeback: 'Take back',
  takebackHint: "Take back your last move (and the bot's answer).",
  offerDraw: 'Offer a draw',
  acceptDraw: 'Accept the draw',
  declineDraw: 'Decline',
  drawOffered: 'You offered a draw. Waiting for the answer…',
  drawOfferedToYou: 'Your opponent offers a draw.',
  drawRefusedByBot: 'The bot declines the draw: it does not see itself behind.',
  hint: 'Hint',
  hintThinking: 'Looking for a move…',
  hintMove: (move: string) => `Hint: ${move} (the arrow on the board).`,
  hintChance: (percent: number) => `Chance to win: about ${percent}%.`,
  hintOthers: 'Also worth a look (paler arrows):',
  hintChanceHidden: (percent: number) => `From what you can see, your chance to win is about ${percent}%.`,
  hintDrop: (piece: string, square: string) => `drop a ${piece} on ${square}`,
  flipBoard: 'Flip board',
  copyPgn: 'Copy PGN',
  pgnCopied: 'The game (PGN) was copied to the clipboard.',
  pgnCopyFailed: 'Could not copy to the clipboard.',
  pgnEvent: 'Game against a bot',
  pgnEventOnline: 'Online game',
  reviewFirst: 'Start of the game',
  reviewPrevious: 'Previous move',
  reviewNext: 'Next move',
  reviewLast: 'Current position',
  reviewing: (turn: number, total: number) =>
    `Reviewing: after turn ${turn}/${total}. Press ⏭ or End to go back to the game.`,
  reviewingStart: (total: number) =>
    `Reviewing: the starting position (${total} turns played). Press ⏭ or End to go back to the game.`,
  premoveSet: (moves: string[]) =>
    `Premove${moves.length > 1 ? `s (${moves.length})` : ''}: ${moves.join(', ')} (one is played each turn if legal; right click or Esc to cancel).`,
  gameOverTitle: 'Game over',
  closeDialog: 'Close',
  reviewGame: 'Review the game',
  materialLead: (lead: number) => `+${lead}`,
  checksGiven: (given: number, needed: number) => `Checks ${given}/${needed}`,
  checksGivenTitle: 'How many times this side has checked the enemy king; enough of them wins.',
  countShown: (count: number, limit: number) => `Count ${count}/${limit}`,
  countTitle: 'This side is counting its own moves: going past the limit without being checkmated is a draw.',
  handLabel: (color: string) => `Pieces in hand (${color})`,
  handEmpty: 'Empty hand',
  handHidden: 'Hand: ?',
  handHiddenTitle: 'You are not told what your opponent holds.',
  handPiece: (piece: string, count: number) => `${piece}: ${count} in hand`,
  handPieceDrop: (piece: string, count: number) => `${piece}: ${count} in hand. Click or drag to drop it on the board`,
  dropChosen: (piece: string) =>
    `Dropping a ${piece}: click a square with a dot. Click the piece again or press Esc to stop.`,
  promotedMark: (piece: string) => `promoted from ${piece}, becomes a ${piece} again when taken`,
  struckSquare: 'a piece taken in this chain, still in the way',

  settingsTitle: 'Settings',
  settingsSections: {
    screen: 'Screen',
    board: 'Board',
    play: 'Playing',
    sound: 'Sound',
    more: 'Engines, network',
    keys: 'Keys',
  },
  settingSound: 'Sound',
  settingSoundHint: 'Sounds for moves, captures, checks and the end of the game.',
  settingVolume: (percent: number) => `Volume: ${percent}%`,
  settingAnimation: 'Piece animation',
  settingAnimationHint: 'Pieces slide from square to square.',
  settingShowLegal: 'Show legal moves',
  settingShowLegalHint:
    'Dots and rings on the squares the selected piece can go to; a piece it can take turns its square red.',
  settingTileTips: 'Explain the squares of the board',
  settingTileTipsHint:
    'Point at terrain, an object or a portal (or hold a finger on it) to see its name and what it does right on the board.',
  settingCoordinates: 'Show coordinates',
  settingCoordinatesHint: 'File letters and rank numbers on the edge of the board.',
  settingPremove: 'Premoves',
  settingPremoveHint:
    "During the opponent's turn, set up one or more moves: one is played each turn if legal, and one that is not drops the rest.",
  settingAutoPromote: 'Always promote to the strongest piece',
  settingAutoPromoteHint: 'No promotion menu.',
  settingTurnBoard: 'Turn the board to the player to move',
  settingTurnBoardHint:
    'With several people at one computer, in games without fog or ambush. Games that hide something always turn.',
  settingsOnline: 'TURN server (optional)',
  turnHint:
    'Only needed when your network blocks direct connections and you have a TURN server of your own: online games then go through it, faster than the public relay. One of the two players having it is enough. The address and the password are only kept on this computer.',
  turnAddress: 'Address',
  turnUser: 'User name',
  turnPassword: 'Password',
  turnBadAddress: 'That is not an address. For example: turn.example.com:3478 or turns:turn.example.com:443.',
  turnNoAccount: 'The TURN server needs both a user name and a password.',
  turnCheck: 'Try the server',
  turnChecking: 'Trying…',
  turnWorks:
    'The TURN server works. Rooms you open or join from now on use it when the computers cannot connect directly.',
  turnRefused: 'The TURN server does not accept this user name or password.',
  turnSilent: 'The TURN server does not answer: check the address, the port and the Internet connection.',
  turnFailed: (message: string) => `The TURN server reported an error: ${message}`,
  turnUnusable:
    'The TURN server in the settings is incomplete or its address is wrong. Fix it, or empty the address to do without.',
  turnNotice: 'The two computers cannot connect directly, so the game goes through a TURN server.',
  settingTheme: 'Board colours',
  themeName: (id: string) => THEME_NAMES.en[id] ?? id,
  shortcuts: [
    [['←', '→'], 'Previous / next move'],
    [['Home', 'End'], 'Start of the game / current position'],
    [[EXTRA_STRINGS.en.shortcutWheel], EXTRA_STRINGS.en.shortcutWheelWhat],
    [['F'], 'Flip the board'],
    [['I'], 'The card of the piece picked up, or last pointed at'],
    [['B'], 'Blindfold chess on / off'],
    [['X'], PLAY_STRINGS.en.shortcutDanger],
    [['Z'], EXTRA_STRINGS.en.shortcutFocus],
    [['?'], EXTRA_STRINGS.en.shortcutKeys],
    [['Enter', 'Esc'], 'Play / take back the move you are asked to confirm'],
    [['Esc'], 'Drop the selection, the premoves, the arrows and the coloured squares'],
    [
      ['Right mouse'],
      'Draw an arrow (drag) or colour a square (click); hold Shift, Alt or Ctrl for other colours; cancels the premoves if there are any',
    ],
    [['Esc'], WINDOW_STRINGS.en.shortcutMenu],
    [['F11', 'Alt+Enter'], WINDOW_STRINGS.en.shortcutScreen],
    [['Ctrl +', 'Ctrl −'], WINDOW_STRINGS.en.shortcutZoom],
    [['Ctrl 0'], WINDOW_STRINGS.en.shortcutZoomReset],
  ] as [string[], string][],

  savesTitle: 'Saved games',
  savesEmpty: 'No saved game yet. In a game against a bot, or online in a room you opened, press “Save game”.',
  loadSave: 'Open',
  resumeSave: 'Open a room to go on',
  resumeSaveHint:
    'Opens a new room for this game; send its code to the people who played it. Whoever joins under their old name gets their old seat.',
  saveOnline: (names: string) => `online with ${names}`,
  deleteSave: 'Delete',
  confirmDelete: 'Delete?',
  saveDetails: (variant: string, color: string, bot: string, ply: number) =>
    `${variant} · you play ${color}${bot ? ` · ${bot}` : ''} · ${ply} half-moves`,
  saveFinished: 'finished',

  onlineTitle: 'Play a friend',
  onlineIntro:
    'No account needed: one player opens a room and sends the code to the other. The two computers connect directly; when the network blocks that, the game goes through a relay server (still encrypted).',
  playerNameLabel: 'Your name',
  playerNamePlaceholder: 'Player',
  createRoomTitle: 'Open a room',
  createRoom: 'Open room',
  creatingRoom: 'Opening the room…',
  joinRoomTitle: 'Join a room',
  roomCodeLabel: 'Room code',
  roomCodePlaceholder: 'e.g. K7P-2QX',
  joinRoom: 'Join',
  joiningRoom: 'Connecting…',
  invalidRoomCode: 'A room code has 6 characters, letters and digits only.',
  roomCodeTitle: 'Your room code',
  roomCodeHint: (free: number) =>
    free > 1
      ? `Send this code to everyone. The game starts when ${free} more are here.`
      : 'Send this code to your opponent. The game starts as soon as they join.',
  roomGuests: 'Guests in the room',
  roomSeats: (guests: number, bots: number) =>
    `You, ${guests} guest${guests === 1 ? '' : 's'}${bots === 0 ? ', no bots.' : ` and ${bots} bot${bots === 1 ? '' : 's'}.`}`,
  roomBot: 'Bot of the other seats',
  roomPeople: 'In the room',
  watchRoom: 'Watch',
  watchRoomHint: 'Watching takes no seat, and you can come in while a game is on.',
  watchingTitle: 'You are watching',
  watchersTitle: (count: number) => (count > 0 ? `Watching (${count})` : 'Invite somebody to watch with the code'),
  watchCodeHint: 'Copy the room code for somebody who wants to watch',
  watcherUnnamed: 'Spectator',
  watchFrom: 'Seen from',
  watchHidden: (name: string) =>
    `Something is hidden in this game. You see the whole board when it is over, or when ${name} lets you look on.`,
  watchShown: (name: string) => `You see exactly what ${name} sees.`,
  watchAllow: 'Let spectators see the board as I see it',
  watchDraft: 'The players are banning pieces and choosing their armies. The game shows as soon as it starts.',
  watchSitDown: 'Take the free seat and play',
  chatWatcher: (name: string) => (name ? `${name} (watching)` : 'Spectator'),
  roomYou: 'you',
  roomFree: (free: number) => `${free} free seat${free === 1 ? '' : 's'}.`,
  roomAwaits: (names: string) =>
    `Playing a saved game on, waiting for ${names}. Joining under the old name gives the old seat back.`,
  roomStart: 'Start now',
  roomStartHint: 'The free seats become bots.',
  roomRemove: (name: string) => `Remove ${name} from the room`,
  roomRemoveConfirm: 'Remove?',
  roomWaitingHost: 'You are in the room. The game starts when everyone is here, or when the creator starts it.',
  copyCode: 'Copy',
  copied: 'Copied',
  closeRoom: 'Close room',
  leaveRoom: 'Leave room',
  rematch: 'Rematch',
  rematchWaiting: (names: string) => `Rematch offered. Waiting for: ${names}.`,
  rematchOffered: (names: string) => `${names} would like a rematch.`,
  opponentDisconnected: (names: string) => `${names} lost the connection. The game is kept; they may come back.`,
  connectionLost: 'The connection to the room was lost.',
  reconnect: 'Reconnect',
  reconnecting: 'Reconnecting…',
  roomClosed: 'The room was closed.',
  crashedTitle: 'Something went wrong on this page',
  crashedText: 'Reload the page to go on. If you are in an online room, you will leave it.',
  crashedReload: 'Reload the page',
  roomUnreachable:
    'No signalling server answers any more: new players cannot join. Players already in the room keep playing.',
  relayNotice:
    'The two computers cannot connect directly, so the game goes through a relay server (still encrypted). Moves may arrive a little later.',
  onlineHelpTitle: 'Cannot join? Play over Radmin VPN',
  onlineHelp: [
    'Both computers need Internet access. A code only works while the player who opened the room keeps it open.',
    'Some networks (offices, schools, some mobile carriers) block direct connections between two computers. After about 15 seconds the game then goes through a relay server: still encrypted, only a little slower.',
    'To connect directly (faster), or when even the relay does not get through, both players use Radmin VPN (free, for Windows):',
    '1. Both download Radmin VPN from radmin-vpn.com, install it and open it.',
    '2. One player clicks “Create network”, picks a network name and a password, and sends both to the other.',
    '3. The other player clicks “Join network” and types that name and password. When their computer shows a green dot in the network, the two computers see each other.',
    '4. Keep Radmin VPN running, then open a room and type the code in Fog Chess as usual: the app connects through the Radmin network by itself. If Windows asks for firewall access for Fog Chess, choose “Allow access”.',
    'If you have a TURN server of your own, enter it in the settings: the game goes through it instead of the public relay.',
    'On Linux, or without Radmin VPN: ZeroTier or Tailscale do the same (both players join the same network).',
    'The player who opened the room holds the game: if they quit, it ends. To go on another day they press “Save game”, then open it from “Saved games” and send the new code.',
    'When the player to move loses the connection their clock waits, for 2 minutes per game at most.',
  ],
  onlineErrorNoServer:
    'Could not reach a signalling server (public MQTT). Check the Internet connection or the firewall and try again.',
  onlineErrorNoAnswer: 'The room did not answer: check the code, and that the other player still has the room open.',
  onlineErrorNoDirect:
    'The two computers could not connect directly, and the room runs an older version that cannot relay the game. Both use the new version, or join the same Radmin VPN network (see “Cannot join?”).',
  onlineErrorNoRelay:
    'The two computers could not connect directly, nor through the relay server. Try again in a few minutes, or join the same Radmin VPN network (see “Cannot join?”).',
  onlineErrorRoomFull: 'The room is full. Press “Watch” to look on.',
  onlineErrorRoomPlaying:
    'A game is being played in this room. Press “Watch” to look on, or try again when it is over.',
  onlineErrorManyWatch: 'Eight people are watching this room already.',
  roomRemoved: 'The creator removed you from the room.',
  onlineErrorSeatLost: 'Your seat in the room is gone (the room was closed or opened again).',
  onlineErrorOtherVersion: (theirs: number, ours: number) =>
    `The room runs another version of the game (protocol ${theirs}, this one ${ours}). Both players need the same version.`,

  libraryTitle: 'Piece library',
  libraryIntro: (count: number) => `${count} pieces. Click one to see how it moves, its abilities and effects.`,
  libraryCredits:
    'Piece drawings: Lorc, Delapouite, Skoll and other contributors of game-icons.net, CC BY 3.0 licence; recoloured and outlined.',
  librarySearch: 'Search pieces…',
  libraryAll: 'Every family',
  libraryFamily: 'Family',
  libraryEmpty: 'No piece matches.',
  libraryLoading: 'Loading the library…',
  libraryBack: '← Library',
  libraryValue: (value: number) => `Value ${value}`,
  libraryRoyal: 'Royal piece: lose it and you lose',
  libraryMovesTitle: 'How it moves',
  libraryDiagramTitle: 'Move diagram',
  libraryDiagramNote: 'A White piece in the middle of an empty board, moving up.',
  libraryAbilitiesTitle: 'Abilities and effects',
  libraryNoAbilities: 'No special ability.',
  libraryTagsTitle: 'Traits',
  libraryVariantsTitle: 'Found in these variants',
  libraryNoVariants: 'No variant uses it yet (it still shows up in the Custom pieces mode).',
  libraryOpen: 'Open in the library',
  legendMove: 'Moves here (empty square)',
  legendFirst: 'Only on its first move',
  legendCapture: 'Captures a piece here',
  legendScreen: 'Needs a piece in the way to jump over',
  legendLanding: 'Lands here after jumping a piece',
  familyName: (family: string) => FAMILY_NAMES.en[family] ?? family,
  familyNote: (family: string) => FAMILY_NOTES.en[family] ?? '',

  dirAll: 'in every direction',
  dirOrthogonal: 'along files and ranks',
  dirDiagonal: 'diagonally',
  dirForward: 'straight forward',
  dirBack: 'straight back',
  dirSideways: 'sideways',
  dirLeft: 'to the left',
  dirRight: 'to the right',
  dirDiagForward: 'diagonally forward',
  dirDiagBack: 'diagonally back',
  dirForwardLeft: 'diagonally forward left',
  dirForwardRight: 'diagonally forward right',
  dirBackLeft: 'diagonally back left',
  dirBackRight: 'diagonally back right',
  shapeStraight: (n: number) => `${n} squares along a file or rank`,
  shapeDiagonal: (n: number) => `${n} squares diagonally`,
  shapeOblique: (a: number, b: number) =>
    a === 1 && b === 2 ? 'in an L (like a knight)' : `${a}×${b} (${a} squares one way, ${b} the other)`,
  shapeForward: (shape: string) => `${shape}, forward only`,
  shapeBack: (shape: string) => `${shape}, backward only`,
  shapeSome: (shape: string) => `${shape}, in some directions`,
  joinList: (items: string[]) =>
    items.length <= 1 ? (items[0] ?? '') : `${items.slice(0, -1).join(', ')} and ${items[items.length - 1]}`,
  ruleStep: (dirs: string) => `Steps one square ${dirs}`,
  ruleLeap: (shapes: string) => `Leaps ${shapes}, over anything in between`,
  reachWithin: (n: number, dirs: string) => `up to ${n} square${n === 1 ? '' : 's'} ${dirs}`,
  ruleReach: (ways: string) => `Goes ${ways}, over anything in between`,
  ruleLeapLame: (shapes: string) =>
    `Goes ${shapes}, straight first, then diagonally; blocked by a piece on the way (like the xiangqi horse)`,
  ruleSlide: (dirs: string, max: number) =>
    max > 0 ? `Slides ${dirs}, at most ${max} squares` : `Slides ${dirs}, any distance until something blocks it`,
  ruleRider: (shapes: string, max: number) =>
    max > 0
      ? `Repeats leaps ${shapes} in a straight line, at most ${max} times`
      : `Repeats leaps ${shapes} in a straight line until something blocks it`,
  ruleMin: (min: number) => `, at least ${min} squares`,
  ruleHop: (dirs: string, max: number) =>
    max === 1
      ? `Jumps over exactly one piece (the screen) ${dirs}, landing right behind it`
      : max > 1
        ? `Jumps over exactly one piece (the screen) ${dirs}, going on at most ${max} squares behind it`
        : `Jumps over exactly one piece (the screen) ${dirs}, then goes on behind it`,
  ruleBent: (dirs: string, turn: string, max: number) =>
    `One step ${dirs}, then turns and slides on ${turn}${max > 0 ? `, at most ${max} squares in all` : ''}`,
  turnOrthogonal: 'along a file or rank',
  turnDiagonal: 'diagonally',
  ruleTeleportMove: 'Teleports to any empty square of the board',
  ruleTeleportCapture: (sameColor: boolean) =>
    `Takes any enemy piece it sees on the board${sameColor ? ' standing on a square of its own colour' : ''}`,
  rulePath: (dirs: string, max: number, fan: boolean) =>
    fan
      ? `Up to ${max} steps ${dirs}, each straight on or one square aside, through empty squares`
      : `Up to ${max} steps in a row ${dirs}, turning as it likes, through empty squares`,
  ruleEdge:
    'While on the edge of the board: runs along the edge either way, round the corners, until something blocks it',
  ruleSwap: 'Changes places with any piece of its own side',
  ruleJump: (dirs: string, max: number) =>
    `Captures like a draughts man: jumps an enemy piece ${dirs}${max > 1 ? ` up to ${max} squares away` : ' right next to it'} onto the empty square behind and removes it`,
  ruleLongLeap: (dirs: string) =>
    `Long leap ${dirs}: over empty squares to an enemy piece, over it onto any empty square beyond, then on over other enemy pieces with an empty square right behind; every piece leapt over is captured`,
  modeMoveOnly: ' (moves only, no capture)',
  modeCaptureOnly: ' (captures only)',
  ruleOnlyUnmoved: ' — only on its first move',
  ruleAgainAny: ', then may step once more in any direction, back included; it may capture with each step',
  ruleAgainLine: ', then may step once more along that line, on or back; it may capture with each step',
  ruleShuns: (tags: string) => `, never over ${tags} and never capturing ${tags}`,
  ruleRoyalOnly: ' — only to capture a royal piece',
  ruleFromZone: (zone: string) => ` — while standing in ${zone}`,
  ruleToZone: (zone: string) => ` — only onto ${zone}`,
  ruleFischerCastling:
    'Castles as in Chess960: while it and the rook have not moved, it moves onto the square of that rook',
  ruleCastling:
    'Castles: while it and the rook have not moved, it moves two squares towards the rook, which jumps to its other side',
  ruleEnPassant: 'En passant: takes a piece that just advanced two squares past a square it attacks',
  rulePromotes: (names: string) => `Promotes to ${names} on the last rank`,
  rulePromotesIn: (names: string, zone: string) => `May promote to ${names} when moving into or out of ${zone}`,
  ruleNone: 'It has no move of its own.',
  zoneShort: (id: string) => ZONE_SHORT.en[id] ?? `the zone "${id}"`,

  guideTitle: 'Guide',
  guideIntro: 'The common rules of Fog Chess, the tiles and objects of the maps, and every special map.',
  guideTabRules: 'Rules',
  guideTabTiles: 'Tiles and objects',
  guideTabMaps: 'Maps',
  guideSections: () => GUIDE_SECTIONS.en,
  guideTilesIntro: 'Every kind of tile: who may stand on it, who may cross it, what it does, and how to use it.',
  guideTileUsedIn: 'Found in',
  guideTileUnused: 'No map uses it yet (pieces that leave tiles behind may bring it).',
  tileTip: (id: string) => TILE_TIPS.en[id] ?? '',
  guideMapsIntro:
    'The maps with tiles, objects, portals or terrain that changes during the game. Pick one to see its starting board and its own rules.',
  guideMapsEmpty: 'There is no special map.',
  guideMapSize: (width: number, height: number) => `${width}×${height} board`,
  guideRoundSize: (sectors: number) => `Round board, ${sectors} sectors`,
  guideMapTiles: 'Tiles and objects of the map',
  guideMapPortals: 'Portals',
  guideMapEvents: 'Terrain that changes',
  guideEvent: (first: number, every: number, count: number) =>
    every > 0
      ? `From ply ${first}, every ${every} plies: ${count} squares change.`
      : `At ply ${first}: ${count} squares change.`,
  guideMapRules: 'Rules of its own',
  guideMapPieces: 'Pieces of the game',
  guideFogRule: 'Fog of war: you only see the squares your pieces can move to.',
  guideNoMapRules: 'No rule of its own besides the map.',
  guidePlay: 'Play this map',
  guidePreviewFailed: (message: string) => `The map preview failed: ${message}`,
  errorNoBridge: 'The bridge to the engine (window.chess) is missing. Open the app with Electron.',
  errorHostOutdated: (host: number, ui: number) =>
    `The host is outdated and must be rebuilt: it speaks protocol ${host}, the UI needs ${ui}. Run "npm run build:engine" and restart the app.`,
  errorUnexpectedReply: 'The engine sent a reply in an unexpected format.',
  errorPrefix: 'Error',

  // Roadmap 17, 18, 19
  navNames: {
    home: 'Home',
    board: 'Game',
    room: 'Room',
    games: 'Play',
    play: 'Play the computer',
    online: 'Play a friend',
    ladder: 'Ranked games',
    saves: 'Saved games',
    quest: 'Adventure',
    learn: 'Learn',
    lessons: 'Lessons',
    puzzles: 'Puzzles',
    practice: 'Practice',
    study: 'Study',
    library: 'Piece library',
    guide: 'Guide',
    stats: 'Statistics',
    settings: 'Settings',
  },
  navHints: {
    play: 'Pick the army, the rules, the board and the bot.',
    online: "Open a room, or join a friend's with its code.",
    ladder: 'The app finds you an opponent. Results change your rating.',
    saves: 'Open a game you saved, or bring in a PGN game or a FEN position.',
    quest: 'Climb a tower, hunt bosses, hold a fort: battle after battle with an army that grows.',
    lessons: 'Step by step for beginners: how the pieces move, the rules, checkmate.',
    puzzles: 'Mate in a few moves; puzzle of the day, rush.',
    practice: 'Endings worth knowing, and the names of the squares.',
    study: 'Xiangqi and chess: opening books, the opening quiz, game records, guess the move.',
    library: 'Over 400 pieces and how they move.',
    guide: 'Fog, ambush, maps and every variant explained.',
  },
  menuTagline: 'Chess, xiangqi, Commander Chess and over 400 pieces, in the fog.',
  menuContinue: 'Continue the game',
  menuContinueHint: (name: string) => `A game of ${name} is in progress.`,
  menuImport: 'Import PGN/FEN',
  setupStepArmy: 'Army',
  setupStepRules: 'Rules',
  setupStepVariant: 'Variant',
  setupArmyIntro: 'Layer 1: the kind of chess. Tick several to mix their pieces in one game.',
  setupArmyNext: 'Choose the rules',
  setupArmyLast: 'Every game needs at least one kind of pieces.',
  setupArmyMixed:
    'The back rank is shared evenly between the kinds chosen, shuffled by the seed, the same for every side.',
  setupArmyAlone: 'Or play one of these alone (they do not mix)',
  setupKingdoms: 'Three Kingdoms',
  setupKingdomsDescription:
    'Three-player xiangqi: Shu, Wei and Wu on a board of three xiangqi halves. Across the river you enter the left or the right kingdom, the middle line forks; taking a Lord wins over its pieces.',
  setupRulesIntro: 'Layer 2: add new rules. Pick as many as you like, or none for the plain game.',
  setupRulesKingdoms:
    'Three Kingdoms only takes the rules that suit three players and three halves: tiles lie at random, as many in the half of every kingdom. For other armies, an army of your own, a position set up by hand or banned pieces, choose “Custom”, 3 players and the board of the Three Kingdoms.',
  setupRulesNone: 'Plain rules',
  setupRuleImplied: (rule: string) => `comes with ${rule}`,
  setupRuleClashReason: (rule: string, reason: string) => `Not together with “${rule}”: ${reason}.`,
  setupRuleNoBoard: 'no board left',
  setupRuleNoBoardReason: 'No board takes this rule together with what is chosen.',
  setupRuleBoard: (board: string) => `The board chosen does not take this rule: with it the game moves to ${board}.`,
  setupRuleImpliedReason: (rule: string) => `“${rule}” brings this rule along.`,
  setupRanks: 'Ranks of pieces',
  setupRanksHint:
    'How many ranks of pieces every side has (ordinary chess: 2). The front rank is always pawns, or the soldiers of that game (unless you choose the Random front rank); every rank more has the pieces of the back rank, the strongest one where the king would be. Square boards, those of other shapes (crosses, octagons, diamonds, rings, hexagons, round boards) and the boards of other games all take it when they are deep enough.',
  setupRanksUsual: 'As many as the game usually has (chess: 2)',
  setupRanksUsualShort: 'Usual',
  setupRanksBoards: (ranks: number, boards: readonly string[]) =>
    `${ranks} ranks of pieces need a deep board. ${boards.length} take them: ${boards.join(', ')}.`,
  setupRulesNext: 'Choose the players',
  setupStepPlayers: 'Players',
  setupPlayersIntro: 'Choose how many sides the game has, and how many of them are people. The others are bots.',
  setupSides: 'Sides in the game',
  setupSidesFixed: (count: number) => `This game always has ${count} sides.`,
  setupPeople: 'People at this computer',
  setupSeats: (people: number, bots: number) =>
    `${people} ${people === 1 ? 'person' : 'people'}${bots === 0 ? ', no bots.' : ` and ${bots} bot${bots === 1 ? '' : 's'}.`}`,
  setupSeatsShort: (people: number, bots: number) =>
    `${people} ${people === 1 ? 'person' : 'people'}${bots === 0 ? '' : `, ${bots} bot${bots === 1 ? '' : 's'}`}`,
  setupPersonSeats: 'Which sides are people (click to change between person and bot)',
  setupSharedScreen:
    'The people take turns at this computer. With fog, ambush or pieces face down the screen is covered whenever another person takes over. For one computer each, use “Play a friend”.',
  setupPlayersNext: 'Choose the board',
  setupPlayersNextLevel: 'Next',
  setupBoardsOther: 'Looking for a board for more or fewer sides? Change their number in the “Players” step.',
  setupAllBots: 'Bot (for every bot side)',
  setupSeatBots: 'Choose each bot',
  setupSeatBotsHint: 'Each side may have a bot and a difficulty of its own. The others use the bot above.',
  setupSeatSame: 'same as above',
  setupNoBots: 'no bots',
  setupAllPeople: 'Every side is a person: no bot needed.',
  setupNoBoards: 'This combination cannot be played on any board yet: drop one of the rules.',
  setupKingdomsBoard: 'Three Kingdoms board (135 points, 3 players)',
  kingdomNames: ['Shu', 'Wei', 'Wu'],
  annexRule: "Winning over: taking a kingdom's Lord makes every piece it has left yours.",
  roundRule:
    'A round board: the sectors go round, the last one next to a; ring 1 is at the rim. Forward is towards the middle. From the innermost ring a move goes on over the middle, into the sector across and outwards (a slanting move into the one beside it); among the sectors of another player forward is outwards. A pawn promotes at the rim there.',
  kingdomsRule:
    "The Three Kingdoms board: across the river the left lines lead to the left kingdom, the right lines to the right one, and the middle line to both. In another kingdom's half, pieces move on towards that half's back rank.",
  drawOfferedBy: (name: string) => `${name} offers a draw.`,
  drawAgreedSoFar: (names: string) => `Agreed so far: ${names}.`,
  drawWaitingFor: (names: string) => `You offered a draw. Still waiting for: ${names}.`,
  drawYouAgreed: 'You agreed to the draw. Waiting for the others…',
  takebackAsk: 'Ask to take back',
  takebackAskHint: 'Ask your opponent to let you take back your last turn.',
  takebackAsked: 'You asked to take back. Waiting for your opponent…',
  takebackWaitingFor: (names: string) => `You asked to take back. Waiting for: ${names}.`,
  takebackYouAgreed: 'You agreed to the takeback. Waiting for the others…',
  takebackOfferedToYou: (name: string) => `${name} asks to take back their last turn.`,
  acceptTakeback: 'Allow',
  declineTakeback: 'Refuse',
  analyze: 'Analyse the game',
  analyzeHint: 'The bot marks every turn: best move, inaccuracy, mistake, blunder.',
  analysisClosed:
    'The analysis opens once the game is over (at once in a game against a bot with no fog and no ambush).',
  analyzing: (done: number, total: number) => `Analysing… ${done}/${total} turns`,
  analysisDone: (total: number) => `${total} turns analysed. Pick a move to see the best one.`,
  verdictName: (verdict: string) => VERDICT_NAMES.en[verdict] ?? verdict,
  analysisTurn: (move: string, verdict: string, before: string, after: string) =>
    `${move}: ${verdict} (${before} → ${after}).`,
  analysisByFsf: 'Judged by Fairy-Stockfish.',
  analysisMany:
    'The score of a turn is that of who played it, against the average of the players left, were they all to play against them.',
  analysisBestWas: (played: string, best: string) =>
    `Next came ${played}; ${best} was better (the arrow on the board).`,
  analysisBoard: 'Analysis board',
  analysisBoardHint: 'Try other moves from the position shown; the real game stays as it is.',
  analysisBoardFrom: (turn: number) =>
    turn === 0 ? 'Analysis board from the start' : `Analysis board after turn ${turn}`,
  analysisUndo: 'Back',
  analysisBest: "Bot's move",
  analysisExit: 'Exit',
  analysisBestLine: (move: string, score: string) => `The bot plays ${move} (${score}).`,
  analysisNoMove: 'There is no move left.',
  analysisNoMoves: 'No move tried yet: pick a piece to move it.',
  importTitle: 'Import PGN/FEN',
  importIntro:
    'Paste a PGN (a whole game) or a FEN (a position). A game copied from Fog Chess comes back with its variant, board and seed. A game of another program opens as its Variant header says (Chess960, King of the Hill, Chinese Chess…), or as ordinary chess without one; moves written as squares (g1f3) and the WXF notation of xiangqi (C2.5) are read too.',
  importText: 'PGN or FEN',
  importSide: 'You play',
  importSideToMove: 'The side to move',
  importStart: 'Open the game',
  importDetectedFen: 'Looks like a FEN (a position).',
  importDetectedPgn: 'Looks like a PGN (a game).',
  importEmpty: 'Paste a PGN or a FEN first.',
  importBot: (bot: string, level: string) =>
    `Opponent: ${bot}${level ? `, ${level}` : ''} (change it in the Opponent step of a new game).`,
  pieceInfoTitle: 'Piece',
  pieceInfoHint: 'Point at a piece or a tile to see what it does; press I or "Details" for everything about the piece.',
  pieceInfoDetails: 'Details',
  pieceInfoClose: 'Close',
  pieceInfoOwner: (name: string) => `${name}'s piece`,
  pieceInfoMoves: 'Moves',
  pieceInfoAbilities: 'Abilities',

  synergyTitle: 'Races and classes',
  synergyAxis: { race: 'Race', class: 'Class' },
  synergyGround: {
    square: 'Boards of squares, round boards',
    hexagon: 'Boards of hexagons',
    kingdoms: 'Board of Three Kingdoms chess',
    commander: 'Board of Commander Chess',
  },
  synergyHint:
    'Counts the different pieces an army starts with: two knights count once. A piece that dies during the game costs no tier. Kings count but get no bonus.',
  synergyOf: (side: string) => `Tiers of ${side}`,
  synergyEnemySide: 'the enemy',
  synergyDetails: 'See every tier',
  synergyWhere: 'Only counts in a run and in games with the rule “Races and classes”.',
  synergyQuestHint:
    'Each kind of piece counts once, wounded units do not. An emblem is gear that gives a unit one more race or class.',
  synergyNoTier: 'No tier reached yet.',
  synergyEmpty: 'No race or class yet.',
  synergyCount: (count: number, next: number | null) => (next === null ? String(count) : `${count}/${next}`),
  synergyMissing: (missing: number) => `${missing} more ${missing === 1 ? 'kind' : 'kinds'} of piece needed`,
  synergyTop: 'highest tier reached',
  synergyTier: (count: number, text: string) => `${count} kinds: ${text}`,
  synergyPieces: (names: string[]) => `You have: ${names.join(', ')}.`,
  synergyLifts: (names: string[]) => `Reaches a tier: ${names.join(', ')}`,
  synergyAll: 'All races and classes',
  synergyFilter: 'Filter by race or class',
  synergyMember: (axis: string, name: string) => `${axis}: ${name}`,
  traitRevivesAs: (piece: string) => `comes back in its corner as a ${piece} the first time it dies`,
  synergyMadeNote: 'This piece is stronger than usual through the tiers of its army.',
};

const DICTIONARIES: Record<Language, Strings> = { vi, en };

export let strings: Strings = vi;
let current: Language = 'vi';

export function setLanguage(language: Language): void {
  current = language;
  strings = DICTIONARIES[language];
}

export function language(): Language {
  return current;
}

/** The name of a data entry (piece, tile, variant) in the current language. */
export function localName(entry: { name: string; name_en: string }): string {
  return current === 'en' && entry.name_en ? entry.name_en : entry.name;
}

/** Why two modes do not go together, in the current language. */
export function localReason(clash: { reason: string; reason_en: string }): string {
  return current === 'en' && clash.reason_en ? clash.reason_en : clash.reason;
}

/** The description of a variant or a bot in the current language. */
export function localDescription(entry: { description: string; description_en: string }): string {
  return current === 'en' && entry.description_en ? entry.description_en : entry.description;
}
