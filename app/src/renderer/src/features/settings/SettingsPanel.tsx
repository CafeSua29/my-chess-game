import { useState } from 'react';
import { turnState } from '../../../../shared/turn';
import { ZOOMS, nextZoom } from '../../../../shared/window';
import { WindowModes } from '../window/GameMenu';
import { ShortcutList } from '../window/Shortcuts';
import { PieceImage } from '../../shared/board/PieceIcon';
import { useWholeScreen, useWindowState } from '../window/appWindow';
import { TUNES } from '../../shared/lib/music';
import { FLIGHT_SPEEDS } from '../../shared/board/boardOptions';
import { PIECE_SETS } from '../../shared/board/pieceSets';
import {
  BLIND_LEVELS,
  BOARD_THEMES,
  HINT_COLOURS,
  LETTER_WEIGHTS,
  PIECE_SIZES,
  type Settings,
  inWindowMode,
  turnOf,
} from '../../shared/lib/settings';
import { LanguageSwitch } from './LanguageSwitch';
import { PikafishCard, StockfishCard } from './PikafishCard';
import { playSound, setVolume } from '../../shared/lib/sound';
import { strings } from '../../shared/i18n/strings';
import { online } from '../../shared/lib/transport';

interface SettingsPanelProps {
  settings: Settings;
  update: (patch: Partial<Settings>) => void;
  /** The ids of the bots the host offers, once it has said: an engine that is in the package and
   * does not start on this computer is not among them. */
  bots?: readonly string[];
}

type Toggle =
  | 'sound'
  | 'animation'
  | 'showLastMove'
  | 'wheelMoves'
  | 'fanfare'
  | 'botTalk'
  | 'showLegal'
  | 'coordinates'
  | 'tileTips'
  | 'premove'
  | 'autoPromote'
  | 'turnBoard'
  | 'blindfold'
  | 'nativeBoards'
  | 'typeMoves'
  | 'speakMoves'
  | 'confirmMoves'
  | 'fogMemory'
  | 'foresight'
  | 'guardRoyal'
  | 'traditional'
  | 'mirror'
  | 'attention'
  | 'muteAway';

/** The settings are shown a part at a time (roadmap 62). */
const SECTIONS = ['screen', 'board', 'play', 'sound', 'more', 'keys'] as const;
type Section = (typeof SECTIONS)[number];

