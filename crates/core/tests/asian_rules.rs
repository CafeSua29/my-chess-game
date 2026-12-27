//! The diagrams of chapter 4 of the rules of the Asian Xiangqi Federation, "Rules on repeated moves"
//! (roadmap 26): each position, the moves the book gives for it, and what the arbiter says.
//!
//! The moves are in the notation of the book: piece, file, `+` forwards, `-` backwards or `=`
//! sideways, then how far, or the file it goes to; files are counted from each player's right, and
//! `R++1` or `R+-1` moves the front one of two on the same file. Black's are in small letters. Where
//! the book leaves the last moves of the cycle out, or a misprint does not fit the diagram, the moves
//! go on in the same manner until the position comes back. Diagram 61 is left out: its moves cannot
//! be played from the position printed. 105 to 107 are the three additional illustrations; the last
//! one is played with the two moves its remark is about: in the moves after them Black's cannon lets
//! the chariot go once.

mod common;

use chess_core::{Color, DrawReason, GameState, Move, Outcome, Square, Variant, WinReason};
use common::variant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Draw,
    RedLoses,
    BlackLoses,
}

struct Diagram {
    number: u16,
    position: &'static str,
    /// Moves before the cycle.
    lead: &'static str,
    /// Moves that bring the position after `lead` back.
    cycle: &'static str,
    verdict: Verdict,
}

/// Reads a move of the book. Red's files run from i to a, Black's from a to i.
fn read(variant: &Variant, state: &GameState, text: &str) -> Move {
    let color = state.to_move;
    let red = color == Color::White;
    let signs: Vec<char> = text.chars().collect();
    let [piece, which, how, number] = signs[..] else {
        panic!("{text}: not four signs");
    };
    assert_eq!(piece.is_ascii_uppercase(), red, "{text}: the other side is to move");
    let id = match piece.to_ascii_uppercase() {
        'K' => "general",
        'A' => "advisor",
        'E' => "elephant",
        'H' => "horse",
        'R' => "chariot",
        'C' => "cannon",
        'P' => "soldier",
        _ => panic!("{text}: no such piece"),
    };
    let kind = variant.kind_by_id(id).expect("a piece of xiangqi");
    let number = u8::try_from(number.to_digit(10).expect("a digit")).unwrap();
    let file_of = |number: u8| if red { 9 - number } else { number - 1 };
    let ahead = |square: Square| {
        if red { square.rank } else { 9 - square.rank }
    };
    let mut there: Vec<Square> = state
        .board
        .pieces()
        .filter(|(_, piece)| piece.color == color && piece.kind == kind)
        .map(|(square, _)| square)
        .collect();
    there.sort_by_key(|&square| ahead(square));
    let file = match which.to_digit(10) {
        Some(file) => file_of(u8::try_from(file).unwrap()),
        // The front one of the two that stand on one file.
        None => {
            assert_eq!(which, '+', "{text}");
            there
                .iter()
                .find(|one| there.iter().any(|two| two != *one && two.file == one.file))
                .expect("two on one file")
                .file
        }
    };
    there.retain(|square| square.file == file);
    if which == '+' {
        there.drain(..there.len() - 1);
    }
    let goes = |from: Square, to: Square| match how {
        '=' => to.rank == from.rank && to.file == file_of(number),
        sign => {
            let forwards = ahead(to) > ahead(from);
            let far = match id {
                "horse" | "elephant" | "advisor" => to.file == file_of(number),
                _ => to.file == from.file && ahead(to).abs_diff(ahead(from)) == number,
            };
            to.rank != from.rank && forwards == (sign == '+') && far
        }
    };
    let found: Vec<Move> = state
        .legal_moves(variant)
        .into_iter()
        .filter(|mv| there.contains(&mv.from) && goes(mv.from, mv.to))
        .collect();
    let [mv] = &found[..] else {
        panic!("{text}: {} moves fit it, the piece is on {there:?}", found.len());
    };
    mv.clone()
}

