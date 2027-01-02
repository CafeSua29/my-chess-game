//! Roadmap 17 on the host: taking back in a room, draws among more than two, the analysis after the
//! game and the analysis board, and games imported from FEN or PGN.

use std::path::{Path, PathBuf};

use chess_core::{Color, Move, Outcome, PlayerView, ViewCell, WinReason};
use chess_data::Catalog;
use chess_host::protocol::{
    Event, MoveRecord, OfferInfo, Phase, Request, Response, SandboxView, Snapshot, TurnAnalysis, TurnMark, Verdict,
};
use chess_host::{Client, Host};

fn catalog() -> Catalog {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Catalog::load(&dir).expect("the shipped data directory is valid")
}

fn host() -> Host {
    Host::new(catalog())
}

fn new_game(variant: &str, mode: Option<(&str, &str)>, human: Color, bot: &str, seed: u32) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: mode.map(|(mode, _)| mode.to_string()),
        board: mode.map(|(_, board)| board.to_string()),
        human,
        bot: bot.to_string(),
        seed,
        level: chess_brain::DEFAULT_LEVEL,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }
}

fn import(text: &str) -> Request {
    Request::ImportGame {
        text: text.to_string(),
        human: None,
        bot: "random".to_string(),
        seed: 3,
        level: 4,
    }
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

fn make_move(text: &str) -> Request {
    Request::MakeMove {
        mv: mv(text),
        hold_bots: false,
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::Game { game, .. } | Response::View { game } => game,
        other => panic!("expected a game, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn analysis(response: Response) -> (Vec<TurnAnalysis>, u32) {
    match response {
        Response::Analysis { turns, total, by } => {
            assert_eq!(by, "alphabeta", "no engine was given to these hosts");
            (turns, total)
        }
        other => panic!("expected an analysis, got {other:?}"),
    }
}

fn sandbox(response: Response) -> SandboxView {
    match response {
        Response::Sandbox { sandbox } => sandbox,
        other => panic!("expected the analysis board, got {other:?}"),
    }
}

/// The view an event to `client` carries.
fn event_view(events: &[(Client, Event)], client: Client) -> &Snapshot {
    events
        .iter()
        .find_map(|(to, event)| match event {
            Event::View { game } if *to == client => Some(game),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no view sent to {client:?}: {events:?}"))
}

fn room(variant: &str) -> Host {
    let mut host = host();
    let opened = host.handle(Request::OpenRoom {
        variant: variant.to_string(),
        mode: None,
        board: None,
        color: Some(Color::White),
        clock: None,
        name: "Ann".to_string(),
        bot: None,
        level: None,
        guests: None,
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: None,
        odds: None,
    });
    assert!(matches!(opened, Response::Room { .. }), "{opened:?}");
    let (joined, _) = host.handle_from(
        Client::Peer(1),
        Request::JoinRoom {
            name: "Bob".to_string(),
        },
    );
    assert!(matches!(joined, Response::Joined { .. }), "{joined:?}");
    host
}

const GUEST: Client = Client::Peer(1);

/// A request to take back by `by` that nobody has agreed to yet.
fn asks(by: Color) -> Option<OfferInfo> {
    Some(OfferInfo { by, agreed: Vec::new() })
}

#[test]
fn in_a_room_a_move_is_taken_back_when_the_other_player_agrees() {
    let mut host = room("open");
    snapshot(host.handle(make_move("e2e4")));
    let (played, _) = host.handle_from(GUEST, make_move("e7e5"));
    snapshot(played);

    // The guest asks; the creator is told; asking twice is refused; the creator says no.
    let (asked, events) = host.handle_from(GUEST, Request::Takeback);
    assert_eq!(snapshot(asked).takeback_offer, asks(Color::Black));
    assert_eq!(event_view(&events, Client::Local).takeback_offer, asks(Color::Black));
    let (again, _) = host.handle_from(GUEST, Request::Takeback);
    assert!(error_of(again).contains("still waiting"));
    let declined = snapshot(host.handle(Request::DeclineTakeback));
    assert_eq!((declined.takeback_offer, declined.view.ply), (None, 2));
    let (once_more, _) = host.handle_from(GUEST, Request::Takeback);
    assert!(error_of(once_more).contains("already asked"));

    // After another move each, the guest asks again and the creator agrees: Black's last turn goes.
    snapshot(host.handle(make_move("d2d4")));
    snapshot(host.handle_from(GUEST, make_move("d7d5")).0);
    snapshot(host.handle_from(GUEST, Request::Takeback).0);
    let (agreed, events) = host.handle_from(Client::Local, Request::Takeback);
    let agreed = snapshot(agreed);
    assert_eq!(
        (agreed.view.ply, agreed.view.to_move, agreed.takeback_offer),
        (3, Color::Black, None)
    );
    assert_eq!(agreed.moves.len(), 3);
    let told = event_view(&events, GUEST);
    assert_eq!((told.view.ply, told.view.to_move), (3, Color::Black));
    assert!(told.view.legal_moves.contains(&mv("d7d5")), "the guest may play again");

    // A move answers a request with no.
    let (asked, _) = host.handle_from(Client::Local, Request::Takeback);
    assert_eq!(snapshot(asked).takeback_offer, asks(Color::White));
    let (moved, _) = host.handle_from(GUEST, make_move("d7d6"));
    assert_eq!(snapshot(moved).takeback_offer, None);
    // Nothing to answer, and nothing to take back once the game is over.
    assert!(error_of(host.handle(Request::DeclineTakeback)).contains("no request"));
    snapshot(host.handle(Request::Resign));
    assert!(error_of(host.handle(Request::Takeback)).contains("over"));
}

#[test]
fn with_more_than_two_every_bot_answers_a_draw_at_once() {
    // Four players, three bots: at the start the bots see an even game and say no.
    let mut host = host();
    let refused = snapshot(host.handle(new_game(
        "",
        Some(("classic", "cross-12")),
        Color::White,
        "alphabeta",
        4,
    )));
    assert_eq!(refused.players.len(), 4);
    let answered = snapshot(host.handle(Request::OfferDraw));
    assert_eq!((answered.view.outcome, answered.draw_offer), (None, None));
    assert!(error_of(host.handle(Request::OfferDraw)).contains("already offered"));
}

#[test]
fn the_analysis_judges_each_turn_and_the_board_tries_other_moves() {
    let mut host = host();
    let start = snapshot(host.handle(new_game("standard", None, Color::White, "random", 5)));
    assert!(
        start.analysis,
        "nothing is hidden in a game against a bot: the analysis is open"
    );
    snapshot(host.handle(make_move("e2e4")));
    snapshot(host.handle(make_move("f2f3")));
    let (turns, total) = analysis(host.handle(Request::AnalyzeGame { from: 1, count: 50 }));
    assert_eq!((turns.len(), total), (4, 4));
    assert_eq!(
        turns.iter().map(|turn| (turn.turn, turn.color)).collect::<Vec<_>>(),
        [
            (1, Color::White),
            (2, Color::Black),
            (3, Color::White),
            (4, Color::Black)
        ]
    );
    for turn in &turns {
        assert!(turn.before.abs() <= 10_000 && turn.after.abs() <= 10_000);
        assert_eq!(turn.verdict == Verdict::Best, turn.best.is_none(), "{turn:?}");
        assert_eq!(turn.best.is_some(), turn.best_move.is_some());
    }
    // The same game always gets the same verdicts; a part of it can be asked alone.
    let (again, _) = analysis(host.handle(Request::AnalyzeGame { from: 3, count: 1 }));
    assert_eq!(again, turns[2..3]);
    assert!(
        analysis(host.handle(Request::AnalyzeGame { from: 9, count: 3 }))
            .0
            .is_empty()
    );

    // The analysis board, from the start: try 1. d4, take it back, ask for the best move.
    let board = sandbox(host.handle(Request::AnalysisStart { turn: 0 }));
    assert_eq!(
        (board.from_turn, board.view.ply, board.view.legal_moves.len()),
        (0, 0, 20)
    );
    let board = sandbox(host.handle(Request::AnalysisMove { mv: mv("d2d4") }));
    assert_eq!(
        (board.moves.as_slice(), board.view.to_move),
        (["d4".to_string()].as_slice(), Color::Black)
    );
    // A move that is not legal there is refused.
    error_of(host.handle(Request::AnalysisMove { mv: mv("d4d5") }));
    let Response::Best {
        mv: best,
        notation,
        score,
        ..
    } = host.handle(Request::AnalysisBest)
    else {
        panic!("expected the best move")
    };
    assert!(board.view.legal_moves.contains(&best.expect("Black has moves")));
    assert!(notation.is_some() && score.abs() < 10_000);
    let board = sandbox(host.handle(Request::AnalysisUndo));
    assert!(board.moves.is_empty());
    assert!(error_of(host.handle(Request::AnalysisUndo)).contains("no move"));
    // The game itself did not move.
    let game = snapshot(host.handle(Request::GetView));
    assert_eq!(game.view.ply, 4);
    assert_eq!(host.handle(Request::AnalysisStop), Response::Done);
    assert!(error_of(host.handle(Request::AnalysisBest)).contains("not open"));
    assert!(error_of(host.handle(Request::AnalysisStart { turn: 9 })).contains("no turn 9"));
}

/// Roadmap 32: with more than two players each turn is judged for who played it.
#[test]
fn a_game_of_four_is_judged_player_by_player() {
    let mut host = host();
    snapshot(host.handle(new_game("", Some(("classic", "cross-14")), Color::White, "greedy", 5)));
    let game = snapshot(host.handle(make_move("e2e4")));
    assert!(game.analysis, "nothing is hidden: the analysis is open");
    let (turns, total) = analysis(host.handle(Request::AnalyzeGame { from: 1, count: 50 }));
    assert_eq!((turns.len(), total), (4, 4));
    let colors: std::collections::BTreeSet<String> = turns.iter().map(|turn| format!("{:?}", turn.color)).collect();
    assert_eq!(colors.len(), 4);
    for turn in &turns {
        // Even armies: nobody starts far behind, although each is one against three.
        assert!(turn.before.abs() < 1_500 && turn.after.abs() < 1_500, "{turn:?}");
        assert_eq!(turn.verdict == Verdict::Best, turn.best.is_none(), "{turn:?}");
        // Roadmap 65: a move stands out against one opponent, not against three.
        assert_eq!((turn.mark, turn.phase), (None, Phase::Opening), "{turn:?}");
    }
    let board = sandbox(host.handle(Request::AnalysisStart { turn: 4 }));
    assert_eq!(board.view.to_move, Color::White);
    // Somebody leaves: the turns after it are judged too.
    let after = snapshot(host.handle(make_move("d2d4")));
    assert_eq!(after.moves.len(), 8);
    assert_eq!(
        analysis(host.handle(Request::AnalyzeGame { from: 5, count: 9 }))
            .0
            .len(),
        4
    );
}

/// The analysis sees the whole board: under fog it stays shut while the game runs, for the
/// player at this computer as for a guest, and opens at the end.
#[test]
fn the_analysis_never_opens_on_a_game_that_still_hides_something() {
    let mut host = host();
    let start = snapshot(host.handle(new_game("fog", None, Color::White, "random", 8)));
    assert!(!start.analysis);
    let view = snapshot(host.handle(Request::MakeMove {
        mv: start.view.legal_moves[0].clone(),
        hold_bots: false,
    }));
    assert!(!view.analysis);
    for request in [
        Request::AnalyzeGame { from: 1, count: 5 },
        Request::AnalysisStart { turn: 0 },
        Request::AnalysisBest,
    ] {
        assert!(error_of(host.handle(request)).contains("once the game is over"));
    }
    let over = snapshot(host.handle(Request::Resign));
    assert!(over.analysis);
    assert_eq!(analysis(host.handle(Request::AnalyzeGame { from: 1, count: 5 })).1, 2);
    let board = sandbox(host.handle(Request::AnalysisStart { turn: 2 }));
    assert!(
        !board.view.cells.iter().any(|cell| matches!(cell, ViewCell::Fog)),
        "after the game the analysis board shows everything"
    );

    // In a room under fog: shut for both players until the game ends.
    let mut host = room("fog");
    let (refused, _) = host.handle_from(GUEST, Request::AnalyzeGame { from: 1, count: 1 });
    assert!(error_of(refused).contains("once the game is over"));
    let (refused, _) = host.handle_from(GUEST, Request::AnalysisStart { turn: 0 });
    assert!(error_of(refused).contains("once the game is over"));
    assert!(error_of(host.handle(Request::AnalysisStart { turn: 0 })).contains("once the game is over"));
    snapshot(host.handle(Request::Resign));
    let (opened, _) = host.handle_from(GUEST, Request::AnalysisStart { turn: 0 });
    assert_eq!(
        sandbox(opened).view.perspective,
        Color::White,
        "White is to move at the start"
    );
    // Each player has a board of their own.
    assert!(error_of(host.handle(Request::AnalysisUndo)).contains("not open"));

    // A game of more than two is analysed too (roadmap 32).
    let mut host = self::host();
    let game = snapshot(host.handle(new_game("", Some(("classic", "cross-12")), Color::White, "random", 2)));
    assert!(game.analysis);
    snapshot(host.handle(Request::Resign));
    analysis(host.handle(Request::AnalyzeGame { from: 1, count: 1 }));
}

/// Roadmap 65: the queen goes where the rook takes it and the knight mates. Nothing else wins, so the
/// sacrifice is brilliant; the mate is the only move that wins, and the move between them is forced.
#[test]
fn a_sacrifice_that_works_is_brilliant_and_the_only_move_is_great() {
    let mut host = host();
    let game = snapshot(host.handle(import(
        "[FEN \"r4r1k/p5pp/7N/8/2Q5/8/1q4PP/7K w - - 0 1\"]\n\n1. Qg8+ Rxg8 2. Nf7# 1-0",
    )));
    assert!(matches!(
        game.view.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            ..
        })
    ));
    let (turns, _) = analysis(host.handle(Request::AnalyzeGame { from: 1, count: 3 }));
    assert_eq!(
        turns.iter().map(|turn| (turn.verdict, turn.mark)).collect::<Vec<_>>(),
        [
            (Verdict::Best, Some(TurnMark::Brilliant)),
            (Verdict::Best, None),
            (Verdict::Best, Some(TurnMark::Great)),
        ]
    );
    // Three quarters of what the game started with still stand.
    assert!(turns.iter().all(|turn| turn.phase == Phase::Opening));
}

/// Roadmap 65: Black walks into a mate in one and White develops a knight instead: a chance let go,
/// not a blunder of White's own, who stands no worse than before.
#[test]
fn a_mate_not_given_is_a_miss() {
    let mut host = host();
    snapshot(host.handle(import("1. e4 e5 2. Qh5 Ke7 3. Nf3 *")));
    let (turns, _) = analysis(host.handle(Request::AnalyzeGame { from: 4, count: 2 }));
    assert_eq!(
        turns
            .iter()
            .map(|turn| (turn.color, turn.verdict, turn.mark))
            .collect::<Vec<_>>(),
        [
            (Color::Black, Verdict::Blunder, None),
            (Color::White, Verdict::Blunder, Some(TurnMark::Miss)),
        ]
    );
}

#[test]
fn a_fen_or_a_pgn_starts_a_game_against_the_bot() {
    let mut host = host();
    // A FEN: the person plays the side to move.
    let Response::Game { info, game } =
        host.handle(import("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"))
    else {
        panic!("expected a game")
    };
    assert_eq!(info.id, "standard");
    assert_eq!((game.view.perspective, game.view.to_move), (Color::Black, Color::Black));
    let e4 = usize::from(3u8) * 8 + 4;
    assert!(matches!(&game.view.cells[e4], ViewCell::Piece { color: Color::White, kind, .. } if kind == "pawn"));
    assert!(game.moves.is_empty());

    // A PGN as other programs write it: headers, comments, annotations, a result.
    let pgn = "[Event \"Casual\"]\n[Site \"https://example.org\"]\n[White \"A\"]\n[Black \"B\"]\n\
               [Result \"*\"]\n\n1. e4 {King's pawn} e5 2. Nf3 Nc6 (2... d6) 3. Bb5 a6!? 4. Ba4 Nf6 \
               5. 0-0 Be7 $6 6. Re1+ *";
    let game = snapshot(host.handle(import(pgn)));
    assert_eq!(game.moves.len(), 11);
    assert_eq!(game.view.perspective, Color::Black, "Black is to move after 6. Re1");
    let notation: Vec<&str> = game
        .moves
        .iter()
        .filter_map(|record| record.notation.as_deref())
        .collect();
    assert_eq!(notation[8], "O-O");
    assert_eq!(notation[10], "Re1");

    // A game that ended in the import is over, and may be analysed at once.
    let mate = snapshot(host.handle(import("1. e4 e5 2. Bc4 Nc6 3. Qh5 Nf6 4. Qxf7#")));
    assert!(matches!(
        mate.view.outcome,
        Some(Outcome::Win {
            winner: Color::White,
            reason: WinReason::Checkmate
        })
    ));
    assert!(mate.analysis);
    assert_eq!(
        analysis(host.handle(Request::AnalyzeGame { from: 7, count: 1 })).0[0].turn,
        7
    );

    for (text, expected) in [
        ("1. e4 e5 2. Ke3", "move 3 ('Ke3') is not legal"),
        ("1. e4 ? 2. d4", "hidden"),
        ("[Variant \"Hexapawn\"]\n1. e4", "unknown variant 'Hexapawn'"),
        ("rnbqkbnr/pppppppp/8/8 w", "fen"),
        ("", "nothing to import"),
    ] {
        let error = error_of(host.handle(import(text)));
        assert!(error.contains(expected), "{text:?}: {error}");
    }
    // A failed import keeps the game that was running.
    assert_eq!(snapshot(host.handle(Request::GetView)).moves.len(), 7);
}

/// The PGN Fog Chess writes (`VariantId`, `Mode`, `Board`, `Seed`, turns of several moves joined
/// by "→") comes back as the same game.
/// Roadmap 29: the names, notations and FEN letters of other programs.
#[test]
fn games_written_by_other_programs_come_in() {
    let mut host = host();
    let notation =
        |game: &Snapshot| -> Vec<String> { game.moves.iter().filter_map(|record| record.notation.clone()).collect() };
    let opened = |host: &mut Host, text: &str| match host.handle(import(text)) {
        Response::Game { info, game } => (info.id, game),
        other => panic!("expected a game, got {other:?}"),
    };
    // WXF from a xiangqi program, its FEN in the letters of that program (n, b, k, p).
    let wxf = "[Game \"Chinese Chess\"]\n\
               [FEN \"rnbakabnr/9/1c5c1/p1p1p1p1p/9/9/P1P1P1P1P/1C5C1/9/RNBAKABNR w - - 0 1\"]\n\n\
               1. C2.5 H8+7 2. H2+3 R9.8 3. R1.2 C8+4";
    let (id, by_wxf) = opened(&mut host, wxf);
    assert_eq!(id, "xiangqi");
    // The same game written as squares, the way engines write moves.
    let squares = "[Variant \"Xiangqi\"]\n\n1. h3e3 h10g8 2. h1-g3 i10-h10 3. i1h1 h8h4";
    let (_, by_squares) = opened(&mut host, squares);
    assert_eq!(notation(&by_wxf).len(), 6);
    assert_eq!(notation(&by_wxf), notation(&by_squares));
    // Two chariots on one file: the front one is `+R`, also written `R+`.
    let position = "[Variant \"Xiangqi\"]\n[FEN \"3k5/9/9/9/9/9/9/9/R8/R3K4 w - - 0 1\"]\n\n";
    let (_, by_wxf) = opened(&mut host, &format!("{position}1. +R.2 K4+1 2. R9+1"));
    let (_, again) = opened(&mut host, &format!("{position}1. R+.2 K4+1 2. R9+1"));
    let (_, by_squares) = opened(&mut host, &format!("{position}1. a2h2 d10d9 2. a1a2"));
    assert_eq!(notation(&by_wxf), notation(&by_squares));
    assert_eq!(notation(&again), notation(&by_squares));
    // Three soldiers on file 5 are numbered from their own side; `+P` and `-P` are the ends.
    let position = "[Variant \"Xiangqi\"]\n[FEN \"3k5/4P4/4P4/4P4/9/9/9/9/9/5K3 w - - 0 1\"]\n\n";
    for (wxf, squares) in [
        ("35.4", "e9f9"),
        ("25=6", "e8d8"),
        ("15.6", "e7d7"),
        ("+P.4", "e9f9"),
        ("P-.4", "e7f7"),
    ] {
        let (_, by_wxf) = opened(&mut host, &format!("{position}1. {wxf}"));
        let (_, by_squares) = opened(&mut host, &format!("{position}1. {squares}"));
        assert_eq!(notation(&by_wxf), notation(&by_squares), "{wxf}");
    }
    // In chess `g1f3` is the knight's move, not the pawn's `f3`.
    let (_, game) = opened(&mut host, "1. e2e4 e7e5 2. g1f3 b8c6 3. f1-c4");
    assert_eq!(notation(&game), ["e4", "e5", "Nf3", "Nc6", "Bc4"]);
    // Chess960 from lichess, castling rights by file: chess, with castling from any squares.
    let chess960 = "[Variant \"Chess960\"]\n\
                    [FEN \"bbqnnrkr/pppppppp/8/8/8/8/PPPPPPPP/BBQNNRKR w HFhf - 0 1\"]\n\n1. e4 e5 2. Nd3";
    let (id, game) = opened(&mut host, chess960);
    assert_eq!((id.as_str(), game.moves.len()), ("standard", 3));
    // Between king and rook there is nothing, but the other rook stands where this one would land.
    let error = error_of(host.handle(import(&format!("{chess960} Nd6 3. O-O"))));
    assert!(error.contains("move 5 ('O-O') is not legal"), "{error}");
    let (id, _) = opened(&mut host, "[Variant \"King of the Hill\"]\n\n1. e4");
    assert_eq!(id, "hill");
}

#[test]
fn a_game_written_by_fog_chess_comes_back_the_same() {
    for (variant, mode, seed) in [
        ("xiangqi", None, 4),
        ("chaos-10", None, 6),
        ("", Some(("custom", "square-10")), 7),
    ] {
        let mut host = host();
        let mut game = snapshot(host.handle(new_game(variant, mode, Color::White, "random", seed)));
        for _ in 0..6 {
            if game.view.outcome.is_some() {
                break;
            }
            let choice = game.view.legal_moves[game.view.legal_moves.len() / 2].clone();
            game = snapshot(host.handle(Request::MakeMove {
                mv: choice,
                hold_bots: false,
            }));
        }
        let mut text = String::new();
        match mode {
            Some((mode, board)) => {
                text.push_str(&format!("[Mode \"{mode}\"]\n[Board \"{board}\"]\n[Seed \"{seed}\"]\n"))
            }
            None => text.push_str(&format!("[VariantId \"{variant}\"]\n")),
        }
        text.push('\n');
        for (index, record) in game.moves.iter().enumerate() {
            if index % 2 == 0 {
                text.push_str(&format!("{}. ", index / 2 + 1));
            }
            text.push_str(&record.notation.clone().unwrap().replace(" → ", "→"));
            text.push(' ');
        }
        let back = snapshot(host.handle(import(&text)));
        let records = |moves: &[MoveRecord]| moves.iter().map(|record| record.notation.clone()).collect::<Vec<_>>();
        assert_eq!(records(&back.moves), records(&game.moves), "{variant} {mode:?}");
        assert_eq!(back.view.cells.len(), game.view.cells.len());
    }
}

/// Roadmap 40: a shot names what it takes, so two of them from one square are told apart. Copied
/// before, it named the square of the piece that fired: still read when that leaves one move.
#[test]
fn a_shot_is_written_with_what_it_takes() {
    let mut host = host();
    let game = |host: &mut Host, moves: &str| {
        host.handle(import(&format!(
            "[VariantId \"rifle\"]\n[FEN \"4k3/8/8/2p1p3/8/3N4/8/4K3 w - - 0 1\"]\n\n{moves}\n"
        )))
    };
    let notations = |answer: Response| -> Vec<String> {
        let moves = snapshot(answer).moves;
        moves.iter().map(|record| record.notation.clone().unwrap()).collect()
    };
    for (shot, left) in [("Nxe5", "c5"), ("Nxc5", "e5")] {
        let back = game(&mut host, &format!("1. {shot} Kd7"));
        let after = snapshot(back.clone());
        let file = usize::from(left.as_bytes()[0] - b'a');
        assert!(matches!(after.view.cells[32 + file], ViewCell::Piece { .. }), "{left}");
        assert_eq!(notations(back), [shot, "Kd7"]);
    }
    let both = error_of(game(&mut host, "1. Nd3 Kd7"));
    assert!(both.contains("more than one move"), "{both}");
    assert_eq!(
        notations(game(&mut host, "1. Nxe5 Kd7 2. Nd3 Kd6")),
        ["Nxe5", "Kd7", "Nxc5", "Kd6"]
    );
}

/// Roadmap 22: drops come in as other programs write them, and a FEN brings the hands along.
#[test]
fn drops_and_hands_are_imported() {
    let mut host = host();
    let pgn = "[VariantId \"crazyhouse\"]\n\n1. e4 d5 2. exd5 Qxd5 3. a4 a5 4. @e6 P@h3 5. g4";
    let game = snapshot(host.handle(import(pgn)));
    let notation: Vec<&str> = game
        .moves
        .iter()
        .filter_map(|record| record.notation.as_deref())
        .collect();
    assert_eq!(notation[6..], ["P@e6", "P@h3", "g4"]);
    let fen = "[VariantId \"crazyhouse\"]\n[FEN \"k7/8/8/8/8/8/8/K6Q~[NNb] w - - 0 1\"]\n\n1. N@e4";
    let game = snapshot(host.handle(import(fen)));
    assert_eq!(game.moves[0].notation.as_deref(), Some("N@e4"));
    assert_eq!(game.view.perspective, Color::Black);
    let hand = |pieces: &[chess_core::HandPiece]| -> Vec<(String, u8)> {
        pieces.iter().map(|held| (held.kind.clone(), held.count)).collect()
    };
    assert_eq!(hand(&game.view.hand), [("bishop".to_string(), 1)]);
    assert_eq!(
        hand(&game.view.opponent_hand.expect("nothing is hidden")),
        [("knight".to_string(), 1)]
    );
    assert_eq!(game.view.promoted.len(), 1, "the queen on h1 was a pawn");
    let error = error_of(host.handle(import("[VariantId \"crazyhouse\"]\n\n1. N@e4")));
    assert!(error.contains("move 1 ('N@e4') is not legal"), "{error}");
}

fn save_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("review").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn an_imported_position_is_saved_and_loaded_from_its_fen() {
    let mut host = host().with_saves(save_dir("fen"));
    let fen = "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1";
    let game = snapshot(host.handle(import(fen)));
    assert_eq!(game.view.to_move, Color::White);
    let played = snapshot(host.handle(make_move("e2e4")));
    let Response::Saved { save } = host.handle(Request::SaveGame {
        name: "fen".to_string(),
    }) else {
        panic!("expected a save")
    };
    let Response::Game { game: loaded, .. } = host.handle(Request::LoadGame { file: save.file }) else {
        panic!("expected the loaded game")
    };
    assert_eq!(loaded.view, played.view);
    let pieces = |view: &PlayerView| {
        view.cells
            .iter()
            .filter(|cell| matches!(cell, ViewCell::Piece { .. }))
            .count()
    };
    assert_eq!(pieces(&loaded.view), 3);
    // Taking back goes back to the imported position, not to the variant's start.
    let back = snapshot(host.handle(Request::Takeback));
    assert_eq!(pieces(&back.view), 3);
    assert_eq!(back.view.ply, game.view.ply);
}

/// Roadmap 32: a Chess960 game castles by `O-O` and by the squares of king and rook, is saved and
/// loaded, and its king on another file is enough to tell; a game of the shuffled mode saved
/// earlier still castles as it did.
#[test]
fn chess960_castles_and_is_saved() {
    fn opened(host: &mut Host, text: &str) -> (String, Snapshot) {
        match host.handle(import(text)) {
            Response::Game { info, game } => (info.id, game),
            other => panic!("expected a game, got {other:?}"),
        }
    }
    let notation = |game: &Snapshot| -> Vec<String> {
        let all = game.moves.iter();
        all.map(|record| record.notation.clone().unwrap_or_default()).collect()
    };
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("review-chess960");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut host = Host::new(catalog()).with_saves(dir.clone());
    // No header says Chess960: the king on b1 has castling rights.
    let position = "[FEN \"rk5r/pppppppp/8/8/8/8/PPPPPPPP/RK5R w KQkq - 0 1\"]\n\n";
    let (id, game) = opened(&mut host, &format!("{position}1. O-O O-O-O 2. a3"));
    assert_eq!(
        (id.as_str(), notation(&game)[..2].to_vec()),
        ("standard", vec!["O-O".to_string(), "O-O-O".to_string()])
    );
    let (_, squares) = opened(&mut host, &format!("{position}1. b1h1 b8a8 2. a2a3"));
    assert_eq!(squares.view.cells, game.view.cells);
    let Response::Saved { save } = host.handle(Request::SaveGame { name: String::new() }) else {
        panic!("the game is saved")
    };
    let Response::Game { info, game: loaded } = host.handle(Request::LoadGame { file: save.file }) else {
        panic!("the game loads")
    };
    assert!(info.fischer_castling);
    assert_eq!(loaded.view, squares.view);

    // The ordinary squares keep the ordinary castling.
    let usual = "[FEN \"r3k2r/pppppppp/8/8/8/8/PPPPPPPP/R3K2R w KQkq - 0 1\"]\n\n1. O-O a6 2. a3";
    let Response::Game { info, .. } = host.handle(import(usual)) else {
        panic!("the game opens")
    };
    assert!(!info.fischer_castling);
    // A save of the shuffled mode: Chess960 since version 5, two squares before.
    for (version, fischer) in [(4, false), (5, true)] {
        let file = format!("old-{version}.json");
        let text = format!(
            r#"{{"format":"fog-chess-save","version":{version},"name":"x","saved_at":1,"variant":"classic_shuffle-square-8","mode":"shuffle","board":"square-8","human":"White","bot":"random","level":1,"seed":3,"moves":[]}}"#
        );
        std::fs::write(dir.join(&file), text).unwrap();
        let Response::Game { info, .. } = host.handle(Request::LoadGame { file }) else {
            panic!("version {version} loads")
        };
        assert_eq!(info.fischer_castling, fischer, "version {version}");
    }
}
