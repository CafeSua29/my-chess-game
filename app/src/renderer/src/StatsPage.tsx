import { type PointerEvent, useState } from 'react';
import { formatDateTime } from './logic';
import {
  ACHIEVEMENTS,
  type GameRecord,
  HUMAN_RATINGS,
  type Measured,
  type Progress,
  SCALES,
  type Scale,
  type Tally,
  emptyProgress,
  humanRating,
  linePoints,
  measuredLevels,
  tallies,
  winStreak,
} from './progress';
import { strings } from './strings';

interface StatsPageProps {
  progress: Progress;
  record: (change: (progress: Progress) => Progress) => void;
  /** Puts a text on the clipboard; false when that failed. */
  copy: (text: string) => Promise<boolean>;
  disabled: boolean;
  /** Opens a finished game again, from its PGN. */
  onOpen: (game: GameRecord) => void;
}

const CHART = { width: 640, height: 170 };
/** The latest games listed. */
const LISTED = 40;

function gameTitle(id: string): string {
  return id === 'other' ? strings.statsOther : strings.gameName(id);
}

/** Who a game was against, in words. */
export function opponentName(game: GameRecord): string {
  if (game.opponent === 'online') return strings.statsOnline;
  if (!game.bot) return strings.opponent;
  const persona = strings.personaName(game.bot, game.level);
  const bot = strings.botPlayer(game.bot, game.level);
  return persona ? `${persona} (${bot})` : bot;
}

/** What the player has done (roadmap 28): ratings, results by kind of chess and by opponent,
 * achievements, and the games themselves. */
export function StatsPage({ progress, record, copy, disabled, onOpen }: StatsPageProps) {
  const [clearing, setClearing] = useState(false);
  const { win, loss, draw } = progress.totals;
  const total = win + loss + draw;
  const rated = Object.entries(progress.ratings).filter(([, rating]) => rating.games > 0);
  const [picked, setPicked] = useState<string | null>(null);
  const chosen = rated.find(([id]) => id === picked) ?? [...rated].sort((a, b) => b[1].games - a[1].games)[0];
  const earned = ACHIEVEMENTS.filter((entry) => progress.achievements[entry.id] !== undefined).length;
  const clear = (): void => {
    if (!clearing) {
      setClearing(true);
      setTimeout(() => setClearing(false), 3000);
      return;
    }
    setClearing(false);
    record(() => emptyProgress());
  };
  return (
    <div className="club-page stats" data-stats={total}>
      <h1 className="page-title">{strings.statsTitle}</h1>
      <p className="hint">{total === 0 ? strings.statsEmpty : strings.statsNote}</p>
      <dl className="tiles">
        <Tile label={strings.statsGames} value={String(total)} id="games" />
        <Tile label={strings.statsWinRate} value={total === 0 ? '–' : `${Math.round((100 * (win + draw / 2)) / total)}%`} id="rate" />
        <Tile label={strings.statsStreak} value={String(winStreak(progress))} id="streak" />
        <Tile label={strings.statsPuzzleRating} value={String(progress.puzzles.rating.value)} id="puzzles" />
      </dl>

      <section className="club-section" data-stats-rating={chosen?.[0] ?? ''}>
        <header className="club-head">
          <h2>{chosen ? strings.statsRatingOf(gameTitle(chosen[0])) : strings.statsRating}</h2>
          {rated.length > 1 && chosen && (
            <select name="stats-game" aria-label={strings.statsByGame} value={chosen[0]} onChange={(event) => setPicked(event.target.value)}>
              {rated.map(([id, rating]) => (
                <option key={id} value={id}>
                  {gameTitle(id)} ({rating.value})
                </option>
              ))}
            </select>
          )}
        </header>
        <p className="hint">{strings.statsRatingHint}</p>
        {chosen ? <RatingLine values={chosen[1].history} games={chosen[1].games} value={chosen[1].value} /> : <p className="meta">{strings.statsNoRating}</p>}
      </section>

      {total > 0 && (
        <div className="club-columns">
          <Tallies title={strings.statsByGame} id="game" rows={rows(progress.games, (game) => gameTitle(game.game))} />
          <Tallies title={strings.statsByLevel} id="opponent" rows={rows(progress.games, opponentName)} />
        </div>
      )}

      <HumanScale progress={progress} record={record} copy={copy} />

      <section className="club-section">
        <h2>{strings.statsAchievements(earned, ACHIEVEMENTS.length)}</h2>
        <ul className="achievements">
          {ACHIEVEMENTS.map((entry) => {
            const at = progress.achievements[entry.id];
            return (
              <li key={entry.id} className={at === undefined ? '' : 'earned'} data-achievement={entry.id} title={at === undefined ? undefined : formatDateTime(new Date(at))}>
                <span className="achievement-icon" aria-hidden="true">
                  {entry.icon}
                </span>
                <span className="achievement-text">
                  <strong>
                    {strings.achievementName(entry.id)}
                    {at !== undefined && ' ✓'}
                  </strong>
                  <span>{strings.achievementNote(entry.id)}</span>
                </span>
              </li>
            );
          })}
        </ul>
      </section>

      {progress.games.length > 0 && (
        <section className="club-section">
          <h2>{strings.statsHistory}</h2>
          <ul className="history">
            {progress.games.slice(0, LISTED).map((game) => (
              <li key={game.at} data-history={game.result}>
                <span className={`result ${game.result}`}>{game.result === 'win' ? strings.statsWins : game.result === 'loss' ? strings.statsLosses : strings.statsDraws}</span>
                <span className="history-text">
                  <strong>{game.title}</strong>
                  <span>
                    {opponentName(game)} · {strings.statsMoves(game.turns)} · {formatDateTime(new Date(game.at))}
                  </span>
                </span>
                {game.pgn && (
                  <button type="button" title={strings.statsOpenHint} data-history-open="" disabled={disabled} onClick={() => onOpen(game)}>
                    {strings.statsOpen}
                  </button>
                )}
              </li>
            ))}
          </ul>
        </section>
      )}
      <button type="button" className={`stats-clear${clearing ? ' danger' : ''}`} data-stats-clear="" onClick={clear}>
        {clearing ? strings.statsClearConfirm : strings.statsClear}
      </button>
    </div>
  );
}