/// Plays a diagram until the game ends; what goes wrong, if anything does.
fn judge(variant: &Variant, diagram: &Diagram) -> Verdict {
    let mut state = GameState::from_fen(variant, &format!("{} w", diagram.position)).expect("a position");
    for text in diagram.lead.split_whitespace() {
        let mv = read(variant, &state, text);
        state.apply(variant, &mv).unwrap();
        assert_eq!(state.outcome, None, "{text} ends the game");
    }
    let board = state.board.clone();
    for round in 0..3 {
        for text in diagram.cycle.split_whitespace() {
            let mv = read(variant, &state, text);
            state.apply(variant, &mv).unwrap();
            match state.outcome {
                None => {}
                Some(Outcome::Draw {
                    reason: DrawReason::Repetition,
                }) => return Verdict::Draw,
                Some(Outcome::Win {
                    winner,
                    reason: WinReason::PerpetualChase,
                }) => {
                    return if winner == Color::White {
                        Verdict::BlackLoses
                    } else {
                        Verdict::RedLoses
                    };
                }
                other => panic!("{text} leads to {other:?}"),
            }
        }
        assert!(
            state
                .board
                .pieces()
                .map(|(square, piece)| (square, piece.kind, piece.color))
                .eq(board.pieces().map(|(square, piece)| (square, piece.kind, piece.color))),
            "round {round} does not lead back"
        );
    }
    panic!("the game goes on");
}

