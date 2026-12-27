//! Armies and bans chosen in an online room before each of its matches (roadmap 31). The players
//! ban in turns, in the turn order of their colours; then everybody confirms the army they play
//! (the guests bring one of their own when the room lets them). The bans are public; an army stays
//! with whoever brings it until the game starts, when every army is shown to everybody.

use chess_core::{ArmySlot, Color, MapChoices};

use crate::protocol::{BroughtArmy, Preparation, RoomPrepare};

/// Most pieces one player bans before a match.
pub const MAX_BAN_TURNS: u32 = 5;

pub struct RoomDraft {
    pub mode: String,
    pub board: String,
    /// The seed of the room's games: their map and the armies drawn for them.
    pub seed: u32,
    /// In percent of the ordinary army.
    pub budget: u32,
    /// How much of its map the games have (roadmap 36).
    pub map: MapChoices,
    pub own_armies: bool,
    pub ban_turns: u32,
    /// The turns of the ban phase of the coming match: the piece banned, `None` for a turn let go.
    pub turns: Vec<Option<String>>,
    /// The room waits for bans and armies before its next game.
    pub drafting: bool,
    /// Why the last game could not start.
    pub problem: Option<String>,
}

impl RoomDraft {
    /// The pieces banned so far.
    pub fn bans(&self) -> Vec<String> {
        self.turns.iter().flatten().cloned().collect()
    }

    /// Whose turn it is to ban among `players` (in turn order); `None` when nobody bans now.
    pub fn banning(&self, players: &[Color]) -> Option<Color> {
        let total = usize::try_from(self.ban_turns)
            .unwrap_or(usize::MAX)
            .saturating_mul(players.len());
        (self.drafting && self.turns.len() < total).then(|| players[self.turns.len() % players.len()])
    }

    /// A new match: its bans are chosen again, and everybody confirms an army.
    pub fn restart(&mut self) {
        self.turns.clear();
        self.drafting = true;
        self.problem = None;
    }

    /// Somebody left before the game started: the draft starts over once the seats are taken.
    pub fn stop(&mut self) {
        self.turns.clear();
        self.drafting = false;
    }

    /// What the game asks for when `army_of` gives the army each colour brings (empty for none, a
    /// bot included). Who brings none plays the creator's army, or the ordinary one.
    pub fn preparation(
        &self,
        players: &[Color],
        creator_army: &[ArmySlot],
        army_of: impl Fn(Color) -> Vec<ArmySlot>,
    ) -> Preparation {
        let armies: Vec<BroughtArmy> = players
            .iter()
            .filter_map(|&color| {
                let army = army_of(color);
                let army = if army.is_empty() { creator_army.to_vec() } else { army };
                (!army.is_empty()).then_some(BroughtArmy { color, army })
            })
            .collect();
        let others =
            (!armies.is_empty() && armies.len() < players.len()).then_some(crate::protocol::ArmySource::Ordinary);
        Preparation {
            bans: self.bans(),
            budget: Some(self.budget),
            armies,
            others,
            position: None,
            map: self.map.clone(),
            handicap: Vec::new(),
        }
    }

    /// The draft as `viewer`, who brings `army`, sees it.
    pub fn view(&self, players: &[Color], army: &[ArmySlot]) -> RoomPrepare {
        RoomPrepare {
            mode: self.mode.clone(),
            board: self.board.clone(),
            budget: self.budget,
            own_armies: self.own_armies,
            ban_turns: self.ban_turns,
            bans: self.turns.clone(),
            drafting: self.drafting,
            banning: self.banning(players),
            army: army.to_vec(),
            problem: self.problem.clone(),
        }
    }
}