/** What a level measured among people is said to be: "≈ 1450 ± 180", or a bound. */
function measuredElo({ elo, low, high }: Measured): string {
  if (elo !== null && high !== null) return `≈ ${elo} ± ${high - elo}`;
  return low !== null ? `> ${low}` : high !== null ? `< ${high}` : '?';
}

function measuredName({ game, bot, level }: Measured): string {
  return `${gameTitle(game)} · ${strings.botPlayer(bot, level)}`;
}

/** The bots measured against people (roadmap 41): the player says what their rating is elsewhere,
 * and rated games against a level say what the level is on the same scale. */
function HumanScale({ progress, record, copy }: Pick<StatsPageProps, 'progress' | 'record' | 'copy'>) {
  const { human } = progress;
  const [scale, setScale] = useState<Scale>(human?.scale ?? 'chesscom');
  const [text, setText] = useState(human ? String(human.value) : '');
  const [copied, setCopied] = useState(false);
  const measured = measuredLevels(progress.games);
  const say = (value: string, on: Scale): void => {
    setText(value);
    setScale(on);
    const rating = humanRating(value.trim() === '' ? null : Number(value), on);
    record((before) => ({ ...before, human: rating }));
  };
  const lines = measured.map(
    (entry) => `${measuredName(entry)}: ${measuredElo(entry)} ${strings.scaleName(entry.scale)} (${strings.statsHumanTally(entry.tally.loss, entry.tally.draw, entry.tally.win)})`,
  );
  const wrong = text.trim() !== '' && human === null;
  return (
    <section className="club-section" data-human={human?.value ?? ''}>
      <h2>{strings.statsHuman}</h2>
      <p className="hint">{strings.statsHumanHint}</p>
      <div className="human-rating">
        <label>
          {strings.statsHumanOwn}
          <input
            type="number"
            name="human-rating"
            min={HUMAN_RATINGS.min}
            max={HUMAN_RATINGS.max}
            step={1}
            value={text}
            aria-invalid={wrong}
            onChange={(event) => say(event.target.value, scale)}
          />
        </label>
        <select name="human-scale" aria-label={strings.statsHumanScale} value={scale} onChange={(event) => say(text, event.target.value as Scale)}>
          {SCALES.map((entry) => (
            <option key={entry} value={entry}>
              {strings.scaleName(entry)}
            </option>
          ))}
        </select>
      </div>
      {wrong && <p className="meta">{strings.statsHumanRange(HUMAN_RATINGS.min, HUMAN_RATINGS.max)}</p>}
      {measured.length === 0 ? (
        <p className="meta">{human ? strings.statsHumanNone : strings.statsHumanAsk}</p>
      ) : (
        <>
          <ul className="tallies human-levels">
            {measured.map((entry, index) => (
              <li key={lines[index]} data-measured={`${entry.bot}-${entry.level}`}>
                <span className="tally-name">
                  {measuredName(entry)}: <strong>{measuredElo(entry)}</strong> {strings.scaleName(entry.scale)}
                </span>
                <span className="tally-numbers">{strings.statsHumanTally(entry.tally.loss, entry.tally.draw, entry.tally.win)}</span>
              </li>
            ))}
          </ul>
          <button
            type="button"
            className="human-copy"
            data-human-copy=""
            onClick={() => {
              void copy(lines.join('\n')).then(setCopied);
            }}
          >
            {copied ? strings.statsHumanCopied : strings.statsHumanCopy}
          </button>
        </>
      )}
    </section>
  );
}

