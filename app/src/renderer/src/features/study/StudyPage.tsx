// The study room (roadmap 47): openings with a name, the player's own opening books, the opening quiz,
// and a library of games; for xiangqi and for chess (roadmap 49).
import { type ReactNode, useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { Color, OpeningInfo, WrittenMove } from '../../../../shared/protocol/index';
import { type GameFilter, NO_FILTER, filterGames, withOpening } from './gameStats';
import { GameFilters } from './GameFilters';
import { nameIn } from '../../shared/lib/logic';
import type { Progress } from '../../shared/lib/progress';
import type { Settings } from '../../shared/lib/settings';
import { shelfHeads, shelfIndex, shippedGames } from './shelf';
import { dropDocs, listDocs, loadDoc, saveDocs } from './store';
import { language, strings } from '../../shared/i18n/strings';
import {
  STUDY_VARIANTS,
  type StudyDoc,
  type StudyHead as Head,
  type StudyVariant,
  addLine,
  bookOfOpenings,
  dayNumber,
  docOfRecord,
  learnedBy,
  lineThrough,
  searchHeads,
  searchOpenings,
  studiedAs,
  studyNaming,
  textOf,
} from '../../shared/lib/study';
import { StudyExplorer, lineTo } from './StudyExplorer';
import { StudyGuess } from './StudyGuess';
import { StudyImport } from './StudyImport';
import { StudyQuiz } from './StudyQuiz';
import { StudyPosition } from './StudyPosition';
import { StudyReview } from './StudyReview';
import { StudyTrain } from './StudyTrain';
import { ask } from '../../shared/lib/transport';
import { VideoButton } from './VideoButton';

type StudyTab = 'openings' | 'books' | 'quiz' | 'games' | 'shelf';

/** What a list is searched for. */
interface Find {
  query: string;
  filter: GameFilter;
}

const NO_FIND: Find = { query: '', filter: NO_FILTER };

/** A document on the board. Until it is `kept` it only lives here: an opening being looked at. */
interface Open {
  doc: StudyDoc;
  kept: boolean;
  view: 'tree' | 'train' | 'guess';
  color: Color;
  /** Where the board starts, and where training and guessing begin. */
  at: number | null;
}

/** How a game goes on from here: the moves so far, and the start where it is not the usual one. */
export interface PlayFrom {
  variant: StudyVariant;
  line: WrittenMove[];
  fen?: string;
}

interface StudyPageProps {
  /** Those of every kind of chess. */
  openings: readonly OpeningInfo[];
  settings: Settings;
  update: (change: Partial<Settings>) => void;
  progress: Progress;
  record: (change: (progress: Progress) => Progress) => void;
  onPlay: (from: PlayFrom, human: Color) => void;
}

const SIDES: readonly Color[] = ['White', 'Black'];

/** Rows a list shows before it is asked for more. */
const ROWS = 60;
/** How long a change waits before it is written down, in milliseconds. */
const SAVE_MS = 400;
/** Games of an older version brought up to date at a time. */
const OLD_GAMES = 100;

const newId = (): string => crypto.randomUUID();
const nameOf = (opening: OpeningInfo): string => (language() === 'en' ? opening.name_en : opening.name);

function docOfOpening(opening: OpeningInfo, mirrored: boolean): StudyDoc {
  const { nodes } = addLine([], null, mirrored ? opening.mirrored : opening.moves);
  return {
    id: newId(),
    kind: 'book',
    name: nameOf(opening),
    variant: opening.variant,
    comment: language() === 'en' ? opening.about_en : opening.about,
    tags: [],
    nodes,
    updated: Date.now(),
  };
}

export function StudyPage({ openings: all, settings, update, progress, record, onPlay }: StudyPageProps) {
  const variant = settings.studyVariant;
  const openings = useMemo(() => all.filter((opening) => opening.variant === variant), [all, variant]);
  const [tab, setTab] = useState<StudyTab>('openings');
  const [open, setOpen] = useState<Open | null>(null);
  const [books, setBooks] = useState<Head[] | null>(null);
  const [games, setGames] = useState<Head[] | null>(null);
  /** The games shipped with the app, of the kind of chess they were asked for (roadmap 61). */
  const [shipped, setShipped] = useState<{ variant: StudyVariant; heads: Head[] } | null>(null);
  /** Kept here, so that it is still there when a game is closed again. */
  const [find, setFind] = useState(NO_FIND);
  const [notice, setNotice] = useState<{ text: string; bad?: boolean } | null>(null);
  const [importing, setImporting] = useState(false);
  /** A position is being set up for a new book. */
  const [placing, setPlacing] = useState(false);
  /** The books being gone over (roadmap 49). */
  const [review, setReview] = useState<StudyDoc[] | null>(null);

  const failed = useCallback((): void => setNotice({ text: strings.studyNoStore, bad: true }), []);
  const refresh = useCallback(async (): Promise<void> => {
    try {
      setBooks(await listDocs('book'));
      const kept = await listDocs('game');
      setGames(kept);
      // Games kept by an older version do not say which opening they are.
      const old = all.length > 0 ? kept.filter((head) => head.opening === undefined) : [];
      for (let at = 0; at < old.length; at += OLD_GAMES) {
        const docs = (await Promise.all(old.slice(at, at + OLD_GAMES).map((head) => loadDoc(head.id)))).filter(
          (doc) => doc !== null,
        );
        await saveDocs(docs.map((doc) => withOpening(doc, all)));
      }
      if (old.length > 0) setGames(await listDocs('game'));
    } catch {
      setBooks([]);
      setGames([]);
      failed();
    }
  }, [failed, all]);
  useEffect(() => void refresh(), [refresh]);
  useEffect(() => {
    if (tab !== 'shelf') return undefined;
    let left = false;
    shippedGames(variant).then(
      (list) => {
        if (!left) setShipped({ variant, heads: shelfHeads(list, variant, openings, strings.gamesUnnamed) });
      },
      (error: Error) => {
        if (left) return;
        setShipped({ variant, heads: [] });
        setNotice({ text: error.message, bad: true });
      },
    );
    return () => {
      left = true;
    };
  }, [tab, variant, openings]);

  // What is changed is written down a moment later, or when the page is left.
  const waiting = useRef<{ doc: StudyDoc; timer: number } | null>(null);
  const write = useCallback((): void => {
    const last = waiting.current;
    if (!last) return;
    waiting.current = null;
    window.clearTimeout(last.timer);
    saveDocs([last.doc]).catch(failed);
  }, [failed]);
  useEffect(() => write, [write]);
  const change = (changed: StudyDoc): void => {
    const doc = withOpening(changed, all);
    setOpen((before) => (before ? { ...before, doc } : before));
    if (!open?.kept) return;
    if (waiting.current) window.clearTimeout(waiting.current.timer);
    waiting.current = { doc, timer: window.setTimeout(write, SAVE_MS) };
  };

  const show = (next: Omit<Open, 'color' | 'at'> & Partial<Open>): void => {
    setNotice(null);
    setOpen({ color: 'White', at: null, ...next });
  };
  const keep = async (docs: StudyDoc[]): Promise<void> => {
    try {
      await saveDocs(docs);
      await refresh();
    } catch {
      failed();
    }
  };
  const openDoc = async (id: string, view: Open['view'] = 'tree', color: Color = 'White'): Promise<void> => {
    try {
      const doc = await loadDoc(id);
      if (doc) show({ doc, kept: true, view, color });
    } catch {
      failed();
    }
  };
  /** A game shipped with the app: it is the player's own once it is kept. */
  const openShipped = async (index: number, view: Open['view'] = 'tree', color: Color = 'White'): Promise<void> => {
    const res = await ask({ type: 'LibraryGame', variant, index });
    if (res.type !== 'Records') {
      setNotice({ text: res.type === 'Error' ? res.message : strings.errorUnexpectedReply, bad: true });
      return;
    }
    const doc = docOfRecord(res.records[0], 'game', strings.gamesUnnamed, newId(), Date.now());
    show({ doc: withOpening(doc, all), kept: false, view, color });
  };
  const close = async (): Promise<void> => {
    write();
    setOpen(null);
    await refresh();
  };
  const remove = async (id: string): Promise<void> => {
    try {
      await dropDocs([id]);
      await refresh();
    } catch {
      failed();
    }
  };
  /** The books or games of this kind of chess. A game that is neither kind is shown with both. */
  const mine = (heads: Head[] | null): Head[] | null =>
    heads && heads.filter((head) => (studiedAs(head.variant) ?? variant) === variant);
  const newBook = async (doc: Partial<StudyDoc> = {}): Promise<void> => {
    const book: StudyDoc = {
      id: newId(),
      kind: 'book',
      name: strings.bookNewName((mine(books)?.length ?? 0) + 1),
      variant,
      tags: [],
      nodes: [],
      updated: Date.now(),
      ...doc,
    };
    await keep([book]);
    show({ doc: book, kept: true, view: 'tree' });
  };

  const told = notice && (
    <p className={`notice${notice.bad ? ' warning' : ''}`} role="status" data-study-notice="">
      {notice.text}
    </p>
  );

  /** The positions due today, of one book or of all. */
  const goOver = async (ids: readonly string[]): Promise<void> => {
    try {
      const docs = (await Promise.all(ids.map(loadDoc))).filter((doc) => doc !== null);
      setNotice(null);
      if (docs.length > 0) setReview(docs);
    } catch {
      failed();
    }
  };
  if (review) {
    const done = (): void => {
      setReview(null);
      void refresh();
    };
    return (
      <StudyReview
        docs={review}
        settings={settings}
        onChange={(doc) => void saveDocs([doc]).catch(failed)}
        onBack={done}
      />
    );
  }

  if (placing) {
    return (
      <StudyPosition
        key={variant}
        variant={variant}
        onBack={() => setPlacing(false)}
        onDone={(fen) => {
          setPlacing(false);
          void newBook({ fen });
        }}
      />
    );
  }

  if (open) {
    const { doc, view, color, at } = open;
    const toTree = (): void => setOpen({ ...open, view: 'tree' });
    if (view === 'train')
      return (
        <StudyTrain
          key={`${doc.id}-${color}`}
          doc={doc}
          color={color}
          from={at}
          settings={settings}
          onChange={change}
          onBack={toTree}
        />
      );
    if (view === 'guess')
      return (
        <StudyGuess key={`${doc.id}-${color}`} doc={doc} color={color} from={at} settings={settings} onBack={toTree} />
      );
    const book = doc.kind === 'book';
    const played = studiedAs(doc.variant);
    const sideOf = (side: Color): string => nameIn(studyNaming(doc.variant), side);
    return (
      <StudyExplorer
        key={doc.id}
        doc={doc}
        onChange={change}
        onBack={() => void close()}
        settings={settings}
        openings={openings}
        startAt={at}
        about={told}
        onNotice={(text) => setNotice({ text })}
        actions={(here, bottom) => (
          <>
            {!open.kept && (
              <button
                type="button"
                className="primary"
                data-study-keep=""
                onClick={() => {
                  setOpen({ ...open, kept: true, at: here });
                  setNotice({ text: strings.studySaved });
                  void keep([doc]);
                }}
              >
                {book ? strings.openingToBook : strings.gameKeep}
              </button>
            )}
            {book
              ? SIDES.map((side) => (
                  <button
                    key={side}
                    type="button"
                    data-study-train={side}
                    disabled={doc.nodes.length === 0}
                    onClick={() => setOpen({ ...open, view: 'train', color: side, at: null })}
                  >
                    {strings.bookTrainAs(sideOf(side))}
                  </button>
                ))
              : SIDES.map((side) => (
                  <button
                    key={side}
                    type="button"
                    data-study-guess={side}
                    disabled={lineThrough(doc.nodes, null).length === 0}
                    onClick={() => setOpen({ ...open, view: 'guess', color: side, at: null })}
                  >
                    {strings.gameGuessAs(sideOf(side))}
                  </button>
                ))}
            <button
              type="button"
              data-study-play=""
              disabled={!played}
              onClick={() => {
                if (played)
                  onPlay({ variant: played, line: lineTo(doc, here), ...(doc.fen ? { fen: doc.fen } : {}) }, bottom);
              }}
            >
              {strings.gamePlayOn}
            </button>
            <VideoButton
              doc={doc}
              at={here}
              bottom={bottom}
              settings={settings}
              onNotice={(text) => setNotice({ text })}
            />
          </>
        )}
      />
    );
  }

  const today = dayNumber(Date.now());
  const shown =
    tab === 'shelf' ? (shipped?.variant === variant ? shipped.heads : null) : mine(tab === 'books' ? books : games);
  const openHead = (id: string, view?: Open['view'], color?: Color): void => {
    const index = shelfIndex(id);
    void (index === null ? openDoc(id, view, color) : openShipped(index, view, color));
  };
  const due = tab === 'books' ? (shown ?? []).filter((head) => learnedBy(head, today).due > 0) : [];
  const tabs: [StudyTab, string][] = [
    ['openings', strings.studyOpenings],
    ['books', strings.studyBooks],
    ['quiz', strings.studyQuiz],
    ['games', strings.studyGames],
    ['shelf', strings.studyShelf],
  ];
  return (
    <div className={`club-page study${tab === 'quiz' ? ' with-board' : ''}`} data-study={tab}>
      <header className="club-head">
        <h1 className="page-title">{strings.studyTitle}</h1>
        <div className="segmented" role="radiogroup" aria-label={strings.studyKind}>
          {STUDY_VARIANTS.map((id) => (
            <button
              key={id}
              type="button"
              role="radio"
              aria-checked={variant === id}
              className={variant === id ? 'active' : ''}
              data-study-kind={id}
              onClick={() => {
                update({ studyVariant: id });
                setNotice(null);
                setFind(NO_FIND);
              }}
            >
              {strings.studyKindName(id)}
            </button>
          ))}
        </div>
        <div className="segmented many study-tabs" role="tablist" aria-label={strings.studyTitle}>
          {tabs.map(([id, label]) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={tab === id}
              className={tab === id ? 'active' : ''}
              data-study-tab={id}
              onClick={() => {
                setTab(id);
                setNotice(null);
                setImporting(false);
                setFind(NO_FIND);
              }}
            >
              {label}
            </button>
          ))}
        </div>
      </header>
      {told}
      {tab === 'openings' && (
        <Openings
          key={variant}
          variant={variant}
          openings={openings}
          settings={settings}
          onShow={(opening, mirrored, view, color) => {
            const doc = docOfOpening(opening, mirrored);
            show({ doc, kept: false, view, color, at: null });
          }}
          onPlay={(line, human) => onPlay({ variant, line: [...line] }, human)}
          onAll={() => void newBook({ name: strings.openingAllBook, nodes: bookOfOpenings(openings, language()) })}
        />
      )}
      {tab === 'quiz' && (
        <StudyQuiz
          key={variant}
          variant={variant}
          openings={openings}
          settings={settings}
          progress={progress}
          record={record}
        />
      )}
      {(tab === 'books' || tab === 'games' || tab === 'shelf') && (
        <section className="club-section">
          <p className="hint">
            {tab === 'books'
              ? strings.booksHint
              : tab === 'games'
                ? strings.gamesHint(variant === 'xiangqi')
                : strings.shelfHint}
          </p>
          <div className="builder-tools" hidden={tab === 'shelf'}>
            {due.length > 0 && (
              <button
                type="button"
                className="primary"
                data-book-review=""
                onClick={() => void goOver(due.map((head) => head.id))}
              >
                {strings.recallToday(due.reduce((sum, head) => sum + learnedBy(head, today).due, 0))}
              </button>
            )}
            {tab === 'books' && (
              <button
                type="button"
                className={due.length > 0 ? '' : 'primary'}
                data-book-new=""
                onClick={() => void newBook()}
              >
                {strings.bookNew}
              </button>
            )}
            {tab === 'books' && (
              <button type="button" data-book-position="" onClick={() => setPlacing(true)}>
                {strings.positionBook}
              </button>
            )}
            <button
              type="button"
              className={tab === 'games' ? 'primary' : ''}
              data-study-import=""
              aria-expanded={importing}
              onClick={() => setImporting(!importing)}
            >
              {tab === 'books' ? strings.bookImport : strings.gamesImport}
            </button>
          </div>
          {importing && (
            <StudyImport
              kind={tab === 'books' ? 'book' : 'game'}
              variant={variant}
              onDone={(docs, said) => {
                setNotice(said);
                if (docs.length === 0) return;
                setImporting(false);
                void keep(docs.map((doc) => withOpening(doc, all)));
              }}
            />
          )}
          <DocList
            key={`${tab}-${variant}`}
            heads={shown}
            find={find}
            onFind={setFind}
            tools={
              tab !== 'books'
                ? (heads, filter, setFilter) => (
                    <GameFilters
                      variant={variant}
                      openings={openings}
                      all={shown ?? []}
                      found={heads}
                      filter={filter}
                      onFilter={setFilter}
                    />
                  )
                : undefined
            }
            empty={tab === 'books' ? strings.bookEmpty : tab === 'games' ? strings.gamesEmpty : strings.shelfEmpty}
            onOpen={openHead}
            onRemove={tab === 'shelf' ? undefined : (id) => void remove(id)}
            extra={(head) =>
              tab === 'books' && head.moves > 0 ? (
                <>
                  {learnedBy(head, today).due > 0 && (
                    <button
                      type="button"
                      data-book-due={learnedBy(head, today).due}
                      onClick={() => void goOver([head.id])}
                    >
                      {strings.recallOneBook(learnedBy(head, today).due)}
                    </button>
                  )}
                  <button
                    type="button"
                    data-book-train={head.id}
                    onClick={() => void openDoc(head.id, 'train', 'White')}
                  >
                    {strings.openingTrain}
                  </button>
                </>
              ) : tab !== 'books' && head.moves > 0 ? (
                <button
                  type="button"
                  data-game-guess={head.id}
                  onClick={() => openHead(head.id, 'guess', head.result === '0-1' ? 'Black' : 'White')}
                >
                  {strings.gameGuess}
                </button>
              ) : null
            }
          />
          {tab === 'shelf' && shown !== null && shown.length > 0 && (
            <p className="meta">{strings.shelfSources[variant]}</p>
          )}
        </section>
      )}
    </div>
  );
}

