//! Developer tools for Fog Chess.

mod appraise;
mod finds;
mod puzzles;
mod render;
mod tiers;

use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use chess_brain::arena::{GameRecord, performance, play_match, play_match_from};
use chess_brain::search::Limits;
use chess_brain::{AlphaBetaBrain, Brain};
use chess_core::{
    Access, Color, Copies, GameState, Move, Outcome, PieceKind, PlayerView, Square, Variant, VariantInfo, ViewCell,
    WinCondition, perft,
};
use chess_data::Catalog;
use chess_fsf::{Budget, FSF_DESCRIPTION, FSF_ID, FsfBrain, FsfSetup, RATINGS, fsf_variant};
use chess_host::Host;
use chess_host::protocol::{Request, Response};
use chess_pikafish::{PIKAFISH_DESCRIPTION, PIKAFISH_ID, PikafishBrain, PikafishSetup, Strength, pikafish_level};
use chess_stockfish::{STOCKFISH_DESCRIPTION, STOCKFISH_ID, StockfishBrain, StockfishSetup, stockfish_level};
use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = "chess-cli", version, about = "Developer tools for Fog Chess")]
struct Cli {
    /// Data directory (default: CHESS_DATA_DIR, then the nearest data/ folder).
    #[arg(long, global = true, value_name = "DIR")]
    data: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Lists the variants and the bots.
    List,
    /// Shows a variant: its pieces and starting position.
    Show {
        /// Variant id.
        variant: String,
    },
    /// Plays against a bot in text mode. You only see what your side sees.
    Play {
        #[arg(long, default_value = "fog")]
        variant: String,
        /// Side you play.
        #[arg(long = "as", value_enum, default_value_t = Side::White)]
        side: Side,
        #[arg(long, default_value = "greedy")]
        bot: String,
        #[arg(long, default_value_t = 1)]
        seed: u32,
    },
    /// Plays bot A against bot B, swapping colours every game. `fsf` is Fairy-Stockfish, `pikafish`
    /// Pikafish (xiangqi only), `stockfish` Stockfish (chess only).
    Selfplay {
        #[arg(long, default_value = "fog")]
        variant: String,
        #[arg(long)]
        a: String,
        #[arg(long)]
        b: String,
        #[arg(long, default_value_t = 100)]
        games: u32,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Prints one line per game.
        #[arg(long)]
        verbose: bool,
        /// Thinking time of the alphabeta and fsf bots, in milliseconds (default: what players get).
        #[arg(long)]
        movetime: Option<u64>,
        /// Node limit of the alphabeta bot instead of a time limit: games become reproducible.
        #[arg(long)]
        nodes: Option<u64>,
        /// Node limit of bot B when it is not that of --nodes: shows what so much more or less speed
        /// is worth.
        #[arg(long)]
        nodes_b: Option<u64>,
        /// Node limit of the fsf bot instead of a time limit.
        #[arg(long)]
        fsf_nodes: Option<u64>,
        /// Difficulty level (1..=5) of bot A when it has levels (alphabeta, fsf); overrides the
        /// limits above for that bot.
        #[arg(long)]
        level_a: Option<u32>,
        /// Difficulty level of bot B, as --level-a.
        #[arg(long)]
        level_b: Option<u32>,
        /// Draws the first moves of each game at random, each opening once with A in every seat:
        /// without it, bots held to a node limit play nearly the same few games.
        #[arg(long, default_value_t = 0)]
        opening: u32,
    },
    /// Measures the Elo of a bot: games against Fairy-Stockfish held to a rating (`UCI_Elo`), each
    /// at the rating the games before suggest. Run it on a machine that does nothing else.
    Elo {
        #[arg(long, default_value = "standard")]
        variant: String,
        #[arg(long)]
        bot: String,
        /// Difficulty level (1..=5) when the bot has levels.
        #[arg(long)]
        level: Option<u32>,
        #[arg(long, default_value_t = 100)]
        games: u32,
        /// Rating of the first opponent.
        #[arg(long, default_value_t = 1200)]
        start: u32,
        /// Thinking time of the opponent, in milliseconds.
        #[arg(long, default_value_t = 100)]
        movetime: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Prints one line per game.
        #[arg(long)]
        verbose: bool,
    },
    /// Which variants Fairy-Stockfish can play and why not; with --variant, its variants.ini section.
    Fsf {
        #[arg(long)]
        variant: Option<String>,
    },
    /// Makes puzzles (roadmap 28) out of games the bot plays against itself, and prints the file
    /// for data/puzzles/.
    Puzzles {
        #[arg(long, default_value = "standard")]
        variant: String,
        /// How many puzzles to collect, about as many of each length.
        #[arg(long, default_value_t = 60)]
        count: usize,
        /// Longest win, in moves of the solver.
        #[arg(long, default_value_t = 3)]
        moves: u32,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Stops after this many seconds with what there is.
        #[arg(long, default_value_t = 60)]
        seconds: u64,
        /// Games played at the same time.
        #[arg(long, default_value_t = 2)]
        threads: usize,
        /// Takes the positions from the games shipped with the app (data/games/<variant>) instead of
        /// playing games; `--seed` is not used then.
        #[arg(long)]
        games: bool,
    },
    /// Prints a file of data/puzzles with the named mates of xiangqi written again as themes
    /// (roadmap 49).
    Retag { file: PathBuf },
    /// Has Pikafish make exercises of xiangqi (roadmap 47), and prints the file for data/puzzles/
    /// (gains) or data/endgames/ (endgames).
    Finds {
        #[arg(long)]
        kind: FindKind,
        /// How many puzzles, or how many endings of each theme.
        #[arg(long, default_value_t = 60)]
        count: usize,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Stops after this many seconds with what there is.
        #[arg(long, default_value_t = 60)]
        seconds: u64,
        /// Engines running at the same time.
        #[arg(long, default_value_t = 4)]
        threads: usize,
    },
    /// Measures what pieces are worth in an army (roadmap 28): the search plays the ordinary army
    /// against the same one with two of its pieces swapped for the piece. One line per piece.
    Appraise {
        /// Piece ids, comma separated (default: every piece an army may have).
        #[arg(long, value_delimiter = ',')]
        pieces: Vec<String>,
        /// The piece they are swapped for: knight, rook or queen (default: the closest in cost).
        #[arg(long)]
        place: Option<String>,
        /// Most games per piece.
        #[arg(long, default_value_t = 24)]
        games: u32,
        /// Positions the search looks at for a move.
        #[arg(long, default_value_t = 1500)]
        nodes: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Pieces measured at the same time.
        #[arg(long, default_value_t = 2)]
        threads: usize,
    },
    /// Measures what the tiers of races and classes are worth (roadmaps 52 and 56): an army plays
    /// itself, and only one side gets the bonuses. One line per tier.
    Tiers {
        /// Races and classes, comma separated (default: all of them).
        #[arg(long, value_delimiter = ',')]
        traits: Vec<String>,
        /// The army and rules, such as `custom+fog` for the pieces that need fog.
        #[arg(long, default_value = "custom")]
        mode: String,
        #[arg(long, default_value = "square-8")]
        board: String,
        /// Games per tier.
        #[arg(long, default_value_t = 48)]
        games: u32,
        /// Positions the search looks at for a move.
        #[arg(long, default_value_t = 1500)]
        nodes: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Tiers measured at the same time.
        #[arg(long, default_value_t = 2)]
        threads: usize,
    },
    /// Counts the positions reachable in exactly DEPTH plies.
    Perft {
        #[arg(long, default_value = "open")]
        variant: String,
        #[arg(long, default_value_t = 4)]
        depth: u32,
        /// Start from this FEN position instead of the variant's starting position.
        #[arg(long)]
        fen: Option<String>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Side {
    White,
    Black,
}

impl From<Side> for Color {
    fn from(side: Side) -> Color {
        match side {
            Side::White => Color::White,
            Side::Black => Color::Black,
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), String> {
    let catalog = Catalog::load_default(cli.data.as_deref()).map_err(|error| error.to_string())?;
    match cli.command {
        Command::List => list(&catalog),
        Command::Show { variant } => show(find_variant(&catalog, &variant)?),
        Command::Play {
            variant,
            side,
            bot,
            seed,
        } => return play(catalog, variant, side.into(), bot, seed),
        Command::Selfplay {
            variant,
            a,
            b,
            games,
            seed,
            verbose,
            movetime,
            nodes,
            nodes_b,
            fsf_nodes,
            level_a,
            level_b,
            opening,
        } => {
            for level in [level_a, level_b].into_iter().flatten() {
                if !(1..=chess_brain::LEVELS).contains(&level) {
                    return Err(format!("levels go from 1 to {}", chess_brain::LEVELS));
                }
            }
            let limits = [nodes, nodes_b.or(nodes)].map(|nodes| match (nodes, movetime) {
                (Some(nodes), _) => Some(Limits::nodes(nodes)),
                (None, Some(ms)) => Some(Limits::time(Duration::from_millis(ms))),
                (None, None) => None,
            });
            let budget = match (fsf_nodes, movetime) {
                (Some(nodes), _) => Budget::Nodes(nodes),
                (None, Some(ms)) => Budget::Time(Duration::from_millis(ms)),
                (None, None) => Budget::Time(chess_brain::PLAYER_TIME),
            };
            let variant = find_variant(&catalog, &variant)?;
            let bots = [(a.as_str(), level_a), (b.as_str(), level_b)];
            return selfplay(variant, bots, (games, opening), seed, verbose, limits, budget);
        }
        Command::Elo {
            variant,
            bot,
            level,
            games,
            start,
            movetime,
            seed,
            verbose,
        } => {
            let variant = find_variant(&catalog, &variant)?;
            let time = Duration::from_millis(movetime);
            return measure_elo(variant, (&bot, level), games, start, time, seed, verbose);
        }
        Command::Puzzles {
            variant,
            count,
            moves,
            seed,
            seconds,
            threads,
            games,
        } => {
            let wanted = puzzles::Wanted {
                count,
                moves,
                seed,
                time: Duration::from_secs(seconds),
                threads,
            };
            if games {
                print!("{}", puzzles::mine(catalog, &variant, &wanted)?);
            } else {
                print!("{}", puzzles::make(find_variant(&catalog, &variant)?, &wanted));
            }
        }
        Command::Retag { file } => {
            let text = std::fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?;
            print!("{}", puzzles::retag(find_variant(&catalog, "xiangqi")?, &text)?);
        }
        Command::Finds {
            kind,
            count,
            seed,
            seconds,
            threads,
        } => {
            let wanted = finds::Wanted {
                count,
                seed,
                time: Duration::from_secs(seconds),
                threads,
            };
            let variant = find_variant(&catalog, "xiangqi")?;
            let setup = pikafish_setup()?;
            let file = match kind {
                FindKind::Gains => finds::gains(variant, &setup, &wanted)?,
                FindKind::Endgames => finds::endgames(variant, &setup, &wanted)?,
            };
            print!("{file}");
        }
        Command::Appraise {
            pieces,
            place,
            games,
            nodes,
            seed,
            threads,
        } => {
            let wanted = appraise::Wanted {
                pieces,
                place,
                games,
                nodes,
                seed,
                threads,
            };
            return appraise::run(&catalog, &wanted);
        }
        Command::Tiers {
            traits,
            mode,
            board,
            games,
            nodes,
            seed,
            threads,
        } => {
            let wanted = tiers::Wanted {
                traits,
                mode,
                board,
                games,
                nodes,
                seed,
                threads,
            };
            return tiers::run(&catalog, &wanted);
        }
        Command::Fsf { variant } => return fsf_report(&catalog, variant.as_deref()),
        Command::Perft { variant, depth, fen } => {
            return run_perft(find_variant(&catalog, &variant)?, depth, fen.as_deref());
        }
    }
    Ok(())
}

fn find_variant<'a>(catalog: &'a Catalog, id: &str) -> Result<&'a Variant, String> {
    catalog.variant(id).ok_or_else(|| {
        let known: Vec<&str> = catalog.variants().iter().map(|variant| variant.id.as_str()).collect();
        format!("unknown variant '{id}' (available: {})", known.join(", "))
    })
}

fn list(catalog: &Catalog) {
    println!("Variants ({}):", catalog.dir().display());
    for variant in catalog.variants() {
        let mut traits = vec![if variant.fog { "fog" } else { "no fog" }];
        if variant.ambush.is_some() {
            traits.push("ambush");
        }
        if variant.has_map() {
            traits.push("map");
        }
        println!(
            "  {:<12} {:>2}x{:<2} {}: {}",
            variant.id,
            variant.width,
            variant.height,
            traits.join(", "),
            variant.name
        );
    }
    println!("Bots:");
    for (id, description) in chess_brain::AVAILABLE {
        println!("  {id:<12} {description}");
    }
    match chess_fsf::find_binary() {
        Some(path) => println!("  {FSF_ID:<12} {FSF_DESCRIPTION} ({})", path.display()),
        None => println!("  {FSF_ID:<12} (not installed: npm run setup downloads Fairy-Stockfish)"),
    }
    match chess_pikafish::find_binary() {
        Some(path) => println!("  {PIKAFISH_ID:<12} {PIKAFISH_DESCRIPTION} ({})", path.display()),
        None => println!("  {PIKAFISH_ID:<12} (not installed: npm run setup:pikafish downloads Pikafish)"),
    }
    match chess_stockfish::find_binary() {
        Some(path) => println!("  {STOCKFISH_ID:<12} {STOCKFISH_DESCRIPTION} ({})", path.display()),
        None => println!("  {STOCKFISH_ID:<12} (not installed: npm run setup:stockfish downloads Stockfish)"),
    }
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum FindKind {
    Gains,
    Endgames,
}

/// Pikafish, where [`chess_pikafish::find_binary`] finds it.
fn pikafish_setup() -> Result<PikafishSetup, String> {
    chess_pikafish::find_binary()
        .map(|binary| PikafishSetup { binary })
        .ok_or_else(|| "Pikafish not found: run npm run setup:pikafish, or set FOG_CHESS_PIKAFISH to the binary".into())
}

/// Stockfish, where [`chess_stockfish::find_binary`] finds it.
fn stockfish_setup() -> Result<StockfishSetup, String> {
    chess_stockfish::find_binary()
        .map(|binary| StockfishSetup { binary })
        .ok_or_else(|| {
            "Stockfish not found: run npm run setup:stockfish, or set FOG_CHESS_STOCKFISH to the binary".into()
        })
}

/// The engine setup for the CLI: the binary found by [`chess_fsf::find_binary`].
fn fsf_setup() -> Result<FsfSetup, String> {
    let binary = chess_fsf::find_binary()
        .ok_or("Fairy-Stockfish not found: run npm run setup, or set FOG_CHESS_FSF to the binary")?;
    Ok(FsfSetup {
        binary,
        work_dir: std::env::temp_dir(),
    })
}

fn fsf_report(catalog: &Catalog, variant: Option<&str>) -> Result<(), String> {
    if let Some(id) = variant {
        let variant = find_variant(catalog, id)?;
        let fsf = fsf_variant(variant).map_err(|reasons| format!("fsf cannot play {id}: {}", reasons.join(" ")))?;
        if fsf.builtin {
            println!(
                "# built into Fairy-Stockfish: setoption name UCI_Variant value {}",
                fsf.name
            );
        }
        print!("{}", fsf.ini);
        return Ok(());
    }
    for variant in catalog.variants() {
        match (fsf_variant(variant), chess_fsf::plays(variant)) {
            (Ok(_), _) => println!("{:<14} yes", variant.id),
            (Err(_), Ok(())) => println!("{:<14} yes, judging what alphabeta guesses in the fog", variant.id),
            (Err(_), Err(reasons)) => println!("{:<14} no: {}", variant.id, reasons.join(" ")),
        }
    }
    Ok(())
}

fn show(variant: &Variant) {
    println!("{} ({})", variant.name, variant.id);
    println!("{}", variant.description);
    println!(
        "board {}x{}, fog: {}, win: {}, draw at ply {}",
        variant.width,
        variant.height,
        if variant.fog { "yes" } else { "no" },
        match variant.win {
            WinCondition::CaptureRoyal => "capture every royal piece",
            WinCondition::Checkmate => "checkmate",
            WinCondition::CaptureAll => "capture every piece",
            WinCondition::LoseAll => "lose every piece, or have no move",
        },
        if variant.max_plies == 0 {
            "never".to_string()
        } else {
            variant.max_plies.to_string()
        }
    );
    println!("\nPieces:");
    for kind in variant.kinds() {
        let royal = if kind.royal { " royal" } else { "" };
        let promotes: Vec<&str> = kind
            .promotes_to
            .iter()
            .map(|id| variant.kind(*id).id.as_str())
            .collect();
        let promotes = if promotes.is_empty() {
            String::new()
        } else {
            format!(" promotes to {}", promotes.join("/"))
        };
        let tags = if kind.tags.is_empty() {
            String::new()
        } else {
            format!(" [{}]", kind.tags.join(", "))
        };
        let traits = traits(variant, kind);
        println!(
            "  {} {:<16} {:<8} value {:>5}{royal}{promotes}{traits}{tags}",
            kind.symbol, kind.id, kind.family, kind.value
        );
    }
    let info = variant.info();
    if info.tiles.len() > 1 {
        println!("\nTiles:");
        for tile in info.tiles.iter().skip(1) {
            let access = |access: Access, tags: &[String]| match access {
                Access::All => "all".to_string(),
                Access::None => "none".to_string(),
                Access::Tags => tags.join("/"),
            };
            let mut effects = String::new();
            if tile.explodes > 0 {
                effects += &format!(", explodes: radius {}", tile.explodes);
            }
            if tile.fatal {
                effects += ", trap: the first piece to stop here is lost";
            }
            if !tile.trodden_to.is_empty() {
                effects += &format!(", becomes {} under the first piece", tile.trodden_to);
            }
            if !tile.crumbles_to.is_empty() {
                effects += &format!(", becomes {} when a piece leaves", tile.crumbles_to);
            }
            println!(
                "  {} {:<8} enter: {}, pass: {}{effects}",
                tile.symbol,
                tile.id,
                access(tile.enter, &tile.enter_tags),
                access(tile.pass, &tile.pass_tags)
            );
        }
    }
    for portal in &info.portals {
        println!("Portal {} <-> {}", portal.a, portal.b);
    }
    if let Some(cycle) = &info.portal_cycle {
        for (index, stop) in cycle.stops.iter().enumerate().skip(1) {
            let ends: Vec<String> = stop
                .iter()
                .map(|portal| format!("{} <-> {}", portal.a, portal.b))
                .collect();
            println!(
                "  from ply {}: {}",
                u32::try_from(index).unwrap_or(0) * cycle.every,
                if ends.is_empty() {
                    "closed".to_string()
                } else {
                    ends.join(", ")
                }
            );
        }
        println!("  and back to the start after {} stops", cycle.stops.len());
    }
    for zone in &info.zones {
        println!(
            "Zone {}: {} squares for each side",
            zone.id,
            zone.squares.first().map_or(0, Vec::len)
        );
    }
    for event in &info.events {
        let when = match event.every {
            0 => format!("at ply {}", event.first),
            every => format!("from ply {}, every {every} plies", event.first),
        };
        let changes: Vec<String> = event
            .set
            .iter()
            .map(|change| format!("{}={}", change.square, info.tiles[usize::from(change.tile)].id))
            .collect();
        println!("Terrain {when}: {}", changes.join(" "));
    }
    println!("\nStarting position:");
    print!("{}", render::board(variant, &variant.initial_board()));
    if let Some(legend) = render::map_legend(&info) {
        println!("Map: {legend}.");
    }
    if !info.lineups.is_empty() {
        println!("\nBefore the game each side sets some pieces out, Black first:");
        for lineup in &info.lineups {
            println!("  *arrange {:<8} {}", lineup.id, lineup.pieces.join(" "));
        }
    }
    let state = GameState::lined_up(variant);
    println!("\n{} opening moves for White.", state.legal_moves(variant).len());
}

/// Text game through the same `Host` the app uses, so only the human's view is ever printed.
fn play(catalog: Catalog, variant: String, human: Color, bot: String, seed: u32) -> Result<(), String> {
    let mut host = Host::new(catalog);
    if bot == FSF_ID {
        host = host.with_fsf(fsf_setup()?);
    } else if bot == PIKAFISH_ID {
        host = host.with_pikafish(vec![pikafish_setup()?.binary]);
    } else if bot == STOCKFISH_ID {
        host = host.with_stockfish(vec![stockfish_setup()?.binary]);
    }
    let (info, mut view) = match host.handle(Request::NewGame {
        variant,
        mode: None,
        board: None,
        human,
        bot,
        seed,
        level: chess_brain::DEFAULT_LEVEL,
        clock: None,
        people: None,
        bots: None,
        prepare: None,
        series: false,
    }) {
        Response::Game { info, game } => (info, game.view),
        Response::Error { message } => return Err(message),
        other => return Err(format!("unexpected reply from the host: {other:?}")),
    };
    println!(
        "{}: you play {human}. Commands: a move like e2e4 or e7e8=queen, moves, resign, quit.",
        info.name
    );
    if info.max_hidden > 0 {
        println!(
            "Ambush: d1d1*ambush hides the piece on d1 (at most {} at a time). Pieces in ambush are listed under the board.",
            info.max_hidden
        );
    }
    if !info.covered.is_empty() {
        println!("Covered pieces are nobody's until they are turned up: c3c3*flip turns up the one on c3.");
    } else if info.facedown {
        println!("Pieces face down move like the letter they show; their first move turns them up.");
    }
    if let [_, _, ..] = info.partners.as_slice() {
        println!("Two teams: White and Red against Black and Blue. What you take goes to your partner's hand.");
    }
    if info.drops.is_some() {
        println!("Drops: e4e4=knight*drop puts a knight from your hand on e4.");
    }
    if !info.lineups.is_empty() {
        println!("Before the first move each side sets some pieces out: `moves` lists the ways.");
    }
    println!("Legend: uppercase = White, lowercase = Black, . = empty, ? = fog.");
    if let Some(legend) = render::map_legend(&info) {
        println!("Map: {legend}. A move names the portal square; the piece comes out on the other end.");
    }
    println!();
    print_position(&info, &view);

    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    while view.outcome.is_none() {
        print!("> ");
        io::stdout().flush().map_err(|error| error.to_string())?;
        // End of input (closed terminal or pipe) ends the session.
        let Some(Ok(line)) = lines.next() else { break };
        let request = match line.trim() {
            "" => continue,
            "quit" | "exit" | "q" => break,
            "moves" => {
                let moves: Vec<String> = view.legal_moves.iter().map(Move::to_string).collect();
                println!("{}", moves.join(" "));
                continue;
            }
            "resign" => Request::Resign,
            text => match Move::parse(text) {
                Ok(mv) => Request::MakeMove { mv, hold_bots: false },
                Err(error) => {
                    println!("{error}");
                    continue;
                }
            },
        };
        match host.handle(request) {
            Response::View { game } => {
                view = game.view;
                print_position(&info, &view);
            }
            Response::Error { message } => println!("{message}"),
            other => return Err(format!("unexpected reply from the host: {other:?}")),
        }
    }
    Ok(())
}

fn print_position(info: &VariantInfo, view: &PlayerView) {
    print!("{}", render::view(info, view));
    if let Some(mv) = &view.opponent_last_move {
        println!("Opponent played {mv}.");
    }
    let in_ambush: Vec<String> = view
        .cells
        .iter()
        .enumerate()
        .filter(|(_, cell)| matches!(cell, ViewCell::Piece { hidden: true, .. }))
        .filter_map(|(index, _)| {
            let width = usize::from(view.width);
            let file = u8::try_from(index % width).ok()?;
            let rank = u8::try_from(index / width).ok()?;
            Some(Square { file, rank }.to_string())
        })
        .collect();
    if !in_ambush.is_empty() {
        println!("In ambush: {}.", in_ambush.join(" "));
    }
    if let Some(collision) = &view.collision {
        println!(
            "Your piece ran into a hidden piece on {} and stopped on {}.",
            collision.blocker, collision.landed
        );
    }
    if let (Some(mv), Some(landing)) = (&view.my_last_move, view.my_last_landing)
        && view.collision.is_none()
        && view.shot_down.is_none()
        && mv.action.is_none()
        && landing != mv.to
    {
        println!(
            "Your piece went through the portal on {} and came out on {landing}.",
            mv.to
        );
    }
    if let Some(square) = view.shot_down {
        println!("Your aircraft was shot down over {square}.");
    }
    if !view.carried.is_empty() {
        let loads: Vec<String> = view
            .carried
            .iter()
            .map(|carried| format!("{} ({})", carried.square, carried.pieces.join(", ")))
            .collect();
        println!("On board: {}.", loads.join(" "));
    }
    if let Some(ply) = view.next_terrain_change
        && view.outcome.is_none()
    {
        println!("The map changes at ply {ply}.");
    }
    if !view.lost.is_empty() {
        let squares: Vec<String> = view.lost.iter().map(ToString::to_string).collect();
        println!("The enemy took your piece(s) on {}.", squares.join(", "));
    }
    if let Some(down) = &view.facedown {
        let squares: Vec<String> = down.squares.iter().map(ToString::to_string).collect();
        println!("Face down: {}.", squares.join(" "));
        for pool in &down.pools {
            println!(
                "Not seen yet of {}: {}.",
                pool.color,
                render::hand(info, &pool.pieces, pool.color)
            );
        }
        for pool in &down.taken {
            println!(
                "You took face down from {}: {}.",
                pool.color,
                render::hand(info, &pool.pieces, pool.color)
            );
        }
    }
    if info.drops.is_some() {
        println!("In your hand: {}.", render::hand(info, &view.hand, view.perspective));
        match &view.opponent_hand {
            Some(hand) => println!(
                "In the opponent's hand: {}.",
                render::hand(info, hand, view.perspective.opposite())
            ),
            // Two teams: everybody's hand is told.
            None if !view.hands.is_empty() => {
                for held in view.hands.iter().filter(|held| held.color != view.perspective) {
                    println!(
                        "In {}'s hand: {}.",
                        held.color,
                        render::hand(info, &held.pieces, held.color)
                    );
                }
            }
            None => println!("The opponent's hand is hidden."),
        }
    }
    if let Some(count) = &view.count {
        println!(
            "{} has {} of {} counted moves left to win.",
            count.color,
            count.limit.saturating_sub(count.count),
            count.limit
        );
    }
    if let Some(continuation) = &view.continuation {
        let square = continuation.square;
        if continuation.chain {
            println!("Your turn is not over: the piece on {square} must jump over and take another piece.");
        } else if continuation.may_stop {
            println!(
                "Your turn is not over: the piece on {square} may move {} more time(s), or type {square}{square}*stop.",
                continuation.moves_left
            );
        } else {
            println!("Your turn is not over: the piece on {square} has just captured and must move once more.");
        }
    }
    match view.outcome {
        Some(outcome) => println!("Game over: {}.", render::outcome(outcome)),
        None if view.in_check => println!("Ply {}, {} to move. Check!", view.ply, view.to_move),
        None => println!("Ply {}, {} to move.", view.ply, view.to_move),
    }
}

#[allow(clippy::too_many_arguments)]
fn selfplay(
    variant: &Variant,
    [(a, level_a), (b, level_b)]: [(&str, Option<u32>); 2],
    (games, opening): (u32, u32),
    seed: u64,
    verbose: bool,
    [limits_a, limits_b]: [Option<Limits>; 2],
    budget: Budget,
) -> Result<(), String> {
    let mut setup = None;
    let mut pikafish = None;
    let mut stockfish = None;
    for id in [a, b] {
        if id == STOCKFISH_ID {
            let found = stockfish_setup()?;
            StockfishBrain::with_level(found.clone(), 0, 1)
                .prepare(variant)
                .map_err(|error| format!("stockfish cannot play {}: {error}", variant.id))?;
            stockfish = Some(found);
        } else if id == PIKAFISH_ID {
            let found = pikafish_setup()?;
            PikafishBrain::with_level(found.clone(), 0, 1)
                .prepare(variant)
                .map_err(|error| format!("pikafish cannot play {}: {error}", variant.id))?;
            pikafish = Some(found);
        } else if id == FSF_ID {
            let found = fsf_setup()?;
            // Fail now rather than in the middle of the match.
            FsfBrain::new(found.clone(), 0)
                .prepare(variant)
                .map_err(|error| format!("fsf cannot play {}: {error}", variant.id))?;
            setup = Some(found);
        } else if chess_brain::create(id, 0).is_none() {
            let mut known: Vec<&str> = chess_brain::AVAILABLE.iter().map(|(id, _)| *id).collect();
            known.extend([FSF_ID, PIKAFISH_ID, STOCKFISH_ID]);
            return Err(format!("unknown bot '{id}' (available: {})", known.join(", ")));
        }
    }
    let make = |id: &str, level: Option<u32>, limits: Option<Limits>, seed: u64| -> Box<dyn Brain> {
        match (id, level, limits, &setup) {
            (FSF_ID, Some(level), _, Some(setup)) => Box::new(FsfBrain::with_level(setup.clone(), seed, level)),
            (FSF_ID, None, _, Some(setup)) => Box::new(FsfBrain::with_budget(setup.clone(), seed, budget)),
            (PIKAFISH_ID, level, _, _) if pikafish.is_some() => {
                let setup = pikafish.clone().expect("it was just looked at");
                let strength = level.map_or(Strength::full(budget), pikafish_level);
                Box::new(PikafishBrain::new(setup, seed, strength))
            }
            (STOCKFISH_ID, level, _, _) if stockfish.is_some() => {
                let setup = stockfish.clone().expect("it was just looked at");
                let strength = level.map_or(chess_stockfish::Strength::full(budget), stockfish_level);
                Box::new(StockfishBrain::new(setup, seed, strength))
            }
            ("alphabeta", Some(level), _, _) => Box::new(AlphaBetaBrain::with_level(seed, level)),
            ("alphabeta", None, Some(limits), _) => Box::new(AlphaBetaBrain::with_limits(seed, limits)),
            _ => chess_brain::create(id, seed).expect("bot ids were checked above"),
        }
    };
    let make_a = |seed: u64| make(a, level_a, limits_a, seed);
    let make_b = |seed: u64| make(b, level_b, limits_b, seed);
    let name = |id: &str, level: Option<u32>| level.map_or_else(|| id.to_string(), |level| format!("{id}@{level}"));
    let (a, b) = (name(a, level_a), name(b, level_b));
    let mut on_game = |record: &GameRecord| {
        if verbose {
            let result = match record.outcome {
                Some(Outcome::Win { winner, .. }) if variant.same_side(winner, record.a_color) => "A wins",
                Some(Outcome::Win { .. }) => "B wins",
                _ => "draw",
            };
            let how = record.outcome.map_or_else(|| "unfinished".to_string(), render::outcome);
            println!(
                "game {:>4}: A={:<5} {result:<6} in {:>3} plies ({how})",
                record.index + 1,
                record.a_color,
                record.plies
            );
        }
    };

    let started = Instant::now();
    let result = play_match_from(variant, games, seed, opening, &make_a, &make_b, &mut on_game);
    println!(
        "{a} (A) vs {b} (B) on {}: +{} -{} ={}  score {:.1}%  avg {:.1} plies  ({} games, seed {seed}, {:.2}s)",
        variant.id,
        result.wins,
        result.losses,
        result.draws,
        result.score_rate() * 100.0,
        result.average_plies(),
        result.games(),
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Games of one bot against Fairy-Stockfish at the rating the bot seems to have, and the rating
/// that explains them best.
fn measure_elo(
    variant: &Variant,
    (bot, level): (&str, Option<u32>),
    games: u32,
    start: u32,
    time: Duration,
    seed: u64,
    verbose: bool,
) -> Result<(), String> {
    if level.is_some_and(|level| !(1..=chess_brain::LEVELS).contains(&level)) {
        return Err(format!("levels go from 1 to {}", chess_brain::LEVELS));
    }
    let setup = fsf_setup()?;
    FsfBrain::new(setup.clone(), 0)
        .prepare(variant)
        .map_err(|error| format!("fsf cannot play {}: {error}", variant.id))?;
    let stockfish = if bot == STOCKFISH_ID {
        let found = stockfish_setup()?;
        StockfishBrain::with_level(found.clone(), 0, 1)
            .prepare(variant)
            .map_err(|error| format!("stockfish cannot play {}: {error}", variant.id))?;
        Some(found)
    } else {
        None
    };
    let make_bot = |seed: u64| -> Option<Box<dyn Brain>> {
        match (bot, level) {
            (STOCKFISH_ID, level) => stockfish.clone().map(|setup| -> Box<dyn Brain> {
                let level = level.unwrap_or(chess_brain::LEVELS);
                Box::new(StockfishBrain::with_level(setup, seed, level))
            }),
            (FSF_ID, Some(level)) => Some(Box::new(FsfBrain::with_level(setup.clone(), seed, level))),
            (FSF_ID, None) => Some(Box::new(FsfBrain::new(setup.clone(), seed))),
            ("alphabeta", Some(level)) => Some(Box::new(AlphaBetaBrain::with_level(seed, level))),
            _ => chess_brain::create(bot, seed),
        }
    };
    if make_bot(0).is_none() {
        return Err(format!("unknown bot '{bot}'"));
    }
    let started = Instant::now();
    let mut seeds = chess_core::Rng::new(seed);
    // One imaginary draw against the first opponent keeps the search for a rating from running off
    // while every game is won or lost; the result leaves it out.
    let mut played = vec![(f64::from(start), 0.5)];
    let (mut wins, mut losses, mut draws) = (0u32, 0u32, 0u32);
    for index in 0..games {
        let guess = performance(&played).map_or(f64::from(start), |(rating, _)| rating);
        let (low, high) = (f64::from(*RATINGS.start()), f64::from(*RATINGS.end()));
        // The clamp keeps it a small whole number.
        let rating = guess.clamp(low, high).round() as u32;
        let make_a = |seed: u64| make_bot(seed).expect("the bot was checked above");
        let make_b =
            |seed: u64| -> Box<dyn Brain> { Box::new(FsfBrain::with_rating(setup.clone(), seed, rating, time)) };
        // Colours swap every game: `play_match` gives A White in its even games, so Black is
        // asked for by letting the two change places.
        let mut ignore = |_: &GameRecord| {};
        let score = if index % 2 == 0 {
            play_match(variant, 1, seeds.next_u64(), &make_a, &make_b, &mut ignore).score_rate()
        } else {
            1.0 - play_match(variant, 1, seeds.next_u64(), &make_b, &make_a, &mut ignore).score_rate()
        };
        match score {
            score if score > 0.75 => wins += 1,
            score if score < 0.25 => losses += 1,
            _ => draws += 1,
        }
        played.push((f64::from(rating), score));
        if verbose {
            println!("game {:>4}: against {rating:>4}: {score}", index + 1);
        }
    }
    let name = level.map_or_else(|| bot.to_string(), |level| format!("{bot}@{level}"));
    let result = performance(&played[1..]).map_or_else(
        || "no rating: every game went the same way".to_string(),
        |(rating, margin)| format!("Elo {rating:.0} +/- {margin:.0}"),
    );
    println!(
        "{name} on {}: {result}  (+{wins} -{losses} ={draws}, {games} games, seed {seed}, {:.0}s)",
        variant.id,
        started.elapsed().as_secs_f64()
    );
    Ok(())
}

fn run_perft(variant: &Variant, depth: u32, fen: Option<&str>) -> Result<(), String> {
    let state = match fen {
        Some(fen) => GameState::from_fen(variant, fen).map_err(|error| error.to_string())?,
        None => GameState::lined_up(variant),
    };
    for current in 1..=depth {
        let started = Instant::now();
        let nodes = perft(variant, &state, current);
        println!(
            "perft {:<12} depth {current}: {nodes:>12} nodes  ({:.2}s)",
            variant.id,
            started.elapsed().as_secs_f64()
        );
    }
    Ok(())
}

/// The passive abilities of a piece kind, for `show`.
fn traits(variant: &Variant, kind: &PieceKind) -> String {
    let mut out = String::new();
    if let Some(target) = kind.becomes {
        out += &format!(", becomes {}", variant.kind(target).id);
    }
    if let Some(target) = kind.promotes_on_capture {
        out += &format!(", becomes {} on capture", variant.kind(target).id);
    }
    if kind.only_royal_captures {
        out += ", only royal pieces capture it";
    }
    if kind.infects {
        out += ", infects its captor";
    }
    if kind.moves_again {
        out += ", moves again after a capture";
    }
    if kind.steps > 1 {
        out += &format!(", {} steps a turn", kind.steps);
    }
    match kind.copies {
        Some(Copies::LastEnemyMover) => out += ", copies the last enemy mover",
        Some(Copies::EnemyKinds) => out += ", copies the enemy kinds in sight",
        Some(Copies::Victims) => out += ", takes each enemy kind the way it moves",
        None => {}
    }
    if kind.teleports {
        out += ", teleports";
    }
    let flags = [
        (kind.immobile, "never moves"),
        (kind.spares_royal, "never captures a royal piece"),
        (kind.warded, "teleport captures cannot take it"),
        (kind.respawns, "comes back in its corner when it dies"),
        (kind.mirrors, "turns into what it captures"),
        (kind.returns, "goes back after a capture"),
        (kind.kills_captor, "its captor dies too"),
        (kind.bomb_proof, "bombs do not hurt it"),
        (kind.freezes, "freezes its neighbours"),
        (kind.stealth, "hides from the enemy"),
        (kind.withdraws, "captures by withdrawing"),
        (kind.pinches, "captures by pinching"),
        (kind.paralyzes, "paralyzes its enemy neighbours"),
        (kind.converts, "wins over what it captures"),
        (kind.perishes, "dies after capturing"),
        (kind.approaches, "captures by approaching"),
        (kind.coordinates, "captures with its king's lines"),
        (kind.pushes, "pushes back what it captures"),
        (kind.cloaks, "hides its neighbours"),
        (kind.airborne, "can be shot down"),
    ];
    for (_, text) in flags.into_iter().filter(|(set, _)| *set) {
        out += ", ";
        out += text;
    }
    if let Some(left) = kind.leaves {
        out += &format!(", leaves a {} behind", variant.kind(left).id);
    }
    if let Some(back) = kind.revives_as {
        out += &format!(", comes back as a {} when it dies", variant.kind(back).id);
    }
    if kind.prey.iter().any(|&takes| !takes) {
        let prey: Vec<&str> = variant
            .kinds()
            .iter()
            .zip(&kind.prey)
            .filter(|(_, takes)| **takes)
            .map(|(kind, _)| kind.id.as_str())
            .collect();
        out += &format!(", only takes {}", prey.join("/"));
    }
    if kind.explodes > 0 {
        out += &format!(", blows up (radius {}) when it dies", kind.explodes);
    }
    if let Some(granted) = kind.grants {
        out += &format!(", lets its neighbours move like a {}", variant.kind(granted).id);
    }
    if kind.shields > 0 {
        out += &format!(", shields its royal pieces within {}", kind.shields);
    }
    if kind.breaks.iter().any(|&breaks| breaks) {
        out += ", breaks tiles";
    }
    if kind.sight > 0 {
        out += &format!(", sight {}", kind.sight);
    }
    if kind.carries > 0 {
        let loads: Vec<&str> = variant
            .kinds()
            .iter()
            .zip(&kind.loads)
            .filter(|(_, fits)| **fits)
            .map(|(kind, _)| kind.id.as_str())
            .collect();
        out += &format!(", carries {} of {}", kind.carries, loads.join("/"));
    }
    if kind.flak != [0, 0] {
        out += &format!(
            ", shoots down aircraft ({} straight, {} diagonally)",
            kind.flak[0], kind.flak[1]
        );
    }
    if let Some(hero) = kind.hero {
        out += &format!(", becomes the hero {}", variant.kind(hero).id);
    }
    out
}