#[test]
fn the_diagrams_of_the_asian_federation() {
    let xiangqi = variant("xiangqi");
    let mut wrong = Vec::new();
    for diagram in DIAGRAMS {
        let verdict = std::panic::catch_unwind(|| judge(&xiangqi, diagram));
        match verdict {
            Ok(verdict) if verdict == diagram.verdict => {}
            Ok(verdict) => wrong.push(format!(
                "diagram {}: {verdict:?}, the book says {:?}",
                diagram.number, diagram.verdict
            )),
            Err(_) => wrong.push(format!("diagram {} cannot be played", diagram.number)),
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        DIAGRAMS.len(),
        wrong.join("\n")
    );
}

const DIAGRAMS: &[Diagram] = &[
    Diagram {
        number: 10,
        position: "5g3/2CSS4/9/9/9/9/9/E3s4/r8/4G4",
        lead: "",
        cycle: "P5=4 k6=5 K5=4 p5=6 P4=5 k5=6 K4=5 p6=5",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 11,
        position: "2eag4/4a4/4e4/8s/5R3/8S/h8/1r2C4/9/1cEAGAE2",
        lead: "",
        cycle: "R4=2 k5=6 R2=4 k6=5",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 12,
        position: "2eag3r/2R1a2C1/2Rce4/2H2S3/5C2s/9/9/4s4/4s2s1/5G3",
        lead: "",
        cycle: "C4=5 k5=6 C5=4 k6=5",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 13,
        position: "2ea1g3/4a4/e8/7R1/9/9/1r2s4/9/4A4/2E1GAE1c",
        lead: "R2+3 k6+1 R2-9 c9-5 R2+8 k6-1 R2-3",
        cycle: "c9-2 R2+4 k6+1 R2-2 c9+4 R2+1 k6-1 R2+1 k6+1 R2-6 c9-2 R2+5 k6-1 R2-3",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 14,
        position: "4ga3/2R1a4/C8/s7r/1S5h1/9/4h4/4E4/9/4G1E2",
        lead: "",
        cycle: "R7+1 a5-4 R7-1 a4+5",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 15,
        position: "1R1C1aer1/4g4/4e4/s7s/2s6/9/r1S3S2/E8/9/2E1GA3",
        lead: "",
        cycle: "R8-1 k5-1 R8+1 k5+1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 16,
        position: "3g1a3/4a1S2/8r/9/2R6/9/2S6/1s7/4Ah2h/3CGA3",
        lead: "",
        cycle: "R7+4 k4+1 R7-4 k4-1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 17,
        position: "H1ra1a3/3hg4/4e4/s1s6/6e1s/2S6/S2R4S/4E4/4A4/2E1GA3",
        lead: "",
        cycle: "R6=2 k5-1 R2=6 k5+1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 18,
        position: "2eagae2/3r5/2h1c2c1/s1R1s1s2/7hs/2S2CS2/S2rS3S/2H1C1H2/4A4/2E1GAE1R",
        lead: "C4-1",
        cycle: "r++2 C4-2 r+-2 C4+2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 19,
        position: "2eag4/4a4/4e4/2s5s/6s2/2Ss5/4S4/2H4C1/2CrA4/3AG4",
        lead: "C2-1 r4-2",
        cycle: "C2+2 r4+2 C2-2 r4-2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 20,
        position: "2eag4/4a4/4e4/8s/2s3s2/9/H2rS4/6HC1/C3A4/4G1E2",
        lead: "C2+1 r4+2",
        cycle: "C2-2 r4-2 C2+2 r4+2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 21,
        position: "2c1gae2/4a4/4e4/9/9/9/S1s5S/2r1H1cC1/4A4/3ACG3",
        lead: "H5+6 r3+1 C2-1 c7+1",
        cycle: "A5+6 c7+1 A6-5 c7-1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 22,
        position: "1r2gae2/4a4/2h1e4/s1s1s3s/5R3/2S2H3/SC2S3S/4Cr3/1R3c3/2E1GA3",
        lead: "",
        cycle: "C8-1 r6-1 C8+1 r6+1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 23,
        position: "4gae2/4a4/4e4/c3C1s1R/8S/2E6/9/3AE1s2/1sr1A4/4G4",
        lead: "C5=7 r3=4 C7=6 r4=3",
        cycle: "C6=7 e5+3 E7-9 e3-5 E9+7 r3=4 C7=6 r4=3",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 24,
        position: "2eag3r/4a4/4e1h2/S2rs3s/2s1c1s2/4R4/H3S3S/4EC1C1/H3A4/4GAE2",
        lead: "C2+4 r4+3 C4+1 r4+2 C2-5",
        cycle: "r4-5 C4+3 r4+3 C2+2 r4+2 C4-5 r4-5 C2+3 r4+3 C4+2 r4+2 C2-5",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 25,
        position: "2ecg3r/4a4/3ae4/S2rs3s/2s1c4/4R4/H3S3S/4EC1C1/H3A4/4GAE2",
        lead: "C2+4 r4+3 C4+1",
        cycle: "r4+2 C4-2 r4-2 C2-3 r4-3 C2+3 r4+3 C4+2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 26,
        position: "4gae2/4a4/4e4/7C1/SS5SS/9/9/4E4/4A4/r2AG1E1r",
        lead: "C2=1",
        cycle: "r9=8 C1=9 r1=2 C9=2 r8=9 C2=8 r2=1 C8=1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 27,
        position: "2e1ga3/4a4/4e4/s2rs4/4h4/4R4/Sr2S2s1/4EC3/4A4/R3GAE2",
        lead: "C4+1 r2+2 C4+3",
        cycle: "r4+3 C4-5 r2-5 C4+2 r4+2 C4+3 r2+3 C4-5 r4-5 C4+2 r2+2 C4+3",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 28,
        position: "2eag4/4a4/4e3h/s3s4/4h3s/4R4/Sr2S4/4EC1C1/3rA4/R3GAE2",
        lead: "C4+1 r2-3 C2-1 r4-4 C4+2 r4+2 C2+2 r4+2",
        cycle: "C2+3 r2+3 C4-4 r4-4 C2-3 r2-3 C4+4 r4+4",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 29,
        position: "2e1ga3/4a4/4e4/9/9/9/9/4E3R/4A1rc1/4GA3",
        lead: "",
        cycle: "R1=2 c8=9 R2=1 c9=8",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 30,
        position: "2eag4/4a4/4e4/9/6c2/5R3/4c4/4C4/4H4/3AGA3",
        lead: "R4=3 c7=3",
        cycle: "R3=7 c3=7 R7=3 c7=3",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 31,
        position: "3g1a3/4a4/9/s1H3h2/4s1e1c/4c2R1/S8/4C4/4A4/2E1G1s2",
        lead: "",
        cycle: "R2=1 c9=8 R1=2 c8=9",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 32,
        position: "2eg1a3/4a4/4e4/9/c8/1R7/3r5/4E4/4A4/4GAE2",
        lead: "R8=9 c1=5",
        cycle: "R9=5 c5=1 R5=9 c1=5",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 33,
        position: "4gae2/4a4/4e4/3rC2R1/9/9/4h4/4E4/4A4/4GAE1c",
        lead: "",
        cycle: "R2=1 c9=8 R1=2 c8=9",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 34,
        position: "3aga3/6R2/7c1/9/9/9/9/9/4A4/3AG1s2",
        lead: "R3=2 c8=3",
        cycle: "R2=7 c3=8 R7=2 c8=3",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 35,
        position: "4g4/4a4/4e4/6c2/9/3R5/4c4/4C4/4H4/3AGA3",
        lead: "R6=3 c7=3",
        cycle: "R3=7 c3=7 R7=3 c7=3",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 36,
        position: "1reagae2/9/2c5h/4s3s/s8/7R1/S1S1S1S1S/2H3H2/4A4/2EAG1E2",
        lead: "R2=7 c3=7",
        cycle: "R7=3 c7=3 R3=7 c3=7",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 37,
        position: "2eag4/4a4/4e4/s8/2s3h2/9/S1S3r2/3AE4/c3H3H/1RE1GA3",
        lead: "",
        cycle: "R8+1 c1+1 R8-1 c1-1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 38,
        position: "2eagae2/9/2c6/8R/s3s1s2/9/S1S1S1S1S/E1H6/1r2A4/2E1GA3",
        lead: "R1=7 c3=8",
        cycle: "R7=2 c8=3 R2=7 c3=8",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 39,
        position: "2eaga3/C4rH2/4e1h2/1Rs5s/6s2/2S6/4c1S1c/4E3C/4A4/4GAE2",
        lead: "",
        cycle: "R8+2 a6+5 R8-3 a5-6 R8+3 a6+5 R8-2 a5-6",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 40,
        position: "1Ceag4/R3arH2/4e1h2/2s5s/6S2/2S6/4s1S1c/4E4/4A4/4GAE2",
        lead: "C8-1",
        cycle: "a5-6 C8-1 a6+5 C8+1 a5-6 C8-5 a6+5 C8+5",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 41,
        position: "2eaga3/C4rH2/4e1h2/H7s/2s3s2/8S/2S3S2/9/4A4/4GA3",
        lead: "H9+8 a6+5",
        cycle: "H8-7 a5-6 H7+6 a6+5 H6-7 a5-6 H7+8 a6+5",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 42,
        position: "1re1gaer1/4a1c2/1ch3h2/s1C1s1R1s/9/9/S1S1S1S1S/2H1C1H2/9/R1EAGAE2",
        lead: "",
        cycle: "R3=4 h7+8 R4=3 h8-7",
        verdict: Verdict::BlackLoses,
    },
    Diagram {
        number: 43,
        position: "1re1gaer1/4a1c2/1ch6/sRs1sR2s/7h1/2S2s3/S3S1S1S/C1H1C1H2/4A4/2EAG1E2",
        lead: "",
        cycle: "R4=3 h8-7 R3=4 h7+8",
        verdict: Verdict::BlackLoses,
    },
    Diagram {
        number: 44,
        position: "r1e1gaer1/4a1c2/1ch6/s1s1sR2s/3HS2h1/9/S1S3s1S/1C2C4/4A4/RHEAG1E2",
        lead: "",
        cycle: "R4=3 h8-7 R3=4 h7+8",
        verdict: Verdict::BlackLoses,
    },
    Diagram {
        number: 45,
        position: "4ga3/1CS1a4/4e4/2s6/1ce1r4/4CH3/4Ss2S/4E4/4A4/2EAG4",
        lead: "",
        cycle: "H4+3 r5-1 H3+4 r5+1 H4-3 r5-1 H3-4 r5+1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 46,
        position: "3ag1er1/4a4/4e4/s8/6s2/9/S7S/h7E/4A4/2R1GA3",
        lead: "R7+2 h1+2",
        cycle: "R7-1 h2-1 R7+1 h1+2",
        verdict: Verdict::BlackLoses,
    },
    Diagram {
        number: 47,
        position: "4gae2/4a4/8e/s1s5s/4c1h2/6R2/S1S1S1S1S/4EC3/8H/2E1GA1r1",
        lead: "",
        cycle: "H1+3 r8=7 H3-1 r7=8",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 48,
        position: "3agc3/4a4/9/9/3h5/1R7/9/9/4A4/4GAE2",
        lead: "R8+1 h4+3 R8=7 h3-5 R7-1 h5-4 R7=6",
        cycle: "h4+6 R6+1 h6+5 R6=5 h5-3 R5-1 h3-4 R5=6",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 49,
        position: "4ga3/4a4/3Se4/2s1r3s/2e6/2R6/1h7/4E4/4A4/4GAE2",
        lead: "R7-1 h2+1",
        cycle: "R7-2 h1-2 R7+2 h2+1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 50,
        position: "3agr3/h3a4/4e4/9/S1e6/9/1h7/4E4/3RA4/2EAG4",
        lead: "",
        cycle: "R6+2 h2+3 R6-2 h3-2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 51,
        position: "2eag3r/4a4/4e4/s3C1R2/9/S8/5R3/9/4r4/5G3",
        lead: "",
        cycle: "R3=1 r9=8 R1=2 r8=7 R2=3 r7=8 R3=2 r8=9 R2=1 r9=7 R1=3 r7=9",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 52,
        position: "2e1ga3/4a4/4e4/s3r3s/9/1R7/S7S/2s1CsC2/4A1h2/2EG1AE1c",
        lead: "",
        cycle: "R8+2 r5+3 R8-3 r5-2 R8+2 r5+2 R8-2 r5-1 R8+1 r5-2",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 53,
        position: "Cc1ag4/4a1S2/9/2s6/1S7/6C2/9/E2s5/2s2s3/4G4",
        lead: "C3=8 c2=3",
        cycle: "C8=7 c3=2 C7=8 c2=3",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 54,
        position: "3g1a1cC/4a4/4e4/9/6SS1/2C6/2s1r4/4E4/4A4/4GAE2",
        lead: "C7=2 c8=7",
        cycle: "C2=3 c7=8 C3=2 c8=7",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 55,
        position: "5ae2/4g2S1/5ah1e/s1s3s2/8s/2S4H1/6S1S/E8/5s2c/3GC4",
        lead: "",
        cycle: "H2+4 h7+9 H4-2 h9-7",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 56,
        position: "4ga1hC/3Sa4/9/8s/8S/4c4/9/7C1/3s1s3/4G4",
        lead: "P1=2 c5=8 P2=3 c8=7",
        cycle: "P3=2 c7=8 P2=3 c8=7",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 57,
        position: "4g1e2/4h4/3aea3/4s4/9/8S/S2hS4/2H1EA3/8c/2EG2C2",
        lead: "C3=4 c9=6",
        cycle: "A4-5 c6=8 A5+4 c8=6",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 58,
        position: "2eagae2/9/4c3h/s1srs3R/9/2S6/S3S1c1S/2H1EC2E/4A4/3AG4",
        lead: "C4=3 c7=6 E1+3 c6=7 E3-1 c7=8",
        cycle: "E5+3 c8=7 E3-5 c7=8",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 59,
        position: "3agae1C/9/4e4/7S1/2h6/8s/3s5/9/4A1c2/2EAG1E1C",
        lead: "E3+1 c7=9",
        cycle: "E1+3 c9=6 E3-1 c6=9",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 60,
        position: "4gaeC1/4a4/4e4/7S1/2h5s/9/3s5/9/4A1c2/2EAG1E1C",
        lead: "E3+1 c7=9",
        cycle: "E1+3 c9=6 E3-1 c6=9",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 62,
        position: "4gae2/4a4/4e3h/2r3s1s/2s2H3/9/1RS3S1S/4E3C/2r1A4/2H1GAEc1",
        lead: "C1-1 c8-1 A5-6 c8+1",
        cycle: "A6+5 c8-1 A5-6 c8+1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 63,
        position: "4ga3/4a4/9/4r4/9/9/9/1C2C4/s3A4/3G1AE1h",
        lead: "C8+3 r5+1 C8+1 r5-1",
        cycle: "C8-2 r5+2 C8+3 r5-3 C8-1 r5+1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 64,
        position: "3aga3/4c4/4r4/9/9/9/SR7/2s1CA3/7s1/2E2G3",
        lead: "R8+4 r5+4 R8-4 r5-1",
        cycle: "R8+1 r5+1 R8-1 r5-1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 65,
        position: "5ge2/4a4/4ea3/5r3/9/S6R1/3csCsc1/4EA3/4A4/2EG3C1",
        lead: "R2+2",
        cycle: "r6+1 R2-1 r6+1 R2-1 r6-1 R2+1 r6-1 R2+1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 66,
        position: "2eg1a1rC/4a1R1S/4e4/9/9/4cs3/9/4E4/H3As3/2EAG4",
        lead: "",
        cycle: "R3=2 r8=7 R2=3 r7=8",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 67,
        position: "4ga3/4a4/4e4/s7s/9/4C4/4S4/4E4/3G5/3Ac1E2",
        lead: "K6=5 c5=6",
        cycle: "K5=4 c6=5 K4=5 c5=6",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 68,
        position: "3g2e1r/4a4/5a2e/3SS4/7S1/9/9/E4H2E/5G3/4s4",
        lead: "",
        cycle: "K4=5 p5=6 K5=4 p6=5",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 69,
        position: "4g1e1c/7S1/3a5/9/9/9/9/9/3G5/9",
        lead: "",
        cycle: "P2=1 c9=8 P1=2 c8=9",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 70,
        position: "4gae2/4a4/4e1h2/4s2S1/2s5S/9/9/7C1/4A4/4G4",
        lead: "",
        cycle: "P2=3 h7-8 P3=2 h8+7",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 71,
        position: "3a2e1r/4ag3/8e/7S1/9/9/9/E2HH3E/3G5/4s4",
        lead: "",
        cycle: "K6=5 p5=4 K5=6 p4=5",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 72,
        position: "1c1ag4/H1SHa4/9/9/5S3/9/9/4Es3/9/3s1G1s1",
        lead: "",
        cycle: "P7=8 c2=3 P8=7 c3=2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 73,
        position: "2eag4/4a4/4e4/1rs6/S2R5/4ss3/9/CC7/4s4/5G3",
        lead: "",
        cycle: "P9=8 r2=1 P8=9 r1=2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 74,
        position: "3rg1e2/4a4/3ae2r1/5R1H1/9/4s4/9/4E4/4A4/3AG1E2",
        lead: "",
        cycle: "R4=5 p5=6 R5=4 p6=5",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 75,
        position: "1Seag2r1/4a4/4e4/2s6/9/3R5/2S6/4s2s1/3CC2H1/5G3",
        lead: "",
        cycle: "R6=5 p5=4 R5=6 p4=5",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 76,
        position: "2e1g1r2/9/4e4/9/9/2S3S2/1R7/2h1E4/4A4/4GAEc1",
        lead: "",
        cycle: "R8=7 h3+2 R7=8 h2-3 R8=2 c8=9 R2=7 h3+2 R7=8 h2-3 R8=1 c9=8 R1=7 h3+2 R7=8 h2-3",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 77,
        position: "4gae2/4a4/3re4/9/9/9/8R/1s5s1/4A4/3AG1E2",
        lead: "R1=2",
        cycle: "p8=7 R2=3 p7=8 R3=8 p2=3 R8=7 p3=2 R7=2",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 78,
        position: "2ragae2/9/8e/2HSS1s2/9/2S1c1S2/7R1/2h1E1s2/4A4/3AG1E2",
        lead: "R2=7 h3+1",
        cycle: "R7=5 c5=6 R5=4 c6=5 R4=3 p7=8 R3=9 h1-3 R9=7 h3+1 R7=5 c5=6 R5=4 c6=5 R4=2 p8=7 R2=9 h1-3 R9=7 h3+1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 79,
        position: "3aga3/9/4e4/s8/2e6/2H3E2/4S3s/2C1E4/3rA1s2/3AG4",
        lead: "C7+1 r4-2",
        cycle: "C7-2 r4+2 C7+2 r4-2",
        verdict: Verdict::BlackLoses,
    },
    Diagram {
        number: 80,
        position: "3rgaec1/4a3R/2h1e4/9/6s2/9/9/E8/1R2A4/c1EAG4",
        lead: "",
        cycle: "R1=2 c8=9 R8=9 c1=2 R2=1 c9=8 R9=8 c2=1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 81,
        position: "2e1ga1S1/4a4/e8/s5R2/8c/7R1/S1s3s2/3rEh3/H2C2h1C/3G1HE2",
        lead: "R2+1 c9-2 R3+1",
        cycle: "c9+1 R2+1 c9+1 R3-2 c9-2 R2+1 c9+1 R3+1 c9+1 R2-2 c9-2 R3+1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 82,
        position: "4g4/9/9/9/3S5/4C4/2H6/6ssc/4s4/5G3",
        lead: "",
        cycle: "H7-5 p5=4 H5+7 p4=5",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 83,
        position: "2eaga3/9/4e4/9/6c2/3R5/4c4/4C4/4H4/3AGA3",
        lead: "R6=3 c7=3",
        cycle: "R3=7 c3=7 R7=3 c7=3",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 84,
        position: "1r2ghe1C/4a4/5ac1e/7R1/s8/9/9/9/4A4/3AG4",
        lead: "",
        cycle: "R2=3 c7=8 R3=2 c8=7",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 85,
        position: "2eagae2/r4rH2/6S2/s3S3s/9/S5R2/5c2S/4E4/4A4/3AG1E2",
        lead: "R3-1 c6-2",
        cycle: "R3+2 c6+2 R3-2 c6-2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 86,
        position: "3agae2/9/4e3r/8c/s8/7R1/S8/9/4A4/r1EAG3R",
        lead: "",
        cycle: "R2+2 c9+2 R2-2 c9+1 R2-1 c9-1 R2+1 c9-2",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 87,
        position: "1r2gae2/4a4/4e4/4R3s/5S3/2R6/4c4/4r4/4A4/2E1GA3",
        lead: "",
        cycle: "R7-1 c5-1 R7+1 c5+1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 88,
        position: "2e1ga2c/4a4/4e3r/8c/s8/9/S4R3/8R/4A4/r1EAG3C",
        lead: "R4+3",
        cycle: "c++1 R4-1 c++1 R4-1 c+-2 R4+2",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 89,
        position: "4gae2/4a3c/2h1ec3/2R6/8s/C8/8S/3CE4/4A4/4GAE2",
        lead: "C6=7 h3-1",
        cycle: "R7=9 h1+3 R9=7 h3-1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 90,
        position: "2eag1r2/4a4/1C2e4/9/6s2/9/9/9/7R1/c1EAG4",
        lead: "R2=9 c1=2",
        cycle: "R9=8 c2=1 R8=9 c1=2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 91,
        position: "2eag4/4a4/4e4/CC7/3r5/1R7/5r3/4E4/4A4/c3GAE2",
        lead: "",
        cycle: "R8=9 c1=2 R9=8 c2=1",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 92,
        position: "2eag4/4a4/4e1h2/4s3s/9/1s1r2S1S/c3RR3/E2CC3E/4s4/2s2G3",
        lead: "",
        cycle: "R5=6 r4=5 R6=5 r5=4",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 93,
        position: "1r1ag1e2/H1RHC4/4e4/9/9/9/4S4/9/4s4/5G3",
        lead: "",
        cycle: "R7=8 r2=3 R8=7 r3=2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 94,
        position: "5g3/4S4/9/9/9/9/9/5H3/9/3GRr1c1",
        lead: "",
        cycle: "H4-2 r6=7 H2+4 r7=6",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 95,
        position: "4g4/9/4c4/6SC1/9/9/9/4EH3/4A4/3AGR1rc",
        lead: "",
        cycle: "H4-2 r8=7 H2+4 r7=8 H4+2 r8=7 H2-4 r7=8",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 96,
        position: "C4g3/3S5/9/5c3/1S7/2E6/2S2r3/3s1R3/5G3/9",
        lead: "C9-6",
        cycle: "r6-1 C9+1 r6-1 C9+1 r6+2 C9-2",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 97,
        position: "C1Ha5/3Rag3/4ec3/2s6/h5e2/9/1s6r/4E4/4A4/2E1GA3",
        lead: "",
        cycle: "C9-1 k6-1 C9+1 k6+1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 98,
        position: "5g3/1h7/9/3S5/S1r5c/2E5R/6S2/4E4/4A4/3AG4",
        lead: "",
        cycle: "R1=2 c9=8 R2=3 c8=7 R3=1 c7=9",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 99,
        position: "4g4/3S2S1S/9/9/6e1c/5s1C1/9/9/4A4/3AG1s2",
        lead: "",
        cycle: "C2=1 c9=8 C1=2 c8=9",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 100,
        position: "4g1e2/3S5/c3e2c1/7R1/9/9/9/9/4G4/9",
        lead: "R2=4 c8=6",
        cycle: "R4=1 c6=9 R1=8 c1=2 R8=3 c9=7 R3=4 c7=6 R4=1 c6=9 R1=8 c2=1 R8=3 c9=7 R3=4 c7=6",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 101,
        position: "2eag4/4a4/4e4/9/2s2s3/r8/1R7/4E4/9/1R2G1E2",
        lead: "R++1",
        cycle: "r1+3 R+-3 r1-2 R++2 r1-3 R++3 r1+2 R+-2",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 102,
        position: "3r1g3/4S4/9/c1s2r3/9/9/2R6/4E4/4A4/4G1E2",
        lead: "R7=3 r6=7 R3=2 r7=8",
        cycle: "R2=4 r8=6 R4=1 r6=9 R1=2 r9=8",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 103,
        position: "2eg5/3c5/4eH3/1R2s4/9/9/3r5/3R1s3/3G5/9",
        lead: "",
        cycle: "R8-3 r4-1 R8+1 r4-2 R8+2 r4+3",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 104,
        position: "1r1ag4/4aS3/e1S1e4/4C4/9/3R5/9/9/4s4/3G5",
        lead: "",
        cycle: "P7=8 r2=3 P8=7 r3=2",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 105,
        position: "2ca1g3/4a4/e3e4/2S5S/6s2/1c7/9/E7H/2hR5/2EAG4",
        lead: "",
        cycle: "P7=6 e1+3 P6=7 e3-1 P7=8 e5+3 P8=7 e3-5",
        verdict: Verdict::RedLoses,
    },
    Diagram {
        number: 106,
        position: "3g2e2/4S4/4e4/9/8s/6Ec1/6S1S/3AE4/4ss3/1s1G3R1",
        lead: "",
        cycle: "R2+1 c8+1 R2-1 c8-1",
        verdict: Verdict::Draw,
    },
    Diagram {
        number: 107,
        position: "3agae2/c2R1R2c/4e4/9/9/9/9/4E4/4G4/2E6",
        lead: "",
        cycle: "R4-2 a4+5 R4+2 a5-4",
        verdict: Verdict::Draw,
    },
];
