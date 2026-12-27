import { useEffect, useMemo, useState } from 'react';
import type { CSSProperties } from 'react';
import type { PieceEntry, PieceSheet, Square, VariantSummary } from '../../shared/protocol';
import { filterPieces, libraryFamilies, moveLines, pieceTraits, sameSquare } from './logic';
import { PieceImage } from './PieceIcon';
import { localName, strings } from './strings';
import { ask } from './transport';

interface LibraryProps {
  pieces: PieceEntry[] | null;
  variants: VariantSummary[];
  /** The piece to open, from outside (the legend of a game). */
  open: string | null;
  onOpen: (id: string | null) => void;
}

/** The piece library: a grid of every piece of the catalog, and one page per piece. */
export function Library({ pieces, variants, open, onOpen }: LibraryProps) {
  const [family, setFamily] = useState('');
  const [search, setSearch] = useState('');
  const families = useMemo(() => libraryFamilies((pieces ?? []).map((entry) => entry.card.info.family)), [pieces]);
  if (!pieces) return <p className="library-loading">{strings.libraryLoading}</p>;
  const selected = open ? pieces.find((entry) => entry.card.info.id === open) : undefined;
  if (selected) return <PiecePage entry={selected} variants={variants} onBack={() => onOpen(null)} />;
  const shown = filterPieces(
    pieces.map((entry) => ({ ...entry, info: entry.card.info })),
    family,
    search,
  );
  return (
    <section className="library" aria-label={strings.libraryTitle}>
      <header className="library-head">
        <div>
          <h1>{strings.libraryTitle}</h1>
          <p className="hint">{strings.libraryIntro(pieces.length)}</p>
        </div>
        <input
          className="library-search"
          type="search"
          value={search}
          placeholder={strings.librarySearch}
          aria-label={strings.librarySearch}
          onChange={(event) => setSearch(event.target.value)}
        />
      </header>
      <div className="family-filter" role="tablist">
        {['', ...families].map((id) => (
          <button
            key={id || 'all'}
            type="button"
            role="tab"
            aria-selected={family === id}
            className={family === id ? 'active' : ''}
            data-family={id || 'all'}
            onClick={() => setFamily(id)}
          >
            {id ? strings.familyName(id) : strings.libraryAll}
          </button>
        ))}
      </div>
      {shown.length === 0 && <p className="hint">{strings.libraryEmpty}</p>}
      <ul className="piece-grid">
        {shown.map((entry) => {
          const info = entry.card.info;
          return (
            <li key={info.id}>
              <button type="button" className="piece-card" data-piece={info.id} onClick={() => onOpen(info.id)}>
                <span className="piece-card-art">
                  <PieceImage piece={info} kind={info.id} color="White" />
                </span>
                <span className="piece-card-name">{localName(info)}</span>
                <span className="piece-card-meta">
                  {strings.familyName(info.family)} · {info.royal ? strings.legendRoyal : info.value}
                </span>
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

function PiecePage({ entry, variants, onBack }: { entry: PieceEntry; variants: VariantSummary[]; onBack: () => void }) {
  const info = entry.card.info;
  const [sheet, setSheet] = useState<PieceSheet | null>(null);
  const [failed, setFailed] = useState<string | null>(null);
  useEffect(() => {
    let cancelled = false;
    setSheet(null);
    setFailed(null);
    void ask({ type: 'PieceSheet', id: info.id }).then((res) => {
      if (cancelled) return;
      if (res.type === 'Sheet') setSheet(res.sheet);
      else setFailed(res.type === 'Error' ? res.message : strings.errorUnexpectedReply);
    });
    return () => {
      cancelled = true;
    };
  }, [info.id]);
  const lookup = { pieces: [info, ...entry.card.related], tiles: entry.card.tiles };
  const moves = moveLines(info, lookup);
  const traits = pieceTraits(info, lookup);
  const usedIn = entry.variants
    .map((id) => variants.find((variant) => variant.id === id))
    .filter((variant): variant is VariantSummary => variant !== undefined);
  return (
    <article className="piece-page" data-piece={info.id}>
      <button type="button" className="ghost library-back" onClick={onBack}>
        {strings.libraryBack}
      </button>
      <div className="piece-page-top">
        <div className="piece-hero">
          <span className="hero-art light">
            <PieceImage piece={info} kind={info.id} color="White" />
          </span>
          <span className="hero-art dark">
            <PieceImage piece={info} kind={info.id} color="Black" />
          </span>
          <h1>{localName(info)}</h1>
          <p className="piece-family">{strings.familyName(info.family)}</p>
          <p className="hint">{strings.familyNote(info.family)}</p>
          <p className="piece-value">{info.royal ? strings.libraryRoyal : strings.libraryValue(info.value)}</p>
        </div>
        <div className="piece-diagram-box">
          <h2>{strings.libraryDiagramTitle}</h2>
          {sheet ? <MoveDiagram sheet={sheet} /> : <div className="diagram-placeholder">{failed ?? strings.libraryLoading}</div>}
          <ul className="diagram-legend">
            <li><span className="mark move" />{strings.legendMove}</li>
            <li><span className="mark capture" />{strings.legendCapture}</li>
            {sheet && sheet.first_moves.length > 0 && <li><span className="mark first" />{strings.legendFirst}</li>}
            {sheet && (sheet.screen_moves.length > 0 || sheet.screen_captures.length > 0) && (
              <li><span className="mark screen" />{strings.legendScreen}</li>
            )}
            {sheet && sheet.landings.length > 0 && <li><span className="mark landing" />{strings.legendLanding}</li>}
          </ul>
          <p className="hint">{strings.libraryDiagramNote}</p>
        </div>
      </div>
      <section className="piece-section">
        <h2>{strings.libraryMovesTitle}</h2>
        <ul className="piece-lines">
          {moves.map((line) => (
            <li key={line}>{line}</li>
          ))}
        </ul>
      </section>
      <section className="piece-section">
        <h2>{strings.libraryAbilitiesTitle}</h2>
        {traits.length === 0 ? (
          <p className="hint">{strings.libraryNoAbilities}</p>
        ) : (
          <ul className="piece-lines">
            {traits.map((line) => (
              <li key={line}>{line.charAt(0).toUpperCase() + line.slice(1)}.</li>
            ))}
          </ul>
        )}
        {info.tags.length > 0 && (
          <p className="piece-tags">
            {strings.libraryTagsTitle}:{' '}
            {info.tags.map((tag) => (
              <span key={tag} className="tag">
                {strings.tagName(tag)}
              </span>
            ))}
          </p>
        )}
      </section>
      <section className="piece-section">
        <h2>{strings.libraryVariantsTitle}</h2>
        {usedIn.length === 0 ? (
          <p className="hint">{strings.libraryNoVariants}</p>
        ) : (
          <p className="variant-chips">
            {usedIn.map((variant) => (
              <span key={variant.id} className="chip">
                {localName(variant)}
              </span>
            ))}
          </p>
        )}
      </section>
    </article>
  );
}


/** The board of a movement sheet: the piece in the middle and a mark on every square it reaches. */
export function MoveDiagram({ sheet }: { sheet: PieceSheet }) {
  const info = sheet.card.info;
  const has = (list: Square[], square: Square): boolean => list.some((other) => sameSquare(other, square));
  const rows: Square[][] = [];
  for (let rank = sheet.size - 1; rank >= 0; rank -= 1) {
    const row: Square[] = [];
    for (let file = 0; file < sheet.size; file += 1) row.push({ file, rank });
    rows.push(row);
  }
  return (
    <div className="move-diagram" style={{ '--files': sheet.size } as CSSProperties} data-size={sheet.size}>
      {rows.flat().map((square) => {
        const screenMove = has(sheet.screen_moves, square);
        const screenCapture = has(sheet.screen_captures, square);
        const marks: string[] = [];
        if (has(sheet.moves, square) || screenMove) marks.push('move');
        if (has(sheet.first_moves, square)) marks.push('first');
        if (has(sheet.captures, square) || screenCapture) marks.push('capture');
        // Squares reached only over a screen carry a corner on top of their move or capture mark.
        if ((screenMove && !has(sheet.moves, square)) || (screenCapture && !has(sheet.captures, square))) marks.push('screen');
        if (has(sheet.landings, square)) marks.push('landing');
        const light = (square.file + square.rank) % 2 === 1;
        const origin = sameSquare(square, sheet.origin);
        return (
          <span
            key={`${square.file}-${square.rank}`}
            className={`diagram-square ${light ? 'light' : 'dark'}${origin ? ' origin' : ''}`}
            data-marks={marks.join(' ') || undefined}
          >
            {origin && <PieceImage piece={info} kind={info.id} color="White" />}
            {marks.map((mark) => (
              <span key={mark} className={`mark ${mark}`} />
            ))}
          </span>
        );
      })}
    </div>
  );
}
