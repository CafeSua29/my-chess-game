import { useState } from 'react';
import { turnState } from '../../shared/turn';
import { PieceImage } from './PieceIcon';
import { TUNES } from './music';
import { PIECE_SETS } from './pieceSets';
import { BLIND_LEVELS, BOARD_THEMES, HINT_COLOURS, LETTER_WEIGHTS, PIECE_SIZES, type Settings, turnOf } from './settings';
import { PikafishCard, StockfishCard } from './PikafishCard';
import { playSound, setVolume } from './sound';
import { strings } from './strings';
import { online } from './transport';

interface SettingsPanelProps {
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  /** The ids of the bots the host offers, once it has said: an engine that is in the package and
   * does not start on this computer is not among them. */
  bots?: readonly string[];
}

type Toggle = 'sound' | 'animation' | 'showLegal' | 'coordinates' | 'tileTips' | 'premove' | 'autoPromote' | 'turnBoard' | 'blindfold' | 'nativeBoards' | 'typeMoves' | 'speakMoves' | 'confirmMoves' | 'traditional' | 'mirror';

/** The player's own TURN server, with a button that asks it for an address. */
function TurnFields({ settings, update }: SettingsPanelProps) {
  const [check, setCheck] = useState<{ state: 'idle' | 'checking' | 'ok' | 'failed'; message?: string }>({ state: 'idle' });
  const server = turnOf(settings);
  const state = turnState(server);
  const change = (patch: Partial<Settings>): void => {
    setCheck({ state: 'idle' });
    update(patch);
  };
  const tryOut = async (): Promise<void> => {
    setCheck({ state: 'checking' });
    const reply = await online({ type: 'check-turn', turn: server });
    setCheck(reply.ok ? { state: 'ok' } : { state: 'failed', message: reply.message });
  };
  const field = (key: 'turnUrl' | 'turnUser' | 'turnPassword', label: string, type: 'text' | 'password', placeholder = '') => (
    <label className="field">
      <span>{label}</span>
      <input
        name={key}
        type={type}
        maxLength={500}
        autoComplete="off"
        spellCheck={false}
        value={settings[key]}
        placeholder={placeholder}
        disabled={check.state === 'checking'}
        onChange={(event) => change({ [key]: event.target.value })}
      />
    </label>
  );
  return (
    <section className="card turn-settings">
      <h3>{strings.settingsOnline}</h3>
      <p className="hint">{strings.turnHint}</p>
      {field('turnUrl', strings.turnAddress, 'text', 'turn.example.com:3478')}
      {field('turnUser', strings.turnUser, 'text')}
      {field('turnPassword', strings.turnPassword, 'password')}
      {(state === 'bad-address' || state === 'no-account') && (
        <p className="notice warning" data-turn-state={state}>
          {state === 'bad-address' ? strings.turnBadAddress : strings.turnNoAccount}
        </p>
      )}
      <button type="button" className="check-turn" disabled={state !== 'ready' || check.state === 'checking'} onClick={() => void tryOut()}>
        {check.state === 'checking' ? strings.turnChecking : strings.turnCheck}
      </button>
      {(check.state === 'ok' || check.state === 'failed') && (
        <p className={`notice${check.state === 'failed' ? ' warning' : ''}`} data-turn-check={check.state}>
          {check.state === 'ok' ? strings.turnWorks : turnFailure(check.message ?? '')}
        </p>
      )}
    </section>
  );
}

function turnFailure(message: string): string {
  if (message.includes('refused the name')) return strings.turnRefused;
  if (message.includes('did not answer') || message === 'timed out') return strings.turnSilent;
  return strings.turnFailed(message);
}

