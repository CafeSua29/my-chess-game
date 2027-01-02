import type { ReactNode } from 'react';
import type { ClockView, Color, PlayerInfo, VariantInfo } from '../../../../shared/protocol/index';
import { clockFace, clockWaits, formatClock } from '../../shared/lib/clocks';
import { type Material, colorName } from '../../shared/lib/logic';
import { personaIcon } from '../../shared/lib/personas';
import { Emblem } from '../../shared/board/PieceArt';
import { colorClass } from '../../shared/board/pieces';
import { PieceIcon } from '../../shared/board/PieceIcon';
import { strings } from '../../shared/i18n/strings';

interface PlayerBarProps {
  player: PlayerInfo;
  color: Color;
  clock?: ClockView;
  /** Milliseconds since the clock values were taken. */
  elapsed: number;
  /** Whose turn it is, for the clock shown as running. */
  toMove: boolean;
  over: boolean;
  /** Several people at this computer: they are named by their colours. */
  shared?: boolean;
  /** Games of more than two: this player is out. */
  out?: boolean;
  /** Games of teams (bughouse): this player is on the player's side. */
  partner?: boolean;
  /** What this player is ahead by, drawn as the opponent's pieces it has taken. */
  material?: { info: VariantInfo; lead: Material; opponent: Color };
  /** The checks this player has given, under a variant that counts them (roadmap 21). */
  checks?: string | null;
  /** What this player has scored, under a variant that counts points (roadmap 25). */
  points?: string | null;
  /** What those points stand for. */
  pointsTitle?: string;
  /** The moves this player has counted towards a draw (roadmap 22). */
  count?: string | null;
  /** The pieces in this player's hand, under a variant with drops. */
  hand?: ReactNode;
  /** What this player just said in the room (roadmap 28). */
  said?: string;
  /** A bot that plays for the person watching (roadmap 60): what it is called, in place of its persona. */
  title?: string;
}

/** Name of a player as shown on the bar above or below the board. `shared`: several people play at
 * this computer, and nobody is "you". */
export function playerName(player: PlayerInfo, shared = false): string {
  if (player.bot) return strings.botPlayer(player.bot, player.level);
  if (shared) return colorName(player.color);
  if (player.you) return player.name || strings.you;
  return player.name || strings.opponent;
}

export function PlayerBar({
  player,
  color,
  clock,
  elapsed,
  toMove,
  over,
  shared = false,
  out = false,
  partner = false,
  material,
  checks,
  points,
  pointsTitle,
  count,
  hand,
  said,
  title: called,
}: PlayerBarProps) {
  const name = playerName(player, shared);
  const face = clock ? clockFace(clock, color, elapsed) : null;
  const left = face?.left ?? 0;
  const waits = clock !== undefined && !over && clockWaits(clock, color, elapsed);
  const running = clock?.running === color && !clock.paused && !over && !waits;
  const byoyomi = clock?.control.periods !== undefined && clock.control.periods > 0;
  const still = waits || (running && (face?.delay ?? 0) > 0);
  const title = waits
    ? strings.clockWaits
    : byoyomi && face?.overtime
      ? face.periods > 0
        ? strings.clockPeriods(face.periods)
        : strings.clockLastPeriod
      : still
        ? strings.clockDelayLeft
        : undefined;
  const persona = called ?? (player.bot ? strings.personaName(player.bot, player.level) : '');
  const portrait = player.bot ? personaIcon(player.bot, player.level) : null;
  return (
    <div className={`player-bar${player.you ? ' you' : ''}${out ? ' out' : ''}`} data-player={color}>
      <span
        className={`avatar ${colorClass(color)}${portrait ? ' persona' : player.bot ? ' bot' : ''}`}
        aria-hidden="true"
      >
        {portrait ? (
          <svg className={`piece svg figure ${colorClass(color)}`} viewBox="0 0 100 100">
            <Emblem icon={portrait} />
          </svg>
        ) : player.bot ? (
          <svg viewBox="0 0 24 24">
            <rect x="4" y="7" width="16" height="12" rx="3" />
            <circle cx="9.5" cy="13" r="1.6" className="eye" />
            <circle cx="14.5" cy="13" r="1.6" className="eye" />
            <path d="M12 3V7M9 3H15" />
          </svg>
        ) : (
          (name[0] ?? '?').toUpperCase()
        )}
      </span>
      <span className="player-name">
        {persona ? (
          <span className="player-title">
            {persona}
            <small>{name}</small>
          </span>
        ) : (
          name
        )}
        {!player.connected && <span className="badge offline">{strings.offline}</span>}
        {partner && (
          <span className="badge partner" data-partner={color}>
            {strings.partnerBadge}
          </span>
        )}
        {out && <span className="badge out">{strings.playerOut}</span>}
        {checks && (
          <span className="badge checks" data-checks={color} title={strings.checksGivenTitle}>
            {checks}
          </span>
        )}
        {points && (
          <span className="badge checks" data-points={color} title={pointsTitle}>
            {points}
          </span>
        )}
        {count && (
          <span className="badge checks" data-count={color} title={strings.countTitle}>
            {count}
          </span>
        )}
      </span>
      {said && (
        <span className="speech" data-speech={color}>
          {said}
        </span>
      )}
      {hand}
      {material && (material.lead.pieces.length > 0 || material.lead.lead > 0) && (
        <span className="material" data-material={color}>
          {material.lead.pieces.map((kind, index) => (
            <PieceIcon key={`${kind}-${index}`} info={material.info} kind={kind} color={material.opponent} />
          ))}
          {material.lead.lead > 0 && <span className="material-lead">{strings.materialLead(material.lead.lead)}</span>}
        </span>
      )}
      {toMove && !over && !out && !clock && <span className="turn-dot" aria-hidden="true" />}
      {clock && (
        <span
          className={`clock${running ? ' running' : ''}${waits ? ' waits' : ''}${left < 20_000 && !(byoyomi && (face?.periods ?? 0) > 0) ? ' low' : ''}${face?.overtime ? ' overtime' : ''}${toMove && !over ? ' to-move' : ''}`}
          data-clock={color}
          title={title}
        >
          {still && <span aria-label={title}>⏸ </span>}
          {formatClock(left)}
          {byoyomi && face && (
            <small className="periods" data-periods={face.periods} aria-label={strings.clockPeriods(face.periods)}>
              +{face.periods}
            </small>
          )}
        </span>
      )}
    </div>
  );
}
