//! Roadmap 31 on the host: in an online room the guests bring armies of their own and the players
//! ban pieces in turns before each match. Nobody learns another army before the game starts.

use std::path::Path;

use chess_core::{ArmySlot, Color, Square, ViewCell};
use chess_data::Catalog;
use chess_host::protocol::{BroughtArmy, Event, Preparation, Request, Response, RoomView};
use chess_host::{Client, Host};

const GUEST: Client = Client::Peer(1);

fn host() -> Host {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("data");
    Host::new(Catalog::load(&dir).expect("the shipped data directory is valid"))
}

fn error_of(response: Response) -> String {
    match response {
        Response::Error { message } => message,
        other => panic!("expected an error, got {other:?}"),
    }
}

fn room_of(response: Response) -> RoomView {
    match response {
        Response::Room { room } => room,
        other => panic!("expected the room, got {other:?}"),
    }
}

fn draw(host: &mut Host, bans: &[String], seed: u32) -> Vec<ArmySlot> {
    match host.handle(Request::DrawArmy {
        mode: "classic".to_string(),
        board: "square-8".to_string(),
        budget: Some(100),
        bans: bans.to_vec(),
        seed,
    }) {
        Response::Army { army } => army,
        other => panic!("expected an army, got {other:?}"),
    }
}

/// Opens a room of `mode` on `board` with `guests` guests where the creator brings `army`.
fn open(host: &mut Host, board: &str, guests: u32, army: &[ArmySlot], own_armies: bool, ban_turns: u32) -> RoomView {
    let prepare = (!army.is_empty()).then(|| Preparation {
        armies: vec![BroughtArmy {
            color: Color::White,
            army: army.to_vec(),
        }],
        budget: Some(100),
        ..Preparation::default()
    });
    room_of(host.handle(Request::OpenRoom {
        variant: String::new(),
        mode: Some("classic".to_string()),
        board: Some(board.to_string()),
        color: Some(Color::White),
        clock: None,
        name: "Ann".to_string(),
        bot: Some("random".to_string()),
        level: None,
        guests: Some(guests),
        prepare,
        series: false,
        own_armies,
        ban_turns: Some(ban_turns),
        odds: None,
    }))
}

/// The guest joins; the game waits for the draft.
fn join(host: &mut Host, client: Client) -> RoomView {
    match host.handle_from(client, Request::JoinRoom { name: "Bob".into() }).0 {
        Response::Joined { room, game: None, .. } => *room,
        other => panic!("the room drafts first, got {other:?}"),
    }
}

fn bring(host: &mut Host, client: Client, army: &[ArmySlot]) -> (Response, Vec<(Client, Event)>) {
    host.handle_from(client, Request::BringArmy { army: army.to_vec() })
}

fn ban(host: &mut Host, client: Client, piece: Option<&str>) -> Response {
    host.handle_from(
        client,
        Request::RoomBan {
            piece: piece.map(str::to_string),
        },
    )
    .0
}

/// The pieces of `color` in the start of the room's game, by square.
fn start_of(host: &mut Host, color: Color) -> Vec<(Square, String)> {
    match host.handle(Request::GameStart) {
        Response::Preview { info, cells, .. } => (0..info.height)
            .flat_map(|rank| (0..info.width).map(move |file| Square::new(file, rank)))
            .zip(cells)
            .filter_map(|(square, cell)| match cell {
                ViewCell::Piece { color: own, kind, .. } if own == color => Some((square, kind)),
                _ => None,
            })
            .collect(),
        other => panic!("expected the start, got {other:?}"),
    }
}

fn placed(army: &[ArmySlot], height: Option<u8>) -> Vec<(Square, String)> {
    let mut placed: Vec<(Square, String)> = army
        .iter()
        .map(|slot| {
            let rank = height.map_or(slot.square.rank, |height| height - 1 - slot.square.rank);
            (Square::new(slot.square.file, rank), slot.piece.clone())
        })
        .collect();
    placed.sort_by_key(|(square, _)| (square.rank, square.file));
    placed
}

