//! What a bot believes about the enemy pieces it cannot see. The starting position of a variant is
//! public, so the bot starts out knowing where every enemy piece stands; from then on it only
//! learns from its own views: the enemy pieces in sight, the squares that turn out to be empty,
//! its own captures, the squares where the enemy took its pieces (`PlayerView::lost`), and the
//! enemy piece that stopped its own last move (`PlayerView::collision`).
//!
//! Each enemy piece the bot believes alive is a [`Ghost`]: its kind, where it was last known to
//! be, and when. [`Belief::sampler`] turns the ghosts into a [`Sampler`], which draws guesses of
//! the whole board at random: a ghost probably stands where it was last seen, less and less so as the enemy turns
//! pass, and otherwise somewhere in the fog not too far from there.
//!
//! Where captured pieces can be dropped again (`[drops]`, roadmap 22) pieces change sides but do not
//! vanish: of each kind there are as many as at the start. What is neither the bot's nor a ghost
//! is in the enemy's hand, or was dropped somewhere out of sight.
//!
//! Where pieces hide (`[ambush]`, tiles and pieces that conceal), a piece gone from a square the bot
//! sees may be lying there still (roadmap 39): [`Ghost::lurks`] says how likely that is, and some of
//! the guesses leave it there, in ambush.
//!
//! Where the pieces start face down (`facedown`, roadmap 44) a piece that left its square out of sight was
//! turned up there, and nobody told the bot what it is ([`Showing`]): each guess deals what may be left
//! to the enemy among those pieces and the ones that still lie face down.
//!
//! Where pieces carry others (combined arms, roadmap 23) every piece on board is a ghost of its own,
//! on the square of its carrier; the guesses put the ghosts last seen together back together.

use chess_core::{
    Board, Cargo, Color, Face, Geometry, KindId, Move, Piece, PlayerView, Rng, Square, Variant, ViewCell, deal_under,
    flak_covers, is_covered, is_detected, movegen,
};

use crate::facedown;
use crate::position::{carried_at, square_at};

/// What the bot knows of what a piece is, where pieces start face down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Showing {
    /// It is what [`Ghost::kind`] says.
    Up,
    /// It lies face down, as far as the bot knows, and `kind` is what it moves like.
    Down,
    /// It has moved out of sight, so it lies face up, and `kind` is what it moved like then.
    TurnedUnseen,
}

/// One enemy piece the bot believes alive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ghost {
    pub kind: KindId,
    pub showing: Showing,
    /// Where it was last known to be.
    pub square: Square,
    /// The ply at which it was last known to be there.
    pub seen_at: u32,
    /// It is in sight right now.
    pub in_sight: bool,
    /// Its last known square is in sight and it is not there: it has moved (or hides in ambush).
    pub gone: bool,
    /// It has never left its starting square, as far as the bot knows.
    pub unmoved: bool,
    /// What it was before it promoted, as far as the bot knows; `kind` otherwise.
    pub base: KindId,
    /// When it is `gone`: how likely it went into ambush, or under cover, on that very square when it
    /// vanished, out of [`SURE`].
    pub lurks: u32,
    /// How many times since then a piece the bot could not see moved, in a game without fog, where
    /// nothing else goes unseen.
    pub stirs: u32,
}

/// [`Ghost::lurks`] of a piece that must be where it vanished.
pub const SURE: u32 = 1_000;
/// How often a turn is spent on an ambush, out of [`SURE`]: what a vanished piece is judged by when it
/// may as well have gone into the fog.
const AMBUSH_RATE: u64 = 100;
/// [`Ghost::lurks`] of a piece under cover that the bot no longer notices: it has not had to move.
const COVERED: u32 = 900;

#[derive(Debug, Clone, Default)]
pub struct Belief {
    started: bool,
    ghosts: Vec<Ghost>,
    /// Square of the enemy piece in sight that the bot's last move took, until the next view
    /// confirms it.
    taking: Option<Square>,
    /// Under `[drops]`: how many pieces of each kind the enemy holds, or has dropped out of sight.
    hand: Vec<u8>,
    /// With more than two players: the one opponent these ghosts belong to ([`Beliefs`]).
    enemy: Option<Color>,
}

/// How close two squares are, to match a piece in sight with a ghost: king steps, then the
/// shorter straight path (a pawn on h4 is the one from h2 rather than g2).
fn closeness(variant: &Variant, a: Square, b: Square) -> (u32, u32) {
    let files = a.file.abs_diff(b.file);
    // The sectors of a round board go round.
    let around = variant.geometry() == Geometry::Round;
    let files = if around {
        files.min(variant.width - files)
    } else {
        files
    };
    (
        distance(variant, a, b),
        u32::from(files) + u32::from(a.rank.abs_diff(b.rank)),
    )
}

/// Chebyshev distance: king steps between two squares.
fn distance(variant: &Variant, a: Square, b: Square) -> u32 {
    u32::from(variant.nearness(a, b))
}

fn cell(view: &PlayerView, square: Square) -> &ViewCell {
    &view.cells[usize::from(square.rank) * usize::from(view.width) + usize::from(square.file)]
}

fn in_fog(view: &PlayerView, square: Square) -> bool {
    matches!(cell(view, square), ViewCell::Fog)
}

impl Belief {
    pub fn new() -> Belief {
        Belief::default()
    }

    pub fn ghosts(&self) -> &[Ghost] {
        &self.ghosts
    }

    /// Under `[drops]`: how many pieces of each kind the enemy holds, or has dropped out of sight,
    /// as far as the bot can count. Empty in other variants.
    pub fn hand(&self) -> &[u8] {
        &self.hand
    }

