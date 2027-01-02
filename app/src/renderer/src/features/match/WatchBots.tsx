// The controls of a game that only bots play (roadmap 45): the host plays one turn each time it is
// asked, so going on, stopping and how fast it goes are up to whoever watches.
import type { Color } from '../../../../shared/protocol/index';
import { colorName } from '../../shared/lib/logic';
import type { Settings } from '../../shared/lib/settings';
import { strings } from '../../shared/i18n/strings';

type Speed = Settings['watchSpeed'];

/** How long a position stays before the bots go on, in milliseconds. */
export const WATCH_DELAY: Readonly<Record<Speed, number>> = { slow: 2500, normal: 1000, fast: 200 };
const SPEEDS: readonly Speed[] = ['slow', 'normal', 'fast'];

export function WatchBots({
  playing,
  speed,
  busy,
  from,
  colors,
  onPlay,
  onStep,
  onSpeed,
  onFrom,
}: {
  playing: boolean;
  speed: Speed;
  busy: boolean;
  /** Whose side the board is seen from, and the sides there are. */
  from: Color;
  colors: readonly Color[];
  onPlay: (playing: boolean) => void;
  onStep: () => void;
  onSpeed: (speed: Speed) => void;
  onFrom: (color: Color) => void;
}) {
  return (
    <div className="watch-bots" data-watch-bots={playing ? 'playing' : 'paused'}>
      <div className="game-actions">
        <button type="button" className="primary watch-play" onClick={() => onPlay(!playing)}>
          {playing ? strings.watchPause : strings.watchPlay}
        </button>
        <button type="button" className="watch-step" disabled={playing || busy} onClick={onStep}>
          {strings.watchStep}
        </button>
        {colors
          .filter((color) => color !== from)
          .map((color) => (
            <button
              key={color}
              type="button"
              className="watch-from"
              data-watch-from={color}
              disabled={busy}
              onClick={() => onFrom(color)}
            >
              {strings.watchSide(colorName(color))}
            </button>
          ))}
      </div>
      <div className="field">
        <span>{strings.watchSpeed}</span>
        <div className="segmented three" role="radiogroup" aria-label={strings.watchSpeed}>
          {SPEEDS.map((id) => (
            <button
              key={id}
              type="button"
              role="radio"
              aria-checked={speed === id}
              className={speed === id ? 'active' : ''}
              data-watch-speed={id}
              onClick={() => onSpeed(id)}
            >
              {strings.watchSpeedName[id]}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