fn ready(room: &RoomView) -> Vec<bool> {
    room.people.iter().map(|person| person.ready).collect()
}

#[test]
fn a_guest_brings_an_army_of_its_own() {
    let mut host = host();
    let mine = draw(&mut host, &[], 3);
    let theirs = draw(&mut host, &[], 5);
    assert_ne!(mine, theirs);
    open(&mut host, "square-8", 1, &mine, true, 0);
    let room = join(&mut host, GUEST);
    let prepare = room.prepare.as_ref().expect("the room chooses armies");
    assert!(prepare.drafting && prepare.own_armies && prepare.banning.is_none());
    assert!(prepare.army.is_empty(), "the guest has brought nothing yet");
    assert_eq!(ready(&room), [false, false]);

    // The guest's army is checked: no two kings, no piece beyond the rules.
    let mut wrong = theirs.clone();
    wrong.push(ArmySlot {
        square: wrong[0].square,
        piece: "queen".to_string(),
    });
    assert!(!error_of(bring(&mut host, GUEST, &wrong).0).is_empty());

    let (answer, events) = bring(&mut host, GUEST, &theirs);
    let room = room_of(answer);
    assert_eq!(
        room.prepare.as_ref().map(|prepare| prepare.army.clone()),
        Some(theirs.clone())
    );
    assert_eq!(ready(&room), [false, true]);
    // The creator is told the guest is ready, and nothing of its army.
    let told = events
        .iter()
        .find_map(|(client, event)| match (client, event) {
            (Client::Local, Event::Room { room }) => Some(room.clone()),
            _ => None,
        })
        .expect("the creator is told");
    assert_eq!(
        told.prepare.as_ref().map(|prepare| prepare.army.clone()),
        Some(mine.clone())
    );

    // The creator confirms; the game starts with both armies, shown to everybody.
    let (answer, events) = bring(&mut host, Client::Local, &mine);
    assert!(matches!(answer, Response::Game { .. }), "{answer:?}");
    assert!(
        events
            .iter()
            .any(|(client, event)| *client == GUEST && matches!(event, Event::Game { .. }))
    );
    assert_eq!(start_of(&mut host, Color::White), placed(&mine, None));
    assert_eq!(start_of(&mut host, Color::Black), placed(&theirs, Some(8)));
    let (start, _) = host.handle_from(GUEST, Request::GameStart);
    assert!(matches!(start, Response::Preview { .. }));
    // Nothing can be brought while the game is played.
    assert!(error_of(bring(&mut host, GUEST, &theirs).0).contains("before a match"));
}

/// Who brings nothing plays the creator's army; without one, the ordinary army.
#[test]
fn bringing_nothing_plays_the_creators_army() {
    let mut host = host();
    let mine = draw(&mut host, &[], 7);
    open(&mut host, "square-8", 1, &mine, true, 0);
    join(&mut host, GUEST);
    bring(&mut host, GUEST, &[]);
    let (answer, _) = bring(&mut host, Client::Local, &mine);
    assert!(matches!(answer, Response::Game { .. }), "{answer:?}");
    assert_eq!(start_of(&mut host, Color::Black), placed(&mine, Some(8)));

    let mut host = self::host();
    let theirs = draw(&mut host, &[], 9);
    let ordinary = start_of_ordinary(&mut host);
    open(&mut host, "square-8", 1, &[], true, 0);
    join(&mut host, GUEST);
    bring(&mut host, GUEST, &theirs);
    let (answer, _) = bring(&mut host, Client::Local, &[]);
    assert!(matches!(answer, Response::Game { .. }), "{answer:?}");
    assert_eq!(start_of(&mut host, Color::White), ordinary);
    assert_eq!(start_of(&mut host, Color::Black), placed(&theirs, Some(8)));
}

