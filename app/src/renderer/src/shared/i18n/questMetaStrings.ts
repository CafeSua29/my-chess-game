// The strings of what roadmap 60 added to the adventure: levels and curses, perks bought with
// shards, the missions of the day, the list of past runs, and what the new modes say about their
// battles. The names and texts of curses, perks and missions come from `data/quest`.

const vi = {
  questTabModes: 'Chế độ',
  questTabPerks: 'Thiên phú',
  questTabMissions: 'Nhiệm vụ',
  questTabHistory: 'Lịch sử',
  questTabs: 'Các phần của Phiêu lưu',
  questShards: (shards: number) => `${shards} mảnh`,
  questShardsTitle: 'Mảnh tinh thể: nhận sau mỗi hành trình (10 điểm một mảnh) và từ nhiệm vụ, dùng để mua thiên phú',

  questChooseLevel: 'Cấp độ thử thách',
  questLevelName: (level: number) => (level === 0 ? 'Thường' : `Cấp ${level}`),
  questLevelHeat: (heat: number) => `Điểm +${heat}%`,
  questLevelLocked: (level: number) => `Thắng cấp ${level - 1} của chế độ này để mở cấp ${level}.`,
  questLevelPlain: 'Không có lời nguyền nào.',
  questLevelNote: 'Cấp càng cao càng nhiều lời nguyền, điểm và số mảnh nhận về cũng cao hơn.',
  questPerksBrought: (count: number) => `Mang theo ${count} thiên phú đã mua.`,
  questCalendarNote: 'Hành trình theo lịch giống nhau cho mọi người: không chọn cấp độ, không mang thiên phú.',
  questWeeklyNote: 'Tuần này ai cũng gặp cùng một hành trình.',
  questCursesDrawn: (count: number) => `${count} lời nguyền được bốc sẵn cho tuần này.`,
  questDeadlineNote: (turns: number) => `Mỗi trận phải thắng trong ${turns} lượt.`,
  questHordeNote: 'Kẻ địch nào cũng kéo tới ba hàng quân.',
  questRosterNote: (cap: number) => `Đội quân không quá ${cap} quân, tính cả thủ lĩnh.`,
  questAutoNote: 'Vào trận, quân của bạn tự đánh: bạn chỉ tuyển quân và xếp đội hình.',
  questTwistsNote: (names: string[]) => `Mỗi trận bốc một luật: ${names.join(', ')}.`,
  questLeagueNote: 'Thua một vòng không mất mạng; đứng đầu bảng sau vòng cuối là vô địch.',
  questStakesNote: 'Trước mỗi trận được nâng cược tới hai lần.',

  questDeadline: (turns: number) => `Phải ăn thủ lĩnh của địch trong ${turns} lượt: hết lượt là thua trận.`,
  questTwist: (name: string) => `Luật của trận: ${name}`,
  questStake: (stake: number) => (stake === 0 ? 'Chưa nâng cược' : `Đã nâng cược ${stake} lần`),
  questStakeNote:
    'Mỗi lần nâng cược, kẻ địch được bốc lại và mạnh hơn; thắng thì thêm vàng, chiến lợi phẩm tốt hơn, và ở mức cao nhất thêm một di vật để chọn.',
  questRaise: 'Nâng cược',
  questAutoBattle: 'Trận này quân của bạn tự đánh, bạn chỉ xem. Xếp lại đội hình trước khi bấm.',
  questWatchBattle: 'Xem trận',
  questWatchResume: 'Xem tiếp',
  questOwnArmy: 'Đội quân của bạn',
  questTable: 'Bảng xếp hạng',
  questTableTeam: 'Đội',
  questTableYou: 'Bạn',
  questTableWon: 'T',
  questTableDrawn: 'H',
  questTableLost: 'B',
  questTablePoints: 'Điểm',
  questRound: (round: number, rounds: number) => `Vòng ${round}/${rounds}`,
  questCurses: 'Lời nguyền',
  questPerks: 'Thiên phú',
  questShardsGained: (shards: number) => `Hành trình này để lại ${shards} mảnh tinh thể.`,
  questArmyCap: (cap: number) => `tối đa ${cap}`,

  questPerksIntro:
    'Thiên phú mua một lần bằng mảnh tinh thể và đi cùng mọi hành trình sau đó, trừ các hành trình theo lịch (hằng ngày, hằng tuần).',
  questPerkBuy: (cost: number) => `Mua · ${cost} mảnh`,
  questPerkOwned: 'Đã có',
  questMissionsIntro:
    'Mỗi ngày có ba nhiệm vụ, tính trên các hành trình kết thúc trong ngày. Xong thì bấm nhận mảnh tinh thể.',
  questMissionClaim: (shards: number) => `Nhận ${shards} mảnh`,
  questMissionClaimed: 'Đã nhận',
  questMissionReward: (shards: number) => `Thưởng ${shards} mảnh`,
  questHistoryEmpty: 'Chưa có hành trình nào kết thúc.',
  questHistoryIntro: (count: number) => `${count} hành trình gần nhất.`,
  questHistoryDate: 'Ngày',
  questHistoryMode: 'Chế độ',
  questHistoryResult: 'Kết quả',
  questHistoryScore: 'Điểm',
  questHistoryWon: 'Thắng',
  questHistoryLost: 'Thua',
  questHistoryBattles: (battles: number, bosses: number) => `${battles} trận, ${bosses} trùm`,
};

