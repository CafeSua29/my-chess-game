import { Fragment, useEffect, useMemo, useState } from 'react';
import type { CSSProperties, ReactNode } from 'react';
import type {
  Carried,
  PieceEntry,
  PieceInfo,
  Response,
  Square,
  TileInfo,
  VariantInfo,
  VariantSummary,
  ViewCell,
} from '../../../../shared/protocol/index';
import {
  boardPlacement,
  carriedAt,
  cellShade,
  goalLine,
  guideMaps,
  halfTurn,
  nativeBoard,
  portalEnds,
  portalIndexAt,
  riverAbove,
  sameSquare,
  specialRuleLines,
  squareName,
  tileRule,
  toldZones,
  zonesAt,
} from '../../shared/lib/logic';
import { PointLines, ShapeLines } from '../../shared/board/BoardLines';
import { PieceIcon, PieceImage } from '../../shared/board/PieceIcon';
import { localDescription, localName, strings } from '../../shared/i18n/strings';
import { ask } from '../../shared/lib/transport';

type GuideTab = 'rules' | 'tiles' | 'maps';

/** A map variant as `PreviewVariant` gives it: its rules and its starting board. */
interface Preview {
  info: VariantInfo;
  cells: ViewCell[];
  tiles: number[];
  /** The pieces that start on board of others. */
  carried: Carried[];
  /** Where pieces start face down (roadmap 44). */
  facedown?: Square[];
}

interface GuideProps {
  variants: VariantSummary[];
  pieces: PieceEntry[] | null;
  onOpenPiece: (id: string) => void;
  onPlay: (variant: string) => void;
}

/** Writes `**bold**` spans of a guide line in bold. */
function rich(line: string): ReactNode {
  return line
    .split('**')
    .map((part, index) =>
      index % 2 === 1 ? <strong key={index}>{part}</strong> : <Fragment key={index}>{part}</Fragment>,
    );
}

/** The user guide: the common rules, every tile and object, and every special map. */
export function Guide({ variants, pieces, onOpenPiece, onPlay }: GuideProps) {
  const [tab, setTab] = useState<GuideTab>('rules');
  const [tiles, setTiles] = useState<TileInfo[] | null>(null);
  const [previews, setPreviews] = useState<Record<string, Preview | string>>({});
  const maps = useMemo(() => guideMaps(variants), [variants]);

  useEffect(() => {
    let cancelled = false;
    void ask({ type: 'ListTiles' }).then((res) => {
      if (!cancelled && res.type === 'Tiles') setTiles(res.tiles);
    });
    // Every map is previewed once: the tile list says which maps use each tile.
    void Promise.all(
      maps.map(async (variant) => [variant.id, await ask({ type: 'PreviewVariant', variant: variant.id })] as const),
    ).then((replies) => {
      if (cancelled) return;
      const next: Record<string, Preview | string> = {};
      for (const [id, res] of replies) next[id] = previewOf(res);
      setPreviews(next);
    });
    return () => {
      cancelled = true;
    };
  }, [maps]);

  const library = useMemo(() => (pieces ?? []).map((entry) => entry.card.info), [pieces]);

  return (
    <section className="guide" aria-label={strings.guideTitle}>
      <header className="library-head">
        <div>
          <h1>{strings.guideTitle}</h1>
          <p className="hint">{strings.guideIntro}</p>
        </div>
      </header>
      <div className="family-filter guide-tabs" role="tablist">
        {(
          [
            ['rules', strings.guideTabRules],
            ['tiles', strings.guideTabTiles],
            ['maps', strings.guideTabMaps],
          ] as [GuideTab, string][]
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={tab === id}
            className={tab === id ? 'active' : ''}
            data-guide-tab={id}
            onClick={() => setTab(id)}
          >
            {label}
          </button>
        ))}
      </div>
      {tab === 'rules' && <RulesTab />}
      {tab === 'tiles' && <TilesTab tiles={tiles} library={library} maps={maps} previews={previews} />}
      {tab === 'maps' && <MapsTab maps={maps} previews={previews} onOpenPiece={onOpenPiece} onPlay={onPlay} />}
    </section>
  );
}

function previewOf(res: Response): Preview | string {
  if (res.type === 'Preview')
    return { info: res.info, cells: res.cells, tiles: res.tiles, carried: res.carried, facedown: res.facedown ?? [] };
  return res.type === 'Error' ? res.message : strings.errorUnexpectedReply;
}

function RulesTab() {
  return (
    <div className="guide-rules">
      {strings.guideSections().map((section) => (
        <article key={section.id} className="guide-card" data-section={section.id}>
          <h2>{section.title}</h2>
          {section.lines.map((line) => (
            <p key={line}>{rich(line)}</p>
          ))}
        </article>
      ))}
    </div>
  );
}