fn start_of_ordinary(host: &mut Host) -> Vec<(Square, String)> {
    match host.handle(Request::GetArmyRules {
        mode: "classic".to_string(),
        board: "square-8".to_string(),
        budget: Some(100),
    }) {
        Response::ArmyRules { rules } => placed(&rules.home, None),
        other => panic!("expected the rules, got {other:?}"),
    }
}

/// What one person is told before the game does not depend on the army somebody else brings.
#[test]
fn nobody_sees_an_army_but_their_own_before_the_game() {
    /// What the guest and the creator are told, when the creator brings the army drawn from
    /// `creator` and the guest the one drawn from `guest`.
    fn told(creator: u32, guest: u32) -> (String, String) {
        let mut host = host();
        let mine = draw(&mut host, &[], creator);
        let theirs = draw(&mut host, &[], guest);
        open(&mut host, "square-8", 1, &mine, true, 1);
        let mut to_guest = Vec::new();
        let mut to_creator = Vec::new();
        let mut note = |answer: Response, events: Vec<(Client, Event)>, from: Client| {
            // The token to come back with is drawn at random, and is the guest's own.
            let answer = match answer {
                Response::Joined { room, info, game, .. } => Response::Joined {
                    token: String::new(),
                    room,
                    info,
                    game,
                },
                other => other,
            };
            let answer = format!("{answer:?}");
            if from == GUEST {
                to_guest.push(answer);
            } else {
                to_creator.push(answer);
            }
            for (client, event) in events {
                if client == GUEST {
                    to_guest.push(format!("{event:?}"));
                } else {
                    to_creator.push(format!("{event:?}"));
                }
            }
        };
        let (answer, events) = host.handle_from(GUEST, Request::JoinRoom { name: "Bob".into() });
        note(answer, events, GUEST);
        let (answer, events) = host.handle_from(Client::Local, Request::RoomBan { piece: None });
        note(answer, events, Client::Local);
        let (answer, events) = host.handle_from(GUEST, Request::RoomBan { piece: None });
        note(answer, events, GUEST);
        let (answer, events) = bring(&mut host, GUEST, &theirs);
        note(answer, events, GUEST);
        (to_guest.join("\n"), to_creator.join("\n"))
    }
    let (guest, creator) = told(11, 50);
    let (other_creator_army, _) = told(12, 50);
    let (_, other_guest_army) = told(11, 51);
    assert!(guest.contains("Joined") && creator.contains("ready: true"));
    assert_eq!(
        guest, other_creator_army,
        "the guest learns nothing of the creator's army"
    );
    assert_eq!(
        creator, other_guest_army,
        "the creator learns nothing of the guest's army"
    );
}