    /// Counts the enemy's hand again: of each kind, what there was at the start less the bot's
    /// pieces (those in its hand too) and the ghosts. When that leaves fewer than none, the ghosts
    /// seen longest ago are the ones that died.
    fn count_hand(&mut self, variant: &Variant, view: &PlayerView) {
        if variant.facedown {
            self.hand = self.unknown_hand(variant, view);
            return;
        }
        let base = |kind: KindId| usize::from(variant.implied_origin(kind).unwrap_or(kind).0);
        let mut left = vec![0i32; variant.kinds().len()];
        for (_, piece) in variant.initial_board().pieces() {
            left[base(piece.kind)] += 1;
        }
        for (index, cell) in view.cells.iter().enumerate() {
            let ViewCell::Piece { color, kind, .. } = cell else {
                continue;
            };
            if *color != view.perspective {
                continue;
            }
            let square = square_at(view.width, index);
            let was = view.promoted.iter().find(|promoted| promoted.square == square);
            if let Some(kind) = variant.kind_by_id(was.map_or(kind.as_str(), |promoted| promoted.from.as_str())) {
                left[base(kind)] -= 1;
            }
        }
        for piece in &view.hand {
            if let Some(kind) = variant.kind_by_id(&piece.kind) {
                left[base(kind)] -= i32::from(piece.count);
            }
        }
        // A ghost that has promoted counts as what it was when there is no other way to tell.
        for ghost in &self.ghosts {
            left[usize::from(ghost.base.0)] -= 1;
        }
        for (index, left) in left.iter_mut().enumerate() {
            while *left < 0 {
                let dead = (0..self.ghosts.len())
                    .filter(|&at| {
                        let ghost = &self.ghosts[at];
                        !ghost.in_sight && usize::from(ghost.base.0) == index && !variant.kind(ghost.kind).royal
                    })
                    .min_by_key(|&at| (!self.ghosts[at].gone, self.ghosts[at].seen_at));
                let Some(dead) = dead else { break };
                self.ghosts.remove(dead);
                *left += 1;
            }
        }
        self.hand = left
            .into_iter()
            .zip(variant.kinds())
            .map(|(left, kind)| {
                if kind.royal {
                    0
                } else {
                    u8::try_from(left.max(0)).unwrap_or(u8::MAX)
                }
            })
            .collect();
    }

    /// [`Belief::count_hand`] where pieces lie face down: as many as are missing, of the kinds the bot
    /// has lost for good as far as it knows, the most valuable last.
    fn unknown_hand(&self, variant: &Variant, view: &PlayerView) -> Vec<u8> {
        let start = variant.initial_board().pieces().count();
        let mine = |cell: &&ViewCell| matches!(cell, ViewCell::Piece { color, .. } if *color == view.perspective);
        let held: usize = view.hand.iter().map(|piece| usize::from(piece.count)).sum();
        let mut missing = start.saturating_sub(view.cells.iter().filter(mine).count() + held + self.ghosts.len());
        let mut lost = vec![0u8; variant.kinds().len()];
        for (_, kind) in variant.dealt_squares(view.perspective) {
            lost[usize::from(kind.0)] = lost[usize::from(kind.0)].saturating_add(1);
        }
        for (index, cell) in view.cells.iter().enumerate() {
            if let ViewCell::Piece { color, kind, .. } = cell
                && *color == view.perspective
                && !facedown::lies(view, square_at(view.width, index))
                && let Some(kind) = variant.kind_by_id(kind)
            {
                let count = &mut lost[usize::from(kind.0)];
                *count = count.saturating_sub(1);
            }
        }
        let mut cheapest: Vec<usize> = (0..lost.len()).collect();
        cheapest.sort_by_key(|&index| variant.kinds()[index].value);
        let mut hand = vec![0u8; lost.len()];
        for index in cheapest {
            let count = usize::from(lost[index]).min(missing);
            hand[index] = u8::try_from(count).unwrap_or(u8::MAX);
            missing -= count;
        }
        hand
    }

    /// The opponent the ghosts belong to.
    fn enemy(&self, view: &PlayerView) -> Color {
        self.enemy.unwrap_or(view.perspective.opposite())
    }

    /// Takes in what `view` shows. Call it once for every view the bot decides on, in order.
    pub fn update(&mut self, variant: &Variant, view: &PlayerView) {
        self.look(variant, view);
        let board = crate::position::view_board(variant, view).ok();
        for square in hidden_losses(variant, view) {
            if let Some((index, _)) = self.capturer(variant, view, board.as_ref(), square) {
                self.has_taken(variant, view, board.as_ref(), index, square);
            }
        }
        if let Some((index, _, blocker)) = self.stopper(variant, view) {
            self.has_stopped(view, index, blocker);
        }
        if let Some(square) = view.shot_down
            && let Some(board) = &board
        {
            self.place_guns(variant, view, board, square);
        }
        if variant.drops.is_some() {
            self.count_hand(variant, view);
        }
    }

