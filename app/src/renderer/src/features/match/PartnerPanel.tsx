import { useRef, useState } from 'react';
import type {
  Color,
  PartnerCall,
  PieceInfo,
  PlayerView,
  Snapshot,
  VariantInfo,
} from '../../../../shared/protocol/index';
import { callKinds, colorIndex, colorName, toggledCall } from '../../shared/lib/logic';
import { PieceIcon } from '../../shared/board/PieceIcon';
import { localName, strings } from '../../shared/i18n/strings';

interface PartnerPanelProps {
  info: VariantInfo;
  view: Pick<PlayerView, 'perspective'>;
  calls: NonNullable<Snapshot['calls']>;
  /** Tells the partner what the player asks for from now on. */
  onCall: (call: PartnerCall) => Promise<void>;
}

/** What one of the two asks for, piece by piece. */
function Asked({
  info,
  kinds,
  color,
  label,
  name,
}: {
  info: VariantInfo;
  kinds: readonly string[];
  color: Color;
  label: string;
  name: string;
}) {
  if (kinds.length === 0) return null;
  const names = kinds.map((kind) =>
    pieceName(
      info.pieces.find((piece) => piece.id === kind),
      kind,
    ),
  );
  return (
    <span className="partner-asked" data-partner-asks={name}>
      <span className="partner-label">{label}</span>
      <span className="partner-pieces" role="img" aria-label={`${label}: ${names.join(', ')}`} title={names.join(', ')}>
        {kinds.map((kind) => (
          <span key={kind} className="hand-piece" data-kind={kind}>
            <PieceIcon info={info} kind={kind} color={color} />
          </span>
        ))}
      </span>
    </span>
  );
}

function pieceName(piece: PieceInfo | undefined, kind: string): string {
  return piece ? localName(piece) : kind;
}

/**
 * What two partners ask each other for (bughouse, roadmap 48): the partner's call, and the player's own, a
 * button for every kind of piece. Opponents and those who watch are not told.
 */
export function PartnerPanel({ info, view, calls, onCall }: PartnerPanelProps) {
  // The host may be busy with the bots: until it answers, the buttons show what was asked for last.
  const [pending, setPending] = useState<PartnerCall | null>(null);
  const latest = useRef(0);
  const me = view.perspective;
  const partner = info.partners?.[colorIndex(me)];
  if (!partner) return null;
  const own = pending ?? calls.own;
  const toggle = async (list: keyof PartnerCall, kind: string): Promise<void> => {
    const next = toggledCall(own, list, kind);
    latest.current += 1;
    const mine = latest.current;
    setPending(next);
    await onCall(next);
    if (latest.current === mine) setPending(null);
  };
  const { wants, keep } = calls.partner;
  const row = (list: keyof PartnerCall, color: Color, label: string, hint: string) => (
    <div className="partner-row" role="group" aria-label={`${label}. ${hint}`} data-call={list}>
      <span className="partner-label" title={hint}>
        {label}
      </span>
      {callKinds(info).map((piece) => {
        const on = own[list].includes(piece.id);
        return (
          <button
            key={piece.id}
            type="button"
            className={`partner-toggle${on ? ' on' : ''}`}
            data-kind={piece.id}
            aria-pressed={on}
            aria-label={localName(piece)}
            title={localName(piece)}
            onClick={() => void toggle(list, piece.id)}
          >
            <PieceIcon info={info} kind={piece.id} color={color} />
          </button>
        );
      })}
    </div>
  );
  return (
    <section
      className="partner-panel"
      data-partner-panel={partner}
      aria-label={strings.partnerPanel(colorName(partner))}
    >
      <div className="partner-heard" role="status">
        <b>{strings.partnerPanel(colorName(partner))}</b>
        {wants.length === 0 && keep.length === 0 && <span className="partner-label">{strings.partnerAsksNothing}</span>}
        <Asked info={info} kinds={wants} color={partner} label={strings.partnerWants} name="wants" />
        <Asked info={info} kinds={keep} color={me} label={strings.partnerKeep} name="keep" />
      </div>
      {row('wants', me, strings.callWants, strings.callWantsHint)}
      {row('keep', partner, strings.callKeep, strings.callKeepHint)}
    </section>
  );
}