#[test]
fn pieces_are_banned_in_turns_and_a_banned_piece_must_go() {
    let mut host = host();
    let mine = draw(&mut host, &[], 3);
    let dear = mine
        .iter()
        .find(|slot| !["king", "pawn"].contains(&slot.piece.as_str()))
        .map(|slot| slot.piece.clone())
        .expect("the army has a piece to ban");
    let room = open(&mut host, "square-8", 1, &mine, true, 2);
    assert!(room.prepare.as_ref().is_some_and(|prepare| !prepare.drafting));
    // Too many bans for the room, or bans decided beforehand, are refused.
    let too_many = host.handle(Request::OpenRoom {
        variant: String::new(),
        mode: Some("classic".to_string()),
        board: Some("square-8".to_string()),
        color: None,
        clock: None,
        name: "Ann".to_string(),
        bot: None,
        level: None,
        guests: None,
        prepare: None,
        series: false,
        own_armies: false,
        ban_turns: Some(6),
        odds: None,
    });
    assert!(error_of(too_many).contains("at most"));
    open(&mut host, "square-8", 1, &mine, true, 2);

    let room = join(&mut host, GUEST);
    assert_eq!(
        room.prepare.as_ref().and_then(|prepare| prepare.banning),
        Some(Color::White)
    );
    assert!(error_of(ban(&mut host, GUEST, Some("queen"))).contains("not your turn"));
    assert!(error_of(bring(&mut host, GUEST, &[]).0).contains("bans are not done"));
    assert!(error_of(ban(&mut host, Client::Local, Some("king"))).contains("cannot be banned"));
    let room = room_of(ban(&mut host, Client::Local, Some(&dear)));
    let prepare = room.prepare.clone().expect("the draft");
    assert_eq!(
        (prepare.bans.clone(), prepare.banning),
        (vec![Some(dear.clone())], Some(Color::Black))
    );
    assert!(error_of(ban(&mut host, GUEST, Some(&dear))).contains("twice"));
    room_of(ban(&mut host, GUEST, None));
    room_of(ban(&mut host, Client::Local, Some("queen")));
    let room = room_of(ban(&mut host, GUEST, Some("rook")));
    let prepare = room.prepare.clone().expect("the draft");
    assert_eq!(
        prepare.bans,
        [
            Some(dear.clone()),
            None,
            Some("queen".to_string()),
            Some("rook".to_string())
        ]
    );
    assert!(prepare.banning.is_none() && prepare.drafting);
    assert!(error_of(ban(&mut host, Client::Local, None)).contains("nobody bans"));

    // The creator's army has a banned piece: it must change before the game starts.
    let bans: Vec<String> = prepare.bans.iter().flatten().cloned().collect();
    assert!(error_of(bring(&mut host, Client::Local, &mine).0).contains(&dear));
    let theirs = draw(&mut host, &bans, 5);
    bring(&mut host, GUEST, &theirs);
    let changed = draw(&mut host, &bans, 6);
    let (answer, _) = bring(&mut host, Client::Local, &changed);
    assert!(matches!(answer, Response::Game { .. }), "{answer:?}");
    assert_eq!(start_of(&mut host, Color::White), placed(&changed, None));
    assert_eq!(start_of(&mut host, Color::Black), placed(&theirs, Some(8)));

    // A rematch is a new match: the bans start over, and the colours are swapped.
    host.handle_from(GUEST, Request::Resign);
    host.handle(Request::Rematch);
    let room = room_of(host.handle_from(GUEST, Request::Rematch).0);
    let prepare = room.prepare.clone().expect("the draft");
    assert!(prepare.drafting && prepare.bans.is_empty());
    assert_eq!((room.color, prepare.banning), (Color::White, Some(Color::White)));
    assert_eq!(ready(&room), [false, false]);
    assert!(room.people.iter().all(|person| !person.rematch));
}

/// In a room where the guests play the creator's army, only the creator confirms it.
#[test]
fn without_armies_of_their_own_the_guests_only_ban() {
    let mut host = host();
    let mine = draw(&mut host, &[], 3);
    open(&mut host, "square-8", 1, &mine, false, 1);
    let room = join(&mut host, GUEST);
    assert_eq!(ready(&room), [false, true]);
    ban(&mut host, Client::Local, Some("queen"));
    ban(&mut host, GUEST, Some("rook"));
    assert!(error_of(bring(&mut host, GUEST, &[]).0).contains("creator's army"));
    let army: Vec<ArmySlot> = mine
        .iter()
        .filter(|slot| slot.piece != "queen" && slot.piece != "rook")
        .cloned()
        .collect();
    let (answer, _) = bring(&mut host, Client::Local, &army);
    assert!(matches!(answer, Response::Game { .. }), "{answer:?}");
    assert_eq!(start_of(&mut host, Color::Black), placed(&army, Some(8)));
}