    /// Matches the pieces of the enemy in sight with the ghosts.
    fn look(&mut self, variant: &Variant, view: &PlayerView) {
        let me = view.perspective;
        let enemy = self.enemy(view);
        let first = !self.started;
        if first {
            self.started = true;
            // The enemy set its pieces out as `view.lineups` says, Black first (roadmap 33).
            let mut start = variant.initial_board();
            for (index, id) in view.lineups.iter().enumerate() {
                let color = if index == 0 { Color::Black } else { Color::White };
                if let Some(lineup) = variant.lineups().iter().find(|lineup| &lineup.id == id)
                    && color != me
                {
                    for &(square, kind) in lineup.places(color) {
                        start.set(square, Some(Piece::new(color, kind)));
                    }
                }
            }
            let dealt: Vec<Square> = if variant.facedown {
                variant
                    .dealt_squares(enemy)
                    .into_iter()
                    .map(|(square, _)| square)
                    .collect()
            } else {
                Vec::new()
            };
            self.ghosts = start
                .pieces()
                .filter(|(_, piece)| piece.color == enemy)
                .map(|(square, piece)| Ghost {
                    base: piece.kind,
                    kind: piece.kind,
                    showing: if dealt.contains(&square) {
                        Showing::Down
                    } else {
                        Showing::Up
                    },
                    square,
                    seen_at: 0,
                    in_sight: false,
                    gone: false,
                    unmoved: true,
                    lurks: 0,
                    stirs: 0,
                })
                .collect();
        }

        // The last move took an enemy piece in sight and all it carried, unless a piece in ambush
        // stopped it or it was shot down before it got there.
        if let Some(target) = self.taking.take()
            && view.collision.is_none()
            && view.shot_down.is_none_or(|square| square == target)
        {
            let taken = |ghost: &Ghost| (ghost.in_sight || ghost.lurks >= SURE / 2) && ghost.square == target;
            self.ghosts.retain(|ghost| !taken(ghost));
        }

        let visible: Vec<(Square, KindId)> = view
            .cells
            .iter()
            .enumerate()
            .filter_map(|(index, cell)| match cell {
                ViewCell::Piece { color, kind, .. } if *color == enemy => variant
                    .kind_by_id(kind)
                    .map(|kind| (square_at(view.width, index), kind)),
                _ => None,
            })
            // With the pieces it carries, each a ghost of its own.
            .flat_map(|(square, kind)| {
                std::iter::once(kind)
                    .chain(carried_at(variant, view, square))
                    .map(move |kind| (square, kind))
            })
            .collect();
        let shows = |square: Square| {
            if facedown::lies(view, square) {
                Showing::Down
            } else {
                Showing::Up
            }
        };
        let mut matched = vec![false; self.ghosts.len()];
        let mut placed = vec![None; visible.len()];
        // The same piece where it was; then the nearest ghost of the same kind; then the nearest
        // ghost that may have changed into that kind (promotion, change of shape), royal for royal.
        for (slot, &(square, kind)) in visible.iter().enumerate() {
            if let Some(index) = (0..self.ghosts.len()).find(|&index| {
                let ghost = &self.ghosts[index];
                !matched[index] && (ghost.square, ghost.kind, ghost.showing) == (square, kind, shows(square))
            }) {
                matched[index] = true;
                placed[slot] = Some(index);
            }
        }
        // Under drops: whether the enemy may have dropped a piece of this kind.
        let dropped = |hand: &[u8], kind: KindId| hand.get(usize::from(kind.0)).is_some_and(|&count| count > 0);
        let sight = if variant.drops.is_some() {
            crate::sight::visible_board(variant, view)
        } else {
            Board::empty(view.width, view.height)
        };
        for pass in 0..2 {
            for (slot, &(square, kind)) in visible.iter().enumerate() {
                if placed[slot].is_some() {
                    continue;
                }
                let royal = variant.kind(kind).royal;
                let nearest = (0..self.ghosts.len())
                    .filter(|&index| !matched[index])
                    .filter(|&index| {
                        let ghost = &self.ghosts[index];
                        if pass == 0 {
                            ghost.kind == kind && ghost.showing == shows(square)
                        } else if shows(square) == Showing::Down {
                            ghost.showing == Showing::Down
                        } else if variant.has_combined_arms() {
                            // Units only change by becoming heroes; a guest may turn into others.
                            may_become(variant, ghost.kind, kind)
                        } else {
                            variant.kind(ghost.kind).royal == royal && !dropped(&self.hand, kind)
                        }
                    })
                    // With such a piece in hand, the enemy dropped it rather than brought it from
                    // far away.
                    .filter(|&index| {
                        !dropped(&self.hand, kind) || {
                            let ghost = &self.ghosts[index];
                            let turns = turns_since(variant, view, ghost.seen_at);
                            within_moves(variant, &sight, ghost, square, turns)
                        }
                    })
                    // What has just been turned up is likelier one of those that lay face down, and of
                    // those one that is not where it was.
                    .min_by_key(|&index| {
                        let ghost = &self.ghosts[index];
                        let known = variant.facedown && ghost.showing == Showing::Up;
                        let there = variant.facedown && in_fog(view, ghost.square);
                        (known, there, closeness(variant, ghost.square, square))
                    });
                if let Some(index) = nearest {
                    matched[index] = true;
                    placed[slot] = Some(index);
                }
            }
        }
        for (slot, &(square, kind)) in visible.iter().enumerate() {
            let index = match placed[slot] {
                Some(index) => index,
                None => {
                    // A piece the bot did not know about.
                    self.ghosts.push(Ghost {
                        base: kind,
                        kind,
                        showing: shows(square),
                        square,
                        seen_at: view.ply,
                        in_sight: true,
                        gone: false,
                        unmoved: false,
                        lurks: 0,
                        stirs: 0,
                    });
                    matched.push(true);
                    continue;
                }
            };
            let ghost = &mut self.ghosts[index];
            ghost.unmoved &= ghost.square == square;
            *ghost = Ghost {
                base: if ghost.showing == Showing::Up
                    && (ghost.kind == kind || variant.kind(ghost.base).promotes_to.contains(&kind))
                {
                    ghost.base
                } else {
                    variant.implied_origin(kind).unwrap_or(kind)
                },
                kind,
                showing: shows(square),
                square,
                seen_at: view.ply,
                in_sight: true,
                gone: false,
                unmoved: ghost.unmoved,
                lurks: 0,
                stirs: 0,
            };
        }
        let mut vanished = Vec::new();
        for (index, ghost) in self.ghosts.iter_mut().enumerate() {
            if !matched[index] {
                if ghost.in_sight {
                    vanished.push(index);
                }
                ghost.in_sight = false;
                ghost.gone = !in_fog(view, ghost.square);
                if ghost.gone {
                    ghost.unmoved = false;
                }
            }
        }
        self.look_for_lurkers(variant, view, &vanished, first);
        // Whatever left its square, and does not hide there, was turned up by that.
        for ghost in &mut self.ghosts {
            if ghost.gone && ghost.lurks == 0 {
                ghost.has_moved();
            }
        }
    }

    /// Judges which of the ghosts gone from a square in sight lie hidden on it (roadmap 39).
    /// `vanished`: those that were in sight in the last view; `first`: there was none before.
    fn look_for_lurkers(&mut self, variant: &Variant, view: &PlayerView, vanished: &[usize], first: bool) {
        if variant.ambush.is_none() && !variant.has_cover() {
            return;
        }
        let Ok(board) = crate::position::view_board(variant, view) else {
            return;
        };
        let enemy = self.enemy(view);
        // In a game of two without fog the enemy's last move is shown unless something hides it.
        let open = !variant.fog && variant.players().len() == 2;
        let unseen = open && view.opponent_last_move.is_none();
        let one_move =
            open && variant.moves_per_turn <= 1 && variant.moves_by_side.is_none() && variant.progressive == 0;
        // Pieces the blast of our own capture took are not in hiding.
        let blast = view.my_last_landing.filter(|_| variant.atomic > 0);
        let mut dead = Vec::new();
        for (index, ghost) in self.ghosts.iter_mut().enumerate() {
            if ghost.in_sight || !ghost.gone {
                ghost.lurks = 0;
                continue;
            }
            let piece = Piece::new(enemy, ghost.kind);
            let covered = is_covered(variant, &board, ghost.square, piece);
            let hideable = !variant.kind(ghost.kind).royal && (covered || variant.ambush.is_some());
            // Our own piece stands there, or one of ours would notice it.
            let empty = matches!(cell(view, ghost.square), ViewCell::Empty)
                && !is_detected(variant, &board, ghost.square, view.perspective);
            let blown = blast.is_some_and(|centre| variant.apart(centre, ghost.square) <= variant.atomic);
            if !hideable || !empty || blown || crossed(view, ghost.square) {
                ghost.lurks = 0;
            } else if vanished.contains(&index) || (first && covered) {
                ghost.lurks = if covered {
                    COVERED
                } else {
                    lurking(variant, view, &board, ghost.square, piece)
                };
                ghost.stirs = 0;
            } else if unseen && vanished.is_empty() {
                ghost.stirs += 1;
            }
            // Its side was seen to do something else with its only move: what vanished then was
            // destroyed. Nor is a piece missing from the first board the bot sees in hiding.
            if one_move && !unseen && !covered && vanished.contains(&index) || (first && open && !covered) {
                dead.push(index);
            }
        }
        for index in dead.into_iter().rev() {
            self.ghosts.remove(index);
        }
    }

