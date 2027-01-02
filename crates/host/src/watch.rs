//! Roadmap 39: people who only watch the games of an online room. They hold no seat, so nothing
//! waits for them, and they come and go while a game is on.
//!
//! In a game that hides something they are shown what every player can work out alone, else a
//! friend among them could tell a player what the other one sees: see
//! [`chess_core::watched_view`]. A player may let them look over their shoulder; they then see what
//! that player does and no more. For the same reason what they say reaches the players only between
//! games.

use chess_core::Color;

use crate::protocol::{Event, Response, RoomView, RoomWatcher, Snapshot};
use crate::{Client, Events, Host, Room, Session, not_started, player_name};

/// How many people may watch a room at once.
pub const MAX_WATCHERS: usize = 8;

/// Somebody who watches a room.
pub struct Watcher {
    /// Its number in the room, never given twice.
    id: u32,
    pub name: String,
    /// Lets it come back after its connection dropped.
    token: String,
    /// The connection it is on; `None` while disconnected.
    pub peer: Option<u32>,
    /// The player from whose side it looks.
    from: Color,
}

/// The people who watch a room.
#[derive(Default)]
pub struct Watchers {
    all: Vec<Watcher>,
    given: u32,
}

impl Watchers {
    pub fn of(&self, client: Client) -> Option<&Watcher> {
        let peer = client.peer()?;
        self.all.iter().find(|watcher| watcher.peer == Some(peer))
    }

    fn of_mut(&mut self, client: Client) -> Option<&mut Watcher> {
        let peer = client.peer()?;
        self.all.iter_mut().find(|watcher| watcher.peer == Some(peer))
    }

    /// Those who can be reached.
    pub fn here(&self) -> impl Iterator<Item = (&Watcher, Client)> {
        let reached = |watcher: &Watcher| watcher.peer.map(Client::Peer);
        self.all
            .iter()
            .filter_map(move |watcher| Some((watcher, reached(watcher)?)))
    }

    pub fn remove(&mut self, client: Client) -> bool {
        let before = self.all.len();
        if let Some(peer) = client.peer() {
            self.all.retain(|watcher| watcher.peer != Some(peer));
        }
        self.all.len() != before
    }

    /// The connection of a watcher dropped: it may come back.
    pub fn drop_connection(&mut self, client: Client) -> bool {
        self.of_mut(client).is_some_and(|watcher| watcher.peer.take().is_some())
    }
}

impl Watcher {
    pub fn id(&self) -> u32 {
        self.id
    }
}

impl Host {
    /// Somebody comes in to watch, whatever the room is doing.
    pub(crate) fn watch_room(&mut self, client: Client, name: &str, events: &mut Events) -> Result<Response, String> {
        let Client::Peer(peer) = client else {
            return Err("only a guest can watch a room".to_string());
        };
        let token = format!("{:016x}{:016x}", self.random_u64(), self.random_u64());
        let room = self.room()?;
        if room.watchers.of(client).is_some() || room.seated(client).is_some() {
            return Err("you are already in this room".to_string());
        }
        if room.watchers.all.len() >= MAX_WATCHERS {
            // Whoever lost their connection makes room for somebody who is here.
            room.watchers.all.retain(|watcher| watcher.peer.is_some());
        }
        if room.watchers.all.len() >= MAX_WATCHERS {
            return Err("too many people are watching this room".to_string());
        }
        let players = room.variant.players();
        let shows = |color: &&Color| room.shows(**color);
        let from = players
            .iter()
            .find(shows)
            .or(players.first())
            .copied()
            .unwrap_or(Color::White);
        room.watchers.given += 1;
        room.watchers.all.push(Watcher {
            id: room.watchers.given,
            name: player_name(name),
            token,
            peer: Some(peer),
            from,
        });
        self.watching(client, events)
    }

    /// A watcher whose connection dropped is back. `None`: the token is no watcher's.
    pub(crate) fn watch_again(&mut self, client: Client, token: &str, events: &mut Events) -> Option<Response> {
        let Session::Room(room) = &mut self.session else {
            return None;
        };
        let watcher = room.watchers.all.iter_mut().find(|watcher| watcher.token == token)?;
        watcher.peer = client.peer();
        self.watching(client, events).ok()
    }