function TilesTab({
  tiles,
  library,
  maps,
  previews,
}: {
  tiles: TileInfo[] | null;
  library: PieceInfo[];
  maps: VariantSummary[];
  previews: Record<string, Preview | string>;
}) {
  if (!tiles) return <p className="hint">{strings.libraryLoading}</p>;
  const lookup = { pieces: library, tiles };
  const usedIn = (tile: TileInfo): VariantSummary[] =>
    maps.filter((variant) => {
      const preview = previews[variant.id];
      return typeof preview === 'object' && preview.info.tiles.some((other) => other.id === tile.id);
    });
  return (
    <div className="guide-tiles">
      <p className="hint">{strings.guideTilesIntro}</p>
      <ul className="tile-list">
        {tiles.map((tile) => {
          const found = usedIn(tile);
          return (
            <li key={tile.id} className="guide-card tile-card" data-tile={tile.id}>
              <span className={`swatch big has-tile tile-${tile.id}`}>
                <span className="terrain">{tile.drift ? arrowOf(tile.drift) : tile.symbol}</span>
              </span>
              <div>
                <h2>{localName(tile)}</h2>
                <p className="tile-rule">{tileRule(tile, lookup)}</p>
                {strings.tileTip(tile.id) && <p>{strings.tileTip(tile.id)}</p>}
                <p className="hint">
                  {found.length > 0
                    ? `${strings.guideTileUsedIn}: ${found.map((variant) => localName(variant)).join(', ')}`
                    : strings.guideTileUnused}
                </p>
              </div>
            </li>
          );
        })}
      </ul>
    </div>
  );
}

/** The drift arrow of a current, as White sees the board. */
function arrowOf(drift: readonly [number, number]): string {
  const arrows: Record<string, string> = { '0,1': '↑', '0,-1': '↓', '1,0': '→', '-1,0': '←' };
  return arrows[`${Math.sign(drift[0])},${Math.sign(drift[1])}`] ?? '';
}

function MapsTab({
  maps,
  previews,
  onOpenPiece,
  onPlay,
}: {
  maps: VariantSummary[];
  previews: Record<string, Preview | string>;
  onOpenPiece: (id: string) => void;
  onPlay: (variant: string) => void;
}) {
  const [chosen, setChosen] = useState<string | null>(null);
  if (maps.length === 0) return <p className="hint">{strings.guideMapsEmpty}</p>;
  const current = maps.find((variant) => variant.id === chosen) ?? maps[0];
  const preview = previews[current.id];
  return (
    <div className="guide-maps">
      <p className="hint">{strings.guideMapsIntro}</p>
      <div className="guide-maps-body">
        <ul className="map-list" role="listbox" aria-label={strings.guideTabMaps}>
          {maps.map((variant) => (
            <li key={variant.id}>
              <button
                type="button"
                role="option"
                aria-selected={variant.id === current.id}
                className={variant.id === current.id ? 'active' : ''}
                data-map={variant.id}
                onClick={() => setChosen(variant.id)}
              >
                <span>{localName(variant)}</span>
                <small>
                  {variant.geometry === 'round'
                    ? strings.guideRoundSize(variant.width)
                    : strings.guideMapSize(variant.width, variant.height)}
                </small>
              </button>
            </li>
          ))}
        </ul>
        <article className="map-page" data-map={current.id}>
          <header>
            <h2>{localName(current)}</h2>
            <button type="button" className="primary" onClick={() => onPlay(current.id)}>
              {strings.guidePlay}
            </button>
          </header>
          <p>{localDescription(current)}</p>
          {preview === undefined && <p className="hint">{strings.libraryLoading}</p>}
          {typeof preview === 'string' && <p className="error">{strings.guidePreviewFailed(preview)}</p>}
          {typeof preview === 'object' && <MapDetails preview={preview} onOpenPiece={onOpenPiece} />}
        </article>
      </div>
    </div>
  );
}