    /// The board in sight with the pieces in ambush that have most likely not moved since they
    /// vanished: what a bot thinks ahead on in a game without fog.
    pub fn with_lurkers(&self, variant: &Variant, view: &PlayerView, mut board: Board) -> Board {
        let enemy = self.enemy(view);
        let lurkers = self.ghosts.iter().filter(|ghost| !ghost.in_sight).count();
        for (ghost, cargo) in self.stacks(variant, enemy) {
            if board.get(ghost.square).is_none()
                && f64::from(ghost.lurks) * ghost.rests(lurkers) >= f64::from(SURE) / 2.0
            {
                let mut piece = with_cargo(enemy, ghost.kind, cargo);
                piece.face = ghost.face();
                piece.moved = true;
                piece.hidden = !is_covered(variant, &board, ghost.square, piece);
                board.set(ghost.square, Some(piece));
            }
        }
        board
    }

    /// The ghost out of sight that most likely took our piece on `square`, and how unlikely that is.
    /// `board` is what the view shows.
    fn capturer(
        &self,
        variant: &Variant,
        view: &PlayerView,
        board: Option<&Board>,
        square: Square,
    ) -> Option<(usize, Unlikely)> {
        let enemy = self.enemy(view);
        let could_reach = |ghost: &Ghost| {
            let Some(board) = board else { return true };
            if board.get(ghost.square).is_some() {
                return false;
            }
            let mut board = board.clone();
            // The piece we lost no longer blocks: put the guess on the board and ask.
            board.set(square, None);
            board.set(ghost.square, Some(Piece::new(enemy, ghost.kind)));
            movegen::destinations_from(variant, &board, ghost.square).contains(&square)
        };
        (0..self.ghosts.len())
            .filter(|&index| !self.ghosts[index].in_sight)
            .map(|index| {
                let ghost = &self.ghosts[index];
                (index, (!could_reach(ghost), closeness(variant, ghost.square, square)))
            })
            .min_by_key(|&(_, unlikely)| unlikely)
    }

    /// The ghost `index` took our piece on `square` and stands there, out of sight.
    fn has_taken(&mut self, variant: &Variant, view: &PlayerView, board: Option<&Board>, index: usize, square: Square) {
        let enemy = self.enemy(view);
        // Troops do not follow what they shoot into the sea, nor ships onto the land.
        let stayed = variant.has_combined_arms()
            && board.is_some_and(|board| !may_stand(variant, self.ghosts[index].kind, board, square));
        if stayed {
            return;
        }
        let ghost = &mut self.ghosts[index];
        ghost.has_moved();
        if ghost.showing == Showing::Up {
            ghost.kind = promoted(variant, ghost.kind, enemy, square);
        }
        ghost.square = square;
        ghost.seen_at = view.ply;
        ghost.gone = !in_fog(view, square);
        ghost.unmoved = false;
        ghost.lurks = 0;
    }

    /// Something stopped our last move: an enemy piece stands on the square that did. When
    /// the fog hides that piece (a Basilisk freezing ours, an Heir shielding the royal piece we
    /// went for, the piece at the end of a teleport), the ghost that explains the stop is put
    /// there, so that the guesses stop the same move instead of playing it again and again. This is
    /// that ghost, how unlikely it is, and the square.
    fn stopper(&self, variant: &Variant, view: &PlayerView) -> Option<(usize, Unlikely, Square)> {
        let collision = view.collision.filter(|collision| in_fog(view, collision.blocker))?;
        let blocker = collision.blocker;
        // Where the portals stood when the bot moved, a full round ago.
        let round = u32::try_from(variant.players().len()).unwrap_or(2);
        let made_at = variant.portal_stop(view.ply.saturating_sub(round));
        let targets: Vec<Square> = view
            .my_last_move
            .iter()
            .filter(|mv| mv.action.is_none())
            .flat_map(|mv| [Some(mv.to), variant.portal_exit(made_at, mv.to)])
            .flatten()
            .collect();
        // A piece on a sanctuary cannot be taken either.
        let on_sanctuary = view
            .tiles
            .get(usize::from(blocker.rank) * usize::from(view.width) + usize::from(blocker.file))
            .is_some_and(|&tile| variant.tile_kind(tile).sanctuary);
        // The piece the move would have taken, if the move took one the bot saw.
        let target_royal = targets
            .iter()
            .find_map(|&target| match cell(view, target) {
                ViewCell::Piece { color, kind, .. } if *color != view.perspective => variant.kind_by_id(kind),
                _ => None,
            })
            .map(|kind| variant.kind(kind).royal);
        let near = |target: Square, reach: u8| distance(variant, blocker, target) <= u32::from(reach);
        let explains = |kind: KindId| {
            let kind = variant.kind(kind);
            ((kind.freezes || kind.paralyzes) && distance(variant, blocker, collision.landed) == 1)
                || (kind.guards > 0
                    && target_royal == Some(false)
                    && targets.iter().any(|&target| near(target, kind.guards)))
                || (kind.shields > 0 && targets.iter().any(|&target| near(target, kind.shields)))
                || ((kind.royal || kind.warded || kind.only_royal_captures) && targets.contains(&blocker))
                || (!kind.royal && on_sanctuary && targets.contains(&blocker))
        };
        (0..self.ghosts.len())
            .filter(|&index| !self.ghosts[index].in_sight)
            .map(|index| {
                let ghost = &self.ghosts[index];
                (
                    index,
                    (!explains(ghost.kind), closeness(variant, ghost.square, blocker)),
                    blocker,
                )
            })
            .min_by_key(|&(_, unlikely, _)| unlikely)
    }

    /// The ghost `index` stands on `blocker`: it stopped our last move there.
    fn has_stopped(&mut self, view: &PlayerView, index: usize, blocker: Square) {
        let ghost = &mut self.ghosts[index];
        if ghost.square != blocker {
            ghost.has_moved();
        }
        ghost.unmoved &= ghost.square == blocker;
        ghost.square = blocker;
        ghost.seen_at = view.ply;
        ghost.gone = false;
        ghost.lurks = 0;
    }

