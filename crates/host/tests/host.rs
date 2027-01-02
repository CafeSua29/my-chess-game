use std::path::Path;

use chess_core::{Color, Move, PlayerView, ViewCell};
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{PROTOCOL_VERSION, Request, RequestEnvelope, Response, ResponseEnvelope, Snapshot, Verdict};

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn new_game(variant: &str, human: Color, bot: &str, seed: u32) -> Request {
    Request::NewGame {
        variant: variant.to_string(),
        mode: None,
        board: None,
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

/// The reply line to `line` (the events that may follow it are dropped).
fn first_line(host: &mut Host, line: &str) -> String {
    host.handle_line(line).remove(0)
}

fn mv(text: &str) -> Move {
    Move::parse(text).unwrap()
}

fn view_of(response: Response) -> PlayerView {
    match response {
        Response::Game { game, .. } | Response::View { game } => game.view,
        other => panic!("expected a view, got {other:?}"),
    }
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn enemy_pieces_seen(view: &PlayerView) -> usize {
    view.cells
        .iter()
        .filter(|cell| matches!(cell, ViewCell::Piece { color, .. } if *color != view.perspective))
        .count()
}

#[test]
fn request_json_shape_is_fixed() {
    let line = r#"{"id":7,"req":{"type":"NewGame","variant":"fog","human":"White","bot":"greedy","seed":42}}"#;
    let envelope: RequestEnvelope = serde_json::from_str(line).unwrap();
    assert_eq!(
        envelope,
        RequestEnvelope {
            id: 7,
            req: new_game("fog", Color::White, "greedy", 42),
            peer: None,
        }
    );

    let line = r#"{"id":3,"req":{"type":"MakeMove","mv":{"from":{"file":4,"rank":1},"to":{"file":4,"rank":3}}}}"#;
    let envelope: RequestEnvelope = serde_json::from_str(line).unwrap();
    assert_eq!(
        envelope,
        RequestEnvelope {
            id: 3,
            req: Request::MakeMove {
                mv: mv("e2e4"),
                hold_bots: false
            },
            peer: None,
        }
    );

    let line = r#"{"id":5,"req":{"type":"MakeMove","mv":{"from":{"file":3,"rank":0},"to":{"file":3,"rank":0},"action":"ambush"}}}"#;
    let envelope: RequestEnvelope = serde_json::from_str(line).unwrap();
    assert_eq!(
        envelope.req,
        Request::MakeMove {
            mv: mv("d1d1*ambush"),
            hold_bots: false
        }
    );
    assert_eq!(serde_json::to_string(&envelope).unwrap(), line);

    let line = r#"{"id":4,"req":{"type":"MakeMove","mv":{"from":{"file":4,"rank":6},"to":{"file":4,"rank":7},"promotion":"queen"}}}"#;
    let envelope: RequestEnvelope = serde_json::from_str(line).unwrap();
    assert_eq!(
        envelope.req,
        Request::MakeMove {
            mv: mv("e7e8=queen"),
            hold_bots: false
        }
    );

    for (text, request) in [
        ("Hello", Request::Hello),
        ("GetView", Request::GetView),
        ("Resign", Request::Resign),
    ] {
        let line = format!(r#"{{"id":1,"req":{{"type":"{text}"}}}}"#);
        assert_eq!(serde_json::from_str::<RequestEnvelope>(&line).unwrap().req, request);
    }
}

#[test]
fn response_json_shape_is_fixed() {
    let envelope = ResponseEnvelope {
        id: 1,
        res: Response::Error {
            message: "x".to_string(),
        },
        peer: None,
    };
    assert_eq!(
        serde_json::to_string(&envelope).unwrap(),
        r#"{"id":1,"res":{"type":"Error","message":"x"}}"#
    );

    let envelope = ResponseEnvelope {
        id: 2,
        res: Response::Hello {
            protocol: 4,
            version: "0.1.0".to_string(),
        },
        peer: None,
    };
    assert_eq!(
        serde_json::to_string(&envelope).unwrap(),
        r#"{"id":2,"res":{"type":"Hello","protocol":4,"version":"0.1.0"}}"#
    );

    // Absent options are left out of the JSON, and cells are tagged objects.
    let mut host = host();
    let json = serde_json::to_string(&host.handle(new_game("fog", Color::White, "random", 1))).unwrap();
    assert!(
        json.starts_with(r#"{"type":"Game","info":{"id":"fog","#),
        "unexpected start: {json}"
    );
    assert!(json.contains(r#"{"type":"Piece","color":"White","kind":"rook","hidden":false}"#));
    assert!(json.contains(r#""in_check":false"#) && json.contains(r#""max_hidden":0"#));
    assert!(!json.contains("collision") && !json.contains("action"));
    assert!(json.contains(r#"{"type":"Fog"}"#));
    assert!(json.contains(r#""perspective":"White""#));
    assert!(!json.contains("my_last_move") && !json.contains("opponent_last_move") && !json.contains("outcome"));
    assert!(!json.contains("null"));
}

#[test]
fn hello_and_lists() {
    let mut host = host();
    match host.handle(Request::Hello) {
        Response::Hello { protocol, version } => {
            assert_eq!(protocol, PROTOCOL_VERSION);
            assert!(!version.is_empty());
        }
        other => panic!("unexpected response: {other:?}"),
    }
    match host.handle(Request::ListVariants) {
        Response::Variants { variants } => {
            let ids: Vec<&str> = variants.iter().map(|variant| variant.id.as_str()).collect();
            assert_eq!(
                ids,
                [
                    "ambush-fog",
                    "andernach",
                    "antichess",
                    "arcana",
                    "atomic",
                    "banqi",
                    "beasts-10",
                    "benedict",
                    "bestiary-12",
                    "bughouse",
                    "builders-fog",
                    "byzantine",
                    "capablanca",
                    "chaos-10",
                    "chaos-fog",
                    "checkers",
                    "checkers-10",
                    "chu-shogi",
                    "chu-shogi-fog",
                    "circe",
                    "circular",
                    "commander-chess",
                    "commander-fog",
                    "commander-total",
                    "commander-total-fog",
                    "conclave-10",
                    "courier",
                    "crazyhouse",
                    "crazyhouse-fog",
                    "draughts-10",
                    "duck",
                    "dungeon-12",
                    "dungeon-fog",
                    "extinction",
                    "fantasy-fog",
                    "flag-fog",
                    "fog",
                    "forest-fog",
                    "glacier-10",
                    "hill",
                    "hill-fog",
                    "horde",
                    "janggi",
                    "knightmate",
                    "labyrinth-12",
                    "legends-12",
                    "legion-10",
                    "makruk",
                    "marseillais",
                    "marsh-fog",
                    "mega-16",
                    "minishogi",
                    "monster",
                    "mythic-fog",
                    "necropolis-fog",
                    "open",
                    "progressive",
                    "quake-fog",
                    "race-fog",
                    "racing-kings",
                    "red-cliffs",
                    "rifle",
                    "river-10",
                    "rocks-fog",
                    "ruins-fog",
                    "sanctum-10",
                    "scattered",
                    "scattered-cross",
                    "scattered-fog",
                    "scattered-gates",
                    "scattered-gates-hex",
                    "scattered-hex",
                    "scattered-quake",
                    "shadows-fog",
                    "shatranj",
                    "shogi",
                    "shogi-lite",
                    "siege-10",
                    "smoke-fog",
                    "standard",
                    "standard-facedown",
                    "three-check",
                    "three-kingdoms",
                    "three-kingdoms-fog",
                    "ultima",
                    "wild-12",
                    "xiangqi",
                    "xiangqi-facedown",
                    "xiangqi-fog",
                ]
            );
            let mega = variants.iter().find(|variant| variant.id == "mega-16").unwrap();
            assert_eq!((mega.width, mega.height, mega.map), (16, 16, true));
        }
        other => panic!("unexpected response: {other:?}"),
    }
    match host.handle(Request::ListBrains) {
        Response::Brains { brains } => {
            // The first bot is the one the UI offers by default: the strongest.
            assert_eq!(brains[0].id, "alphabeta");
            assert!(brains.iter().any(|brain| brain.id == "greedy"));
            assert!(brains.iter().any(|brain| brain.id == "random"));
        }
        other => panic!("unexpected response: {other:?}"),
    }
}

#[test]
fn human_as_white_moves_and_the_bot_replies() {
    let mut host = host();
    let response = host.handle(new_game("fog", Color::White, "greedy", 42));
    let Response::Game {
        info,
        game: Snapshot { view, .. },
    } = response
    else {
        panic!("expected Game")
    };
    assert_eq!((info.id.as_str(), info.fog, info.pieces.len()), ("fog", true, 6));
    assert_eq!(
        (view.ply, view.to_move, view.perspective),
        (0, Color::White, Color::White)
    );
    assert_eq!(view.legal_moves.len(), 20);
    assert_eq!(enemy_pieces_seen(&view), 0, "the opening view shows no enemy piece");

    let view = view_of(host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: false,
    }));
    assert_eq!(view.ply, 2);
    assert_eq!(view.to_move, Color::White);
    assert_eq!(view.my_last_move, Some(mv("e2e4")));
    assert_eq!(view.opponent_last_move, None, "the bot's move stays hidden under fog");
    assert!(!view.legal_moves.is_empty());
}

#[test]
fn human_as_black_lets_the_bot_move_first() {
    let mut host = host();
    let view = view_of(host.handle(new_game("fog", Color::Black, "greedy", 42)));
    assert_eq!(view.ply, 1);
    assert_eq!((view.to_move, view.perspective), (Color::Black, Color::Black));
    assert_eq!(view.opponent_last_move, None);
    assert_eq!(view.my_last_move, None);
    assert_eq!(view.legal_moves.len(), 20);
    assert_eq!(enemy_pieces_seen(&view), 0);
}

#[test]
fn open_variant_shows_the_bots_move() {
    let mut host = host();
    host.handle(new_game("open", Color::White, "random", 5));
    let view = view_of(host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: false,
    }));
    assert!(view.opponent_last_move.is_some());
    assert_eq!(enemy_pieces_seen(&view), 16);
}

#[test]
fn illegal_move_is_an_error_and_the_game_goes_on() {
    let mut host = host();
    host.handle(new_game("fog", Color::White, "greedy", 1));
    let message = error_of(host.handle(Request::MakeMove {
        mv: mv("e2e5"),
        hold_bots: false,
    }));
    assert!(message.contains("e2e5"), "unexpected message: {message}");
    assert!(
        !error_of(host.handle(Request::MakeMove {
            mv: mv("e7e5"),
            hold_bots: false
        }))
        .is_empty()
    );

    let view = view_of(host.handle(Request::GetView));
    assert_eq!((view.ply, view.to_move), (0, Color::White));
    let view = view_of(host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: false,
    }));
    assert_eq!(view.ply, 2);
}

#[test]
fn requests_before_new_game_are_errors() {
    let mut host = host();
    for request in [
        Request::GetView,
        Request::Resign,
        Request::MakeMove {
            mv: mv("e2e4"),
            hold_bots: false,
        },
    ] {
        let message = error_of(host.handle(request));
        assert!(message.contains("NewGame"), "unexpected message: {message}");
    }
}

#[test]
fn unknown_variant_or_bot_is_an_error_and_keeps_the_current_game() {
    let mut host = host();
    host.handle(new_game("fog", Color::White, "greedy", 1));
    host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: false,
    });
    assert!(error_of(host.handle(new_game("hexapawn", Color::White, "greedy", 1))).contains("hexapawn"));
    assert!(error_of(host.handle(new_game("fog", Color::White, "deep-blue", 1))).contains("deep-blue"));
    assert_eq!(view_of(host.handle(Request::GetView)).ply, 2);
}

#[test]
fn resigning_ends_the_game_and_reveals_the_board() {
    let mut host = host();
    host.handle(new_game("fog", Color::White, "greedy", 1));
    let view = view_of(host.handle(Request::Resign));
    assert_eq!(
        view.outcome,
        Some(chess_core::Outcome::Win {
            winner: Color::Black,
            reason: chess_core::WinReason::Resignation
        })
    );
    assert!(view.cells.iter().all(|cell| !matches!(cell, ViewCell::Fog)));
    assert!(view.legal_moves.is_empty());

    assert!(error_of(host.handle(Request::Resign)).contains("over"));
    assert!(
        error_of(host.handle(Request::MakeMove {
            mv: mv("e2e4"),
            hold_bots: false
        }))
        .contains("over")
    );
    // The finished game can still be looked at, and a new one can be started.
    assert!(view_of(host.handle(Request::GetView)).outcome.is_some());
    assert_eq!(view_of(host.handle(new_game("fog", Color::White, "greedy", 2))).ply, 0);
}

#[test]
fn same_seed_gives_the_same_bot_play() {
    let play = |seed: u32| {
        let mut host = host();
        host.handle(new_game("fantasy-fog", Color::Black, "greedy", seed));
        let first = view_of(host.handle(Request::GetView));
        let reply = first.legal_moves[0].clone();
        (
            first,
            view_of(host.handle(Request::MakeMove {
                mv: reply,
                hold_bots: false,
            })),
        )
    };
    assert_eq!(play(9), play(9));
}

#[test]
fn fogged_views_never_carry_hidden_information() {
    // Play a whole game as a human who always picks the first legal move, checking every reply.
    let mut host = host();
    let mut view = view_of(host.handle(new_game("fantasy-fog", Color::White, "greedy", 3)));
    let mut replies = 0;
    let mut losses = 0;
    let cell_of = |view: &chess_core::PlayerView, square: chess_core::Square| {
        usize::from(square.rank) * usize::from(view.width) + usize::from(square.file)
    };
    while view.outcome.is_none() {
        assert_eq!(view.opponent_last_move, None, "ply {}: opponent move leaked", view.ply);
        assert!(
            view.cells.iter().any(|cell| matches!(cell, ViewCell::Fog)),
            "ply {}: no fog left",
            view.ply
        );
        // Every visible enemy piece stands on a square one of our moves can reach.
        for (index, cell) in view.cells.iter().enumerate() {
            if matches!(cell, ViewCell::Piece { color, .. } if *color != view.perspective) {
                let reachable = view
                    .legal_moves
                    .iter()
                    .any(|mv| usize::from(mv.to.rank) * usize::from(view.width) + usize::from(mv.to.file) == index);
                assert!(
                    reachable,
                    "ply {}: enemy piece on cell {index} is visible but not attackable",
                    view.ply
                );
            }
        }
        let choice = view.legal_moves[0].clone();
        let mine_before: Vec<usize> = (0..view.cells.len())
            .filter(|&cell| matches!(&view.cells[cell], ViewCell::Piece { color, .. } if *color == view.perspective))
            .collect();
        view = view_of(host.handle(Request::MakeMove {
            mv: choice,
            hold_bots: false,
        }));
        // `lost` only names squares where our own pieces stood, and nothing of ours stands there now.
        for &square in &view.lost {
            let cell = cell_of(&view, square);
            assert!(
                mine_before.contains(&cell) || view.my_last_landing == Some(square),
                "ply {}: lost on {square}, where we had no piece",
                view.ply
            );
            assert!(
                !matches!(&view.cells[cell], ViewCell::Piece { color, .. } if *color == view.perspective),
                "ply {}: lost on {square}, where our piece still stands",
                view.ply
            );
            losses += 1;
        }
        replies += 1;
        assert!(replies <= 300, "the game should end within the move limit");
    }
    assert!(losses > 0, "greedy took nothing: the check of `lost` did not run");
    assert!(
        view.cells.iter().all(|cell| !matches!(cell, ViewCell::Fog)),
        "a finished game is fully revealed"
    );
}

#[test]
fn lines_are_answered_with_matching_ids() {
    let mut host = host();
    assert_eq!(
        host.handle_line(r#"{"id":5,"req":{"type":"Hello"}}"#)[0],
        format!(
            r#"{{"id":5,"res":{{"type":"Hello","protocol":{PROTOCOL_VERSION},"version":"{}"}}}}"#,
            env!("CARGO_PKG_VERSION")
        )
    );

    // Garbage gets id 0; valid JSON with a usable id keeps it.
    let reply: ResponseEnvelope = serde_json::from_str(&first_line(&mut host, "this is not json")).unwrap();
    assert_eq!(reply.id, 0);
    assert!(matches!(reply.res, Response::Error { .. }));

    let reply: ResponseEnvelope =
        serde_json::from_str(&first_line(&mut host, r#"{"id":9,"req":{"type":"Fly"}}"#)).unwrap();
    assert_eq!(reply.id, 9);
    assert!(matches!(reply.res, Response::Error { .. }));

    let reply: ResponseEnvelope =
        serde_json::from_str(&first_line(&mut host, r#"{"id":-1,"req":{"type":"Hello"}}"#)).unwrap();
    assert_eq!(reply.id, 0);

    // The host keeps working afterwards.
    let reply: ResponseEnvelope =
        serde_json::from_str(&first_line(&mut host, r#"{"id":10,"req":{"type":"ListBrains"}}"#)).unwrap();
    assert!(matches!(reply.res, Response::Brains { .. }));
    assert!(host.handle_line("").iter().all(|line| !line.contains('\n')));
}

#[test]
fn host_without_data_explains_why() {
    let mut host = Host::without_data("data directory not found");
    assert!(matches!(host.handle(Request::Hello), Response::Hello { .. }));
    assert!(error_of(host.handle(Request::ListVariants)).contains("data directory not found"));
    assert!(error_of(host.handle(new_game("fog", Color::White, "greedy", 1))).contains("data directory not found"));
}

#[test]
fn standard_chess_reports_check_and_mate() {
    let mut host = host();
    let Response::Game {
        info,
        game: Snapshot { view, .. },
    } = host.handle(new_game("standard", Color::White, "random", 1))
    else {
        panic!("expected Game")
    };
    assert_eq!((info.win, info.fog), (chess_core::WinCondition::Checkmate, false));
    assert!(!view.in_check);
    assert_eq!(view.legal_moves.len(), 20);
    let view = view_of(host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: false,
    }));
    assert!(view.opponent_last_move.is_some());
    assert_eq!(view.ply, 2);
}

#[test]
fn ambush_goes_through_the_host_without_leaking() {
    // The human hides a piece, then plays first legal moves to the end. No reply may ever show an
    // enemy piece in ambush that is not next to (or, for a scout, near) one of the human's pieces.
    let mut host = host();
    let Response::Game {
        info,
        game: Snapshot { view, .. },
    } = host.handle(new_game("ambush-fog", Color::White, "random", 11))
    else {
        panic!("expected Game")
    };
    assert_eq!(info.max_hidden, 1);
    assert!(info.pieces.iter().any(|piece| piece.id == "scout" && piece.detect == 2));
    assert!(view.legal_moves.contains(&mv("b1b1*ambush")));

    let mut view = view_of(host.handle(Request::MakeMove {
        mv: mv("b1b1*ambush"),
        hold_bots: false,
    }));
    assert_eq!(view.my_last_move, Some(mv("b1b1*ambush")));
    assert_eq!(
        view.cells[1],
        ViewCell::Piece {
            color: Color::White,
            kind: "knight".to_string(),
            hidden: true
        }
    );
    assert!(
        view.legal_moves.iter().all(|mv| mv.action.is_none()),
        "one hidden piece is the limit"
    );

    let width = usize::from(view.width);
    let mut replies = 0;
    while view.outcome.is_none() {
        assert_eq!(view.opponent_last_move, None, "ply {}: opponent move leaked", view.ply);
        for (index, cell) in view.cells.iter().enumerate() {
            let ViewCell::Piece {
                color, hidden: true, ..
            } = cell
            else {
                continue;
            };
            if *color == view.perspective {
                continue;
            }
            // A visible enemy ambusher must be within reach of one of our detectors.
            let near = view.cells.iter().enumerate().any(|(other, cell)| {
                let ViewCell::Piece { color, kind, .. } = cell else {
                    return false;
                };
                let range = if kind == "scout" { 2 } else { 1 };
                *color == view.perspective
                    && (index % width).abs_diff(other % width) <= range
                    && (index / width).abs_diff(other / width) <= range
            });
            assert!(near, "ply {}: undetected ambusher shown on cell {index}", view.ply);
        }
        let choice = view.legal_moves[0].clone();
        view = view_of(host.handle(Request::MakeMove {
            mv: choice,
            hold_bots: false,
        }));
        replies += 1;
        assert!(replies <= 300, "the game should end within the move limit");
    }
}

#[test]
fn the_map_is_sent_with_the_game() {
    let mut host = host();
    let response = host.handle(new_game("rocks-fog", Color::White, "greedy", 4));
    let json = serde_json::to_string(&response).unwrap();
    assert!(json.contains(r#""portals":[{"a":{"file":0,"rank":3},"b":{"file":7,"rank":4},"one_way":false}]"#));
    assert!(json.contains(
        r##"{"id":"rock","name":"Đá","name_en":"Rock","symbol":"#","enter":"tags","enter_tags":["flying"],"pass":"tags","pass_tags":["flying","phasing"],"explodes":0,"broken_by":["breaker"],"sight":0,"conceals":false,"sanctuary":false,"slows":false,"transforms_to":"","switch":false,"flips_to":"","fatal":false,"trodden_to":"","crumbles_to":""}"##
    ));
    assert!(json.contains(r#""tags":["flying"]"#) && json.contains(r#""family":"original""#));
    assert!(!json.contains("null") && !json.contains("next_terrain_change"));
    let Response::Game {
        info,
        game: Snapshot { view, .. },
    } = response
    else {
        panic!("expected Game")
    };
    assert_eq!(info.tiles.len(), 2, "plain and rock");
    assert_eq!(info.tiles[0].id, "plain");
    assert_eq!(view.tiles.len(), 64);
    assert_eq!(view.tiles.iter().filter(|tile| **tile == 1).count(), 4);
    assert!(info.events.is_empty() && info.zones.is_empty());

    // Zones and glyphs of xiangqi.
    let Response::Game {
        info,
        game: Snapshot { view, .. },
    } = host.handle(new_game("xiangqi", Color::White, "random", 4))
    else {
        panic!("expected Game")
    };
    assert_eq!((info.width, info.height, view.cells.len()), (9, 10, 90));
    let palace = info.zones.iter().find(|zone| zone.id == "palace").unwrap();
    assert_eq!((palace.squares[0].len(), palace.squares[1].len()), (9, 9));
    assert!(palace.squares[1].contains(&chess_core::Square { file: 4, rank: 9 }));
    assert!(
        info.pieces
            .iter()
            .any(|piece| piece.id == "cannon" && piece.glyph == "砲")
    );
    assert_eq!(view.legal_moves.len(), 44);
}

#[test]
fn terrain_changes_reach_the_player_without_leaking_moves() {
    let mut host = host();
    let Response::Game {
        info,
        game: Snapshot { mut view, .. },
    } = host.handle(new_game("quake-fog", Color::White, "random", 9))
    else {
        panic!("expected Game")
    };
    assert_eq!(info.events.len(), 2);
    assert_eq!(view.next_terrain_change, Some(12));
    assert!(view.tiles.iter().all(|tile| *tile == 0));
    let centre = [27usize, 28, 35, 36];
    while view.outcome.is_none() && view.ply < 30 {
        assert_eq!(view.opponent_last_move, None);
        let risen = (12..24).contains(&view.ply);
        for index in centre {
            assert_eq!(view.tiles[index] == 1, risen, "ply {} cell {index}", view.ply);
            if risen {
                assert!(
                    !matches!(view.cells[index], ViewCell::Piece { .. }),
                    "ply {}: a piece is shown on a rock",
                    view.ply
                );
            }
        }
        let expected = if view.ply < 12 {
            12
        } else if view.ply < 24 {
            24
        } else {
            36
        };
        assert_eq!(view.next_terrain_change, Some(expected));
        // No move may end on a rock, and the list must be accepted as it is.
        assert!(
            view.legal_moves
                .iter()
                .all(|mv| { view.tiles[usize::from(mv.to.rank) * 8 + usize::from(mv.to.file)] == 0 })
        );
        let choice = view.legal_moves[view.legal_moves.len() / 2].clone();
        view = view_of(host.handle(Request::MakeMove {
            mv: choice,
            hold_bots: false,
        }));
    }
}

#[test]
fn a_big_map_with_ambush_plays_through_the_host() {
    let mut host = host();
    let Response::Game {
        info,
        game: Snapshot { mut view, .. },
    } = host.handle(new_game("wild-12", Color::Black, "greedy", 21))
    else {
        panic!("expected Game")
    };
    assert_eq!((info.max_hidden, info.portals.len()), (2, 2));
    let mut replies = 0;
    while view.outcome.is_none() {
        assert_eq!(view.opponent_last_move, None, "ply {}: opponent move leaked", view.ply);
        if let (Some(mv), Some(landing)) = (&view.my_last_move, view.my_last_landing) {
            // The piece is where the view says it landed, unless the bot has taken it since.
            let cell = &view.cells[usize::from(landing.rank) * 12 + usize::from(landing.file)];
            assert!(
                mv.action.is_some() || !matches!(cell, ViewCell::Fog),
                "ply {}: the landing square is in the fog",
                view.ply
            );
        }
        let choice = view.legal_moves[(replies * 7) % view.legal_moves.len()].clone();
        view = view_of(host.handle(Request::MakeMove {
            mv: choice,
            hold_bots: false,
        }));
        replies += 1;
        assert!(replies <= 500, "the game should end within the move limit");
    }
    assert!(view.cells.iter().all(|cell| !matches!(cell, ViewCell::Fog)));
}

#[test]
fn turns_of_several_moves_go_through_the_host() {
    let mut host = host();
    let opening = view_of(host.handle(new_game("chaos-10", Color::White, "greedy", 3)));
    assert!(opening.continuation.is_none());
    // The marauder on f2 opens with the first of its three steps.
    let mut view = view_of(host.handle(Request::MakeMove {
        mv: mv("f2f3"),
        hold_bots: false,
    }));
    assert_eq!(
        view.continuation
            .as_ref()
            .map(|continuation| (continuation.square, continuation.may_stop)),
        Some((chess_core::Square::parse("f3").unwrap(), true))
    );
    let mut continued = 0;
    for _ in 0..400 {
        if view.outcome.is_some() {
            break;
        }
        // The bot finishes its whole turn before the host answers.
        assert_eq!(view.to_move, Color::White);
        if let Some(continuation) = &view.continuation {
            continued += 1;
            // Stopping comes last when the turn may end here; the extra move after a capture
            // must be played.
            let stop = Move::action(continuation.square, "stop");
            if continuation.may_stop {
                assert_eq!(view.legal_moves.last(), Some(&stop));
            } else {
                assert!(!view.legal_moves.contains(&stop));
            }
            assert!(view.legal_moves.iter().all(|mv| mv.from == continuation.square));
        }
        let choice = view.legal_moves[0].clone();
        view = view_of(host.handle(Request::MakeMove {
            mv: choice,
            hold_bots: false,
        }));
    }
    assert!(continued > 0, "the game should have had a turn of several moves");
}

#[test]
fn chains_of_jumps_go_through_the_host() {
    let mut host = host();
    let mut view = view_of(host.handle(new_game("checkers-10", Color::White, "greedy", 5)));
    let mut chained = 0;
    for replies in 0..400 {
        if view.outcome.is_some() {
            break;
        }
        // The bot finishes its chains before the host answers.
        assert_eq!(view.to_move, Color::White);
        if let Some(continuation) = view.continuation {
            chained += 1;
            assert!(continuation.chain && !continuation.may_stop);
            assert!(
                view.legal_moves
                    .iter()
                    .all(|mv| mv.from == continuation.square && mv.action.is_none())
            );
            // Any other move is refused.
            let refused = host.handle(Request::MakeMove {
                mv: mv("a1a1*stop"),
                hold_bots: false,
            });
            assert!(matches!(refused, Response::Error { .. }), "{refused:?}");
        }
        let choice = view.legal_moves[(replies * 7) % view.legal_moves.len()].clone();
        view = view_of(host.handle(Request::MakeMove {
            mv: choice,
            hold_bots: false,
        }));
    }
    assert!(chained > 0, "the game should have had a chain of jumps");
}

#[test]
fn two_moves_a_turn_go_through_the_host() {
    let mut host = host();
    view_of(host.handle(new_game("marseillais", Color::White, "greedy", 4)));
    // White's first turn is a single move; the bot then plays both moves of its turn.
    let mut view = view_of(host.handle(Request::MakeMove {
        mv: mv("e2e4"),
        hold_bots: false,
    }));
    assert_eq!((view.to_move, view.continuation), (Color::White, None));
    let mut second_moves = 0;
    for replies in 0..300 {
        if view.outcome.is_some() {
            break;
        }
        assert_eq!(view.to_move, Color::White);
        let choice = view.legal_moves[(replies * 5) % view.legal_moves.len()].clone();
        view = view_of(host.handle(Request::MakeMove {
            mv: choice,
            hold_bots: false,
        }));
        if view.outcome.is_some() {
            break;
        }
        // The first move of a turn leaves one more, with any piece and no way to stop.
        let continuation = view.continuation.expect("a second move to play");
        assert!(continuation.any_piece && !continuation.may_stop && continuation.moves_left == 1);
        let squares: std::collections::BTreeSet<_> = view.legal_moves.iter().map(|mv| mv.from).collect();
        if second_moves == 0 {
            assert!(squares.len() > 1, "the second move may use another piece");
        }
        assert!(view.legal_moves.iter().all(|mv| mv.action.is_none()));
        let choice = view.legal_moves[(replies * 3) % view.legal_moves.len()].clone();
        view = view_of(host.handle(Request::MakeMove {
            mv: choice,
            hold_bots: false,
        }));
        second_moves += 1;
        if view.outcome.is_none() {
            assert_eq!(
                view.continuation, None,
                "the bot finishes its turn before the host answers"
            );
        }
    }
    assert!(second_moves > 0);
    assert!(view.outcome.is_some(), "the game should end");
}

/// A host that offers Fairy-Stockfish, or `None` when the binary is missing (`npm run setup`
/// downloads it). With `FOG_CHESS_FSF_REQUIRED` set, as in `npm run check`, a missing binary fails.
fn host_with_fsf() -> Option<Host> {
    let Some(binary) = chess_fsf::find_binary() else {
        assert!(
            std::env::var_os("FOG_CHESS_FSF_REQUIRED").is_none(),
            "FOG_CHESS_FSF_REQUIRED is set but Fairy-Stockfish was not found"
        );
        eprintln!("skipped: Fairy-Stockfish not found");
        return None;
    };
    let work_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("host-fsf");
    std::fs::create_dir_all(&work_dir).unwrap();
    Some(host().with_fsf(chess_fsf::FsfSetup { binary, work_dir }))
}

#[test]
fn fsf_is_listed_with_the_variants_it_plays() {
    // Without an engine the bot is not offered at all.
    match host().handle(Request::ListBrains) {
        Response::Brains { brains } => {
            assert!(brains.iter().all(|brain| brain.id != "fsf"));
            assert!(brains.iter().all(|brain| brain.variants.is_none()));
        }
        other => panic!("unexpected response: {other:?}"),
    }
    let Some(mut host) = host_with_fsf() else { return };
    match host.handle(Request::ListBrains) {
        Response::Brains { brains } => {
            assert_eq!(brains[0].id, "alphabeta", "the default bot stays first");
            let fsf = brains.iter().find(|brain| brain.id == "fsf").expect("fsf is listed");
            // The games of the menu come after them (roadmap 50).
            let (composed, ready_made): (Vec<&String>, Vec<&String>) =
                fsf.variants.iter().flatten().partition(|id| id.starts_with("classic"));
            for id in [
                "classic-square-8",
                "classic-square-10",
                "classic_shuffle-square-8",
                "classic_fog-square-8",
                "classic_fog_shuffle-square-10",
                "classic_drops-shogi",
                "classic_stalemate_checks_drops-square-8",
            ] {
                assert!(
                    composed.iter().any(|other| *other == id),
                    "{id} is missing in {composed:?}"
                );
            }
            // What the engine does not know, what depends on the seed, and what it plays by its own name.
            for id in [
                "classic_ambush-square-8",
                "classic_terrain-square-8",
                "classic_front-square-10",
                "classic-hex-11",
                "classic-xiangqi",
            ] {
                assert!(composed.iter().all(|other| *other != id), "{id} is offered");
            }
            assert_eq!(
                ready_made,
                [
                    "antichess",
                    "bughouse",
                    "capablanca",
                    "courier",
                    "crazyhouse",
                    "crazyhouse-fog",
                    "extinction",
                    "fantasy-fog",
                    "fog",
                    "hill",
                    "hill-fog",
                    "horde",
                    "janggi",
                    "knightmate",
                    "makruk",
                    "minishogi",
                    "open",
                    "race-fog",
                    "racing-kings",
                    "shatranj",
                    "shogi",
                    "shogi-lite",
                    "standard",
                    "three-check",
                    "xiangqi",
                    "xiangqi-fog"
                ]
            );
        }
        other => panic!("unexpected response: {other:?}"),
    }
}

#[test]
fn fsf_refuses_a_variant_it_cannot_play_before_the_game_starts() {
    let Some(mut host) = host_with_fsf() else { return };
    let message = error_of(host.handle(new_game("ambush-fog", Color::White, "fsf", 1)));
    assert!(message.contains("fsf cannot play 'ambush-fog'"), "{message}");
    // No game was started.
    assert!(error_of(host.handle(Request::GetView)).contains("NewGame"));
}

/// Roadmap 41: in the fog it plays by judging guesses, and tells the person no more than any bot does.
#[test]
fn fsf_plays_in_the_fog_and_gives_nothing_away() {
    let Some(mut host) = host_with_fsf() else { return };
    let view = view_of(host.handle(new_game("fog", Color::Black, "fsf", 1)));
    assert_eq!((view.ply, view.to_move), (1, Color::Black));
    assert_eq!(view.opponent_last_move, None);
    let reply = view_of(host.handle(Request::MakeMove {
        mv: view.legal_moves[0].clone(),
        hold_bots: false,
    }));
    assert_eq!((reply.ply, reply.to_move), (3, Color::Black));
    let seen = reply
        .cells
        .iter()
        .filter(|cell| matches!(cell, chess_core::ViewCell::Fog))
        .count();
    assert!(seen > 20, "{seen} squares in the fog");
}

#[test]
fn fsf_moves_first_when_the_human_plays_black() {
    let Some(mut host) = host_with_fsf() else { return };
    let view = view_of(host.handle(new_game("standard", Color::Black, "fsf", 7)));
    assert_eq!((view.ply, view.to_move), (1, Color::Black));
    assert!(view.opponent_last_move.is_some());
    // And it answers a move of ours.
    let reply = view_of(host.handle(Request::MakeMove {
        mv: view.legal_moves[0].clone(),
        hold_bots: false,
    }));
    assert_eq!((reply.ply, reply.to_move), (3, Color::Black));
}

/// Roadmap 48: it plays any seat of bughouse, beside a person and against one, each bot at its table.
#[test]
fn fsf_sits_at_both_tables() {
    let Some(mut host) = host_with_fsf() else { return };
    let mut view = view_of(host.handle(new_game("bughouse", Color::White, "fsf", 1)));
    for ply in [0, 4, 8] {
        assert_eq!((view.ply, view.to_move), (ply, Color::White));
        view = view_of(host.handle(Request::MakeMove {
            mv: view.legal_moves[0].clone(),
            hold_bots: false,
        }));
    }
    // The other bots judge such a game: the engine only knows of one table.
    match host.handle(Request::AnalyzeGame { from: 1, count: 4 }) {
        Response::Analysis { turns, by, .. } => assert_eq!((turns.len(), by.as_str()), (4, "alphabeta")),
        other => panic!("expected Analysis, got {other:?}"),
    }
}

/// Roadmap 40: Fairy-Stockfish judges the games of the variants it plays, our search the others.
#[test]
fn fsf_judges_the_variants_it_plays() {
    let Some(mut host) = host_with_fsf() else { return };
    let analysis = |host: &mut Host, from: u32| match host.handle(Request::AnalyzeGame { from, count: 50 }) {
        Response::Analysis { turns, by, .. } => (turns, by),
        other => panic!("expected Analysis, got {other:?}"),
    };
    let import = |host: &mut Host, text: &str| {
        view_of(host.handle(Request::ImportGame {
            text: text.to_string(),
            human: None,
            bot: "random".to_string(),
            seed: 1,
            level: 1,
        }))
    };
    let mate = "[VariantId \"standard\"]\n\n1. f3 e5 2. g4 Qh4# 0-1\n";
    import(&mut host, mate);
    let (turns, by) = analysis(&mut host, 1);
    assert_eq!((turns.len(), by.as_str()), (4, "fsf"));
    assert_eq!((turns[2].verdict, turns[2].after), (Verdict::Blunder, -10_000));
    assert!(turns[2].best.is_some() && turns[2].best_move.is_some());
    assert_eq!(
        (turns[3].verdict, turns[3].before, turns[3].after),
        (Verdict::Best, 10_000, 10_000)
    );
    // The same game always gets the same verdicts, wherever the analysis starts.
    import(&mut host, mate);
    assert_eq!(analysis(&mut host, 4).0, turns[3..]);
    assert_eq!(analysis(&mut host, 1).0, turns);
    // The best move on the analysis board is its own too.
    assert!(matches!(
        host.handle(Request::AnalysisStart { turn: 3 }),
        Response::Sandbox { .. }
    ));
    match host.handle(Request::AnalysisBest) {
        Response::Best { notation, score, .. } => assert_eq!((notation.as_deref(), score), (Some("Qh4#"), 10_000)),
        other => panic!("expected Best, got {other:?}"),
    }
    // Pieces in hand, another game, one that the engine does not play, then one put together by a mode.
    for (id, expected) in [("crazyhouse", "fsf"), ("xiangqi", "fsf"), ("atomic", "alphabeta")] {
        let start = view_of(host.handle(new_game(id, Color::White, "random", 3)));
        let mut view = start;
        for turn in 0..3 {
            let mv = view.legal_moves[(turn * 7) % view.legal_moves.len()].clone();
            view = view_of(host.handle(Request::MakeMove { mv, hold_bots: false }));
        }
        let (turns, by) = analysis(&mut host, 1);
        assert_eq!((turns.len(), by.as_str()), (6, expected), "{id}");
        for turn in &turns {
            assert_eq!(turn.verdict == Verdict::Best, turn.best.is_none(), "{id}: {turn:?}");
        }
    }
    import(
        &mut host,
        "[Mode \"classic\"]\n[Board \"square-8\"]\n[Seed \"2\"]\n[Edition \"40\"]\n\n1. e4 e5 *\n",
    );
    let (turns, by) = analysis(&mut host, 1);
    assert_eq!((turns.len(), by.as_str()), (2, "fsf"));
}

#[test]
fn the_library_and_the_guide_are_served_to_the_local_player_only() {
    let mut host = host();
    let Response::Pieces { pieces, traits } = host.handle(Request::ListPieces) else {
        panic!("expected Pieces")
    };
    assert_eq!(pieces.len(), 412, "one entry per piece of the catalog");
    // Roadmap 52: every race and class a piece names is told with it.
    assert_eq!(traits.len(), 18);
    for id in pieces.iter().flat_map(|entry| &entry.card.info.traits) {
        assert!(traits.iter().any(|entry| entry.id == *id), "nothing is said of '{id}'");
    }
    let knight = pieces.iter().find(|entry| entry.card.info.id == "knight").unwrap();
    assert!(knight.variants.iter().any(|id| id == "standard"));
    assert!(knight.card.related.is_empty() && knight.card.tiles.is_empty());
    let pawn = pieces.iter().find(|entry| entry.card.info.id == "pawn").unwrap();
    assert!(pawn.card.related.iter().any(|info| info.id == "queen"));
    // Pieces that lay tiles bring their tiles along.
    assert!(
        pieces
            .iter()
            .filter(|entry| !entry.card.info.leaves_tile.is_empty())
            .all(|entry| entry
                .card
                .tiles
                .iter()
                .any(|tile| tile.id == entry.card.info.leaves_tile))
    );

    let Response::Sheet { sheet } = host.handle(Request::PieceSheet {
        id: "knight".to_string(),
    }) else {
        panic!("expected Sheet")
    };
    assert_eq!((sheet.size, sheet.moves.len(), sheet.captures.len()), (9, 8, 8));
    assert!(
        error_of(host.handle(Request::PieceSheet {
            id: "nobody".to_string()
        }))
        .contains("unknown piece 'nobody'")
    );

    let Response::Tiles { tiles } = host.handle(Request::ListTiles) else {
        panic!("expected Tiles")
    };
    assert_eq!(tiles.len(), 29);
    assert!(
        tiles
            .iter()
            .any(|tile| tile.id == "rock" && tile.broken_by == ["breaker"])
    );
    assert!(
        tiles
            .iter()
            .any(|tile| tile.id == "treasure" && tile.transforms_to == "dragon")
    );

    // A map preview: the starting position and the tiles, nothing in fog.
    let Response::Preview {
        info,
        cells,
        tiles,
        carried,
        facedown,
    } = host.handle(Request::PreviewVariant {
        variant: "rocks-fog".to_string(),
    })
    else {
        panic!("expected Preview")
    };
    assert_eq!(info.id, "rocks-fog");
    assert_eq!((cells.len(), tiles.len()), (64, 64));
    assert!(carried.is_empty(), "nobody carries anything there");
    assert!(facedown.is_empty(), "nothing lies face down there");
    assert!(!cells.iter().any(|cell| matches!(cell, ViewCell::Fog)));
    assert_eq!(
        cells
            .iter()
            .filter(|cell| matches!(cell, ViewCell::Piece { .. }))
            .count(),
        32
    );
    assert!(
        !cells
            .iter()
            .any(|cell| matches!(cell, ViewCell::Piece { hidden: true, .. }))
    );
    assert_eq!(tiles.iter().filter(|tile| **tile == 1).count(), 4);
    assert!(
        error_of(host.handle(Request::PreviewVariant {
            variant: "nowhere".to_string()
        }))
        .contains("unknown variant")
    );

    // None of this is for a room guest.
    for request in [
        Request::ListPieces,
        Request::PieceSheet {
            id: "knight".to_string(),
        },
        Request::ListTiles,
        Request::PreviewVariant {
            variant: "rocks-fog".to_string(),
        },
    ] {
        let (response, _) = host.handle_from(chess_host::Client::Peer(1), request);
        assert!(error_of(response).contains("not allowed for a remote player"));
    }
}

/// Roadmap 50: the games the menu composes are offered to it by the names they get, and played.
#[test]
fn fsf_plays_the_games_of_the_menu() {
    let Some(mut host) = host_with_fsf() else { return };
    for (mode, board) in [
        ("classic", "square-8"),
        ("classic+shuffle", "square-10"),
        ("classic+drops", "square-8"),
    ] {
        let view = view_of(host.handle(Request::NewGame {
            variant: String::new(),
            mode: Some(mode.to_string()),
            board: Some(board.to_string()),
            human: Color::Black,
            bot: "fsf".to_string(),
            seed: 3,
            level: 1,
            clock: None,
            people: None,
            bots: None,
            prepare: None,
            series: false,
        }));
        assert_eq!((view.ply, view.to_move), (1, Color::Black), "{mode} on {board}");
    }
}