function MapDetails({ preview, onOpenPiece }: { preview: Preview; onOpenPiece: (id: string) => void }) {
  const { info } = preview;
  const rules: string[] = [];
  if (info.fog) rules.push(strings.guideFogRule);
  if (info.max_hidden > 0) rules.push(strings.ambushRule(info.max_hidden));
  const goal = goalLine(info);
  if (goal) rules.push(goal);
  for (const zone of toldZones(info)) if (zone.id !== info.goal?.zone) rules.push(strings.zoneName(zone.id));
  if (info.atomic > 0) rules.push(strings.atomicRule(info.atomic));
  if (info.forced_capture) rules.push(strings.forcedCaptureRule(!info.max_capture));
  if (info.chain_captures) rules.push(strings.chainCaptureRule);
  rules.push(...specialRuleLines(info));
  return (
    <div className="map-details">
      <MiniBoard preview={preview} />
      <section>
        <h3>{strings.guideMapTiles}</h3>
        <ul className="map-tiles">
          {info.tiles.slice(1).map((tile) => (
            <li key={tile.id}>
              <span className={`swatch has-tile tile-${tile.id}`}>
                <span className="terrain">{tile.drift ? arrowOf(tile.drift) : tile.symbol}</span>
              </span>
              <span>
                <strong>{localName(tile)}</strong> {tileRule(tile, info)}
                {strings.tileTip(tile.id) && <span className="hint block">{strings.tileTip(tile.id)}</span>}
              </span>
            </li>
          ))}
          {info.portals.map((portal, index) => (
            <li key={`portal-${index}`}>
              <span className="swatch">
                <span className={`portal portal-${index % 6}`}>{index + 1}</span>
              </span>
              <span>
                <strong>{strings.portalName(index + 1)}</strong> {portalEnds(portal)}
                {portal.one_way && ` (${strings.portalOneWay})`}
              </span>
            </li>
          ))}
        </ul>
        {info.portals.length > 0 && <p className="hint">{strings.portalLegend}</p>}
      </section>
      {info.events.length > 0 && (
        <section>
          <h3>{strings.guideMapEvents}</h3>
          <ul className="piece-lines">
            {info.events.map((event, index) => (
              <li key={index}>
                {strings.guideEvent(event.first, event.every, event.set.length)}{' '}
                <span className="hint">
                  {event.set
                    .map(
                      (change) =>
                        `${squareName(change.square)} → ${change.tile === 0 ? strings.plainTile : localName(info.tiles[change.tile] ?? { name: '?', name_en: '' })}`,
                    )
                    .join(', ')}
                </span>
              </li>
            ))}
          </ul>
        </section>
      )}
      <section>
        <h3>{strings.guideMapRules}</h3>
        {rules.length === 0 ? (
          <p className="hint">{strings.guideNoMapRules}</p>
        ) : (
          <ul className="piece-lines">
            {rules.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
        )}
      </section>
      <section>
        <h3>{strings.guideMapPieces}</h3>
        <p className="variant-chips">
          {info.pieces.map((piece) => (
            <button
              key={piece.id}
              type="button"
              className="chip piece-chip"
              data-piece={piece.id}
              onClick={() => onOpenPiece(piece.id)}
            >
              <PieceImage piece={piece} kind={piece.id} color="White" />
              {localName(piece)}
            </button>
          ))}
        </p>
      </section>
    </div>
  );
}

/** The starting board of a map, drawn with the classes of the game board. */
export function MiniBoard({ preview }: { preview: Preview }) {
  const { info, cells, tiles, carried, facedown } = preview;
  const { shape, board, cells: spots, rows } = boardPlacement(info, 'White');
  const native = nativeBoard(info);
  const hole = (square: Square): boolean =>
    info.tiles[tiles[square.rank * info.width + square.file] ?? 0]?.id === 'void';
  return (
    <div
      className={`board mini-board${shape ? ` ${shape}` : ''}${native ? ` ${native}` : ''}`}
      style={board as CSSProperties}
      data-variant={info.id}
    >
      <ShapeLines info={info} bottom="White" hole={hole} />
      <PointLines info={info} bottom="White" />
      {rows.flat().map((square) => {
        const name = squareName(square);
        // Outside the board, or a hole in it: as on the board of a game.
        if (hole(square)) return shape ? null : <span key={name} className="square hole" />;
        const index = square.rank * info.width + square.file;
        const tile = info.tiles[tiles[index] ?? 0];
        const cell = cells[index];
        const cargo = carriedAt({ carried }, square);
        const portal = portalIndexAt(info.portals, square);
        const zones = zonesAt(info, square);
        const classes = ['square', cellShade(info, square)];
        if (tile && tile.id !== '' && tiles[index] !== 0) classes.push('has-tile', `tile-${tile.id}`);
        for (const zone of zones) classes.push(`zone-${zone}`);
        if (shape !== 'kingdoms' && riverAbove(info, square, tile?.id)) classes.push('river-top');
        return (
          <span
            key={name}
            className={classes.join(' ')}
            data-square={name}
            style={spots?.get(name) as CSSProperties | undefined}
          >
            {classes.includes('river-top') && <span className="river-line" />}
            {tiles[index] !== 0 && tile && (
              <span
                className="terrain"
                style={shape && tile.drift ? { rotate: `${halfTurn(info, square, 'White')}deg` } : undefined}
              >
                {tile.drift ? arrowOf(tile.drift) : tile.symbol}
              </span>
            )}
            {portal >= 0 && (
              <span
                className={`portal portal-${portal % 6}${info.portals[portal].one_way && sameSquare(info.portals[portal].b, square) ? ' portal-out' : ''}`}
              >
                {portal + 1}
              </span>
            )}
            {cell?.type === 'Piece' && (
              <PieceIcon
                info={info}
                kind={cell.kind}
                color={cell.color}
                flip={cell.color === 'Black'}
                down={facedown?.some((other) => sameSquare(other, square))}
              />
            )}
            {cell?.type === 'Piece' && cargo.length > 0 && (
              <span className="cargo">
                {cargo.map((kind, slot) => (
                  <span key={slot} className="cargo-piece" data-cargo={kind}>
                    <PieceIcon info={info} kind={kind} color={cell.color} />
                  </span>
                ))}
              </span>
            )}
          </span>
        );
      })}
    </div>
  );
}