    /// Our aircraft was shot down over `square`. When no gun in sight, nor one where a ghost was last
    /// seen, explains it, the gun of the nearest ghost that has one is put in the fog within range.
    fn place_guns(&mut self, variant: &Variant, view: &PlayerView, board: &Board, square: Square) {
        let range = |ghost: &Ghost| variant.kind(ghost.kind).flak;
        let explained = self
            .ghosts
            .iter()
            .any(|ghost| (ghost.in_sight || !ghost.gone) && flak_covers(range(ghost), ghost.square, square));
        if explained {
            return;
        }
        let spots: Vec<Square> = board.squares().filter(|&spot| in_fog(view, spot)).collect();
        let nearest = (0..self.ghosts.len())
            .filter(|&index| !self.ghosts[index].in_sight)
            .flat_map(|index| spots.iter().map(move |&spot| (index, spot)))
            .filter(|&(index, spot)| {
                let ghost = &self.ghosts[index];
                flak_covers(range(ghost), spot, square) && may_stand(variant, ghost.kind, board, spot)
            })
            .min_by_key(|&(index, spot)| closeness(variant, self.ghosts[index].square, spot));
        if let Some((index, spot)) = nearest {
            let ghost = &mut self.ghosts[index];
            ghost.has_moved();
            ghost.unmoved = false;
            ghost.square = spot;
            ghost.seen_at = view.ply;
            ghost.gone = false;
            ghost.lurks = 0;
        }
    }

    /// The ghosts out of sight as the pieces to place: one each, but those last seen together on one
    /// square, where one carries the others, make one piece. Each with the ghost that stands for it.
    fn stacks(&self, variant: &Variant, enemy: chess_core::Color) -> Vec<(Ghost, Cargo)> {
        let mut stacks: Vec<(Ghost, Vec<KindId>, Cargo)> = Vec::new();
        for ghost in self.ghosts.iter().filter(|ghost| !ghost.in_sight) {
            let together = (variant.has_combined_arms() && ghost.showing == Showing::Up)
                .then(|| {
                    stacks
                        .iter_mut()
                        .filter(|(other, _, _)| other.showing == Showing::Up)
                        .filter(|(other, _, _)| other.square == ghost.square && other.seen_at == ghost.seen_at)
                        .find_map(|stack| {
                            let kinds: Vec<KindId> = stack.1.iter().copied().chain([ghost.kind]).collect();
                            variant.stack(enemy, &kinds).map(|piece| (stack, kinds, piece))
                        })
                })
                .flatten();
            match together {
                Some((stack, kinds, piece)) => {
                    stack.0.kind = piece.kind;
                    stack.0.base = piece.kind;
                    stack.1 = kinds;
                    stack.2 = piece.cargo;
                }
                None => stacks.push((ghost.clone(), vec![ghost.kind], Cargo::EMPTY)),
            }
        }
        stacks.into_iter().map(|(ghost, _, cargo)| (ghost, cargo)).collect()
    }

    /// Remembers the move the bot plays, to drop the enemy piece it takes once the next view shows
    /// the capture happened.
    pub fn chose(&mut self, variant: &Variant, view: &PlayerView, mv: &Move) {
        if mv.is_in_place() {
            self.taking = None;
            return;
        }
        let target = match (
            cell(view, mv.to),
            variant.portal_exit(variant.portal_stop(view.ply), mv.to),
        ) {
            (ViewCell::Empty, Some(exit)) => exit,
            _ => mv.to,
        };
        // Or one that probably lies in ambush there: nothing tells whether it was taken.
        self.taking = self
            .ghosts
            .iter()
            .any(|ghost| (ghost.in_sight || ghost.lurks >= SURE / 2) && ghost.square == target)
            .then_some(target);
    }

    /// Prepares the guesses for `view`: where each ghost out of sight may stand, and how likely.
    /// `board` is what the view shows ([`crate::position::view_board`]).
    pub fn sampler(&self, variant: &Variant, view: &PlayerView, board: &Board) -> Sampler {
        let enemy = self.enemy(view);
        // The ghosts out of sight block one another where they were last known to be.
        let stacks = self.stacks(variant, enemy);
        let mut known = board.clone();
        for (ghost, cargo) in stacks.iter().filter(|(ghost, _)| !ghost.gone) {
            if known.get(ghost.square).is_none() && in_fog(view, ghost.square) {
                let mut piece = with_cargo(enemy, ghost.kind, *cargo);
                piece.face = ghost.face();
                known.set(ghost.square, Some(piece));
            }
        }
        // Each enemy turn moves one enemy piece; a piece with more moves is likelier to be the one.
        let options = |square: Square| movegen::destinations_from(variant, &known, square).len();
        let all_options: usize = known
            .pieces()
            .filter(|(_, piece)| piece.color == enemy)
            .map(|(square, _)| options(square))
            .sum();
        let mut ghosts: Vec<Spread> = stacks
            .iter()
            .map(|(ghost, cargo)| {
                // Enemy turns since the ghost was last seen.
                let turns = turns_since(variant, view, ghost.seen_at);
                let share = if known.get(ghost.square).is_some_and(|piece| piece.color == enemy) {
                    options(ghost.square) as f64 / all_options.max(1) as f64
                } else {
                    1.0 / self.ghosts.len().max(1) as f64
                };
                let moved = 1.0 - (1.0 - share.clamp(0.0, 1.0)).powi(i32::try_from(turns).unwrap_or(i32::MAX));
                let stays = !ghost.gone && in_fog(view, ghost.square);
                let piece = with_cargo(enemy, ghost.kind, *cargo);
                let lurks = f64::from(ghost.lurks) / f64::from(SURE);
                let rests = if variant.fog || variant.players().len() > 2 {
                    // The turn it vanished in is the one it hid in.
                    (1.0 - share.clamp(0.0, 1.0)).powi(i32::try_from(turns.saturating_sub(1)).unwrap_or(i32::MAX))
                } else {
                    ghost.rests(stacks.len())
                };
                Spread {
                    lurks: lurks * rests,
                    kind: ghost.kind,
                    showing: ghost.showing,
                    cargo: *cargo,
                    from: ghost.square,
                    unmoved: ghost.unmoved,
                    royal: variant.holds_royal(piece),
                    stay: if stays { 1.0 - moved } else { 0.0 },
                    squares: spread(variant, view, &known, ghost.square, piece, turns.clamp(1, SPREAD_MOVES)),
                }
            })
            .collect();
        // Royal ghosts first, so they always find a square.
        ghosts.sort_by_key(|ghost| !ghost.royal);
        // What may lie under the enemy's pieces, or is what one of them turned out to be unseen: not
        // those the bot has seen turned up, which the view only leaves out while they are in sight.
        let mut pool = facedown::pool(variant, view, enemy);
        for ghost in self
            .ghosts
            .iter()
            .filter(|ghost| !ghost.in_sight && ghost.showing == Showing::Up)
        {
            if let Some(at) = pool.iter().position(|&kind| kind == ghost.base) {
                pool.swap_remove(at);
            }
        }
        Sampler {
            enemy,
            hand: self.hand.clone(),
            pool,
            board: board.clone(),
            fog: board.squares().filter(|&square| in_fog(view, square)).collect(),
            ghosts,
        }
    }
}

