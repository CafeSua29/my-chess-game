// The strings of roadmap 65: what the chess sites have and the game had not. `strings.ts` puts them
// into its two dictionaries.
import type { Phase } from '../../../../shared/protocol/index';
import type { FlightSpeed } from '../board/boardOptions';

const vi = {
  // ---------- the board and its settings ----------
  settingFlightSpeed: 'Tốc độ quân trượt',
  flightSpeeds: { fast: 'Nhanh', normal: 'Vừa', slow: 'Chậm' } as Record<FlightSpeed, string>,
  settingShowLastMove: 'Tô nước vừa đi và ô bị chiếu',
  settingShowLastMoveHint: 'Hai ô của nước vừa đi đổi màu, ô của Vua (hay Tướng) đang bị chiếu có quầng đỏ.',
  settingWheelMoves: 'Lăn chuột trên bàn để xem lại nước',
  settingWheelMovesHint: 'Lăn lên là lùi một nước, lăn xuống là tới một nước, như phím ← và →.',
  shortcutWheel: 'Lăn chuột trên bàn',
  shortcutWheelWhat: 'Xem lại nước trước / nước sau (tắt được trong Cài đặt)',
  shortcutFocus: 'Bật / tắt chế độ tập trung: chỉ còn bàn cờ, người chơi và đồng hồ',
  shortcutKeys: 'Mở bảng phím tắt này',

  focusEnter: 'Tập trung',
  focusEnterHint: 'Chỉ còn bàn cờ, người chơi và đồng hồ. Phím Z hay Esc để trở lại.',
  focusExit: 'Thoát chế độ tập trung (Z)',
  shortcutsTitle: 'Phím tắt',
  shortcutsOpen: 'Phím tắt (?)',

  settingFanfare: 'Dải "Chiếu!" và hoa giấy khi thắng',
  settingFanfareHint: 'Chữ hiện giữa bàn khi Vua (hay Tướng) bị chiếu, hoa giấy rơi khi bạn thắng.',
  checkBanner: 'Chiếu!',
  settingBotTalk: 'Bot nói vài câu',
  settingBotTalkHint: 'Lời của bot hiện cạnh tên nó khi ván bắt đầu, khi ăn quân lớn, khi chiếu và khi hết ván.',

  botLines: {
    greet: ['Chúc bạn một ván hay.', 'Mời bạn đi trước... hoặc sau, tùy bàn cờ.', 'Ta bắt đầu nhé.'],
    check: ['Chiếu!', 'Vua của bạn hở rồi.', 'Coi chừng Vua.'],
    checked: ['Ồ, chiếu à.', 'Được lắm.', 'Để tôi tránh.'],
    take: ['Quân này tôi xin.', 'Cảm ơn nhé.', 'Ăn một quân.'],
    taken: ['Ái chà.', 'Nước đó tôi không thấy.', 'Đau đấy.'],
    won: ['Ván hay lắm. Làm ván nữa chứ?', 'Lần này tôi may hơn.'],
    lost: ['Bạn chơi hay quá.', 'Chúc mừng, tôi chịu thua.'],
    drawn: ['Hòa. Ngang tài ngang sức.', 'Không ai chịu ai.'],
  } as Record<'greet' | 'check' | 'checked' | 'take' | 'taken' | 'won' | 'lost' | 'drawn', readonly string[]>,

  // ---------- the first visit ----------
  welcomeTitle: 'Mới chơi lần đầu?',
  welcomeHint: 'Chọn trình độ, game đặt mức bot cho vừa. Đổi lại được bất cứ lúc nào ở form Ván mới.',
  welcomeAnswers: {
    new: 'Chưa biết chơi: vào Bài học',
    some: 'Biết luật: bot dễ',
    good: 'Chơi khá: bot khó',
  } as Record<'new' | 'some' | 'good', string>,
  welcomeSkip: 'Bỏ qua',

  // ---------- the review of a game ----------
  reviewBrilliant: 'Xuất sắc',
  reviewGreat: 'Rất hay',
  reviewMiss: 'Bỏ lỡ',
  reviewPhases: { opening: 'Khai cuộc', middlegame: 'Trung cuộc', endgame: 'Tàn cuộc' } as Record<Phase, string>,
  reviewKeyBack: 'Nước đáng xem trước',
  reviewKeyOn: 'Nước đáng xem sau',

  // ---------- playing a bot ----------
  feedbackTurn: (move: string, verdict: string) => `${move}: ${verdict}.`,
  feedbackBetter: (best: string) => `Tốt hơn là ${best}.`,
  feedbackTakeback: 'Đi lại',
  levelFit: 'Chọn mức vừa sức',
  levelFitHint: (rating: number) => `Mức có Elo gần điểm của bạn ở loại cờ này nhất (${rating}).`,
  crownsHint:
    'Vương miện khi thắng mức này: 3 khi không dùng gợi ý hay đi lại, 2 khi dùng tối đa 3 lần, 1 cho mọi trận thắng khác.',
  crownsWon: (count: number) => `${count}/3 vương miện`,

  // ---------- statistics ----------
  statsBestStreak: 'Chuỗi thắng bot dài nhất',
  statsDays: 'Số ngày liên tiếp có chơi',
  statsBestWin: (opponent: string, title: string, rating: number) =>
    `Trận thắng trước đối thủ mạnh nhất: ${opponent}, ${title} (Elo ≈ ${rating}).`,
  statsBySeat: 'Theo lượt đi',
  statsSeats: { first: 'Đi trước', second: 'Đi sau', other: 'Ghế thứ ba, thứ tư' } as Record<
    'first' | 'second' | 'other',
    string
  >,
  statsByOpening: 'Theo khai cuộc',
  statsCrowns: 'Chinh phục bot',
  statsBots: 'Bot',
  statsNoneListed: 'Không có ván nào khớp bộ lọc.',
  statsFilters: { game: 'Mọi loại cờ', result: 'Mọi kết quả', seat: 'Mọi lượt đi', opponent: 'Mọi đối thủ' },

  // ---------- puzzles ----------
  puzzlesReport: 'Ôn lại',
  rushStreak: 'Chuỗi',
  rushStreakHint: 'Không đồng hồ, câu khó dần, sai một câu là hết; được bỏ qua một câu.',
  rushSkip: (left: number) => `Bỏ qua câu này (còn ${left} lần)`,
  reportIntro: 'Chọn "Làm lại câu sai" hoặc một chủ đề ở bên.',
  reportRetry: (count: number) => `Làm lại câu sai (${count})`,
  reportRetryHint:
    'Câu tính điểm mà bạn giải sai nằm ở đây cho tới khi giải đúng ngay lần đầu. Làm lại không tính điểm.',
  reportTrain: (theme: string) => `Luyện chủ đề yếu nhất: ${theme}`,
  reportEmpty: 'Chưa có số liệu: giải vài câu ở tab Tính điểm trước.',
  reportSolved: 'Đúng',
  dailyHearts: (left: number) => `Còn ${left} tim`,
  dailyHeartsHint: 'Mỗi nước sai hay mỗi lần xem gợi ý mất một tim. Hết tim thì hôm nay không đạt.',
  dailySolved: (hearts: number) => `Đã giải, còn ${hearts} tim.`,
  dailyLost: 'Hết tim: hôm nay chưa đạt. Vẫn xem được lời giải; mai có câu mới.',
  dailyMonth: 'Các ngày trong tháng này',
  dailyWeekdays: ['T2', 'T3', 'T4', 'T5', 'T6', 'T7', 'CN'],
};

