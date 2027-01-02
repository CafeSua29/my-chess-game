import { afterEach, describe, expect, it } from 'vitest';
import { LADDERS, TEMPOS } from '../../../../shared/ladder';
import { ladderError } from './LadderPage';
import { ladderName, ratingText, seasonDaysLeft, seasonName, tempoName } from './ladderNames';
import { LADDER_STRINGS } from '../../shared/i18n/ladderStrings';
import { setLanguage } from '../../shared/i18n/strings';

afterEach(() => setLanguage('vi'));

describe('the words of rated games', () => {
  it('name every ladder and every tempo in both languages', () => {
    for (const language of ['vi', 'en'] as const) {
      setLanguage(language);
      for (const { id } of LADDERS) expect(ladderName(id)).toBe(LADDER_STRINGS[language].ladderNames[id]);
      expect(Object.keys(LADDER_STRINGS[language].ladderNames).sort()).toEqual(LADDERS.map(({ id }) => id).sort());
      for (const { id } of TEMPOS) expect(tempoName(id)).not.toBe(id);
    }
    expect(tempoName('5+3')).toBe('5 min + 3 s');
  });

  it('mark a rating that is not sure yet', () => {
    expect(ratingText({ rating: 1362, rd: 290 })).toBe('1362?');
    expect(ratingText({ rating: 1510, rd: 80 })).toBe('1510');
    expect(LADDER_STRINGS.vi.ladderRated(1400, 1388, true)).toBe('Điểm xếp hạng: 1400 → 1388 (−12)');
  });

  it('name the season and count the days that are left of it', () => {
    expect(seasonName('2026-4')).toBe('Mùa 4/2026');
    expect(seasonDaysLeft('2026-4', Date.UTC(2026, 11, 24, 12))).toBe(8);
    expect(seasonDaysLeft('2026-4', Date.UTC(2026, 11, 31, 23, 59))).toBe(1);
    expect(seasonDaysLeft('2026-4', Date.UTC(2027, 0, 1))).toBe(0);
    setLanguage('en');
    expect(seasonName('2026-4')).toBe('Season 4/2026');
  });

  it('tell the errors of main in the language of the player', () => {
    for (const message of [
      'the password is too short',
      'wrong password',
      'not a backup',
      'a name is needed',
      'nothing to look for',
      'a rated game is going on',
      'there is an account already',
      'another copy of the app is open',
      'no such match',
      'the challenge is over',
      'the player is not there',
    ]) {
      expect(ladderError(message)).not.toBe(message);
    }
    expect(ladderError('something else')).toBe('something else');
  });
});
