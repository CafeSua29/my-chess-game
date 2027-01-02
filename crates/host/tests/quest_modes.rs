//! Roadmap 60 on the host: a run is begun at a level and with perks, a stake is raised with a
//! request, and where the army fights by itself the battle is a game of bots the player watches.

use std::path::Path;

use chess_core::Color;
use chess_data::Catalog;
use chess_host::Host;
use chess_host::protocol::{Request, Response, Snapshot};
use chess_quest::{Action, QuestView, StageView};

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

fn run_of(response: Response) -> QuestView {
    match response {
        Response::Quest { quest } => *quest.expect("a run is in progress"),
        other => panic!("expected the run, got {other:?}"),
    }
}

fn snapshot(response: Response) -> Snapshot {
    match response {
        Response::View { game } | Response::Game { game, .. } => game,
        other => panic!("expected a view, got {other:?}"),
    }
}

fn begin(mode: &str, level: u8, perks: &[&str]) -> Request {
    Request::QuestBegin {
        mode: mode.to_string(),
        warband: "guard".to_string(),
        seed: 12,
        endless: false,
        level,
        perks: perks.iter().map(|perk| perk.to_string()).collect(),
    }
}

/// Walks on, taking nothing, until the run stands before a battle.
fn to_battle(host: &mut Host) -> QuestView {
    let mut run = run_of(host.handle(Request::QuestState));
    for _ in 0..20 {
        let action = match &run.stage {
            StageView::Battle { .. } => return run,
            StageView::Path => Action::Go {
                node: u32::from(run.reachable[0]),
            },
            _ => Action::Next,
        };
        run = run_of(host.handle(Request::QuestAct { action }));
    }
    panic!("no battle on the way: {:?}", run.stage);
}

#[test]
fn a_run_is_begun_at_a_level_and_with_perks() {
    let mut host = host();
    let run = run_of(host.handle(begin("tower", 2, &["nest_egg", "iron_will"])));
    assert_eq!((run.level, run.curses.len(), run.perks.len()), (2, 2, 2));
    assert!(run.heat > 0);
    assert_eq!(run.max_lives, 4);
    assert_eq!(run.shards, 0, "shards are counted when the run is over");

    // A request the run refuses leaves the one in progress alone.
    assert!(error_of(host.handle(begin("tower", 0, &["no_such_perk"]))).contains("unknown perk"));
    assert!(error_of(host.handle(begin("tower", 200, &[]))).contains("no level"));
    assert!(error_of(host.handle(begin("weekly", 1, &[]))).contains("neither a level nor perks"));
    assert!(error_of(host.handle(begin("daily", 0, &["nest_egg"]))).contains("neither a level nor perks"));
    assert_eq!(run_of(host.handle(Request::QuestState)), run);

    // Without them a request is the one of every version before.
    let lines =
        host.handle_line(r#"{"id":3,"req":{"type":"QuestBegin","mode":"weekly","warband":"guard","seed":202701}}"#);
    assert!(lines[0].contains(r#""curses":[""#), "{}", lines[0]);
    host.handle(Request::QuestAbandon);
    let over = run_of(host.handle(Request::QuestState));
    assert_eq!(
        over.stage,
        StageView::Over {
            won: false,
            continues: false
        }
    );
    assert_eq!(over.shards, over.score / 10);
}

#[test]
fn a_stake_is_raised_with_a_request() {
    let mut host = host();
    run_of(host.handle(begin("gamble", 0, &[])));
    let run = to_battle(&mut host);
    assert!(matches!(
        run.stage,
        StageView::Battle {
            stake: 0,
            raises: true,
            ..
        }
    ));
    let lines = host.handle_line(r#"{"id":4,"req":{"type":"QuestAct","action":{"kind":"raise"}}}"#);
    assert!(lines[0].contains(r#""stake":1"#), "{}", lines[0]);
    let run = run_of(host.handle(Request::QuestAct { action: Action::Raise }));
    assert!(matches!(
        run.stage,
        StageView::Battle {
            stake: 2,
            raises: false,
            ..
        }
    ));
    assert!(error_of(host.handle(Request::QuestAct { action: Action::Raise })).contains("stake"));
    // Not once the game is on.
    run_of(host.handle(begin("gamble", 0, &[])));
    to_battle(&mut host);
    snapshot(host.handle(Request::QuestFight));
    assert!(matches!(
        host.handle(Request::QuestAct { action: Action::Raise }),
        Response::Error { .. }
    ));
}

#[test]
fn an_army_that_fights_by_itself_is_watched_to_the_end() {
    let mut host = host();
    let run = run_of(host.handle(begin("auto", 0, &[])));
    assert!(run.auto);
    to_battle(&mut host);
    let mut game = snapshot(host.handle(Request::QuestFight));
    assert!(
        game.players.iter().all(|player| !player.you),
        "nobody sits at the board"
    );
    assert_eq!(game.view.perspective, Color::White);
    assert!(game.view.legal_moves.is_empty());
    assert_eq!(game.view.ply, 0, "the bots wait to be asked");

    // The other side keeps what it hides; the player gives no move and takes none back.
    assert!(error_of(host.handle(Request::TakeSeat { color: Color::Black })).contains("side of the player"));
    assert!(matches!(host.handle(Request::Hint), Response::Error { .. }));
    assert!(matches!(host.handle(Request::Takeback), Response::Error { .. }));
    assert!(matches!(host.handle(Request::Resign), Response::Error { .. }));

    let mut turns = 0;
    while game.view.outcome.is_none() {
        let before = game.view.ply;
        game = snapshot(host.handle(Request::PlayBots));
        assert_eq!(game.view.perspective, Color::White);
        assert!(game.view.legal_moves.is_empty());
        assert!(
            game.view.outcome.is_some() || game.view.ply > before,
            "a turn is played"
        );
        turns += 1;
        assert!(turns < 1000, "the battle ends");
    }
    // The run was told how it went.
    let after = run_of(host.handle(Request::QuestState));
    assert!(
        !matches!(after.stage, StageView::Battle { started: true, .. }),
        "{:?}",
        after.stage
    );
    assert!(after.stats.battles == 1 || after.lives < after.max_lives || matches!(after.stage, StageView::Path));
}

#[test]
fn a_battle_left_in_the_middle_of_its_bots_goes_on() {
    let mut host = host();
    run_of(host.handle(begin("auto", 0, &[])));
    to_battle(&mut host);
    snapshot(host.handle(Request::QuestFight));
    let mut game = snapshot(host.handle(Request::PlayBots));
    for _ in 0..5 {
        game = snapshot(host.handle(Request::PlayBots));
    }
    if game.view.outcome.is_some() {
        return;
    }
    // Another game, then back: the moves played are the ones of the run.
    let resumed = snapshot(host.handle(Request::QuestFight));
    assert_eq!(resumed.view.ply, game.view.ply);
    assert_eq!(resumed.view.cells, game.view.cells);
    assert!(resumed.players.iter().all(|player| !player.you));
}
