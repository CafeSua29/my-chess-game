import { describe, expect, it } from 'vitest';
import { strings } from '../shared/i18n/strings';
import { GROUP_PAGES, NAV_ICONS, type Nav, RAIL, groupOf, navHint, standsBesideBoard } from './navigation';

describe('the menu', () => {
  const reached = RAIL.flatMap((nav) => [
    nav,
    ...Object.entries(GROUP_PAGES).flatMap(([id, pages]) => (id === nav ? pages : [])),
  ]);

  it('reaches every page once', () => {
    const pages = Object.keys(strings.navNames).filter((id) => id !== 'board' && id !== 'room');
    expect([...reached].sort()).toEqual(pages.sort());
  });

  it('fits across a phone with the game that is going on', () => {
    expect(RAIL.length + 1).toBeLessThanOrEqual(7);
  });

  it('knows the group of a page', () => {
    expect(groupOf('puzzles')).toBe('learn');
    expect(groupOf('games')).toBe('games');
    expect(groupOf('quest')).toBeNull();
    expect(groupOf('home')).toBeNull();
  });

  it('tells on the card of a group what is in it', () => {
    expect(navHint('games')).toContain(strings.navNames.ladder);
    expect(navHint('quest')).toBe(strings.navHints.quest);
  });

  it('gives a page of a group the whole width unless it goes with a game', () => {
    const beside: Nav[] = ['play', 'online', 'saves', 'settings'];
    expect(reached.filter(standsBesideBoard).sort()).toEqual(beside.sort());
  });

  it('draws every button', () => {
    for (const nav of reached) expect(NAV_ICONS[nav], nav).toMatch(/^M/);
  });
});