interface OpeningsProps {
  variant: StudyVariant;
  openings: readonly OpeningInfo[];
  settings: Settings;
  onShow: (opening: OpeningInfo, mirrored: boolean, view: Open['view'], color: Color) => void;
  onPlay: (line: readonly WrittenMove[], human: Color) => void;
  onAll: () => void;
}

/** The openings with a name; each has a line on either wing. */
function Openings({ variant, openings, settings, onShow, onPlay, onAll }: OpeningsProps) {
  const [left, setLeft] = useState<Record<string, boolean>>({});
  const [query, setQuery] = useState('');
  const found = searchOpenings(openings, query);
  return (
    <section className="club-section">
      <div className="club-head">
        <p className="hint">{strings.openingsHint}</p>
        <button type="button" data-openings-all="" onClick={onAll}>
          {strings.openingAllToBook}
        </button>
      </div>
      <label className="field">
        <span>{strings.openingsSearch}</span>
        <input name="opening-search" type="search" value={query} onChange={(event) => setQuery(event.target.value)} />
      </label>
      <p className="meta">{strings.openingsCount(found.length)}</p>
      <ul className="opening-list">
        {found.map((opening) => {
          const mirrored = left[opening.id] ?? false;
          const line = mirrored ? opening.mirrored : opening.moves;
          return (
            <li key={opening.id} data-opening-card={opening.id}>
              <h3>{nameOf(opening)}</h3>
              <p className="drill-note">{language() === 'en' ? opening.about_en : opening.about}</p>
              <p className="study-line">{line.map((mv) => textOf(mv, settings.traditional)).join(' ')}</p>
              <div className="builder-tools">
                <button
                  type="button"
                  className="primary"
                  data-opening-show=""
                  onClick={() => onShow(opening, mirrored, 'tree', 'White')}
                >
                  {strings.openingShow}
                </button>
                <button
                  type="button"
                  data-opening-train=""
                  onClick={() => onShow(opening, mirrored, 'train', line.length % 2 === 0 ? 'Black' : 'White')}
                >
                  {strings.openingTrain}
                </button>
                {SIDES.map((side) => (
                  <button key={side} type="button" data-opening-play={side} onClick={() => onPlay(line, side)}>
                    {strings.openingPlayAs(nameIn(studyNaming(variant), side))}
                  </button>
                ))}
                {opening.mirrored.length > 0 && (
                  <button
                    type="button"
                    className="ghost"
                    data-opening-wing={mirrored ? 'left' : 'right'}
                    onClick={() => setLeft({ ...left, [opening.id]: !mirrored })}
                  >
                    ⇄ {mirrored ? strings.openingWingLeft : strings.openingWingRight}
                  </button>
                )}
              </div>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

interface DocListProps {
  heads: Head[] | null;
  empty: string;
  find: Find;
  onFind: (find: Find) => void;
  /** Above the list: the filters, and what the games that fit them say. */
  tools?: (found: readonly Head[], filter: GameFilter, setFilter: (filter: GameFilter) => void) => ReactNode;
  onOpen: (id: string) => void;
  /** Absent where nothing can be deleted: the games shipped with the app. */
  onRemove?: (id: string) => void;
  extra: (head: Head) => ReactNode;
}

/** The books or the games kept on this computer, or the games shipped with the app. */
function DocList({ heads, empty, find, onFind, tools, onOpen, onRemove, extra }: DocListProps) {
  const { query, filter } = find;
  const [rows, setRows] = useState(ROWS);
  /** The one whose deletion was asked for once. */
  const [asked, setAsked] = useState<string | null>(null);
  // There may be tens of thousands: they are only looked through again when the search changes.
  const found = useMemo(() => filterGames(searchHeads(heads ?? [], query), filter), [heads, query, filter]);
  if (heads === null) return <p className="hint">{strings.studyLoading}</p>;
  if (heads.length === 0) return <p className="hint">{empty}</p>;
  const games = heads[0].kind === 'game';
  return (
    <>
      {games && (
        <label className="field">
          <span>{strings.gamesSearch}</span>
          <input
            name="study-search"
            type="search"
            value={query}
            onChange={(event) => {
              onFind({ query: event.target.value, filter });
              setRows(ROWS);
            }}
          />
        </label>
      )}
      {tools?.(found, filter, (next) => {
        onFind({ query, filter: next });
        setRows(ROWS);
      })}
      {games && <p className="meta">{strings.gamesCount(found.length, heads.length)}</p>}
      <ul className="doc-list" data-docs={found.length}>
        {found.slice(0, rows).map((head) => (
          <li key={head.id} data-doc={head.id}>
            <button type="button" className="ghost doc-open" onClick={() => onOpen(head.id)}>
              <strong>{head.name || strings.gamesUnnamed}</strong>
              <span className="meta">
                {[
                  head.result,
                  head.date,
                  head.event === head.name ? '' : head.event,
                  games ? strings.gamesMoves(head.moves) : strings.bookMoves(head.moves),
                  head.learn
                    ? strings.bookLearned(
                        learnedBy(head, dayNumber(Date.now())).known,
                        learnedBy(head, dayNumber(Date.now())).learning,
                      )
                    : '',
                ]
                  .filter(Boolean)
                  .join(' · ')}
              </span>
            </button>
            {extra(head)}
            {onRemove && (
              <button
                type="button"
                className={asked === head.id ? 'danger' : 'ghost'}
                data-doc-remove=""
                onBlur={() => setAsked(null)}
                onClick={() => {
                  if (asked === head.id) onRemove(head.id);
                  else setAsked(head.id);
                }}
              >
                {asked === head.id ? strings.bookDeleteConfirm : strings.bookDelete}
              </button>
            )}
          </li>
        ))}
      </ul>
      {found.length > rows && (
        <button type="button" onClick={() => setRows(rows + ROWS)}>
          {strings.gamesMore}
        </button>
      )}
    </>
  );
}