/// With more players than people, the bots ban on their turns at once.
#[test]
fn the_bots_of_a_room_ban_on_their_turns() {
    let mut host = host();
    let room = open(&mut host, "cross-14-3", 1, &[], false, 2);
    assert_eq!(room.free, 1);
    let room = join(&mut host, GUEST);
    let prepare = room.prepare.clone().expect("the draft");
    assert_eq!(prepare.banning, Some(Color::White));
    room_of(ban(&mut host, Client::Local, None));
    let room = room_of(ban(&mut host, GUEST, None));
    // The bot has banned after the guest, and it is the creator's turn again.
    let prepare = room.prepare.clone().expect("the draft");
    assert_eq!(prepare.bans.len(), 3);
    assert!(prepare.bans[2].is_some(), "the bot bans a piece");
    assert_eq!(prepare.banning, Some(Color::White));
    room_of(ban(&mut host, Client::Local, None));
    // The bot's second ban comes right after the guest's; then the creator confirms.
    let room = room_of(ban(&mut host, GUEST, None));
    let prepare = room.prepare.clone().expect("the draft");
    assert_eq!(prepare.bans.len(), 6);
    assert!(prepare.banning.is_none());
    let (answer, _) = bring(&mut host, Client::Local, &[]);
    assert!(matches!(answer, Response::Game { .. }), "{answer:?}");
}

/// Somebody leaving the draft ends it; it starts over when the seat is taken again.
#[test]
fn leaving_during_the_draft_starts_it_over() {
    let mut host = host();
    open(&mut host, "square-8", 1, &[], true, 1);
    join(&mut host, GUEST);
    ban(&mut host, Client::Local, Some("queen"));
    let (_, events) = host.handle_from(GUEST, Request::LeaveRoom);
    let told = events
        .iter()
        .find_map(|(client, event)| match (client, event) {
            (Client::Local, Event::Room { room }) => Some(room.clone()),
            _ => None,
        })
        .expect("the creator is told");
    let prepare = told.prepare.expect("the draft");
    assert!(!prepare.drafting && prepare.bans.is_empty() && told.free == 1);
    assert!(error_of(ban(&mut host, Client::Local, Some("rook"))).contains("nobody bans"));
    let room = join(&mut host, Client::Peer(2));
    let prepare = room.prepare.clone().expect("the draft");
    assert!(prepare.drafting && prepare.bans.is_empty());
}

/// Armies that cannot start together are refused, and everybody confirms again.
#[test]
fn armies_that_clash_at_the_start_are_chosen_again() {
    let mut host = host();
    let rules = match host.handle(Request::GetArmyRules {
        mode: "classic".to_string(),
        board: "square-8".to_string(),
        budget: Some(100),
    }) {
        Response::ArmyRules { rules } => rules,
        other => panic!("expected the rules, got {other:?}"),
    };
    let king = rules
        .home
        .iter()
        .find(|slot| slot.piece == "king")
        .map(|slot| slot.square)
        .expect("a king");
    let slot = |square: Square, piece: &str| ArmySlot {
        square,
        piece: piece.to_string(),
    };
    let alone = vec![slot(king, "king")];
    // A piece in front of the king that takes a lone king across the board at once.
    let reaching = rules
        .pool
        .iter()
        .filter(|piece| piece.cost <= rules.front_cost)
        .map(|piece| {
            vec![
                slot(king, "king"),
                slot(Square::new(king.file, king.rank + 1), &piece.id),
            ]
        })
        .find(|army| {
            let prepare = Preparation {
                armies: vec![
                    BroughtArmy {
                        color: Color::White,
                        army: army.clone(),
                    },
                    BroughtArmy {
                        color: Color::Black,
                        army: alone.clone(),
                    },
                ],
                ..Preparation::default()
            };
            let preview = host.handle(Request::PreviewGame {
                mode: "classic".to_string(),
                board: "square-8".to_string(),
                seed: 0,
                prepare: Some(prepare),
            });
            matches!(preview, Response::Error { .. })
        })
        .expect("some piece reaches across the board");
    open(&mut host, "square-8", 1, &[], true, 0);
    join(&mut host, GUEST);
    room_of(bring(&mut host, GUEST, &alone).0);
    let room = room_of(bring(&mut host, Client::Local, &reaching).0);
    let prepare = room.prepare.clone().expect("the draft");
    assert!(prepare.drafting && prepare.problem.is_some(), "{prepare:?}");
    assert_eq!(ready(&room), [false, false]);
    bring(&mut host, GUEST, &[]);
    let (answer, _) = bring(&mut host, Client::Local, &[]);
    assert!(matches!(answer, Response::Game { .. }), "{answer:?}");
}

