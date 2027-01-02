// The filters of the game library and what the games say when they are counted (roadmap 49).
import { useMemo } from 'react';
import type { OpeningInfo } from '../../../../shared/protocol/index';
import { type GameFilter, NO_FILTER, type Score, filterCount, libraryStats, scorePercent } from './gameStats';
import { nameIn } from '../../shared/lib/logic';
import { language, strings } from '../../shared/i18n/strings';
import { type StudyHead, type StudyVariant, studyNaming } from '../../shared/lib/study';

interface GameFiltersProps {
  variant: StudyVariant;
  openings: readonly OpeningInfo[];
  /** Every game, for the names to choose from. */
  all: readonly StudyHead[];
  /** Those that fit the filter. */
  found: readonly StudyHead[];
  filter: GameFilter;
  onFilter: (filter: GameFilter) => void;
}

export function GameFilters({ variant, openings, all, found, filter, onFilter }: GameFiltersProps) {
  const set = (change: Partial<GameFilter>): void => onFilter({ ...filter, ...change });
  const used = filterCount(filter);
  const sides = (['White', 'Black'] as const).map((side) => ({ side, name: nameIn(studyNaming(variant), side) }));
  const [first, second] = sides.map(({ name }) => name);
  const nameOf = (id: string): string => {
    const opening = openings.find((entry) => entry.id === id);
    return opening ? (language() === 'en' ? opening.name_en : opening.name) : id;
  };
  // A library may hold tens of thousands of games: what is told from all of them is told once.
  const { known, names, events, rated } = useMemo(() => {
    const sorted = (values: (string | undefined)[]): string[] =>
      [...new Set(values.flatMap((value) => (value ? [value] : [])))].sort((a, b) => a.localeCompare(b));
    return {
      known: new Set(all.map((head) => head.opening)),
      names: sorted(all.flatMap((head) => [head.white, head.black])),
      events: sorted(all.map((head) => head.event)),
      rated: all.some((head) => head.elo !== undefined),
    };
  }, [all]);
  const lists = {
    player: 'library-names',
    opponent: 'library-names',
    event: 'library-events',
    from: undefined,
    to: undefined,
    elo: undefined,
  };
  const isNumber = (name: keyof typeof lists): boolean => lists[name] === undefined;
  const text = (name: keyof typeof lists, label: string): React.ReactNode => (
    <label className="field">
      <span>{label}</span>
      <input
        name={`library-${name}`}
        type="text"
        inputMode={isNumber(name) ? 'numeric' : undefined}
        maxLength={isNumber(name) ? 4 : 80}
        list={lists[name]}
        value={filter[name]}
        onChange={(event) => set({ [name]: event.target.value })}
      />
    </label>
  );
  return (
    <details className="library" data-library-filters={used}>
      <summary>
        {strings.libraryTools}
        {used > 0 ? ` (${used})` : ''}
      </summary>
      <div className="library-filters">
        <datalist id="library-names">
          {names.map((name) => (
            <option key={name} value={name} />
          ))}
        </datalist>
        <datalist id="library-events">
          {events.map((name) => (
            <option key={name} value={name} />
          ))}
        </datalist>
        {text('player', strings.libraryPlayer)}
        <label className="field">
          <span>{strings.librarySide}</span>
          <select
            name="library-side"
            value={filter.side}
            onChange={(event) => set({ side: event.target.value as GameFilter['side'] })}
          >
            <option value="">{strings.librarySideAny}</option>
            {sides.map(({ side, name }) => (
              <option key={side} value={side}>
                {name}
              </option>
            ))}
          </select>
        </label>
        {text('opponent', strings.libraryOpponent)}
        <label className="field">
          <span>{strings.libraryResult}</span>
          <select
            name="library-result"
            value={filter.result}
            onChange={(event) => set({ result: event.target.value as GameFilter['result'] })}
          >
            <option value="">{strings.libraryResultAny}</option>
            <option value="1-0">{strings.libraryWon(first)}</option>
            <option value="1/2-1/2">{strings.statsDraws}</option>
            <option value="0-1">{strings.libraryWon(second)}</option>
          </select>
        </label>
        {text('event', strings.libraryEvent)}
        {text('from', strings.libraryFrom)}
        {text('to', strings.libraryTo)}
        {rated && text('elo', strings.libraryElo)}
        <label className="field">
          <span>{strings.quizWhich}</span>
          <select
            name="library-opening"
            value={filter.opening}
            onChange={(event) => set({ opening: event.target.value })}
          >
            <option value="">{strings.quizAny}</option>
            {openings
              .filter((opening) => known.has(opening.id) || filter.opening === opening.id)
              .map((opening) => (
                <option key={opening.id} value={opening.id}>
                  {nameOf(opening.id)}
                </option>
              ))}
          </select>
        </label>
        <button type="button" data-library-clear="" disabled={used === 0} onClick={() => onFilter(NO_FILTER)}>
          {strings.libraryClear}
        </button>
      </div>
      <LibraryScores found={found} filter={filter} first={first} second={second} nameOf={nameOf} onPick={set} />
    </details>
  );
}

