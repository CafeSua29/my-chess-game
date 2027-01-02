// The strings of the window and of the menu over the game (roadmap 53). `strings.ts` puts them into its
// two dictionaries.
import type { WindowMode } from '../../../../shared/window';

const vi = {
  barMinimize: 'Thu nhỏ',
  barMaximize: 'Phóng to',
  barRestore: 'Thu lại',
  barClose: 'Đóng',

  settingWindowMode: 'Chế độ màn hình',
  windowModes: { windowed: 'Cửa sổ', borderless: 'Không viền', fullscreen: 'Toàn màn hình' } as Record<
    WindowMode,
    string
  >,
  windowModeNotes: {
    windowed: 'Có thanh tiêu đề, kéo được và đổi cỡ được. Game nhớ chỗ và cỡ cho lần mở sau.',
    borderless: 'Phủ kín màn hình, cả thanh tác vụ; chuyển sang cửa sổ khác thì không bị nháy.',
    fullscreen: 'Dùng chế độ toàn màn hình của hệ điều hành.',
  } as Record<WindowMode, string>,
  settingWindowModeHint: 'Đổi nhanh bằng F11 hay Alt+Enter.',
  settingZoom: (percent: number) => `Cỡ giao diện: ${percent}%`,
  settingZoomSmaller: 'Nhỏ hơn',
  settingZoomLarger: 'To hơn',
  settingZoomReset: 'Về 100%',
  settingZoomHint: 'Phóng to hay thu nhỏ cả chữ, nút và bàn cờ. Phím: Ctrl + và Ctrl −, Ctrl 0 để về 100%.',
  settingZoomCapped: (percent: number) =>
    `Cửa sổ đang nhỏ nên chỉ phóng tới ${percent}%. Mở rộng cửa sổ thì giao diện to thêm.`,
  settingAttention: 'Nháy trên thanh tác vụ',
  settingAttentionHint: 'Khi bạn đang ở cửa sổ khác mà tới lượt bạn, ván kết thúc, hay có người thách đấu',
  settingMuteAway: 'Tắt tiếng khi ở cửa sổ khác',
  settingMuteAwayHint: 'Tiếng và nhạc dừng khi game không ở phía trước, và có lại khi bạn quay về',

  railCover: 'Toàn màn hình',
  railWindow: 'Về cửa sổ',
  railCoverTitle: 'Đổi giữa cửa sổ và phủ kín màn hình (F11)',

  gameMenuTitle: 'Tạm nghỉ',
  gameMenuContinue: 'Tiếp tục',
  gameMenuSettings: 'Cài đặt',
  gameMenuSave: 'Lưu ván',
  gameMenuSaved: (name: string) => `Đã lưu “${name}”`,
  gameMenuHome: 'Về menu chính',
  gameMenuMinimize: 'Thu nhỏ xuống thanh tác vụ',
  gameMenuQuit: 'Thoát game',
  gameMenuPaused: 'Đồng hồ đang dừng, chạy lại khi bạn bấm “Tiếp tục”.',
  gameMenuRunning: 'Ván online vẫn chạy trong lúc menu mở.',
  gameMenuKept: 'Ván đang chơi được giữ lại: mở game lần sau là chơi tiếp được.',

  menuQuit: 'Thoát game',
  quitTitle: 'Thoát game khi ván đang chơi?',
  quitRated: 'Đây là ván xếp hạng: thoát bây giờ là bỏ ván và thua.',
  quitHosting:
    'Bạn là chủ phòng: thoát thì phòng đóng và ván dừng với mọi người. Muốn chơi tiếp lần sau thì bấm “Lưu ván” trước.',
  quitGuest: 'Bạn đang ở trong phòng của người khác: thoát là rời ván và không lấy lại chỗ được.',
  quitStay: 'Ở lại',
  quitAnyway: 'Vẫn thoát',
  quitLeaving: 'Đang thoát…',

  shortcutMenu: 'Mở menu tạm nghỉ, khi không còn gì để bỏ',
  shortcutScreen: 'Đổi giữa cửa sổ và phủ kín màn hình',
  shortcutZoom: 'Phóng to / thu nhỏ giao diện',
  shortcutZoomReset: 'Giao diện về cỡ 100%',
};

type WindowStrings = typeof vi;

const en: WindowStrings = {
  barMinimize: 'Minimize',
  barMaximize: 'Maximize',
  barRestore: 'Restore',
  barClose: 'Close',

  settingWindowMode: 'Display mode',
  windowModes: { windowed: 'Window', borderless: 'Borderless', fullscreen: 'Full screen' },
  windowModeNotes: {
    windowed: 'With a title bar; it can be moved and resized. The game remembers its place and size.',
    borderless: 'Covers the whole screen, the task bar too; other windows come up without a flicker.',
    fullscreen: 'Uses the full screen mode of the system.',
  },
  settingWindowModeHint: 'Switch quickly with F11 or Alt+Enter.',
  settingZoom: (percent) => `Size of the interface: ${percent}%`,
  settingZoomSmaller: 'Smaller',
  settingZoomLarger: 'Larger',
  settingZoomReset: 'Back to 100%',
  settingZoomHint: 'Enlarges or shrinks the text, the buttons and the board. Keys: Ctrl + and Ctrl −, Ctrl 0 for 100%.',
  settingZoomCapped: (percent) =>
    `The window is small, so it is enlarged to ${percent}% only. A larger window makes room for more.`,
  settingAttention: 'Flash in the task bar',
  settingAttentionHint: 'When it is your turn, a game ends or somebody challenges you while you are in another window',
  settingMuteAway: 'Silent in the background',
  settingMuteAwayHint: 'Sounds and music stop while another window is in front, and come back with you',

  railCover: 'Full screen',
  railWindow: 'Window',
  railCoverTitle: 'Switch between a window and the whole screen (F11)',

  gameMenuTitle: 'Take a break',
  gameMenuContinue: 'Continue',
  gameMenuSettings: 'Settings',
  gameMenuSave: 'Save game',
  gameMenuSaved: (name) => `Saved “${name}”`,
  gameMenuHome: 'Main menu',
  gameMenuMinimize: 'Minimize to the task bar',
  gameMenuQuit: 'Quit',
  gameMenuPaused: 'The clock stands still until you press “Continue”.',
  gameMenuRunning: 'The online game goes on while the menu is open.',
  gameMenuKept: 'The game is kept: you can go on with it the next time.',

  menuQuit: 'Quit',
  quitTitle: 'Quit in the middle of the game?',
  quitRated: 'This is a rated game: quitting now gives it up, and you lose.',
  quitHosting:
    'You opened the room: when you quit it closes, and the game stops for everybody. To go on another time, press “Save game” first.',
  quitGuest: 'You are in the room of somebody else: quitting leaves the game, and you cannot get your seat back.',
  quitStay: 'Stay',
  quitAnyway: 'Quit anyway',
  quitLeaving: 'Leaving…',

  shortcutMenu: 'Open the menu, when there is nothing left to drop',
  shortcutScreen: 'Switch between a window and the whole screen',
  shortcutZoom: 'Enlarge / shrink the interface',
  shortcutZoomReset: 'Interface back to 100%',
};

export const WINDOW_STRINGS: Record<'vi' | 'en', WindowStrings> = { vi, en };
