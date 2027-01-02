// The races and classes of an army and their tiers (roadmap 52): a strip of chips where there is
// little room, and a list that says what every tier does.
import { useState } from 'react';
import { QuestIcon } from './QuestIcon';
import { localDescription, localName, strings } from '../i18n/strings';
import type { TraitRow } from '../lib/synergy';

/** How far a race or class is, for the colour of its chip. */
function standing(row: TraitRow): string {
  if (row.reached === 0) return 'none';
  return row.next === null ? 'top' : `tier-${Math.min(row.reached, 3)}`;
}

/** Whether the name leaves open if it is a race or a class: "Long tộc" does not. */
function saysAxis(row: TraitRow): boolean {
  return !localName(row.info).toLowerCase().endsWith(strings.synergyAxis[row.info.axis].toLowerCase());
}

function rowTitle(row: TraitRow): string {
  const missing = row.next === null ? strings.synergyTop : strings.synergyMissing(row.next - row.count);
  return `${strings.synergyMember(strings.synergyAxis[row.info.axis], localName(row.info))} · ${missing}`;
}

/** One line of chips: the picture and the count of every race and class, those with a tier first. */
export function TraitChips({
  rows,
  label,
  onlyReached = false,
}: {
  rows: readonly TraitRow[];
  label: string;
  onlyReached?: boolean;
}) {
  const shown = onlyReached ? rows.filter((row) => row.reached > 0) : rows;
  return (
    <span className="trait-chips" aria-label={label}>
      {shown.map((row) => (
        <span
          key={row.info.id}
          className={`trait-chip ${standing(row)}`}
          data-trait={row.info.id}
          data-reached={row.reached}
          title={rowTitle(row)}
        >
          <QuestIcon icon={row.info.icon} />
          <b>{strings.synergyCount(row.count, row.next)}</b>
        </span>
      ))}
      {shown.length === 0 && <span className="hint">{strings.synergyNoTier}</span>}
    </span>
  );
}

/** Every race and class of an army; a press on one opens what its tiers do. */
export function TraitList({ rows, pieceName }: { rows: readonly TraitRow[]; pieceName: (id: string) => string }) {
  const [open, setOpen] = useState<string | null>(null);
  if (rows.length === 0) return <p className="hint">{strings.synergyEmpty}</p>;
  return (
    <ul className="trait-list">
      {rows.map((row) => {
        const shown = open === row.info.id;
        return (
          <li
            key={row.info.id}
            className={`trait-row ${standing(row)}`}
            data-trait={row.info.id}
            data-count={row.count}
            data-reached={row.reached}
          >
            <button
              type="button"
              className="trait-head"
              aria-expanded={shown}
              title={rowTitle(row)}
              onClick={() => setOpen(shown ? null : row.info.id)}
            >
              <QuestIcon icon={row.info.icon} />
              <span className="trait-name">
                {saysAxis(row) && <small>{strings.synergyAxis[row.info.axis]} </small>}
                {localName(row.info)}
              </span>
              <span className="trait-steps" aria-hidden="true">
                {row.info.tiers.map((tier, at) => (
                  <span key={tier.count} className={at < row.reached ? 'reached' : ''}>
                    {tier.count}
                  </span>
                ))}
              </span>
              <b>{strings.synergyCount(row.count, row.next)}</b>
            </button>
            {/* What an army has is told at once; what it could have only when asked for. */}
            {(shown || row.reached > 0) && (
              <ul className="trait-tiers">
                {row.info.tiers.map((tier, at) =>
                  shown || at < row.reached ? (
                    <li key={tier.count} className={at < row.reached ? 'reached' : ''}>
                      {strings.synergyTier(tier.count, localDescription(tier))}
                    </li>
                  ) : null,
                )}
              </ul>
            )}
            {shown && <p className="hint">{strings.synergyPieces(row.pieces.map(pieceName))}</p>}
          </li>
        );
      })}
    </ul>
  );
}