type ExtraStrings = typeof vi;

const en: ExtraStrings = {
  settingFlightSpeed: 'How fast the pieces slide',
  flightSpeeds: { fast: 'Fast', normal: 'Normal', slow: 'Slow' },
  settingShowLastMove: 'Colour the last move and a check',
  settingShowLastMoveHint:
    'The two squares of the last move change colour, and the square of a king in check glows red.',
  settingWheelMoves: 'Go through the moves with the mouse wheel',
  settingWheelMovesHint: 'Over the board: up is one move back, down one move on, like the ← and → keys.',
  shortcutWheel: 'Mouse wheel over the board',
  shortcutWheelWhat: 'Previous / next move (can be switched off in the settings)',
  shortcutFocus: 'Focus mode on / off: only the board, the players and the clocks',
  shortcutKeys: 'Open this list of keys',

  focusEnter: 'Focus',
  focusEnterHint: 'Only the board, the players and the clocks. Press Z or Esc to come back.',
  focusExit: 'Leave focus mode (Z)',
  shortcutsTitle: 'Keys',
  shortcutsOpen: 'Keys (?)',

  settingFanfare: 'A word at a check, confetti at a win',
  settingFanfareHint: 'A word across the board when a king is in check, and confetti when you win.',
  checkBanner: 'Check!',
  settingBotTalk: 'The bot says a word',
  settingBotTalkHint:
    'What the bot says shows beside its name: when the game starts, when a big piece falls, at a check and at the end.',

  botLines: {
    greet: ['Have a good game.', 'After you... or before, as the board says.', 'Shall we?'],
    check: ['Check!', 'Your king is in the open.', 'Mind your king.'],
    checked: ['Oh, a check.', 'Well played.', 'Let me step aside.'],
    take: ['I will have this one.', 'Thank you.', 'One piece for me.'],
    taken: ['Ouch.', 'I did not see that.', 'That hurt.'],
    won: ['Good game. Another?', 'I was luckier this time.'],
    lost: ['You played well.', 'Well done, I give up.'],
    drawn: ['A draw. Evenly matched.', 'Neither of us gave way.'],
  },

  welcomeTitle: 'Here for the first time?',
  welcomeHint: 'Say how well you play and the bot is set to match. It can be changed any time in the New game form.',
  welcomeAnswers: {
    new: 'Never played: to the lessons',
    some: 'I know the rules: an easy bot',
    good: 'I play well: a hard bot',
  },
  welcomeSkip: 'Skip',

  reviewBrilliant: 'Brilliant',
  reviewGreat: 'Great',
  reviewMiss: 'Missed',
  reviewPhases: { opening: 'Opening', middlegame: 'Middlegame', endgame: 'Endgame' },
  reviewKeyBack: 'Previous key move',
  reviewKeyOn: 'Next key move',

  feedbackTurn: (move: string, verdict: string) => `${move}: ${verdict}.`,
  feedbackBetter: (best: string) => `Better was ${best}.`,
  feedbackTakeback: 'Take it back',
  levelFit: 'The level that fits me',
  levelFitHint: (rating: number) => `The level whose Elo is nearest to your rating in this kind of chess (${rating}).`,
  crownsHint:
    'Crowns for beating this level: 3 without a hint or a move taken back, 2 with at most 3 of them, 1 for any other win.',
  crownsWon: (count: number) => `${count}/3 crowns`,

  statsBestStreak: 'Longest run of wins against bots',
  statsDays: 'Days played in a row',
  statsBestWin: (opponent: string, title: string, rating: number) =>
    `Best win: ${opponent}, ${title} (Elo ≈ ${rating}).`,
  statsBySeat: 'By who moved first',
  statsSeats: { first: 'Moving first', second: 'Moving second', other: 'A third or fourth seat' },
  statsByOpening: 'By opening',
  statsCrowns: 'Bots beaten',
  statsBots: 'Bots',
  statsNoneListed: 'No game passes the filter.',
  statsFilters: { game: 'Any kind of chess', result: 'Any result', seat: 'Any seat', opponent: 'Any opponent' },

  puzzlesReport: 'Review',
  rushStreak: 'Streak',
  rushStreakHint: 'No clock, harder each time, over at the first mistake; one puzzle may be skipped.',
  rushSkip: (left: number) => `Skip this one (${left} left)`,
  reportIntro: 'Choose "Solve again" or a theme on the side.',
  reportRetry: (count: number) => `Solve again what went wrong (${count})`,
  reportRetryHint:
    'A rated puzzle that went wrong stays here until it is solved at the first try. Solving again is not rated.',
  reportTrain: (theme: string) => `Train the weakest theme: ${theme}`,
  reportEmpty: 'Nothing to show yet: solve a few rated puzzles first.',
  reportSolved: 'Right',
  dailyHearts: (left: number) => (left === 1 ? '1 heart left' : `${left} hearts left`),
  dailyHeartsHint: 'A wrong move or a look at the hint costs a heart. Without hearts the day is lost.',
  dailySolved: (hearts: number) => (hearts === 1 ? 'Solved, 1 heart left.' : `Solved, ${hearts} hearts left.`),
  dailyLost: 'No hearts left: not today. The solution can still be seen; a new puzzle comes tomorrow.',
  dailyMonth: 'The days of this month',
  dailyWeekdays: ['Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa', 'Su'],
};

export const EXTRA_STRINGS: Record<'vi' | 'en', ExtraStrings> = { vi, en };
