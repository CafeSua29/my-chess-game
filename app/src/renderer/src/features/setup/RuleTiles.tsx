import type { CSSProperties, ReactNode } from 'react';
import type { MapChoices, ModeInfo, ModeTile } from '../../../../shared/protocol/index';
import { tileBrief } from '../../shared/lib/logic';
import {
  amountOf,
  amountsOf,
  changeMap,
  hasItsFog,
  isUsualMap,
  type MapFault,
  type MapThing,
  mapFault,
  mapThings,
  usableMap,
  usualAmount,
  withAmount,
} from '../../shared/lib/mapAmounts';
import { localName, strings } from '../../shared/i18n/strings';

/** One thing a rule lays on the board, drawn as there, with what it does. */
function TileLine({ tile, children }: { tile: ModeTile | 'portal'; children?: ReactNode }) {
  const portal = tile === 'portal';
  return (
    <span className="rule-tile" data-rule-tile={portal ? 'portal' : tile.id}>
      <span className={portal ? 'swatch' : `swatch has-tile tile-${tile.id}`} aria-hidden="true">
        {portal ? <span className="portal portal-0">1</span> : <span className="terrain">{tile.symbol}</span>}
      </span>
      <span>
        <strong>{portal ? strings.portals : localName(tile)}</strong>: {portal ? strings.portalBrief : tileBrief(tile)}
      </span>
      {children}
    </span>
  );
}

/** The tiles and portals a rule lays on the board, each with what it does (roadmap 34). */
export function RuleTiles({ mode }: { mode: ModeInfo }) {
  if (mode.tiles.length === 0 && mode.portals === 0) return null;
  return (
    <span className="rule-tiles">
      {mode.tiles.map((tile) => (
        <TileLine key={tile.id} tile={tile} />
      ))}
      {mode.portals > 0 && <TileLine tile="portal" />}
    </span>
  );
}

function faultText(fault: MapFault): string {
  if (fault === 'portals') return strings.mapFaultPortals;
  return fault === 'levers' ? strings.mapFaultLevers : strings.mapFaultEmpty;
}

function amountText(thing: MapThing, amount: number): string {
  if (thing.part === 'terrain') return strings.mapTerrain(amount);
  if (thing.part === 'stops') return strings.mapStops(amount);
  if (thing.part === 'every') return strings.mapEvery(amount);
  return thing.part === 'portal' ? strings.mapPortals(amount) : strings.mapObjects(amount);
}

/** The words behind the numbers of a thing. */
function unitText(part: MapThing['part']): string {
  if (part === 'portal') return strings.mapPairsEach;
  if (part === 'stops') return strings.mapStopsUnit;
  return part === 'every' ? strings.mapEveryUnit : strings.mapEach;
}

/** The buttons for how much there is of one thing; those the host would refuse are off. */
function AmountField({
  thing,
  name,
  map,
  rules,
  onChange,
  disabled,
}: {
  thing: MapThing;
  name: string;
  map: MapChoices;
  rules: readonly ModeInfo[];
  onChange: (amount: number) => void;
  disabled: boolean;
}) {
  const amounts = amountsOf(thing);
  const now = amountOf(map, thing);
  return (
    <span className="map-amount" data-amount-of={thing.part}>
      <span
        className="segmented counts"
        role="radiogroup"
        aria-label={strings.mapAmountOf(name)}
        style={{ '--choices': amounts.length } as CSSProperties}
      >
        {amounts.map((amount) => {
          const wrong = mapFault(withAmount(map, thing, amount), rules);
          return (
            <button
              key={amount}
              type="button"
              role="radio"
              aria-checked={now === amount}
              className={now === amount ? 'active' : ''}
              data-amount={amount}
              title={wrong ? faultText(wrong.fault) : amountText(thing, amount)}
              aria-label={amountText(thing, amount)}
              disabled={disabled || wrong !== null}
              onClick={() => onChange(amount)}
            >
              {thing.part === 'terrain' ? strings.mapTerrain(amount) : amount}
            </button>
          );
        })}
      </span>
      {thing.part !== 'terrain' && <small>{unitText(thing.part)}</small>}
    </span>
  );
}

/** How much of each thing a chosen rule lays there is in the game (roadmap 36). It hangs under the
 * card of the rule, not in it: the card is one big box to tick. */
export function MapAmounts({
  mode,
  rules,
  kept,
  onChange,
  disabled,
}: {
  mode: ModeInfo;
  /** Every rule of the game, this one among them. */
  rules: readonly ModeInfo[];
  /** The amounts chosen before, for these rules and others. */
  kept: MapChoices;
  onChange: (map: MapChoices) => void;
  disabled: boolean;
}) {
  const map = usableMap(kept, rules);
  const things = mapThings(mode);
  const change = (thing: MapThing, amount: number): void => onChange(changeMap(kept, rules, [{ thing, amount }]));
  const usual = things.every((thing) => amountOf(map, thing) === usualAmount(thing));
  const faults = new Set(
    things.flatMap((thing) =>
      amountsOf(thing).flatMap((amount) => mapFault(withAmount(map, thing, amount), rules)?.fault ?? []),
    ),
  );
  return (
    <div className="rule-amounts" data-rule-amounts={mode.id}>
      <p className="hint">
        {strings.mapAmountsHint}
        {!usual && (
          <button
            type="button"
            className="link"
            data-amounts-reset=""
            disabled={disabled}
            onClick={() =>
              onChange(
                changeMap(
                  kept,
                  rules,
                  things.map((thing) => ({ thing, amount: usualAmount(thing) })),
                ),
              )
            }
          >
            {strings.mapReset}
          </button>
        )}
      </p>
      {mode.tiles.map((tile) => (
        <TileLine key={tile.id} tile={tile}>
          {tile.part === 'river' ? null : hasItsFog(tile.needs, rules) ? (
            <AmountField
              thing={{ part: tile.part, id: tile.id }}
              name={localName(tile)}
              map={map}
              rules={rules}
              onChange={(amount) => change({ part: tile.part as 'terrain' | 'object', id: tile.id }, amount)}
              disabled={disabled}
            />
          ) : (
            <small className="map-amount">{strings.mapNeedsFog}</small>
          )}
        </TileLine>
      ))}
      {mode.portals > 0 && (
        <TileLine tile="portal">
          {things.map((thing) =>
            thing.part === 'terrain' || thing.part === 'object' ? null : (
              <AmountField
                key={thing.part}
                thing={thing}
                name={thing.part === 'portal' ? strings.portals : strings.mapSchedule}
                map={map}
                rules={rules}
                onChange={(amount) => change(thing, amount)}
                disabled={disabled}
              />
            ),
          )}
        </TileLine>
      )}
      {[...faults].map((fault) => (
        <p key={fault} className="rule-note" data-map-fault={fault}>
          {faultText(fault)}
        </p>
      ))}
    </div>
  );
}

/** Whether the rules of the setup lay something in an amount that is not the usual one. */
export function ownMap(kept: MapChoices, rules: readonly ModeInfo[]): boolean {
  return !isUsualMap(usableMap(kept, rules));
}
