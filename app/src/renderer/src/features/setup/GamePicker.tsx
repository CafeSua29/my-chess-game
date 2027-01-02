import type { BoardInfo, ModeInfo, VariantSummary } from '../../../../shared/protocol/index';
import { GAMES, type GameChoice, TWISTS, chooseGame, gameAvailable, gameOf } from './games';
import { PRESET_MODE } from '../../shared/lib/logic';
import { PieceFigure } from '../../shared/board/PieceArt';
import { PieceImage } from '../../shared/board/PieceIcon';
import type { Settings } from '../../shared/lib/settings';
import { localName, strings } from '../../shared/i18n/strings';

/** The picture of a game card: a chess piece, the token of the game, or an emblem. */
export function GameArt({ game }: { game: GameChoice }) {
  const art = game.art;
  if ('kind' in art) return <PieceImage kind={art.kind} color="White" />;
  if ('token' in art) {
    return (
      <span className={`piece token ${art.shape} white`} aria-hidden="true">
        <span className="token-text">{art.token}</span>
      </span>
    );
  }
  if ('tile' in art) {
    return (
      <span className={`swatch has-tile tile-${art.tile}`} aria-hidden="true">
        <span className="terrain" />
      </span>
    );
  }
  return (
    <svg className="piece svg figure white" viewBox="0 0 100 100" aria-hidden="true">
      <PieceFigure icon={art.icon} body={art.icon.startsWith('checker') ? 'none' : 'major'} badge="" />
    </svg>
  );
}

interface GamePickerProps {
  modes: readonly ModeInfo[];
  boards: readonly BoardInfo[];
  variants: readonly VariantSummary[];
  settings: Settings;
  disabled: boolean;
  /** The game was picked: its settings, ready to choose an opponent. */
  onPick: (patch: Partial<Settings>) => void;
  /** The list of every ready-made variant. */
  onPresets: () => void;
  onCustomize: () => void;
}

/** The first step (roadmap 28): the kinds of chess there are, one click away from a game. */
export function GamePicker({
  modes,
  boards,
  variants,
  settings,
  disabled,
  onPick,
  onPresets,
  onCustomize,
}: GamePickerProps) {
  const current = gameOf(settings, modes);
  const name = (id: string): string => {
    const board = boards.find((entry) => entry.id === id);
    if (board) return localName(board);
    const variant = variants.find((entry) => entry.id === id);
    return variant ? localName(variant) : id;
  };
  const card = (game: GameChoice) => {
    const active = current?.game.id === game.id;
    const kinds = (game.boards ?? game.variants ?? []).filter(
      (id) => boards.some((entry) => entry.id === id) || variants.some((entry) => entry.id === id),
    );
    const chosen = game.boards ? settings.board : settings.variant;
    return (
      <div key={game.id} className={`game-card${active ? ' active' : ''}`} data-game-card={game.id}>
        <button
          type="button"
          className="game-main"
          data-game={game.id}
          aria-pressed={active}
          disabled={disabled}
          onClick={() => onPick(chooseGame(game, settings, active ? chosen : undefined))}
        >
          <span className="game-art">
            <GameArt game={game} />
          </span>
          <span className="game-text">
            <span className="game-name">{strings.gameName(game.id)}</span>
            <span className="game-note">{strings.gameNote(game.id)}</span>
            {active && current && !current.plain && <span className="chip game-custom">{strings.gamesCustom}</span>}
          </span>
        </button>
        {kinds.length > 1 && (
          <div className="game-kinds" role="group" aria-label={strings.gamesKind}>
            {kinds.map((id) => (
              <button
                key={id}
                type="button"
                className={active && chosen === id ? 'active' : ''}
                data-game-kind={id}
                disabled={disabled}
                onClick={() => onPick(chooseGame(game, settings, id))}
              >
                {name(id)}
              </button>
            ))}
          </div>
        )}
      </div>
    );
  };
  const offered = (games: readonly GameChoice[]): GameChoice[] =>
    games.filter((game) => gameAvailable(game, modes, boards, variants));
  return (
    <div className="setup-step games" data-setup-step="game">
      <p className="hint">{strings.gamesIntro}</p>
      <h3 className="board-group-title">{strings.gamesClassic}</h3>
      <div className="game-grid">{offered(GAMES).map(card)}</div>
      <h3 className="board-group-title">{strings.gamesTwists}</h3>
      <div className="game-grid twists">{offered(TWISTS).map(card)}</div>
      <div className="game-more">
        <button type="button" className="mode-card" data-games-custom="" disabled={disabled} onClick={onCustomize}>
          <span className="mode-name">{strings.gamesCustomize}</span>
          <span className="mode-description">{strings.gamesCustomizeHint}</span>
        </button>
        <button
          type="button"
          className={`mode-card${settings.mode === PRESET_MODE && !current ? ' active' : ''}`}
          data-games-preset=""
          disabled={disabled}
          onClick={onPresets}
        >
          <span className="mode-name">{strings.gamesPreset(variants.length)}</span>
          <span className="mode-description">{strings.gamesPresetHint}</span>
        </button>
      </div>
    </div>
  );
}
