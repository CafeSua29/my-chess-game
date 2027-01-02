// The strings of the adventure (roadmap 51): runs against the bots, with relics, potions and gear.
// The names and texts of the modes, relics, potions, gear, events, enemies and arenas come from
// `data/quest`; here is what the pages say around them. `strings.ts` puts them into its two
// dictionaries.

import type { QuestBan, QuestLoot, QuestNodeKind } from '../../../../shared/protocol/index';

type Pair = readonly [name: string, note: string];
/** The shelves of the collection (`features/quest/collection.ts`). */
type Shelf = 'relics' | 'potions' | 'gear' | 'marks' | 'medals' | 'foes';

const vi = {
  questTitle: 'Phiêu lưu',
  questIntro:
    'Mỗi hành trình là một chuỗi trận cờ với máy. Đội quân của bạn đi cùng bạn từ trận này sang trận khác: thắng thì thêm quân, di vật, thuốc và trang bị; thua thì mất mạng. Ăn được thủ lĩnh của địch là thắng trận.',
  questLoading: 'Đang mở hành trình…',
  questModes: 'Cách chơi',
  questChooseArmy: 'Chọn đạo quân',
  questBegin: 'Bắt đầu hành trình',
  questReplaces: 'Hành trình đang dở sẽ bị bỏ khi bạn bắt đầu hành trình mới.',
  questSeedLabel: 'Mã hành trình',
  questSeedPlaceholder: 'ngẫu nhiên',
  questSeedHint:
    'Để trống thì bốc ngẫu nhiên. Cùng mã, cùng chế độ, đội quân, bậc và thiên phú thì ra đúng hành trình đó: chép mã để chơi lại hay đưa cho bạn bè.',
  questSeedBad: 'Mã là một số nguyên từ 0 tới 4294967295.',
  questSeedOf: (seed: number) => `Mã ${seed}`,
  questBackToRun: 'Quay lại hành trình đang dở',
  questBackToEnd: 'Quay lại',
  questRecord: (best: number, wins: number, runs: number) => `Kỷ lục ${best} điểm · thắng ${wins}/${runs} lần`,
  questRecordFar: (best: number, far: number, runs: number) =>
    `Kỷ lục ${best} điểm · xa nhất ${far} bước · ${runs} lượt`,
  questEndless: 'Vô tận',
  questChooseLength: 'Đi tới đâu',
  questLengthActs: 'Tới trùm cuối',
  questLengthActsNote: (acts: number) =>
    acts === 1 ? 'Hạ trùm cuối là thắng hành trình.' : `Hạ trùm của hồi ${acts} là thắng hành trình.`,
  questLengthEndlessNote:
    'Không có hồi cuối: hạ trùm cuối thì đi tiếp, địch mạnh dần, tới khi bạn hết mạng. Kỷ lục tính riêng.',
  questStartsWith: (names: string[]) => `Mang theo: ${names.join(', ')}`,
  questModeLives: (lives: number) => `${lives} mạng`,
  questDailyNote: 'Hôm nay ai cũng gặp cùng một hành trình.',
  questDraftNote: (picks: number) => `Trước trận đầu, chọn thêm ${picks} lần một trong ba quân.`,
  questCasualties: {
    none: 'Quân bị ăn trở lại ngay trận sau.',
    wound: 'Quân bị ăn trong trận thắng phải nghỉ trận kế tiếp.',
    death: 'Quân bị ăn là mất hẳn.',
  } as Record<'none' | 'wound' | 'death', string>,

  questActOf: (act: number, acts: number) => `Hồi ${act}/${acts} ·`,
  questAct: (act: number) => `Hồi ${act} ·`,
  questFloor: (floor: number) => `Bước ${floor}`,
  questLives: (lives: number, most: number) => `Mạng: ${lives}/${most}`,
  questGold: 'Vàng',
  questScoreTitle: 'Điểm của hành trình',
  questAbandon: 'Bỏ hành trình',
  questAbandonAsk: 'Bỏ hành trình này?',
  questAbandonYes: 'Bỏ',
  questAbandonNo: 'Không',
  questMap: 'Đường đi',
  questNotes: 'Vừa xảy ra',
  questCancel: 'Thôi',

  questNodeName: {
    battle: 'Trận đánh',
    elite: 'Trận tinh nhuệ',
    boss: 'Trùm',
    shop: 'Cửa hàng',
    camp: 'Trại nghỉ',
    event: 'Sự kiện',
    treasure: 'Kho báu',
    trial: 'Thử thách',
    puzzle: 'Cờ thế',
  } as Record<QuestNodeKind, string>,
  questChooseStep: 'Chọn bước tiếp theo',
  questChooseStepHint: 'Bấm vào một bước đang sáng trên đường đi bên dưới.',

  questEnemyPieces: 'Các loại quân của địch',
  questEnemyHint:
    'Bạn biết địch mang những loại quân nào, không biết bao nhiêu và đứng ở đâu. Bấm một quân để xem nó đi thế nào.',
  questBotLevel: (level: number) => (level === 0 ? 'Máy đi theo lợi trước mắt.' : `Máy tính trước, mức ${level}.`),
  questSurvive: (turns: number) => `Trụ đủ ${turns} lượt là thắng; ăn được thủ lĩnh địch cũng thắng.`,
  questTakeLeader: 'Ăn thủ lĩnh của địch là thắng. Mất thủ lĩnh của mình là thua.',
  questTries: (tries: number) => `Đã thua trận này ${tries} lần.`,
  questStartBattle: 'Vào trận',
  questResumeBattle: 'Tiếp tục trận',
  questFormationHint: 'Trước khi vào trận, bạn xếp lại đội hình ở mục Đội quân được.',

  questRewardTitle: 'Chiến lợi phẩm',
  questGoldGained: (gold: number) => `Nhận ${gold} vàng.`,
  questGroupChoose: 'Chọn một:',
  questGroupTaken: 'Đã chọn.',
  questGoOn: 'Đi tiếp',
  questLeave: 'Rời đi',
  questShopHint: 'Mỗi món chỉ có một. Trang bị, dấu ấn và huân chương thì chọn luôn quân nhận nó.',
  questCampHint: 'Chỉ làm được một việc ở mỗi trại.',
  questCampOption: {
    rest: ['Nghỉ ngơi', 'Hồi một mạng và chữa mọi quân bị thương.'],
    train: ['Luyện quân', 'Một quân trở thành quân mạnh hơn, chọn một trong ba.'],
    brew: ['Pha thuốc', 'Nhận một lọ thuốc ngẫu nhiên.'],
    muster: ['Chiêu mộ', 'Một lính mới vào đội.'],
  } as Record<string, Pair>,
  questChooseTrainee: 'Chọn quân để luyện trong đội hình.',
  questChooseWearer: (gear: string) => `Chọn quân mặc ${gear} trong đội hình.`,
  questUpgradeTitle: (piece: string) => `${piece} trở thành`,
  questKeepAsIs: 'Giữ nguyên',

  questWon: 'Hành trình thành công!',
  questLost: 'Hành trình kết thúc',
  questScore: (score: number) => `${score} điểm`,
  questStatSteps: (steps: number) => `Đã đi ${steps} bước.`,
  questStatBattles: (battles: number, elites: number, bosses: number) =>
    `Thắng ${battles} trận, trong đó ${elites} trận tinh nhuệ và ${bosses} trùm.`,
  questStatLost: (lost: number) => `${lost} lượt quân bị ăn trong các trận thắng.`,
  questStatGold: (gold: number) => `Kiếm được ${gold} vàng.`,
  questBest: (best: number) => `Kỷ lục của cách chơi này: ${best} điểm.`,
  questFar: (steps: number) => `Đi xa nhất: ${steps} bước.`,
  questNewRun: 'Hành trình mới',

  questArmy: 'Đội quân',
  questArmyWorth: (units: number, worth: string) => `${units}/16 quân · ${worth} điểm`,
  questArmyHint: (casualties: string) => `Bấm một quân rồi bấm một ô để đổi chỗ đứng lúc vào trận. ${casualties}`,
  questArmyLocked: 'Đang trong trận: đội hình giữ nguyên tới khi trận xong.',
  questMoveHint: 'Bấm một ô khác để đưa quân này tới đó.',
  questSeePiece: 'Xem quân',
  questDismiss: 'Cho rời đội',
  questWounded: 'bị thương',
  questWoundedNote: 'Bị thương: nghỉ trận kế tiếp.',
  questWears: (gear: string) => `Mặc: ${gear}`,
  questUnitNote: (cost: string, front: boolean) => `${cost} điểm · ${front ? 'đứng hàng trước' : 'đứng hàng sau'}`,

  questPotions: 'Thuốc',
  questNoPotions: 'Chưa có lọ nào.',
  questPotionsHint: 'Trong trận, dùng một lọ thuốc thay cho một nước đi.',
  questDiscard: 'Bỏ lọ thuốc này',
  questRelics: 'Di vật',
  questNoRelics: 'Chưa có di vật nào.',
  questLootKind: {
    unit: 'Quân',
    relic: 'Di vật',
    potion: 'Thuốc',
    gear: 'Trang bị',
    gold: 'Vàng',
    life: 'Mạng',
    mark: 'Dấu ấn',
    medal: 'Huân chương',
  } as Record<QuestLoot['kind'], string>,
  questGoldAmount: (gold: number) => `${gold} vàng`,
  questLifeLoot: 'Một mạng',
  questLifeLootNote: 'Hồi một mạng đã mất.',

  // ---------- roadmap 57 ----------
  questEnemyPotions: 'Địch mang thuốc, và tự chọn lúc dùng:',
  questEnemyRules: (name: string) => `Luật của trùm: ${name}`,
  questThreeSides:
    'Ba đạo quân: hai phe địch cũng đánh lẫn nhau. Mất thủ lĩnh là thua; không ai mang thuốc vào trận này.',
  questThreeRanks: 'Địch đông: quân của chúng đứng ba hàng.',
  questBoardSize: (width: number, height: number) => `Bàn ${width}×${height}.`,
  questContinue: 'Đi tiếp vô tận',
  questContinueNote: 'Giữ nguyên đội quân, di vật và điểm; địch mạnh dần, tới khi bạn hết mạng.',
  questMerge: (piece: string) => `Ghép 3 ${piece}`,
  questMergeHint: 'Ba quân cùng loại ghép thành một quân mạnh hơn; trang bị của hai quân kia mất theo.',
  questMergeNote: 'Ba quân cùng loại ghép được thành một quân mạnh hơn.',
  questLocked: 'Chưa mở',
  questUnlockWins: (count: number, mode: string) =>
    mode ? `Mở khi thắng ${count} hành trình ${mode}.` : `Mở khi thắng ${count} hành trình.`,
  questUnlockBosses: (count: number) => `Mở khi hạ ${count} trùm, cộng mọi hành trình.`,
  questUnlockSteps: (count: number) => `Mở khi đi được ${count} bước trong một hành trình.`,
  questUnlockSoFar: (done: number, count: number) => `(${done}/${count})`,

  // ---------- roadmap 63: trials, puzzles, tonics, marks ----------
  questTrialGoal: {
    take: (count: number) => `Ăn ${count} quân của địch.`,
    worth: (points: string) => `Ăn số quân địch đáng từ ${points} điểm trở lên.`,
    hunt: (piece: string) => `Ăn quân ${piece} của địch.`,
    hold: (losses: number) =>
      losses === 0 ? 'Trụ tới hết hạn mà không mất quân nào.' : `Trụ tới hết hạn mà mất không quá ${losses} quân.`,
    slay: () => 'Ăn thủ lĩnh của địch.',
  },
  questTrialTurns: (turns: number) => `Hạn: ${turns} lượt của mỗi bên. Đạt mục tiêu là trận dừng ngay.`,
  questTrialGold: (gold: number) => `Đạt thì nhận ${gold} vàng, có khi thêm một món để chọn.`,
  questTrialSafe: 'Đây là buổi tập: không đạt thì không mất mạng, quân ngã trong trận trở lại sau trận.',
  questTrialQuarry: 'Quân phải săn',
  questTrialStart: 'Vào thử thách',
  questTrialBadge: (name: string, goal: string) => `Thử thách "${name}": ${goal}`,
  questTrialTurn: (turn: number, turns: number) => `Lượt ${turn}/${turns}`,
  questPuzzleIntro: (gold: number) => `Giải thế cờ này để nhận ${gold} vàng, có khi thêm một món để chọn.`,
  questPuzzleTries: (left: number) =>
    left > 0 ? `Còn được đi sai ${left} nước.` : 'Đi sai một nước nữa là thế cờ khép lại.',
  questPuzzleSafe: 'Không giải được thì không mất gì: bạn đi tiếp tay trắng.',
  questPuzzleSkip: 'Bỏ qua thế cờ',
  questStatSide: (trials: number, puzzles: number) => `Đạt ${trials} thử thách, giải ${puzzles} thế cờ.`,
  questDrink: 'Uống',
  questDrinkTitle: 'Uống ngay lọ này',
  questTonicsHint: 'Lọ có nút Uống là thuốc dùng trên đường đi, không mang vào trận.',
  questChooseBearer: (mark: string) => `Chọn quân nhận dấu ấn ${mark} trong đội hình.`,
  questBears: (mark: string) => `Dấu ấn: ${mark}`,
  questHasteStatus: (left: number) =>
    `Thần tốc: đi thêm ${left} nước nữa, bằng quân nào cũng được. Trong lượt này không ăn được quân chủ của địch.`,

  // ---------- in a battle ----------
  questSatchel: 'Thuốc',
  questSatchelHint: 'Bấm một lọ rồi bấm ô muốn dùng. Dùng thuốc thay cho một nước đi.',
  questUsing: (item: string) => `Chọn ô để dùng ${item}.`,
  questNoTarget: 'Lúc này không có ô nào dùng được lọ này.',
  questBattleBadge: 'Trận của hành trình',
  questBackToRun2: 'Về hành trình',
  questBattleWon: 'Thắng trận! Về hành trình để nhận chiến lợi phẩm.',
  questBattleLost: 'Thua trận: mất một mạng.',
  questBattleDrawn: 'Trận hòa.',

  // ---------- roadmap 67: medals, what an enemy forbids, detours, the shop, the collection ----------
  questChooseDecorated: (medal: string) => `Chọn quân nhận huân chương ${medal} trong đội hình.`,
  questMedalOf: (medal: string) => `Huân chương: ${medal}`,
  questFadesIn: (battles: number) => `Dấu ấn phai sau ${battles} trận thắng nữa.`,
  questTrainsIn: (battles: number) => `Tự luyện lên sau ${battles} trận thắng nữa.`,
  questAlliesOf: (names: string) => `Kết minh: ${names}`,
  questCoupons: (count: number) => `${count} phiếu`,
  questCouponsTitle: 'Món mua kế tiếp ở cửa hàng không mất vàng.',
  questPledged: (gold: number) => `+${gold} sau trùm`,
  questPledgedTitle: 'Vàng được hứa: nhận sau khi hạ trùm kế tiếp.',

  questBansTitle: 'Cấm chế của kẻ địch',
  questBan: {
    potions: 'Không mang thuốc vào trận này; thuốc ở lại với hành trình.',
    gear: 'Quân của bạn ra trận không có trang bị.',
    marks: 'Quân của bạn ra trận không có dấu ấn.',
    blessings: 'Di vật không ban sức cho quân nào trong trận này.',
    tiers: 'Mốc tộc hệ của đội bạn không kích.',
    takebacks: 'Không được đi lại nước nào.',
  } as Record<QuestBan, string>,

  questDetourTitle: (name: string) => `Lối vòng: ${name}`,
  questDetourNote: 'Đi lối vòng là bỏ qua trận này: không vàng, không chiến lợi phẩm của trận, chỉ nhận món trên.',
  questDetourTake: 'Đi lối vòng',
  questStatDetours: (count: number) => `Đi ${count} lối vòng.`,

  questRestock: (price: number) => (price === 0 ? 'Đổi hàng · miễn phí' : `Đổi hàng · ${price} vàng`),
  questRestockNote: 'Cửa hàng bày lại toàn bộ hàng. Mỗi lần đổi trong cùng một cửa hàng đắt hơn lần trước.',
  questCouponNote: (count: number) => `Bạn có ${count} phiếu: món mua kế tiếp không mất vàng.`,
  questSell: (gold: number) => `Bán · ${gold}`,
  questSellTitle: 'Bán lọ thuốc này cho cửa hàng',

  questTabCollection: 'Bộ sưu tập',
  questCollectionIntro:
    'Mọi thứ một hành trình có thể mang lại. Món bạn chưa gặp lần nào hiện mờ; gặp nó trong một hành trình là nó sáng lên.',
  questShelfName: {
    relics: 'Di vật',
    potions: 'Thuốc',
    gear: 'Trang bị',
    marks: 'Dấu ấn',
    medals: 'Huân chương',
    foes: 'Kẻ địch',
  } as Record<Shelf, string>,
  questShelfCount: (seen: number, all: number) => `đã gặp ${seen}/${all}`,
};