impl Ghost {
    /// It went somewhere on its own: if it lay face down, it does no more.
    fn has_moved(&mut self) {
        if self.showing == Showing::Down {
            self.showing = Showing::TurnedUnseen;
        }
    }

    /// Its side that is up, as a piece on a guess before what lies face down is dealt.
    fn face(&self) -> Face {
        face_of(self.showing, self.kind)
    }

    /// How likely it still rests where it vanished in a game without fog, among `lurkers` hidden
    /// pieces: each of the moves nobody saw since was made by one of them.
    fn rests(&self, lurkers: usize) -> f64 {
        let stays = 1.0 - 1.0 / f64::from(u32::try_from(lurkers.max(1)).unwrap_or(u32::MAX));
        stays.powi(i32::try_from(self.stirs).unwrap_or(i32::MAX))
    }
}

fn face_of(showing: Showing, kind: KindId) -> Face {
    match showing {
        Showing::Down => Face::Down(kind),
        Showing::Up | Showing::TurnedUnseen => Face::Up,
    }
}

/// How likely `piece`, which vanished from `square` in sight, lies in ambush there rather than having gone
/// where the bot does not see it, out of [`SURE`]: certain when none of its moves leads out of sight.
fn lurking(variant: &Variant, view: &PlayerView, board: &Board, square: Square, piece: Piece) -> u32 {
    let mut before = board.clone();
    before.set(square, Some(piece));
    let moves = movegen::destinations_from(variant, &before, square);
    let away = moves
        .iter()
        .filter(|&&to| in_fog(view, to) || is_covered(variant, board, to, piece))
        .count() as u64;
    let sure = u64::from(SURE);
    let left = (sure - AMBUSH_RATE) * away / (moves.len() as u64).max(1);
    u32::try_from(sure * AMBUSH_RATE / (AMBUSH_RATE + left)).unwrap_or(0)
}

/// Whether the bot's last move went in a straight line over `square` or stopped on it, so that nothing lay
/// there.
fn crossed(view: &PlayerView, square: Square) -> bool {
    let (Some(mv), Some(landing)) = (&view.my_last_move, view.my_last_landing) else {
        return false;
    };
    if mv.action.is_some() {
        return false;
    }
    if landing == square {
        return true;
    }
    let line = |a: Square, b: Square| {
        (
            i16::from(b.file) - i16::from(a.file),
            i16::from(b.rank) - i16::from(a.rank),
        )
    };
    let ((df, dr), (sf, sr)) = (line(mv.from, landing), line(mv.from, square));
    let straight = df == 0 || dr == 0 || df.abs() == dr.abs();
    straight
        && df * sr == dr * sf
        && (sf.signum(), sr.signum()) == (df.signum(), dr.signum())
        && sf.abs().max(sr.abs()) < df.abs().max(dr.abs())
}

/// Sorts guesses at which ghost did something: whether its moves do not explain it, then how far away it
/// was last seen.
type Unlikely = (bool, (u32, u32));

/// The squares where our pieces were taken by something we do not see.
fn hidden_losses(variant: &Variant, view: &PlayerView) -> Vec<Square> {
    let me = view.perspective;
    view.lost
        .iter()
        .copied()
        .filter(|&square| !matches!(cell(view, square), ViewCell::Piece { color, .. } if *color != me))
        // Nobody stands there: it was shot from a distance (roadmap 23).
        .filter(|&square| !variant.has_combined_arms() || in_fog(view, square))
        .collect()
}

/// How many turns each opponent has had since `ply`, at most.
fn turns_since(variant: &Variant, view: &PlayerView, ply: u32) -> u32 {
    let players = variant.players().len() - view.out.len();
    view.ply
        .saturating_sub(ply)
        .div_ceil(u32::try_from(players).unwrap_or(2).max(2))
}

/// What a bot believes about the pieces of every opponent, in a game of more than two in the fog
/// (roadmap 35): a [`Belief`] for each.
#[derive(Debug, Clone, Default)]
pub struct Beliefs {
    each: Vec<(Color, Belief)>,
}

impl Beliefs {
    pub fn new() -> Beliefs {
        Beliefs::default()
    }

    /// Takes in what `view` shows. Call it once for every view the bot decides on, in order.
    pub fn update(&mut self, variant: &Variant, view: &PlayerView) {
        if self.each.is_empty() {
            let others = variant.players().iter().filter(|&&color| color != view.perspective);
            self.each = others
                .map(|&color| {
                    let belief = Belief {
                        enemy: Some(color),
                        ..Belief::new()
                    };
                    (color, belief)
                })
                .collect();
        }
        for (_, belief) in &mut self.each {
            belief.look(variant, view);
        }
        self.bury(variant, view);
        let board = crate::position::view_board(variant, view).ok();
        // Each thing out of sight was done by one of them: by the likeliest ghost of all.
        for square in hidden_losses(variant, view) {
            let likeliest = self
                .each
                .iter()
                .enumerate()
                .filter_map(|(at, (_, belief))| {
                    let (index, unlikely) = belief.capturer(variant, view, board.as_ref(), square)?;
                    Some((unlikely, at, index))
                })
                .min();
            if let Some((_, at, index)) = likeliest {
                self.each[at].1.has_taken(variant, view, board.as_ref(), index, square);
            }
        }
        let stopper = self
            .each
            .iter()
            .enumerate()
            .filter_map(|(at, (_, belief))| {
                let (index, unlikely, blocker) = belief.stopper(variant, view)?;
                Some((unlikely, at, index, blocker))
            })
            .min();
        if let Some((_, at, index, blocker)) = stopper {
            self.each[at].1.has_stopped(view, index, blocker);
        }
    }

    /// Whoever is out has no pieces left; where they go over to the winner (`annex`) and that was
    /// not us, they are taken to belong to the one opponent left, if there is only one.
    fn bury(&mut self, variant: &Variant, view: &PlayerView) {
        for &color in &view.out {
            let Some(at) = self.each.iter().position(|(other, _)| *other == color) else {
                continue;
            };
            let (_, dead) = self.each.remove(at);
            if !variant.annex || self.each.len() != 1 {
                continue;
            }
            let ours = |ghost: &Ghost| matches!(cell(view, ghost.square), ViewCell::Piece { color, .. } if *color == view.perspective);
            let hidden: Vec<Ghost> = dead.ghosts.into_iter().filter(|ghost| !ghost.in_sight).collect();
            if hidden.iter().any(ours) {
                continue;
            }
            let heir = &mut self.each[0].1;
            heir.ghosts
                .extend(hidden.into_iter().filter(|ghost| !variant.kind(ghost.kind).royal));
        }
    }

