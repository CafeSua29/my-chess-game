import type { Color, VariantInfo } from '../../../../shared/protocol/index';
import { PORTAL_COLOURS } from '../../shared/board/Ground';
import {
  crossesMiddle,
  goalLine,
  HOLE_TILE,
  pieceTitle,
  pieceTraits,
  playerColors,
  portalEnds,
  sideName,
  specialRuleLines,
  squareName,
  tileRule,
  toldZones,
} from '../../shared/lib/logic';
import { PieceIcon } from '../../shared/board/PieceIcon';
import { baseKind } from '../../shared/board/pieces';
import { localName, strings } from '../../shared/i18n/strings';
import { armyTraits } from '../../shared/lib/synergy';
import { TraitList } from '../../shared/board/SynergyPanel';

/** What every piece of the variant does, and the map: tiles, portals, zones. */
export function Legend({
  info,
  perspective,
  onOpenPiece,
}: {
  info: VariantInfo;
  perspective: Color;
  onOpenPiece?: (id: string) => void;
}) {
  const tiles = info.tiles.slice(1).filter((tile) => tile.id !== HOLE_TILE);
  const hasMap =
    tiles.length > 0 || info.portals.length > 0 || info.portal_cycle !== undefined || info.zones.length > 0;
  const goal = goalLine(info);
  const seats = playerColors(info.players);
  return (
    <>
      {/* What is new to most players comes first: the things on the board. */}
      {hasMap && (
        <section className="legend map-legend">
          <h2>{strings.mapTitle}</h2>
          <ul>
            {tiles.map((tile) => (
              <li key={tile.id}>
                <span className={`swatch has-tile tile-${tile.id}`}>
                  <span className="terrain">{tile.symbol}</span>
                </span>
                <span className="legend-name">
                  {localName(tile)}
                  {strings.tileTip(tile.id) && <span className="legend-tip">{strings.tileTip(tile.id)}</span>}
                  <span className="legend-rule">{tileRule(tile, info)}</span>
                </span>
              </li>
            ))}
            {/* Portals that move are told by their schedule, with the rules below. */}
            {(info.portal_cycle ? [] : info.portals).map((portal, index) => (
              <li key={`portal-${squareName(portal.a)}`}>
                <span className="swatch">
                  <span className={`portal portal-${index % PORTAL_COLOURS}`}>{index + 1}</span>
                </span>
                <span className="legend-name">
                  {strings.portalName(index + 1)}
                  <span className="legend-rule">
                    {portalEnds(portal)}
                    {portal.one_way && ` (${strings.portalOneWay})`}
                  </span>
                </span>
              </li>
            ))}
          </ul>
          {(info.portals.length > 0 || info.portal_cycle) && <p className="hint">{strings.portalLegend}</p>}
          {toldZones(info).map((zone) => (
            <p key={zone.id} className="hint">
              {zone.id === info.goal?.zone ? goal : strings.zoneName(zone.id)}
            </p>
          ))}
        </section>
      )}

      {info.synergy && (
        <section className="legend synergy-legend">
          <h2>{strings.synergyTitle}</h2>
          <p className="hint">{strings.synergyHint}</p>
          {info.synergy.armies.map((_army, seat) => {
            const color = seats[seat];
            return color ? (
              <div key={color} data-army-traits={color}>
                <h3>{strings.synergyOf(sideName(info, color))}</h3>
                <TraitList
                  rows={armyTraits(info.synergy, seats, color)}
                  pieceName={(id) =>
                    localName(info.pieces.find((piece) => baseKind(piece.id) === id) ?? { name: id, name_en: id })
                  }
                />
              </div>
            ) : null;
          })}
        </section>
      )}

      <section className="legend">
        <h2>{strings.legendTitle}</h2>
        <ul>
          {info.pieces.map((piece) => {
            const traits = pieceTraits(piece, info);
            return (
              <li key={piece.id}>
                <PieceIcon info={info} kind={piece.id} color={perspective} />
                <span className="legend-name">
                  {pieceTitle(piece)}
                  {piece.tags.map((tag) => (
                    <span key={tag} className="tag">
                      {strings.tagName(tag)}
                    </span>
                  ))}
                  {traits.length > 0 && <span className="legend-rule">{traits.join('; ')}</span>}
                  {onOpenPiece && (
                    <button
                      type="button"
                      className="link legend-open"
                      data-open-piece={piece.id}
                      onClick={() => onOpenPiece(piece.id)}
                    >
                      {strings.libraryOpen}
                    </button>
                  )}
                </span>
                <span className="legend-value">
                  {piece.royal ? strings.legendRoyal : piece.value}
                  {info.max_hidden > 0 && piece.detect > 1 ? ` · ${strings.legendDetect(piece.detect)}` : ''}
                </span>
              </li>
            );
          })}
        </ul>
        {info.max_hidden > 0 && <p className="hint">{strings.ambushRule(info.max_hidden)}</p>}
        {info.atomic > 0 && <p className="hint">{strings.atomicRule(info.atomic)}</p>}
        {info.forced_capture && <p className="hint">{strings.forcedCaptureRule(!info.max_capture)}</p>}
        {info.chain_captures && <p className="hint">{strings.chainCaptureRule}</p>}
        {specialRuleLines(info).map((line) => (
          <p key={line} className="hint">
            {line}
          </p>
        ))}
        {info.geometry === 'kingdoms' && <p className="hint">{strings.kingdomsRule}</p>}
        {crossesMiddle(info) && <p className="hint">{strings.roundRule}</p>}
        {info.annex && <p className="hint">{strings.annexRule}</p>}
      </section>
    </>
  );
}