#[test]
fn a_commander_room_opens_without_a_draft() {
    let mut host = host();
    let room = room_of(host.handle(Request::OpenRoom {
        variant: String::new(),
        mode: Some("classic".to_string()),
        board: Some("commander".to_string()),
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
    }));
    assert!(room.prepare.is_none());
}

/// Roadmap 33: on the board of Cờ Tư Lệnh the players ban its pieces and bring armies of them.
#[test]
fn the_commander_board_drafts_its_own_pieces() {
    let mut host = host();
    let own = |host: &mut Host, bans: &[String], seed: u32| match host.handle(Request::DrawArmy {
        mode: "classic".to_string(),
        board: "commander".to_string(),
        budget: Some(100),
        bans: bans.to_vec(),
        seed,
    }) {
        Response::Army { army } => army,
        other => panic!("expected an army, got {other:?}"),
    };
    open(&mut host, "commander", 1, &[], true, 1);
    let room = join(&mut host, GUEST);
    let prepare = room.prepare.as_ref().expect("the room drafts");
    assert_eq!(prepare.banning, Some(Color::White));
    // A piece of another game that cannot fight here is no piece of this board (roadmap 37).
    assert!(!error_of(ban(&mut host, Client::Local, Some("chameleon"))).is_empty());
    room_of(ban(&mut host, Client::Local, Some("tank")));
    room_of(ban(&mut host, GUEST, Some("navy")));
    let bans = vec!["tank".to_string(), "navy".to_string()];
    let mine = own(&mut host, &bans, 3);
    let theirs = own(&mut host, &bans, 4);
    for army in [&mine, &theirs] {
        assert!(
            army.iter().all(|slot| slot.piece != "tank" && slot.piece != "navy"),
            "{army:?}"
        );
    }
    // An army with a banned piece must go.
    let mut banned = theirs.clone();
    let slot = banned
        .iter_mut()
        .find(|slot| slot.piece != "commander")
        .expect("a soldier");
    slot.piece = "tank".to_string();
    assert!(error_of(bring(&mut host, GUEST, &banned).0).contains("tank"));
    bring(&mut host, GUEST, &theirs);
    let (answer, _) = bring(&mut host, Client::Local, &mine);
    assert!(matches!(answer, Response::Game { .. }), "{answer:?}");
    for color in [Color::White, Color::Black] {
        let pieces = start_of(&mut host, color);
        assert!(pieces.iter().any(|(_, kind)| kind == "commander"), "{pieces:?}");
        assert!(
            pieces.iter().all(|(_, kind)| kind != "tank" && kind != "navy"),
            "{pieces:?}"
        );
    }
}

/// Roadmap 39: two people ban the pieces of a hexagon in turns and bring an army each.
#[test]
fn two_armies_meet_on_a_hexagon() {
    let mut host = host();
    let own = |host: &mut Host, bans: &[String], seed: u32| match host.handle(Request::DrawArmy {
        mode: "classic".to_string(),
        board: "hex-11".to_string(),
        budget: Some(100),
        bans: bans.to_vec(),
        seed,
    }) {
        Response::Army { army } => army,
        other => panic!("expected an army, got {other:?}"),
    };
    open(&mut host, "hex-11", 1, &[], true, 1);
    let room = join(&mut host, GUEST);
    assert_eq!(room.prepare.expect("the room drafts").banning, Some(Color::White));
    room_of(ban(&mut host, Client::Local, Some("hex_queen")));
    room_of(ban(&mut host, GUEST, Some("hex_rook")));
    let bans = vec!["hex_queen".to_string(), "hex_rook".to_string()];
    let (first, second) = (own(&mut host, &bans, 3), own(&mut host, &bans, 4));
    let refused = own(&mut host, &[], 3);
    if refused.iter().any(|slot| bans.contains(&slot.piece)) {
        error_of(bring(&mut host, GUEST, &refused).0);
    }
    bring(&mut host, GUEST, &second);
    let (answer, _) = bring(&mut host, Client::Local, &first);
    assert!(matches!(answer, Response::Game { .. }), "{answer:?}");
    let (white, black) = (start_of(&mut host, Color::White), start_of(&mut host, Color::Black));
    assert_eq!(white, placed(&first, None));
    assert_eq!(black.len(), second.len());
    assert!(white.iter().chain(&black).all(|(_, kind)| !bans.contains(kind)));
}

