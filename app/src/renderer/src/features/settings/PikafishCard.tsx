import { useEffect, useState } from 'react';
import {
  type EngineCommand,
  type EngineId,
  type EngineStatus,
  PIKAFISH,
  engineStanding,
} from '../../../../shared/engine';
import { strings } from '../../shared/i18n/strings';
import { engine } from '../../shared/lib/transport';

const MEGABYTE = 1_000_000;

/** What there is of an engine on this computer, kept up to date; null until main has said. */
function useEngine(id: EngineId): [EngineStatus | null, (type: EngineCommand['type']) => void] {
  const [status, setStatus] = useState<EngineStatus | null>(null);
  const run = (type: EngineCommand['type']): void => {
    void engine({ type, engine: id }).then((answer) => {
      if (answer) setStatus(answer);
    });
  };
  useEffect(() => {
    let gone = false;
    void engine({ type: 'status', engine: id }).then((answer) => {
      if (answer && !gone) setStatus(answer);
    });
    const stop = window.chess?.onEvent((event) => {
      if (event.type === 'engine' && event.engine === id) setStatus(event.status);
    });
    return () => {
      gone = true;
      stop?.();
    };
  }, [id]);
  return [status, run];
}

/** The words of the card of one engine. */
interface Words {
  name: string;
  about: (megabytes: number) => string;
  licence: string;
  remove: string;
  ready: string;
  foreign: string;
  /** It came with the app: what it is for, and under which terms it is there. */
  bundled: string;
  missing: string;
}

/** Says what there is of an engine. The package brings it, and then the card names its terms; a
 * copy of the app without it gets it for the player, who is told whose it is and under which terms
 * before it is downloaded. With `offer` it only shows while there is something to get. `size` is
 * that of the download when main has not said yet; `plays` whether the host offers the bot, where
 * the caller knows. */
function EngineCard({
  id,
  words,
  size: known,
  offer,
  plays,
}: {
  id: EngineId;
  words: Words;
  size: number;
  offer: boolean;
  plays?: boolean;
}) {
  const [status, run] = useEngine(id);
  if (!status || status.unsupported || (offer && status.state === 'ready')) return null;
  const { state, received = 0, problem, foreign, bundled } = status;
  const size = status.size ?? known;
  const busy = state === 'downloading' || state === 'unpacking';
  const standing = engineStanding(status, plays);
  // The attributes carry the name of the engine, so that a page with both cards tells them apart.
  const mark = (what: string, value = ''): Record<string, string> => ({ [`data-${id}${what}`]: value });
  return (
    <section className={`card engine-card ${id}${offer ? ' offer' : ''}`} {...mark('', state)}>
      <h3>{offer ? words.missing : words.name}</h3>
      <p className="hint">{bundled ? words.bundled : words.about(Math.round(size / MEGABYTE))}</p>
      {state === 'ready' ? (
        <>
          {standing === 'idle' ? (
            <p className="notice warning" role="alert" {...mark('-bundled', 'idle')}>
              {strings.engineBundledIdle}
            </p>
          ) : (
            <p className="notice" {...mark('-bundled', bundled ? 'yes' : 'no')}>
              {bundled ? strings.engineBundled : foreign ? words.foreign : words.ready}
            </p>
          )}
          {!foreign && !bundled && (
            <button type="button" {...mark('-remove')} onClick={() => run('remove')}>
              {words.remove}
            </button>
          )}
        </>
      ) : (
        <>
          <p className={`hint ${id}-licence`}>{words.licence}</p>
          {busy ? (
            <>
              <p className="meta" role="status">
                {state === 'unpacking'
                  ? strings.pikafishUnpacking
                  : strings.pikafishDownloading((received / MEGABYTE).toFixed(1), (size / MEGABYTE).toFixed(1))}
              </p>
              <progress max={size} value={state === 'unpacking' ? undefined : received} />
              {state === 'downloading' && (
                <button type="button" {...mark('-cancel')} onClick={() => run('cancel')}>
                  {strings.pikafishCancel}
                </button>
              )}
            </>
          ) : (
            <button
              type="button"
              className={offer ? '' : 'primary'}
              {...mark('-install')}
              onClick={() => run('install')}
            >
              {strings.pikafishInstall}
            </button>
          )}
          {problem && !busy && (
            <p className="notice warning" role="alert" {...mark('-problem', problem)}>
              {strings.pikafishProblem(problem)}
            </p>
          )}
        </>
      )}
    </section>
  );
}

/** Pikafish (roadmap 47): its network may not be used commercially, which the player is told on the
 * card, and before it is downloaded where the app came without it. */
export function PikafishCard({ offer = false, plays }: { offer?: boolean; plays?: boolean }) {
  const words: Words = {
    name: strings.pikafishName,
    about: strings.pikafishAbout,
    licence: strings.pikafishLicence,
    remove: strings.pikafishRemove,
    ready: strings.pikafishReady,
    foreign: strings.pikafishForeign,
    bundled: strings.pikafishBundled,
    missing: strings.pikafishMissing,
  };
  return <EngineCard id="pikafish" words={words} size={PIKAFISH.size} offer={offer} plays={plays} />;
}

/** Stockfish: in the package, or some 80 MB to download where the app came without it. Nothing
 * shows where there is neither a copy nor an official build of it for this computer. */
export function StockfishCard({ offer = false, plays }: { offer?: boolean; plays?: boolean }) {
  const words: Words = {
    name: strings.stockfishName,
    about: strings.stockfishAbout,
    licence: strings.stockfishLicence,
    remove: strings.stockfishRemove,
    ready: strings.stockfishReady,
    foreign: strings.stockfishForeign,
    bundled: strings.stockfishBundled,
    missing: strings.stockfishMissing,
  };
  return <EngineCard id="stockfish" words={words} size={0} offer={offer} plays={plays} />;
}