function LibraryScores({
  found,
  filter,
  first,
  second,
  nameOf,
  onPick,
}: {
  found: readonly StudyHead[];
  filter: GameFilter;
  first: string;
  second: string;
  nameOf: (id: string) => string;
  onPick: (change: Partial<GameFilter>) => void;
}) {
  const stats = useMemo(() => libraryStats(found, filter), [found, filter]);
  const rows: [string, string, Score][] = stats.player
    ? [
        ['all', filter.player.trim(), stats.player.all],
        ['White', strings.libraryWith(first), stats.player.White],
        ['Black', strings.libraryWith(second), stats.player.Black],
      ]
    : [['all', first, stats.sides]];
  return (
    <div className="library-scores" data-library-games={stats.games}>
      <Table
        title={strings.libraryScore(stats.games)}
        head={stats.player ? strings.libraryPlayer : strings.librarySideName}
        rows={rows.map(([id, label, score]) => ({ id, label, score }))}
      />
      {stats.openings.length > 0 && (
        <Table
          title={strings.libraryOpenings}
          head={strings.quizWhich}
          rows={stats.openings.map(({ id, score, games }) => ({ id, label: nameOf(id), score, games }))}
          onPick={(id) => onPick({ opening: id })}
        />
      )}
      {!stats.player && stats.players.length > 0 && (
        <Table
          title={strings.libraryPlayers}
          head={strings.libraryPlayer}
          rows={stats.players.map(({ name, score, games }) => ({ id: name, label: name, score, games }))}
          onPick={(player) => onPick({ player })}
        />
      )}
      {stats.pairs.length > 0 && (
        <Table
          title={strings.libraryPairs}
          head={strings.libraryPair}
          rows={stats.pairs.map(({ first, second, score, games }) => ({
            id: `${first}|${second}`,
            label: `${first} – ${second}`,
            score,
            games,
          }))}
          onPick={(id) => {
            const pair = stats.pairs.find(({ first, second }) => `${first}|${second}` === id);
            if (pair) onPick({ player: pair.first, opponent: pair.second, side: '' });
          }}
        />
      )}
    </div>
  );
}

interface Row {
  id: string;
  label: string;
  score: Score;
  games?: number;
}

function Table({
  title,
  head,
  rows,
  onPick,
}: {
  title: string;
  head: string;
  rows: readonly Row[];
  onPick?: (id: string) => void;
}) {
  return (
    <table className="library-table">
      <caption>{title}</caption>
      <thead>
        <tr>
          <th scope="col">{head}</th>
          <th scope="col">{strings.statsGames}</th>
          <th scope="col">{strings.statsWins}</th>
          <th scope="col">{strings.statsDraws}</th>
          <th scope="col">{strings.statsLosses}</th>
          <th scope="col">{strings.libraryPoints}</th>
        </tr>
      </thead>
      <tbody>
        {rows.map(({ id, label, score, games }) => {
          const percent = scorePercent(score);
          return (
            <tr key={id} data-library-row={id}>
              <th scope="row">
                {onPick ? (
                  <button type="button" className="ghost" onClick={() => onPick(id)}>
                    {label}
                  </button>
                ) : (
                  label
                )}
              </th>
              <td>{games ?? score.won + score.drawn + score.lost}</td>
              <td>{score.won}</td>
              <td>{score.drawn}</td>
              <td>{score.lost}</td>
              <td>{percent === null ? '–' : `${percent}%`}</td>
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}