    /// What a watcher who came in is told; the others are told of it.
    fn watching(&mut self, client: Client, events: &mut Events) -> Result<Response, String> {
        let now = self.now();
        let room = self.room()?;
        room.tell_room(Some(client), events);
        let watcher = room.watchers.of(client).ok_or("you do not watch this room")?;
        Ok(Response::Joined {
            token: watcher.token.clone(),
            room: Box::new(room.view_of_watcher(watcher)),
            info: crate::notation::info(&room.variant),
            game: room.watched(watcher, now).ok(),
        })
    }

    /// A watcher looks from the side of `color`.
    pub(crate) fn watch_from(&mut self, client: Client, color: Color) -> Result<Response, String> {
        let now = self.now();
        let room = self.room()?;
        if !room.variant.plays(color) {
            return Err(format!("{color} does not play in this room"));
        }
        let watcher = room
            .watchers
            .of_mut(client)
            .ok_or("only somebody who watches chooses a side to look from")?;
        watcher.from = color;
        let watcher = room.watchers.of(client).ok_or_else(not_started)?;
        Ok(Response::View {
            game: room.watched(watcher, now)?,
        })
    }

    /// A player lets those who watch see what they see themselves, or no longer does.
    pub(crate) fn show_watchers(
        &mut self,
        client: Client,
        shown: bool,
        events: &mut Events,
    ) -> Result<Response, String> {
        let now = self.now();
        let room = self.room()?;
        let person = room.person_of(client)?;
        match person.checked_sub(1).and_then(|seat| room.guests[seat].as_mut()) {
            Some(guest) => guest.shows = shown,
            None => room.creator_shows = shown,
        }
        room.tell_room(Some(client), events);
        room.tell_watchers(now, events);
        Ok(Response::Room {
            room: room.view(person),
        })
    }

    /// The creator puts a watcher out of the room.
    pub(crate) fn remove_watcher(&mut self, id: u32, events: &mut Events) -> Result<Response, String> {
        let room = self.room()?;
        let index = room
            .watchers
            .all
            .iter()
            .position(|watcher| watcher.id == id)
            .ok_or("nobody with this number watches the room")?;
        if let Some(peer) = room.watchers.all.remove(index).peer {
            events.push((
                Client::Peer(peer),
                Event::Closed {
                    reason: "you were put out of the room".to_string(),
                },
            ));
        }
        room.tell_room(Some(Client::Local), events);
        Ok(Response::Room { room: room.view(0) })
    }
}

impl Room {
    /// Whether the player of `color` lets those who watch see what they see. A bot never does: nobody
    /// could tell the others.
    fn shows(&self, color: Color) -> bool {
        match self.person_at(color) {
            Some(0) => self.creator_shows,
            Some(person) => self.guests[person - 1].as_ref().is_some_and(|guest| guest.shows),
            None => false,
        }
    }

    /// The game as `watcher` sees it.
    pub fn watched(&self, watcher: &Watcher, now: u64) -> Result<Snapshot, String> {
        let game = self.game.as_ref().ok_or_else(not_started)?;
        Ok(game.watched(watcher.from, self.shows(watcher.from), now))
    }

    /// From whose side `client` watches, and whether that player lets them see everything they see.
    pub fn watches_from(&self, client: Client) -> Option<(Color, bool)> {
        let watcher = self.watchers.of(client)?;
        Some((watcher.from, self.shows(watcher.from)))
    }

    /// Sends the game as it now stands to those who watch.
    pub fn tell_watchers(&self, now: u64, events: &mut Events) {
        for (watcher, to) in self.watchers.here() {
            if let Ok(game) = self.watched(watcher, now) {
                events.push((to, Event::View { game }));
            }
        }
    }

    /// The room as `watcher` sees it.
    pub fn view_of_watcher(&self, watcher: &Watcher) -> RoomView {
        self.described(watcher.from, None, Some(watcher.id))
    }

    /// Those who watch, for the one of number `you`, if any.
    pub fn watchers_listed(&self, you: Option<u32>) -> Vec<RoomWatcher> {
        self.watchers
            .here()
            .map(|(watcher, _)| RoomWatcher {
                id: watcher.id,
                name: watcher.name.clone(),
                you: you == Some(watcher.id),
            })
            .collect()
    }
}