type QuestMetaStrings = typeof vi;

const en: QuestMetaStrings = {
  questTabModes: 'Modes',
  questTabPerks: 'Perks',
  questTabMissions: 'Missions',
  questTabHistory: 'History',
  questTabs: 'The parts of the adventure',
  questShards: (shards: number) => (shards === 1 ? '1 shard' : `${shards} shards`),
  questShardsTitle: 'Shards: left by every run (one for 10 points) and by missions, spent on perks',

  questChooseLevel: 'Challenge level',
  questLevelName: (level: number) => (level === 0 ? 'Plain' : `Level ${level}`),
  questLevelHeat: (heat: number) => `Score +${heat}%`,
  questLevelLocked: (level: number) => `Win level ${level - 1} of this mode to open level ${level}.`,
  questLevelPlain: 'No curses.',
  questLevelNote: 'A higher level bears more curses, and brings a higher score and more shards.',
  questPerksBrought: (count: number) =>
    count === 1 ? 'You bring the 1 perk you bought.' : `You bring the ${count} perks you bought.`,
  questCalendarNote: 'A run of the calendar is the same for everybody: no level is chosen and no perk is brought.',
  questWeeklyNote: 'Everybody meets the same run this week.',
  questCursesDrawn: (count: number) => `${count} curses were drawn for this week.`,
  questDeadlineNote: (turns: number) => `Every battle is to be won within ${turns} turns.`,
  questHordeNote: 'Every enemy comes three ranks deep.',
  questRosterNote: (cap: number) => `The army never has more than ${cap} units, its leader too.`,
  questAutoNote: 'In battle your army plays by itself: you only enlist units and place them.',
  questTwistsNote: (names: string[]) => `Every battle draws a rule: ${names.join(', ')}.`,
  questLeagueNote: 'A round lost costs no life; lead the table after the last round and you are champion.',
  questStakesNote: 'Before each battle the stake may be raised, twice at most.',

  questDeadline: (turns: number) =>
    `Take the enemy leader within ${turns} turns: when they run out, the battle is lost.`,
  questTwist: (name: string) => `The rule of this battle: ${name}`,
  questStake: (stake: number) =>
    stake === 0
      ? 'The stake is not raised'
      : stake === 1
        ? 'The stake was raised once'
        : `The stake was raised ${stake} times`,
  questStakeNote:
    'Each raise draws the enemy anew, and stronger; a win then brings more gold and better spoils, and at the highest stake one more relic to choose.',
  questRaise: 'Raise the stake',
  questAutoBattle: 'Your army fights this battle by itself and you watch. Place your units before you start.',
  questWatchBattle: 'Watch the battle',
  questWatchResume: 'Watch on',
  questOwnArmy: 'Your army',
  questTable: 'Table',
  questTableTeam: 'Team',
  questTableYou: 'You',
  questTableWon: 'W',
  questTableDrawn: 'D',
  questTableLost: 'L',
  questTablePoints: 'Pts',
  questRound: (round: number, rounds: number) => `Round ${round}/${rounds}`,
  questCurses: 'Curses',
  questPerks: 'Perks',
  questShardsGained: (shards: number) =>
    shards === 1 ? 'This run leaves you 1 shard.' : `This run leaves you ${shards} shards.`,
  questArmyCap: (cap: number) => `${cap} at most`,

  questPerksIntro:
    'A perk is bought once with shards and comes along on every run after that, except the runs of the calendar (daily and weekly).',
  questPerkBuy: (cost: number) => `Buy · ${cost} shards`,
  questPerkOwned: 'Owned',
  questMissionsIntro:
    'Three missions a day, counted over the runs that end that day. When one is done, press it to take the shards.',
  questMissionClaim: (shards: number) => `Take ${shards} shards`,
  questMissionClaimed: 'Taken',
  questMissionReward: (shards: number) => `Reward: ${shards} shards`,
  questHistoryEmpty: 'No run has ended yet.',
  questHistoryIntro: (count: number) => (count === 1 ? 'The last run.' : `The last ${count} runs.`),
  questHistoryDate: 'Date',
  questHistoryMode: 'Mode',
  questHistoryResult: 'Result',
  questHistoryScore: 'Score',
  questHistoryWon: 'Won',
  questHistoryLost: 'Lost',
  questHistoryBattles: (battles: number, bosses: number) =>
    `${battles} ${battles === 1 ? 'battle' : 'battles'}, ${bosses} ${bosses === 1 ? 'boss' : 'bosses'}`,
};

export const QUEST_META_STRINGS: Record<'vi' | 'en', QuestMetaStrings> = { vi, en };