/// Roadmap 35: three people on the board of the Three Kingdoms ban its pieces in turns and bring an
/// army each. The game is saved with those armies.
#[test]
fn three_armies_meet_on_the_board_of_the_three_kingdoms() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("room-prepare")
        .join(format!("kingdoms-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut host = host().with_saves(dir);
    let own = |host: &mut Host, bans: &[String], seed: u32| match host.handle(Request::DrawArmy {
        mode: "classic".to_string(),
        board: "kingdoms".to_string(),
        budget: Some(100),
        bans: bans.to_vec(),
        seed,
    }) {
        Response::Army { army } => army,
        other => panic!("expected an army, got {other:?}"),
    };
    let kinds = |army: &[(Square, String)]| {
        let mut kinds: Vec<String> = army.iter().map(|(_, kind)| kind.clone()).collect();
        kinds.sort();
        kinds
    };
    let third = Client::Peer(2);
    open(&mut host, "kingdoms", 2, &[], true, 1);
    join(&mut host, GUEST);
    let room = join(&mut host, third);
    assert_eq!(room.prepare.expect("the room drafts").banning, Some(Color::White));
    let dear: Vec<String> = kinds(&placed(&own(&mut host, &[], 1), None));
    let banned = dear
        .iter()
        .find(|kind| !["king", "general", "pawn", "soldier"].contains(&kind.as_str()))
        .expect("an officer")
        .clone();
    room_of(ban(&mut host, Client::Local, Some(&banned)));
    room_of(ban(&mut host, GUEST, None));
    room_of(ban(&mut host, third, None));
    let bans = vec![banned.clone()];
    let armies: Vec<Vec<ArmySlot>> = (3..6).map(|seed| own(&mut host, &bans, seed)).collect();
    bring(&mut host, GUEST, &armies[1]);
    bring(&mut host, third, &armies[2]);
    let (answer, _) = bring(&mut host, Client::Local, &armies[0]);
    assert!(
        matches!(answer, Response::Game { .. }),
        "three armies start the game, got {answer:?}"
    );
    let colors = [Color::White, Color::Black, Color::Red];
    let starts: Vec<_> = colors.iter().map(|&color| start_of(&mut host, color)).collect();
    for (army, start) in armies.iter().zip(&starts) {
        assert_eq!(kinds(&placed(army, None)), kinds(start));
        assert!(start.iter().all(|(_, kind)| *kind != banned));
    }
    let Response::Saved { save } = host.handle(Request::SaveGame { name: String::new() }) else {
        panic!("the creator saves the game");
    };
    room_of(host.handle(Request::ResumeRoom {
        file: save.file,
        name: "Ann".to_string(),
    }));
    for peer in [4, 5] {
        let (answer, _) = host.handle_from(Client::Peer(peer), Request::JoinRoom { name: "Bob".into() });
        assert!(matches!(answer, Response::Joined { .. }), "{answer:?}");
    }
    let again: Vec<_> = colors.iter().map(|&color| start_of(&mut host, color)).collect();
    assert_eq!(again, starts);
}
