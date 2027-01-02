// Moves read aloud (roadmap 45), with a voice of the computer.
import type { MoveRecord, VariantInfo } from '../../../../shared/protocol/index';
import { letterOf } from '../../shared/board/pieces';
import { localName, strings } from '../../shared/i18n/strings';

const square = (text: string): string => `${text[0]} ${text.slice(1)}`;

/** One step of a turn in words. */
function spokenStep(step: string, info: Pick<VariantInfo, 'pieces'>): string {
  const words = strings.speak;
  const named = (symbol: string): string => {
    const entry = info.pieces.find((piece) => letterOf(piece) === symbol);
    return entry ? localName(entry) : symbol;
  };
  const end = step.endsWith('#') ? `, ${words.mate}` : step.endsWith('+') ? `, ${words.check}` : '';
  // What the piece was that lay face down, and the marks at the end, are not read.
  const text = step.replace(/\(\p{L}\)/gu, '').replace(/[+#^†]+$/u, '');
  if (text === '--') return words.pass;
  if (text === 'O-O') return words.castleShort + end;
  if (text === 'O-O-O') return words.castleLong + end;
  const duck = /^&([a-v]\d+)$/.exec(text);
  if (duck) return `${words.duck} ${square(duck[1])}`;
  if (/^\(.+\)$/.test(text)) return words.ambush;
  const drop = /^(\p{L})@([a-v]\d+)$/u.exec(text);
  if (drop) return `${named(drop[1])} ${words.drops} ${square(drop[2])}${end}`;
  const move = /^(.*?)([x_&]?)([a-v]\d+)(?:=(\p{L}))?$/u.exec(text);
  if (!move) return '';
  const [, before, sign, to, promoted] = move;
  // A pawn is named by where it goes, as players say it: "e 4", "e takes d 5".
  const mover = /^\p{Lu}/u.test(before) ? named(before[0]) : before;
  const takes = sign === 'x' || sign === '_' ? words.takes : '';
  const became = promoted ? `, ${words.promotes} ${named(promoted)}` : '';
  return [mover, takes, square(to)].filter((part) => part !== '').join(' ') + became + end;
}

/** A turn in words, "Mã ăn f 3, chiếu"; "" for one the player is not told. */
export function spokenMove(record: MoveRecord, info: Pick<VariantInfo, 'pieces'>): string {
  if (!record.notation) return '';
  return record.notation
    .split(' → ')
    .map((step) => spokenStep(step, info))
    .filter((step) => step !== '')
    .join(', ');
}

const LANGUAGE_TAGS = { vi: 'vi-VN', en: 'en-US' } as const;

/** The voice for `language` among `voices`; undefined when the computer has none. */
export function voiceFor<T extends { lang: string }>(voices: readonly T[], language: 'vi' | 'en'): T | undefined {
  const tag = (voice: T): string => voice.lang.replace('_', '-').toLowerCase();
  return (
    voices.find((voice) => tag(voice) === LANGUAGE_TAGS[language].toLowerCase()) ??
    voices.find((voice) => tag(voice).startsWith(language))
  );
}

/** Says `text`, cutting off what was being said. `volume` is 0 to 100. */
export function say(text: string, language: 'vi' | 'en', volume: number): void {
  if (text === '' || typeof speechSynthesis === 'undefined') return;
  const utterance = new SpeechSynthesisUtterance(text);
  utterance.lang = LANGUAGE_TAGS[language];
  const voice = voiceFor(speechSynthesis.getVoices(), language);
  if (voice) utterance.voice = voice;
  utterance.volume = Math.min(1, Math.max(0, volume / 100));
  speechSynthesis.cancel();
  speechSynthesis.speak(utterance);
}