    /// Remembers the move the bot plays, as [`Belief::chose`].
    pub fn chose(&mut self, variant: &Variant, view: &PlayerView, mv: &Move) {
        for (_, belief) in &mut self.each {
            belief.chose(variant, view, mv);
        }
    }

    /// Guesses of the whole board: what is in sight (`board`), and every ghost somewhere.
    pub fn draw(&self, variant: &Variant, view: &PlayerView, board: &Board, count: usize, rng: &mut Rng) -> Vec<Board> {
        let samplers: Vec<Sampler> = self
            .each
            .iter()
            .map(|(_, belief)| belief.sampler(variant, view, board))
            .collect();
        (0..count)
            .map(|_| {
                let mut guess = samplers
                    .iter()
                    .fold(board.clone(), |guess, sampler| sampler.draw_on(variant, guess, rng));
                facedown::deal(variant, view, &mut guess, view.perspective, rng);
                guess
            })
            .collect()
    }
}

/// A piece of `color` with `cargo` on board.
fn with_cargo(color: chess_core::Color, kind: KindId, cargo: Cargo) -> Piece {
    Piece {
        cargo,
        ..Piece::new(color, kind)
    }
}

/// A piece the enemy may hold is taken to be on the board, out of sight, one time in this many.
const DROPPED_ONE_IN: u32 = 3;

/// Whether `ghost` could walk to `to` in at most `turns` of its own moves (three at most) on the
/// board in sight.
fn within_moves(variant: &Variant, board: &Board, ghost: &Ghost, to: Square, turns: u32) -> bool {
    let Some(enemy) = board.get(to).map(|piece| piece.color) else {
        return false;
    };
    let mut scratch = board.clone();
    scratch.set(to, None);
    let mut reached = vec![false; board.area()];
    let mut frontier = vec![ghost.square];
    for _ in 0..turns.clamp(1, SPREAD_MOVES) {
        let mut next = Vec::new();
        for from in frontier {
            let previous = scratch.get(from);
            scratch.set(from, Some(Piece::new(enemy, ghost.kind)));
            for square in movegen::destinations_from(variant, &scratch, from) {
                if square == to {
                    return true;
                }
                if !reached[board.index(square)] {
                    reached[board.index(square)] = true;
                    next.push(square);
                }
            }
            scratch.set(from, previous);
        }
        frontier = next;
    }
    false
}

/// Enemy moves a ghost is followed for when spreading it out.
const SPREAD_MOVES: u32 = 3;
/// How much less likely each further move is, in percent.
const FURTHER: u64 = 50;

/// Where `ghost`, last seen on `start`, may stand, and how likely each square is, given that it moved: the
/// squares its own moves reach on the board in sight, one move away first, then two, then three,
/// each step `FURTHER` percent as likely, shared evenly between the squares of that step. Only
/// squares in the fog that the piece may stand on count. A piece that reaches a promotion square
/// is assumed to have promoted to its most valuable choice. Empty when its moves lead nowhere in
/// the fog: then it has not moved.
fn spread(
    variant: &Variant,
    view: &PlayerView,
    board: &Board,
    start: Square,
    ghost: Piece,
    moves: u32,
) -> Vec<(Square, KindId, u64)> {
    let enemy = ghost.color;
    let mut scratch = board.clone();
    let mut reached = vec![false; board.area()];
    reached[board.index(start)] = true;
    let mut frontier = vec![(start, ghost.kind)];
    let mut weight: u64 = 1_000_000;
    let mut out = Vec::new();
    for _ in 0..moves {
        let mut next = Vec::new();
        for &(from, kind) in &frontier {
            let previous = scratch.get(from);
            scratch.set(from, Some(with_cargo(enemy, kind, ghost.cargo)));
            for to in movegen::destinations_from(variant, &scratch, from) {
                if !reached[board.index(to)] {
                    reached[board.index(to)] = true;
                    next.push((to, promoted(variant, kind, enemy, to)));
                }
            }
            scratch.set(from, previous);
        }
        let landing: Vec<(Square, KindId)> = next
            .iter()
            .copied()
            .filter(|&(square, kind)| {
                in_fog(view, square) && board.get(square).is_none() && may_stand(variant, kind, board, square)
            })
            .collect();
        if !landing.is_empty() {
            let share = (weight / landing.len() as u64).max(1);
            out.extend(landing.into_iter().map(|(square, kind)| (square, kind, share)));
        }
        weight = weight * FURTHER / 100;
        frontier = next;
        if frontier.is_empty() {
            break;
        }
    }
    out
}

fn may_stand(variant: &Variant, kind: KindId, board: &Board, square: Square) -> bool {
    variant
        .kind(kind)
        .enter
        .get(usize::from(board.tile(square)))
        .copied()
        .unwrap_or(false)
}

/// What a piece of `kind` and `color` becomes when it reaches `square`: its most valuable
/// promotion when it may promote there, else itself.
pub(crate) fn promoted(variant: &Variant, kind: KindId, color: chess_core::Color, square: Square) -> KindId {
    let piece = variant.kind(kind);
    let may = match piece.promotes_in {
        Some(zone) => variant.in_zone(zone, color, square),
        None => variant.at_far_end(color, square),
    };
    if !may {
        return kind;
    }
    piece
        .promotes_to
        .iter()
        .copied()
        .max_by_key(|&target| variant.kind(target).value)
        .unwrap_or(kind)
}

/// Whether a piece of the kind `from` can be one of the kind `to` some moves later: as a hero, by
/// promoting, or by turning into it, once or several times. (Copies and pieces that are converted are
/// not on the boards that ask.)
fn may_become(variant: &Variant, from: KindId, to: KindId) -> bool {
    let mut met = vec![from];
    let mut next = 0;
    while let Some(&kind) = met.get(next) {
        let kind = variant.kind(kind);
        let turned = [kind.hero, kind.becomes, kind.promotes_on_capture];
        for other in turned.into_iter().flatten().chain(kind.promotes_to.iter().copied()) {
            if other == to {
                return true;
            }
            if !met.contains(&other) {
                met.push(other);
            }
        }
        next += 1;
    }
    false
}

/// One ghost out of sight, ready to be placed.
#[derive(Debug, Clone)]
struct Spread {
    kind: KindId,
    showing: Showing,
    /// What it was last seen carrying: it is taken to carry it still.
    cargo: Cargo,
    from: Square,
    unmoved: bool,
    royal: bool,
    /// Chance that it is still on `from`.
    stay: f64,
    /// Where it may be if it moved, with the kind it would be there and a weight.
    squares: Vec<(Square, KindId, u64)>,
    /// Chance that it lies in ambush on `from`, a square in sight.
    lurks: f64,
}