/** The player's own TURN server, with a button that asks it for an address. */
function TurnFields({ settings, update }: SettingsPanelProps) {
  const [check, setCheck] = useState<{ state: 'idle' | 'checking' | 'ok' | 'failed'; message?: string }>({
    state: 'idle',
  });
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
  const field = (
    key: 'turnUrl' | 'turnUser' | 'turnPassword',
    label: string,
    type: 'text' | 'password',
    placeholder = '',
  ) => (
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
      <button
        type="button"
        className="check-turn"
        disabled={state !== 'ready' || check.state === 'checking'}
        onClick={() => void tryOut()}
      >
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
  const [section, setSection] = useState<Section>('screen');
  const screen = useWindowState();
  const wholeScreen = useWholeScreen();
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
  const choice = <Key extends 'blindLevel' | 'music' | 'letterWeight' | 'hintColour' | 'flightSpeed'>(
    key: Key,
    label: string,
    ids: readonly Settings[Key][],
    names: Record<Settings[Key], string>,
    className?: string,
  ) => (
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
      <div className="segmented three" role="tablist" aria-label={strings.settingsTitle}>
        {SECTIONS.map((id) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={section === id}
            className={section === id ? 'active' : ''}
            data-settings-section={id}
            onClick={() => setSection(id)}
          >
            {strings.settingsSections[id]}
          </button>
        ))}
      </div>
      {section === 'screen' && (
        <section className="card screen-settings">
          {wholeScreen && (
            <div className="field">
              <span>{strings.languageLabel}</span>
              <LanguageSwitch value={settings.language} onChange={(language) => update({ language })} />
            </div>
          )}
          {!wholeScreen && (
            <>
              <div className="field" data-setting="windowMode">
                <span>{strings.settingWindowMode}</span>
                <WindowModes mode={settings.windowMode} onMode={(mode) => update(inWindowMode(mode))} />
                <span className="hint">
                  {strings.windowModeNotes[screen?.mode ?? settings.windowMode]} {strings.settingWindowModeHint}
                </span>
              </div>
              <div className="field" data-setting="zoom">
                <span>{strings.settingZoom(settings.zoom)}</span>
                <div className="zoom-row">
                  <button
                    type="button"
                    data-zoom="smaller"
                    disabled={settings.zoom === ZOOMS[0]}
                    onClick={() => update({ zoom: nextZoom(settings.zoom, -1) })}
                  >
                    {strings.settingZoomSmaller}
                  </button>
                  <button
                    type="button"
                    data-zoom="reset"
                    disabled={settings.zoom === 100}
                    onClick={() => update({ zoom: 100 })}
                  >
                    {strings.settingZoomReset}
                  </button>
                  <button
                    type="button"
                    data-zoom="larger"
                    disabled={settings.zoom === ZOOMS[ZOOMS.length - 1]}
                    onClick={() => update({ zoom: nextZoom(settings.zoom, 1) })}
                  >
                    {strings.settingZoomLarger}
                  </button>
                </div>
                <span className="hint">{strings.settingZoomHint}</span>
                {screen && screen.zoom < settings.zoom && (
                  <span className="hint warning" data-zoom-capped={screen.zoom}>
                    {strings.settingZoomCapped(screen.zoom)}
                  </span>
                )}
              </div>
              {toggle('attention', strings.settingAttention, strings.settingAttentionHint)}
            </>
          )}
        </section>
      )}
      {section === 'board' && (
        <section className="card">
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
          {toggle('showLastMove', strings.settingShowLastMove, strings.settingShowLastMoveHint)}
          {toggle('tileTips', strings.settingTileTips, strings.settingTileTipsHint)}
          {toggle('animation', strings.settingAnimation, strings.settingAnimationHint)}
          {settings.animation && choice('flightSpeed', strings.settingFlightSpeed, FLIGHT_SPEEDS, strings.flightSpeeds)}
          {toggle('fanfare', strings.settingFanfare, strings.settingFanfareHint)}
        </section>
      )}
      {section === 'play' && (
        <section className="card">
          {toggle('confirmMoves', strings.settingConfirmMoves, strings.settingConfirmMovesHint)}
          {toggle('typeMoves', strings.settingTypeMoves, strings.settingTypeMovesHint)}
          {toggle('premove', strings.settingPremove, strings.settingPremoveHint)}
          {toggle('autoPromote', strings.settingAutoPromote, strings.settingAutoPromoteHint)}
          {toggle('wheelMoves', strings.settingWheelMoves, strings.settingWheelMovesHint)}
          {toggle('botTalk', strings.settingBotTalk, strings.settingBotTalkHint)}
          {toggle('fogMemory', strings.settingFogMemory, strings.settingFogMemoryHint)}
          {toggle('foresight', strings.settingForesight, strings.settingForesightHint)}
          {toggle('guardRoyal', strings.settingGuardRoyal, strings.settingGuardRoyalHint)}
          {toggle('turnBoard', strings.settingTurnBoard, strings.settingTurnBoardHint)}
          {toggle('blindfold', strings.settingBlindfold, strings.settingBlindfoldHint)}
          {choice('blindLevel', strings.settingBlindLevel, BLIND_LEVELS, strings.blindLevels)}
        </section>
      )}
      {section === 'sound' && (
        <section className="card">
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
              <input
                type="range"
                min={0}
                max={100}
                step={5}
                value={settings.musicVolume}
                onChange={(event) => update({ musicVolume: Number(event.target.value) })}
              />
            </label>
          )}
          {toggle('speakMoves', strings.settingSpeakMoves, strings.settingSpeakMovesHint)}
          {toggle('muteAway', strings.settingMuteAway, strings.settingMuteAwayHint)}
        </section>
      )}
      {section === 'more' && (
        <>
          <StockfishCard plays={bots?.includes('stockfish')} />
          <PikafishCard plays={bots?.includes('pikafish')} />
          <TurnFields settings={settings} update={update} />
        </>
      )}
      {section === 'keys' && (
        <section className="card">
          <ShortcutList />
        </section>
      )}
    </div>
  );
}