type QuestStrings = typeof vi;

const en: QuestStrings = {
  questTitle: 'Adventure',
  questIntro:
    'A run is a chain of chess battles against the bots. Your army goes with you from one battle to the next: a win brings units, relics, potions and gear; a loss costs a life. Taking the enemy leader wins a battle.',
  questLoading: 'Opening the run…',
  questModes: 'Ways to play',
  questChooseArmy: 'Choose your army',
  questBegin: 'Begin the run',
  questReplaces: 'The run in progress is given up when you begin a new one.',
  questSeedLabel: 'Run seed',
  questSeedPlaceholder: 'random',
  questSeedHint:
    'Leave it empty for a random run. The same seed with the same mode, army, level and perks gives the same run: note it down to play it again or to hand it to a friend.',
  questSeedBad: 'A seed is a whole number from 0 to 4294967295.',
  questSeedOf: (seed: number) => `Seed ${seed}`,
  questBackToRun: 'Back to the run in progress',
  questBackToEnd: 'Back',
  questRecord: (best: number, wins: number, runs: number) => `Best ${best} points · won ${wins} of ${runs}`,
  questRecordFar: (best: number, far: number, runs: number) =>
    `Best ${best} points · furthest ${far} steps · ${runs === 1 ? '1 run' : `${runs} runs`}`,
  questEndless: 'Endless',
  questChooseLength: 'How far to go',
  questLengthActs: 'To the last boss',
  questLengthActsNote: (acts: number) =>
    acts === 1 ? 'Beat the last boss and the run is won.' : `Beat the boss of act ${acts} and the run is won.`,
  questLengthEndlessNote:
    'No last act: past the last boss the run goes on, the enemies growing stronger, until your last life is lost. It has records of its own.',
  questStartsWith: (names: string[]) => `Brings: ${names.join(', ')}`,
  questModeLives: (lives: number) => (lives === 1 ? '1 life' : `${lives} lives`),
  questDailyNote: 'Everybody meets the same run today.',
  questDraftNote: (picks: number) => `Before the first battle you choose one of three units, ${picks} times.`,
  questCasualties: {
    none: 'Units taken are back for the next battle.',
    wound: 'Units taken in a battle you win sit out the next one.',
    death: 'Units taken are gone for good.',
  },

  questActOf: (act: number, acts: number) => `Act ${act} of ${acts} ·`,
  questAct: (act: number) => `Act ${act} ·`,
  questFloor: (floor: number) => `Step ${floor}`,
  questLives: (lives: number, most: number) => `Lives: ${lives}/${most}`,
  questGold: 'Gold',
  questScoreTitle: 'Score of the run',
  questAbandon: 'Give up the run',
  questAbandonAsk: 'Give this run up?',
  questAbandonYes: 'Give up',
  questAbandonNo: 'No',
  questMap: 'The way',
  questNotes: 'What just happened',
  questCancel: 'Cancel',

  questNodeName: {
    battle: 'Battle',
    elite: 'Elite battle',
    boss: 'Boss',
    shop: 'Shop',
    camp: 'Camp',
    event: 'Event',
    treasure: 'Treasure',
    trial: 'Trial',
    puzzle: 'Puzzle',
  },
  questChooseStep: 'Choose the next step',
  questChooseStepHint: 'Press one of the lit steps of the way below.',

  questEnemyPieces: 'The kinds of pieces the enemy brings',
  questEnemyHint:
    'You know which kinds of pieces the enemy brings, not how many nor where they stand. Press a piece to see how it moves.',
  questBotLevel: (level: number) =>
    level === 0 ? 'The bot plays for what it can take at once.' : `The bot looks ahead, level ${level}.`,
  questSurvive: (turns: number) => `Last ${turns} turns and you win; taking the enemy leader wins too.`,
  questTakeLeader: 'Take the enemy leader to win. Lose yours and the battle is lost.',
  questTries: (tries: number) => (tries === 1 ? 'You lost this battle once.' : `You lost this battle ${tries} times.`),
  questStartBattle: 'Fight',
  questResumeBattle: 'Go on with the battle',
  questFormationHint: 'Before the battle you may arrange your army under Army.',

  questRewardTitle: 'Spoils',
  questGoldGained: (gold: number) => `${gold} gold gained.`,
  questGroupChoose: 'Choose one:',
  questGroupTaken: 'Chosen.',
  questGoOn: 'Go on',
  questLeave: 'Leave',
  questShopHint: 'There is one of each. For gear, marks and medals you choose the unit that takes it.',
  questCampHint: 'A camp lets you do one thing.',
  questCampOption: {
    rest: ['Rest', 'A life comes back and the wounded are fit again.'],
    train: ['Train', 'A unit becomes a stronger one, one of three.'],
    brew: ['Brew', 'A random potion.'],
    muster: ['Muster', 'A new soldier joins the army.'],
  },
  questChooseTrainee: 'Choose the unit to train in the formation.',
  questChooseWearer: (gear: string) => `Choose the unit that wears ${gear} in the formation.`,
  questUpgradeTitle: (piece: string) => `${piece} becomes`,
  questKeepAsIs: 'Keep it as it is',

  questWon: 'The run is won!',
  questLost: 'The run is over',
  questScore: (score: number) => `${score} points`,
  questStatSteps: (steps: number) => `${steps} steps taken.`,
  questStatBattles: (battles: number, elites: number, bosses: number) =>
    `${battles} battles won, ${elites} of them elite and ${bosses} against bosses.`,
  questStatLost: (lost: number) => `${lost} units taken in battles you won.`,
  questStatGold: (gold: number) => `${gold} gold earned.`,
  questBest: (best: number) => `Best of this way to play: ${best} points.`,
  questFar: (steps: number) => `Furthest: ${steps} steps.`,
  questNewRun: 'New run',

  questArmy: 'Army',
  questArmyWorth: (units: number, worth: string) => `${units}/16 units · ${worth} points`,
  questArmyHint: (casualties: string) =>
    `Press a unit, then a square, to change where it stands when a battle starts. ${casualties}`,
  questArmyLocked: 'In a battle: the formation stays as it is until the battle is over.',
  questMoveHint: 'Press another square to put this unit there.',
  questSeePiece: 'See the piece',
  questDismiss: 'Dismiss',
  questWounded: 'wounded',
  questWoundedNote: 'Wounded: sits out the next battle.',
  questWears: (gear: string) => `Wears: ${gear}`,
  questUnitNote: (cost: string, front: boolean) => `${cost} points · ${front ? 'front rank' : 'back rank'}`,

  questPotions: 'Potions',
  questNoPotions: 'None yet.',
  questPotionsHint: 'In a battle, using a potion takes the place of a move.',
  questDiscard: 'Throw this potion away',
  questRelics: 'Relics',
  questNoRelics: 'None yet.',
  questLootKind: {
    unit: 'Unit',
    relic: 'Relic',
    potion: 'Potion',
    gear: 'Gear',
    gold: 'Gold',
    life: 'Life',
    mark: 'Mark',
    medal: 'Medal',
  },
  questGoldAmount: (gold: number) => `${gold} gold`,
  questLifeLoot: 'A life',
  questLifeLootNote: 'A lost life comes back.',

  // ---------- roadmap 57 ----------
  questEnemyPotions: 'The enemy carries potions, and uses them when it likes:',
  questEnemyRules: (name: string) => `The rules of this boss: ${name}`,
  questThreeSides:
    'Three armies: the two enemies fight each other too. Lose your leader and you lose; nobody takes potions into this battle.',
  questThreeRanks: 'A horde: its pieces stand on three ranks.',
  questBoardSize: (width: number, height: number) => `A ${width}×${height} board.`,
  questContinue: 'Go on without an end',
  questContinueNote: 'You keep your army, relics and score; the enemies grow stronger until your lives run out.',
  questMerge: (piece: string) => `Merge 3 × ${piece}`,
  questMergeHint: 'Three units of a kind merge into one stronger piece; the gear of the other two is lost.',
  questMergeNote: 'Three units of a kind can be merged into one stronger piece.',
  questLocked: 'Locked',
  questUnlockWins: (count: number, mode: string) =>
    mode ? `Opens once you have won ${count} run(s) of ${mode}.` : `Opens once you have won ${count} run(s).`,
  questUnlockBosses: (count: number) => `Opens once you have beaten ${count} bosses, over all runs.`,
  questUnlockSteps: (count: number) => `Opens once you have taken ${count} steps in one run.`,
  questUnlockSoFar: (done: number, count: number) => `(${done}/${count})`,

  questTrialGoal: {
    take: (count: number) => `Take ${count} enemy pieces.`,
    worth: (points: string) => `Take enemy pieces worth ${points} points or more.`,
    hunt: (piece: string) => `Take the enemy ${piece}.`,
    hold: (losses: number) =>
      losses === 0
        ? 'Last until the turns run out without losing a unit.'
        : `Last until the turns run out, losing no more than ${losses}.`,
    slay: () => 'Take the enemy leader.',
  },
  questTrialTurns: (turns: number) => `${turns} turns for each side. The battle stops as soon as the goal is met.`,
  questTrialGold: (gold: number) => `Meeting it pays ${gold} gold, and sometimes something to choose.`,
  questTrialSafe: 'This is an exercise: failing costs no life, and units that fall are back after it.',
  questTrialQuarry: 'The piece to hunt',
  questTrialStart: 'Begin the trial',
  questTrialBadge: (name: string, goal: string) => `Trial "${name}": ${goal}`,
  questTrialTurn: (turn: number, turns: number) => `Turn ${turn}/${turns}`,
  questPuzzleIntro: (gold: number) => `Solve this puzzle for ${gold} gold, and sometimes something to choose.`,
  questPuzzleTries: (left: number) =>
    left > 0
      ? `You may still play ${left} wrong ${left === 1 ? 'move' : 'moves'}.`
      : 'One more wrong move closes the puzzle.',
  questPuzzleSafe: 'An unsolved puzzle costs nothing: you go on empty-handed.',
  questPuzzleSkip: 'Leave the puzzle',
  questStatSide: (trials: number, puzzles: number) => `${trials} trials met, ${puzzles} puzzles solved.`,
  questDrink: 'Drink',
  questDrinkTitle: 'Drink this one now',
  questTonicsHint: 'A potion with a Drink button is used on the way, and not taken into battle.',
  questChooseBearer: (mark: string) => `Choose the unit that bears the mark ${mark} in the formation.`,
  questBears: (mark: string) => `Mark: ${mark}`,
  questHasteStatus: (left: number) =>
    `Haste: ${left} more ${left === 1 ? 'move' : 'moves'}, with any piece. No royal piece of the enemy is taken this turn.`,

  questSatchel: 'Potions',
  questSatchelHint: 'Press a potion, then the square to use it on. A potion takes the place of a move.',
  questUsing: (item: string) => `Choose a square to use ${item} on.`,
  questNoTarget: 'There is no square for this potion right now.',
  questBattleBadge: 'Battle of a run',
  questBackToRun2: 'Back to the run',
  questBattleWon: 'Battle won! Go back to the run for your spoils.',
  questBattleLost: 'Battle lost: a life is gone.',
  questBattleDrawn: 'The battle is drawn.',

  // ---------- roadmap 67: medals, what an enemy forbids, detours, the shop, the collection ----------
  questChooseDecorated: (medal: string) => `Choose the unit that bears the medal ${medal} in the formation.`,
  questMedalOf: (medal: string) => `Medal: ${medal}`,
  questFadesIn: (battles: number) =>
    `Its mark fades after ${battles} more ${battles === 1 ? 'battle' : 'battles'} won.`,
  questTrainsIn: (battles: number) =>
    `It trains itself after ${battles} more ${battles === 1 ? 'battle' : 'battles'} won.`,
  questAlliesOf: (names: string) => `Allied with: ${names}`,
  questCoupons: (count: number) => (count === 1 ? '1 coupon' : `${count} coupons`),
  questCouponsTitle: 'The next thing bought at a shop costs no gold.',
  questPledged: (gold: number) => `+${gold} after the boss`,
  questPledgedTitle: 'Gold pledged: paid once the next boss is beaten.',

  questBansTitle: 'What the enemy forbids',
  questBan: {
    potions: 'No potion is taken into this battle; they stay with the run.',
    gear: 'Your units fight without their gear.',
    marks: 'Your units fight without their marks.',
    blessings: 'Your relics make no piece stronger in this battle.',
    tiers: 'The races and classes of your army reach no tier.',
    takebacks: 'No move is taken back.',
  },

  questDetourTitle: (name: string) => `A way round: ${name}`,
  questDetourNote: 'Taking it passes this battle by: no gold and no spoils of the battle, only what is named above.',
  questDetourTake: 'Take the detour',
  questStatDetours: (count: number) => (count === 1 ? '1 detour taken.' : `${count} detours taken.`),

  questRestock: (price: number) => (price === 0 ? 'Other wares · free' : `Other wares · ${price} gold`),
  questRestockNote: 'The shop shows other wares. Each time costs more than the last in the same shop.',
  questCouponNote: (count: number) =>
    `You hold ${count === 1 ? 'a coupon' : `${count} coupons`}: the next thing you buy costs no gold.`,
  questSell: (gold: number) => `Sell · ${gold}`,
  questSellTitle: 'Sell this potion to the shop',

  questTabCollection: 'Collection',
  questCollectionIntro:
    'Everything a run may bring. What you have never met is dimmed; meeting it in a run lights it up.',
  questShelfName: {
    relics: 'Relics',
    potions: 'Potions',
    gear: 'Gear',
    marks: 'Marks',
    medals: 'Medals',
    foes: 'Enemies',
  },
  questShelfCount: (seen: number, all: number) => `${seen}/${all} met`,
};

export const QUEST_STRINGS: Record<'vi' | 'en', QuestStrings> = { vi, en };