/// Draws guesses of the whole board from a [`Belief`].
#[derive(Debug, Clone)]
pub struct Sampler {
    enemy: chess_core::Color,
    board: Board,
    fog: Vec<Square>,
    ghosts: Vec<Spread>,
    /// See [`Belief::hand`].
    hand: Vec<u8>,
    /// What may lie under the enemy's pieces that are face down, and those that were turned up unseen.
    pool: Vec<KindId>,
}

impl Sampler {
    /// One guess: [`Sampler::draw`], and what the enemy then still holds: each piece it may have
    /// dropped out of sight was, one time in [`DROPPED_ONE_IN`], and stands somewhere in the fog.
    pub fn draw_with_hand(&self, variant: &Variant, rng: &mut Rng) -> (Board, Vec<u8>) {
        let mut board = self.draw(variant, rng);
        let mut hand = self.hand.clone();
        for (kind, count) in (0u16..).map(KindId).zip(&mut hand) {
            for _ in 0..*count {
                if rng.below(DROPPED_ONE_IN) != 0 {
                    continue;
                }
                let open: Vec<(Square, KindId, u64)> = self
                    .fog
                    .iter()
                    .filter(|&&square| {
                        board.get(square).is_none()
                            && may_stand(variant, kind, &board, square)
                            && !variant.at_far_end(self.enemy, square)
                    })
                    .map(|&square| (square, kind, 1))
                    .collect();
                if let Some((square, _)) = pick(&open, rng) {
                    let mut piece = Piece::new(self.enemy, kind);
                    piece.moved = true;
                    board.set(square, Some(piece));
                    *count -= 1;
                }
            }
        }
        (board, hand)
    }

    /// The board in sight plus every ghost out of sight, placed in the fog.
    pub fn draw(&self, variant: &Variant, rng: &mut Rng) -> Board {
        self.draw_on(variant, self.board.clone(), rng)
    }

    /// `board`, which shows what is in sight and perhaps the ghosts of other players, plus every ghost
    /// of this one out of sight.
    fn draw_on(&self, variant: &Variant, mut board: Board, rng: &mut Rng) -> Board {
        let free = |board: &Board, square: Square, kind: KindId| {
            board.get(square).is_none() && may_stand(variant, kind, board, square)
        };
        // First the ghosts that stay where they were, so that the others do not take their squares.
        let stays: Vec<bool> = self
            .ghosts
            .iter()
            .map(|ghost| ghost.stay > 0.0 && f64::from(rng.below(1_000_000)) / 1_000_000.0 < ghost.stay)
            .collect();
        let mut pool = self.pool.clone();
        for index in (1..pool.len()).rev() {
            pool.swap(index, rng.index(index + 1));
        }
        let mut moving = Vec::new();
        let mut hidden = variant.ambush.as_ref().map_or(0, |rules| usize::from(rules.max_hidden));
        for (ghost, &stays) in self.ghosts.iter().zip(&stays) {
            if ghost.lurks > 0.0
                && f64::from(rng.below(1_000_000)) / 1_000_000.0 < ghost.lurks
                && free(&board, ghost.from, ghost.kind)
            {
                let mut piece = with_cargo(self.enemy, ghost.kind, ghost.cargo);
                piece.face = face_of(ghost.showing, ghost.kind);
                piece.moved = true;
                let covered = is_covered(variant, &board, ghost.from, piece);
                if covered || hidden > 0 {
                    piece.hidden = !covered;
                    hidden -= usize::from(!covered);
                    board.set(ghost.from, Some(piece));
                    continue;
                }
            }
            if stays && free(&board, ghost.from, ghost.kind) {
                let mut piece = with_cargo(self.enemy, ghost.kind, ghost.cargo);
                piece.face = face_of(ghost.showing, ghost.kind);
                piece.moved = !ghost.unmoved;
                if ghost.showing == Showing::TurnedUnseen {
                    piece.kind = turned_up(variant, &board, ghost.from, ghost.kind, &mut pool);
                }
                board.set(ghost.from, Some(piece));
            } else {
                moving.push(ghost);
            }
        }
        for ghost in moving {
            let placed = {
                let open: Vec<(Square, KindId, u64)> = ghost
                    .squares
                    .iter()
                    .copied()
                    .filter(|&(square, kind, _)| free(&board, square, kind))
                    .collect();
                // Never where the bot sees that nobody stands, unless the board would lack a royal piece.
                let stuck = ghost.squares.is_empty()
                    && (ghost.royal || self.fog.contains(&ghost.from))
                    && free(&board, ghost.from, ghost.kind);
                let stay = stuck.then_some((ghost.from, ghost.kind));
                stay.or_else(|| pick(&open, rng)).or_else(|| {
                    // Every square it could reach is taken: any free square in the fog.
                    let any: Vec<(Square, KindId, u64)> = self
                        .fog
                        .iter()
                        .filter(|&&square| free(&board, square, ghost.kind))
                        .map(|&square| (square, ghost.kind, 1))
                        .collect();
                    pick(&any, rng)
                })
            };
            if let Some((square, kind)) = placed {
                let mut piece = with_cargo(self.enemy, kind, ghost.cargo);
                piece.moved = !(ghost.unmoved && square == ghost.from);
                if ghost.showing == Showing::Down && square == ghost.from {
                    piece.face = Face::Down(ghost.kind);
                } else if ghost.showing != Showing::Up {
                    piece.kind = turned_up(variant, &board, square, ghost.kind, &mut pool);
                }
                board.set(square, Some(piece));
            }
        }
        if variant.facedown {
            deal_under(variant, &mut board, self.enemy, &pool, rng);
        }
        board
    }
}

/// What a piece that moved like `cover` turned out to be on `square`: the next of `pool` that may stand
/// there, or what it moved like when there is none.
fn turned_up(variant: &Variant, board: &Board, square: Square, cover: KindId, pool: &mut Vec<KindId>) -> KindId {
    pool.iter()
        .position(|&kind| variant.share_ground(kind, cover) && may_stand(variant, kind, board, square))
        .map_or(cover, |at| pool.remove(at))
}

/// One entry of `pool` drawn at random by weight.
fn pick(pool: &[(Square, KindId, u64)], rng: &mut Rng) -> Option<(Square, KindId)> {
    let total: u64 = pool.iter().map(|&(_, _, weight)| weight).sum();
    if total == 0 {
        return None;
    }
    let mut draw = rng.next_u64() % total;
    for &(square, kind, weight) in pool {
        if draw < weight {
            return Some((square, kind));
        }
        draw -= weight;
    }
    None
}