/** How the board looks and behaves, remembered with the other settings. */
export function SettingsPanel({ settings, update, bots }: SettingsPanelProps) {
  const toggle = (key: Toggle, label: string, hint: string) => (
    <label className="toggle" data-setting={key}>
      <input type="checkbox" checked={settings[key]} onChange={(event) => update({ [key]: event.target.checked })} />
      <span className="toggle-text">
        <span>{label}</span>
        <span className="hint">{hint}</span>
      </span>
    </label>
  );
  /** One of a few choices, side by side. */
  const choice = <Key extends 'blindLevel' | 'music' | 'letterWeight' | 'hintColour'>(key: Key, label: string, ids: readonly Settings[Key][], names: Record<Settings[Key], string>, className?: string) => (
    <div className="field" data-setting={key}>
      <span>{label}</span>
      <div className={`segmented ${ids.length === 3 ? 'three' : 'many'}`} role="radiogroup" aria-label={label}>
        {ids.map((id) => (
          <button
            key={id}
            type="button"
            role="radio"
            aria-checked={settings[key] === id}
            className={[className, settings[key] === id ? 'active' : ''].filter(Boolean).join(' ')}
            data-choice={id}
            data-colour={className ? id : undefined}
            onClick={() => update({ [key]: id })}
          >
            {names[id]}
          </button>
        ))}
      </div>
    </div>
  );
  return (
    <div className="settings">
      <h2 className="panel-title">{strings.settingsTitle}</h2>
      <section className="card">
        <h3>{strings.settingsBoard}</h3>
        <div className="field">
          <span>{strings.settingTheme}</span>
          <div className="theme-choices" role="radiogroup" aria-label={strings.settingTheme}>
            {BOARD_THEMES.map((theme) => (
              <button
                key={theme}
                type="button"
                role="radio"
                aria-checked={settings.boardTheme === theme}
                className={`theme-choice${settings.boardTheme === theme ? ' active' : ''}`}
                data-theme={theme}
                title={strings.themeName(theme)}
                onClick={() => update({ boardTheme: theme })}
              >
                <span className="theme-swatch" aria-hidden="true">
                  <span />
                  <span />
                  <span />
                  <span />
                </span>
                <span className="theme-name">{strings.themeName(theme)}</span>
              </button>
            ))}
          </div>
        </div>
        <div className="field">
          <span>{strings.settingPieces}</span>
          <div className="theme-choices piece-sets" role="radiogroup" aria-label={strings.settingPieces}>
            {PIECE_SETS.map((set) => (
              <button
                key={set}
                type="button"
                role="radio"
                aria-checked={settings.pieceSet === set}
                className={`theme-choice${settings.pieceSet === set ? ' active' : ''}`}
                data-piece-set={set}
                title={strings.pieceSetName[set]}
                onClick={() => update({ pieceSet: set })}
              >
                <span className="piece-set-sample" data-pieces={set} aria-hidden="true">
                  <PieceImage kind="knight" color="White" set={set} />
                  <PieceImage kind="queen" color="Black" set={set} />
                </span>
                <span className="theme-name">{strings.pieceSetName[set]}</span>
              </button>
            ))}
          </div>
        </div>
        <label className="field volume" data-setting="pieceSize">
          <span>{strings.settingPieceSize(settings.pieceSize)}</span>
          <input
            type="range"
            min={PIECE_SIZES.least}
            max={PIECE_SIZES.most}
            step={PIECE_SIZES.step}
            value={settings.pieceSize}
            onChange={(event) => update({ pieceSize: Number(event.target.value) })}
          />
        </label>
        {choice('letterWeight', strings.settingLetterWeight, LETTER_WEIGHTS, strings.letterWeights)}
        {choice('hintColour', strings.settingHintColour, HINT_COLOURS, strings.hintColours, 'hint-colour')}
        {toggle('nativeBoards', strings.settingNativeBoards, strings.settingNativeBoardsHint)}
        {toggle('mirror', strings.settingMirror, strings.settingMirrorHint)}
        {toggle('traditional', strings.settingTraditional, strings.settingTraditionalHint)}
        {toggle('coordinates', strings.settingCoordinates, strings.settingCoordinatesHint)}
        {toggle('showLegal', strings.settingShowLegal, strings.settingShowLegalHint)}
        {toggle('tileTips', strings.settingTileTips, strings.settingTileTipsHint)}
        {toggle('animation', strings.settingAnimation, strings.settingAnimationHint)}
      </section>
      <section className="card">
        <h3>{strings.settingsPlay}</h3>
        {toggle('sound', strings.settingSound, strings.settingSoundHint)}
        <label className="field volume" data-setting="volume">
          <span>{strings.settingVolume(settings.volume)}</span>
          <input
            type="range"
            min={0}
            max={100}
            step={5}
            value={settings.volume}
            disabled={!settings.sound}
            onChange={(event) => {
              const volume = Number(event.target.value);
              setVolume(volume);
              update({ volume });
            }}
            // Let the player hear the new loudness once they let go.
            onPointerUp={() => playSound('move')}
            onKeyUp={() => playSound('move')}
          />
        </label>
        {choice('music', strings.settingMusic, TUNES, strings.musicTunes)}
        {settings.music !== 'none' && (
          <label className="field volume" data-setting="musicVolume">
            <span>{strings.settingMusicVolume(settings.musicVolume)}</span>
            <input type="range" min={0} max={100} step={5} value={settings.musicVolume} onChange={(event) => update({ musicVolume: Number(event.target.value) })} />
          </label>
        )}
        {toggle('speakMoves', strings.settingSpeakMoves, strings.settingSpeakMovesHint)}
        {toggle('confirmMoves', strings.settingConfirmMoves, strings.settingConfirmMovesHint)}
        {toggle('typeMoves', strings.settingTypeMoves, strings.settingTypeMovesHint)}
        {toggle('premove', strings.settingPremove, strings.settingPremoveHint)}
        {toggle('autoPromote', strings.settingAutoPromote, strings.settingAutoPromoteHint)}
        {toggle('turnBoard', strings.settingTurnBoard, strings.settingTurnBoardHint)}
        {toggle('blindfold', strings.settingBlindfold, strings.settingBlindfoldHint)}
        {choice('blindLevel', strings.settingBlindLevel, BLIND_LEVELS, strings.blindLevels)}
      </section>
      <StockfishCard plays={bots?.includes('stockfish')} />
      <PikafishCard plays={bots?.includes('pikafish')} />
      <TurnFields settings={settings} update={update} />
      <section className="card">
        <h3>{strings.shortcutsTitle}</h3>
        <dl className="shortcuts">
          {strings.shortcuts.map(([keys, what]) => (
            <div key={what} className="shortcut">
              <dt>
                {keys.map((key) => (
                  <kbd key={key}>{key}</kbd>
                ))}
              </dt>
              <dd>{what}</dd>
            </div>
          ))}
        </dl>
      </section>
    </div>
  );
}
