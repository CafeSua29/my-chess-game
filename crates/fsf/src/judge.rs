//! Fairy-Stockfish in the fog (roadmap 41). The engine knows nothing of fog, so it never plays such a
//! game itself: `alphabeta` guesses the whole board many times from what its side has seen, and the
//! engine scores every move on each guess ([`chess_brain::fog::Judge`]). A guess is made from the
//! [`chess_core::PlayerView`] alone, so nothing of the real game can reach the engine.

use std::thread;

use chess_brain::fog::{self, Judge};
use chess_brain::search::MATE;
use chess_core::movegen::is_attacked;
use chess_core::{GameState, Move, Variant, WinCondition, view_for};

use crate::brain::{FsfSetup, Session};
use crate::config::{FsfVariant, fsf_variant};
use crate::engine::Score;
use crate::notation::{uci_move, view_fen};

/// Nodes for each guess: about a millisecond, a sixth of what the bot spends there itself.
const NODES: u64 = 1_000;
/// Lines the engine is asked for (`MultiPV`): its most, so that every move of a position has one.
const LINES: &str = "500";

/// The rules by which the engine judges the guesses of `variant`: the same without the fog. Where the
/// king is taken in the fog and the engine cannot play that (a palace, drops, a hill to reach), it goes
/// by check and mate, which is the same game but for the last move. A map or ambush stays in the rules,
/// so that `fsf_variant` refuses it: judged on plain ground, the guesses were measured to be of no help
/// (roadmap 43, `docs/rules/bots.md`).
fn in_the_open(variant: &Variant) -> Result<(Variant, FsfVariant), Vec<String>> {
    let open = variant.without_fog();
    let reasons = match fsf_variant(&open) {
        Ok(fsf) => return Ok((open, fsf)),
        Err(reasons) => reasons,
    };
    if variant.fog && open.win == WinCondition::CaptureRoyal {
        let mut by_check = open;
        by_check.win = WinCondition::Checkmate;
        if let Ok(fsf) = fsf_variant(&by_check) {
            return Ok((by_check, fsf));
        }
    }
    Err(reasons)
}

/// Whether the `fsf` bot plays `variant`: the engine itself where nothing is hidden, and in the fog on
/// guesses. `Err` lists the reasons when it does not, in Vietnamese like those of [`fsf_variant`].
pub fn plays(variant: &Variant) -> Result<(), Vec<String>> {
    in_the_open(variant).map(drop)
}

/// Whether the side to move can take the enemy royal piece: by check and mate no game gets there, and
/// the engine must not be asked about it.
pub fn can_take_royal(variant: &Variant, state: &GameState) -> bool {
    let me = state.to_move;
    state
        .board
        .pieces()
        .filter(|(_, piece)| piece.color != me && variant.kind(piece.kind).royal)
        .any(|(square, _)| is_attacked(variant, &state.board, square, me))
}

/// One engine that judges guesses of one variant.
pub struct FsfJudge {
    /// `None` once the engine has failed: the bot goes on without it.
    session: Option<Session>,
    /// The variant of the guesses.
    open: Variant,
}

impl FsfJudge {
    pub fn start(setup: &FsfSetup, variant: &Variant) -> Result<FsfJudge, String> {
        let (open, _) = in_the_open(variant).map_err(|reasons| reasons.join(" "))?;
        let mut session = Session::start(setup, &open)?;
        session.engine().set_option("MultiPV", LINES)?;
        Ok(FsfJudge {
            session: Some(session),
            open,
        })
    }

    /// As many as the bot searches guesses at a time, started side by side.
    pub fn start_all(setup: &FsfSetup, variant: &Variant) -> Result<Vec<Box<dyn Judge>>, String> {
        thread::scope(|scope| {
            let starting: Vec<_> = (0..fog::threads())
                .map(|_| scope.spawn(|| FsfJudge::start(setup, variant)))
                .collect();
            starting
                .into_iter()
                .map(|judge| {
                    let judge = judge.join().map_err(|_| "starting the engine panicked".to_string())??;
                    Ok(Box::new(judge) as Box<dyn Judge>)
                })
                .collect()
        })
    }

    fn scores(&mut self, guess: &GameState, moves: &[Move]) -> Result<Vec<Option<i32>>, String> {
        let session = self.session.as_mut().ok_or("the engine has stopped")?;
        // The bot's own search has seen that such a guess is won.
        if self.open.win == WinCondition::Checkmate && can_take_royal(&self.open, guess) {
            return Ok(vec![None; moves.len()]);
        }
        let view = view_for(&self.open, guess, guess.to_move);
        let fen = view_fen(session.variant(), &self.open, &view)?;
        let scores = session.engine().score_moves(&fen, NODES)?;
        Ok(moves
            .iter()
            .map(|mv| {
                let uci = uci_move(session.variant(), &self.open, &view, mv).ok()?;
                scores.get(&uci).map(|score| match *score {
                    Score::Centipawns(cp) => cp,
                    Score::Mate(moves) if moves > 0 => MATE - 2 * moves,
                    Score::Mate(moves) => -MATE - 2 * moves,
                })
            })
            .collect())
    }
}

impl Judge for FsfJudge {
    fn judge(&mut self, _variant: &Variant, guess: &GameState, moves: &[Move]) -> Option<Vec<Option<i32>>> {
        self.session.as_ref()?;
        match self.scores(guess, moves) {
            Ok(scores) => Some(scores),
            Err(error) => {
                eprintln!("fsf: {error}; alphabeta judges the rest of the guesses alone");
                self.session = None;
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    /// An engine that stops in the middle of a game says so once; the bot goes on without it.
    #[test]
    fn a_judge_whose_engine_stops_has_nothing_more_to_say() {
        let Some(binary) = crate::find_binary() else {
            assert!(std::env::var_os("FOG_CHESS_FSF_REQUIRED").is_none(), "no engine");
            return;
        };
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let work_dir = here.join("../../target/tmp/fsf-judge");
        fs::create_dir_all(&work_dir).expect("create the work directory");
        let catalog = chess_data::Catalog::load(&here.join("../../data")).expect("the shipped data is valid");
        let variant = catalog.variant("fog").expect("fog");
        let mut judge = FsfJudge::start(&FsfSetup { binary, work_dir }, variant).expect("starts");
        let guess = GameState::new(variant);
        let moves = guess.legal_moves(variant);
        let scores = judge.judge(variant, &guess, &moves).expect("it works");
        assert_eq!(scores.len(), moves.len());
        assert!(scores.iter().all(Option::is_some), "every move has a score: {scores:?}");

        let session = judge.session.as_mut().expect("still there");
        session.engine().send("quit").expect("it still listens");
        assert_eq!(judge.judge(variant, &guess, &moves), None);
        assert!(judge.session.is_none(), "it is not asked again");
        assert_eq!(judge.judge(variant, &guess, &moves), None);
    }
}