function Tile({ label, value, id }: { label: string; value: string; id: string }) {
  return (
    <div className="tile" data-tile={id}>
      <dt>{label}</dt>
      <dd>{value}</dd>
    </div>
  );
}

function rows(games: readonly GameRecord[], key: (game: GameRecord) => string): [string, Tally][] {
  const count = (tally: Tally): number => tally.win + tally.draw + tally.loss;
  return [...tallies(games, key)].sort((a, b) => count(b[1]) - count(a[1])).slice(0, 8);
}

/** Wins, draws and losses as one bar a row; the numbers stand beside it. */
function Tallies({ title, id, rows: list }: { title: string; id: string; rows: [string, Tally][] }) {
  return (
    <section className="club-section" data-tallies={id}>
      <h2>{title}</h2>
      <ul className="tallies">
        {list.map(([name, tally]) => (
          <li key={name}>
            <span className="tally-name">{name}</span>
            <span className="tally-numbers">{strings.statsTally(tally.win, tally.draw, tally.loss)}</span>
            <span className="tally-bar" aria-hidden="true">
              {(['win', 'draw', 'loss'] as const).map((result) => tally[result] > 0 && <span key={result} className={result} style={{ flexGrow: tally[result] }} />)}
            </span>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** The rating after each game, as a line; the pointer reads off single games. */
function RatingLine({ values, games, value }: { values: readonly number[]; games: number; value: number }) {
  const [at, setAt] = useState<number | null>(null);
  const points = linePoints(values, CHART.width, CHART.height - 20).map((point) => ({ x: point.x, y: point.y + 10 }));
  const move = (event: PointerEvent<SVGSVGElement>): void => {
    const box = event.currentTarget.getBoundingClientRect();
    const share = Math.max(0, Math.min(1, (event.clientX - box.left) / box.width));
    setAt(Math.round(share * (values.length - 1)));
  };
  const shown = at === null ? null : points[at];
  const first = games - values.length + 1;
  const last = points[points.length - 1];
  return (
    <div className="chart" data-chart="rating">
      <strong className="chart-value">{value}</strong>
      <div className="chart-plot">
        <svg
          viewBox={`0 0 ${CHART.width} ${CHART.height}`}
          preserveAspectRatio="none"
          role="img"
          aria-label={strings.statsRatingPoint(games, value)}
          onPointerMove={move}
          onPointerLeave={() => setAt(null)}
        >
          <line className="chart-grid" x1="0" x2={CHART.width} y1={CHART.height - 1} y2={CHART.height - 1} />
          {points.length > 1 && <polyline className="chart-line" points={points.map((point) => `${point.x},${point.y}`).join(' ')} />}
          {shown && <line className="chart-cross" x1={shown.x} x2={shown.x} y1="0" y2={CHART.height} />}
        </svg>
        {/* Drawn as HTML: the plot is stretched, and a circle in it would be too. */}
        {(shown ?? last) && (
          <span className="chart-dot" style={{ left: `${((shown ?? last).x / CHART.width) * 100}%`, top: `${((shown ?? last).y / CHART.height) * 100}%` }} aria-hidden="true" />
        )}
        {shown && at !== null && (
          <span className="chart-tip" style={{ left: `${Math.max(8, Math.min(92, (shown.x / CHART.width) * 100))}%` }} role="status">
            {strings.statsRatingPoint(first + at, values[at])}
          </span>
        )}
      </div>
    </div>
  );
}
