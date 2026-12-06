//! Acceptance of spec 0003, slice S4, over WebSocket: the controller
//! follows the stranger, which knows nothing of the past (D6, D10, D11).
//!
//! On the test entry, the world of `token()` holds the client's character on
//! the start tile (1, 1), and a second character east of it that the server
//! drives: whenever the world awaits it, it attacks west, toward the start
//! tile, or waits when no entity stands there. The test plays the same rule
//! on a replay of the world, which gives the changes the server must send:
//! those of the characters the client's controller drove (spec 0003, S5).

use std::net::SocketAddr;
use std::sync::OnceLock;

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::Time;

use ash_protocol::message::{
    Action, ClientMessage, Condition, Died, Offer, OwnHealth, Part, PerceivedCorpse,
    PerceivedEntity, PerceivedHealth, ResumeToken, ServerMessage, Snapshot,
};
use ash_sim::action::Action as SimAction;
use ash_sim::body::plan::Part as SimPart;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome, PerceivedChange};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

use connection::{Socket, send};
use message::receive;
use struck::start_struck_server;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/body.rs"]
mod body;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/struck.rs"]
mod struck;
#[path = "websocket/token.rs"]
mod token;

/// The second character, created after the client's (F2).
const SECOND: EntityId = EntityId::new(1);

/// The token of a world the test plays to its end, found by a predicate on
/// the run (ADR 0006, Consequences). The hits a death takes now depend on
/// the parts the location draws name (B25), so no pattern of the strike
/// draws alone describes the world the test needs.
fn token() -> ResumeToken {
    // Each connection of the test names it: the search runs once.
    static TOKEN: OnceLock<ResumeToken> = OnceLock::new();
    *TOKEN.get_or_init(|| token::token_where(|seed| play_of(seed).is_some()))
}

/// The play of the test on the world of its token.
fn play() -> Play {
    static PLAY: OnceLock<Play> = OnceLock::new();
    *PLAY.get_or_init(|| {
        play_of(ash_server::world_seed(token())).expect("the search accepted this token")
    })
}

/// What the test reads of the world its token starts.
#[derive(Clone, Copy)]
struct Play {
    /// The time the client's first character died.
    first_died: u64,
    /// The time the stranger that followed it died in turn.
    stranger_died: u64,
}

/// The play of the test on the world of `seed`: the client's character
/// waits until it dies, then the stranger that follows it. `None` unless
/// both die within `MOST_WAITS` waits, the second character hits the
/// stranger on its torso at its arrival (D9, B25), and misses the second
/// stranger at the second arrival. The torso keeps the numbers the test
/// pins literal: a strike hits at 0.7 and a torso weighs 7 of the 20
/// weights of a biped, so a token serves at about one in fourteen.
fn play_of(seed: u64) -> Option<Play> {
    let (mut world, first, second) = world_of(seed);
    let (first_died, lethal) = waits_until_dead(&mut world, first, second)?;
    let stranger = world.stranger_of(first)?;
    let on_the_torso = ChangeKind::Act(Outcome::Hit {
        target: stranger,
        part: SimPart::Torso,
    });
    if !lethal
        .iter()
        .any(|change| (change.entity, change.kind) == (second, on_the_torso))
    {
        return None;
    }
    let (stranger_died, lethal) = waits_until_dead(&mut world, stranger, second)?;
    let second_stranger = world.stranger_of(stranger)?;
    let missed = ChangeKind::Act(Outcome::Missed(second_stranger));
    lethal
        .iter()
        .any(|change| (change.entity, change.kind) == (second, missed))
        .then_some(Play {
            first_died,
            stranger_died,
        })
}

/// The character the world awaits waits until `character` dies: the time
/// of its death, and the changes of the command during which it died.
/// `None` when it still lives after `MOST_WAITS` waits.
fn waits_until_dead(
    world: &mut World,
    character: EntityId,
    second: EntityId,
) -> Option<(u64, Vec<PerceivedChange>)> {
    for _ in 0..MOST_WAITS {
        let seen = world.perceived_changes().len();
        world.submit(SimAction::Wait).ok()?;
        drive_second(world, second);
        let changes = world.perceived_changes()[seen..].to_vec();
        let died = changes
            .iter()
            .find(|change| (change.entity, change.kind) == (character, ChangeKind::Death));
        if let Some(died) = died {
            return Some((died.time.units(), changes));
        }
    }
    None
}
/// The waits after which a character that has not died fails the test.
const MOST_WAITS: usize = 200;

/// Where the first character of every world starts (D8).
const START: TilePosition = TilePosition { x: 1, y: 1, z: 0 };
/// Where the second character stands, east of the start tile.
const EAST_OF_START: TilePosition = TilePosition { x: 2, y: 1, z: 0 };

fn start_server() -> SocketAddr {
    start_struck_server(token())
}

fn connect(address: SocketAddr, received: usize) -> Socket {
    let received = u64::try_from(received).expect("a small count");
    connection::connect(address, token(), received)
}

/// Every message of one greeting or one reply: up to the turn of the
/// client's character or a refusal, both included.
fn reply(socket: &mut Socket) -> Vec<ServerMessage> {
    let mut messages = Vec::new();
    loop {
        match receive(socket) {
            Some(message @ (ServerMessage::Awaited { .. } | ServerMessage::Refused)) => {
                messages.push(message);
                return messages;
            }
            Some(message) => messages.push(message),
            None => panic!("the server sent {messages:?}, then nothing"),
        }
    }
}

/// The world of the test entry on `seed`: the client's character on the
/// start tile, then the second character east of it, both at speed 1.
fn world_of(seed: u64) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let first = world.awaited();
    let second = world.create_entity(
        Species::Character.parameters(),
        EAST_OF_START,
        Controller::Player,
    );
    assert_eq!(second, SECOND);
    (world.start(), first, second)
}

/// The world of the test entry, replayed.
fn replay() -> (World, EntityId, EntityId) {
    world_of(ash_server::world_seed(token()))
}

/// The rule of the test entry: while the world awaits `second`, or the last
/// stranger that followed it (D6), that character attacks west when that
/// attack is offered, and waits otherwise.
fn drive_second(world: &mut World, second: EntityId) {
    while std::iter::successors(Some(second), |&character| world.stranger_of(character)).last()
        == Some(world.awaited())
    {
        let attack = SimAction::attack(Direction::West);
        let offered = world.offers().iter().any(|offer| offer.action == attack);
        let action = if offered { attack } else { SimAction::Wait };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
}

/// The client's side of the session and the replay that predicts it.
struct Session {
    socket: Socket,
    world: World,
    /// The first character the client's controller drove.
    first: EntityId,
    second: EntityId,
}

impl Session {
    /// `entity` takes `action`; returns the reply. The replay takes it too,
    /// unless the server refused it.
    fn command(&mut self, entity: EntityId, action: Action) -> Vec<ServerMessage> {
        send(&mut self.socket, ClientMessage::Command { entity, action });
        let reply = reply(&mut self.socket);
        if reply != [ServerMessage::Refused] {
            assert_eq!(self.world.submit(action::to_sim(action)), Ok(()));
            drive_second(&mut self.world, self.second);
        }
        reply
    }

    /// `character` waits until it dies. Returns the count of changes before
    /// the command during which it died, and the reply to that command.
    fn wait_until_dead(&mut self, character: EntityId) -> (usize, Vec<ServerMessage>) {
        for _ in 0..MOST_WAITS {
            let seen = self.controller().len();
            let reply = self.command(character, Action::Wait);
            if self.world.stranger_of(character).is_some() {
                return (seen, reply);
            }
            assert!(
                matches!(reply.last(), Some(ServerMessage::Awaited { entity, .. }) if *entity == character),
                "{reply:?}"
            );
        }
        panic!("{character:?} still lives after {MOST_WAITS} waits");
    }

    /// R17, D11: the changes of each character the client's controller
    /// drove, in turn, on the replay.
    fn controller(&self) -> Vec<PerceivedChange> {
        std::iter::successors(Some(self.first), |&character| {
            self.world.stranger_of(character)
        })
        .flat_map(|character| self.world.perceived_changes_of(character))
        .collect()
    }

    /// The changes of the controller after the first `seen`, as the server
    /// must send them.
    fn changes_since(&self, seen: usize) -> Vec<ServerMessage> {
        self.controller()[seen..]
            .iter()
            .map(|&change| ServerMessage::Perceived(change::to_wire(change)))
            .collect()
    }

    /// The turn of `character` as the server must send it.
    fn awaited(&self, character: EntityId) -> ServerMessage {
        assert_eq!(self.world.awaited(), character);
        let turn = self.world.turn(character).expect("the world awaits it");
        ServerMessage::Awaited {
            time: self.world.clock(),
            entity: character,
            offers: turn
                .offers
                .into_iter()
                .map(|offer| Offer {
                    action: action::to_wire(offer.action),
                    cost: offer.cost,
                })
                .collect(),
            healing_time: turn.healing_time,
            waiting_time: turn.waiting_time,
            time_to_a_whole_body: turn.time_to_a_whole_body,
        }
    }
}

/// Opens the session: the greeting of a first connection is the snapshot
/// of the client's character and its turn, with no change before them.
fn open(address: SocketAddr) -> (Session, EntityId) {
    let (world, first, second) = replay();
    let mut socket = connect(address, 0);
    let greeting = reply(&mut socket);
    let session = Session {
        socket,
        world,
        first,
        second,
    };
    assert!(
        matches!(&greeting[..], [ServerMessage::Snapshot(_), ServerMessage::Awaited { entity, .. }] if *entity == first),
        "{greeting:?}"
    );
    (session, first)
}

/// D10: the changes of the command during which `dead` died at `died`:
/// its wait, the lethal hit, the death, then the arrival of `stranger` on
/// the start tile, 10 000 later (D18). Returns the changes after the
/// arrival: D9 puts there the acts of the second character, due then.
fn assert_died_waiting(
    changes: &[PerceivedChange],
    died: u64,
    (dead, second, stranger): (EntityId, EntityId, EntityId),
) -> Vec<PerceivedChange> {
    let Some((waited, rest)) = changes.split_first() else {
        panic!("{changes:?}");
    };
    assert_eq!(
        (waited.entity, waited.kind),
        (dead, ChangeKind::Act(Outcome::Waited))
    );
    let at = |time, (entity, kind)| PerceivedChange {
        time: Time::new(time),
        entity,
        kind,
    };
    let arrived = died + 10_000;
    // H6, B33: a wait that reaches the healing time gives a point, and the
    // character perceives the numbers of its own body right after it, at the
    // time of the wait. B20, B23: its wounds then drain blood before the
    // turns of each later time, which gives those numbers again; their times
    // are the claim of `bleeding.rs`. R18: every reading is of its own body.
    let numbers = rest
        .iter()
        .take_while(|change| matches!(change.kind, ChangeKind::Health(_)))
        .count();
    assert!(
        rest[..numbers].iter().all(|change| change.entity == dead),
        "{rest:?}"
    );
    let [hit, death, arrival, after @ ..] = &rest[numbers..] else {
        panic!("{rest:?}");
    };
    // B36: the lethal hit names the part its draw landed on, whichever it
    // is: no play of this test pins the parts of a death.
    assert!(
        (hit.time, hit.entity) == (Time::new(died), second)
            && matches!(hit.kind, ChangeKind::Act(Outcome::Hit { target, .. }) if target == dead),
        "{hit:?}"
    );
    assert_eq!(
        [*death, *arrival],
        [
            at(died, (dead, ChangeKind::Death)),
            at(arrived, (stranger, ChangeKind::Arrival(START))),
        ]
    );
    after.to_vec()
}

/// The snapshot `message` is.
fn snapshot(message: &ServerMessage) -> &Snapshot {
    match message {
        ServerMessage::Snapshot(snapshot) => snapshot,
        other => panic!("expected a snapshot, got {other:?}"),
    }
}

/// D6, B34, B38: what `stranger` perceives right after its arrival on the
/// start tile and the strike of the second character: the second character
/// in signs, its body whole, and `own`, the numbers of its own body.
fn arrived(stranger: EntityId, second: EntityId, own: OwnHealth) -> Vec<PerceivedEntity> {
    vec![
        PerceivedEntity {
            entity: second,
            position: EAST_OF_START,
            disposition: None,
            health: PerceivedHealth::Sensed(body::sensed_whole(Condition::Unhurt)),
        },
        PerceivedEntity {
            entity: stranger,
            position: START,
            disposition: None,
            health: PerceivedHealth::Own(own),
        },
    ]
}

/// D2, D4, D11: the corpse of a character that died on the start tile
/// before the viewer arrived: a character, with no entity named.
const UNNAMED_CHARACTER_CORPSE: PerceivedCorpse = PerceivedCorpse {
    position: START,
    died: Died::Character,
    entity: None,
};

#[test]
fn the_reply_to_the_lethal_command_holds_the_death_the_arrival_and_the_stranger() {
    let address = start_server();
    let (mut session, first) = open(address);

    let (seen, lethal) = session.wait_until_dead(first);

    // D10, D11: the lethal hit, the death, the arrival, the hit of the
    // second character on the stranger and the numbers of its body, the
    // snapshot of the stranger and its turn, in that order, and nothing
    // else.
    let stranger = session.world.stranger_of(first).expect("a stranger");
    let after = assert_died_waiting(
        &session.controller()[seen..],
        play().first_died,
        (first, session.second, stranger),
    );
    // D9, B25, B33: the hit on the torso of the stranger, then the numbers
    // of its body, which only the stranger perceives, so no test builds
    // them: the wire snapshot below holds them.
    let [hit, numbers] = &after[..] else {
        panic!("{after:?}");
    };
    assert_eq!(
        (hit.entity, hit.kind),
        (
            session.second,
            ChangeKind::Act(Outcome::Hit {
                target: stranger,
                part: SimPart::Torso,
            })
        )
    );
    assert!(
        matches!(numbers.kind, ChangeKind::Health(_)) && numbers.entity == stranger,
        "{numbers:?}"
    );
    let changes = session.changes_since(seen);
    assert_eq!(lethal.len(), changes.len() + 2, "{lethal:?}");
    assert_eq!(lethal[..changes.len()], changes);
    let snapshot = snapshot(&lethal[changes.len()]);
    assert_eq!(snapshot.time, session.world.clock());
    // B6, B8: the torso of a biped holds 8 points and the hit took 3. B20,
    // B21: that wound drains 1 of blood per 100 time units, 3 in all.
    assert_eq!(
        snapshot.entities,
        arrived(
            stranger,
            session.second,
            body::draining(body::with(Part::Torso, 5), body::BLOOD, 1, 3)
        )
    );
    assert_eq!(snapshot.corpses, [UNNAMED_CHARACTER_CORPSE]);
    assert_eq!(lethal[changes.len() + 1], session.awaited(stranger));

    // The next command moves the stranger. No entity stands on the start
    // tile then, so the second character waits.
    let seen = session.controller().len();
    let moved = session.command(stranger, Action::Move(Direction::South));
    let mut expected = session.changes_since(seen);
    assert_eq!(
        expected.first(),
        Some(&ServerMessage::Perceived(change::to_wire(
            PerceivedChange {
                time: session.controller()[seen].time,
                entity: stranger,
                kind: ChangeKind::Act(Outcome::Stepped(Direction::South)),
            }
        )))
    );
    expected.push(session.awaited(stranger));
    assert_eq!(moved, expected);
}

/// The test entry: the server makes the second character act on every turn
/// the world awaits it, however many come in a row, before it answers.
#[test]
fn the_striker_acts_on_every_turn_the_world_awaits_it() {
    let address = start_server();
    let (mut session, first) = open(address);
    session.wait_until_dead(first);
    let stranger = session.world.stranger_of(first).expect("a stranger");

    // R6, R8: each move costs the stranger 100, each wait 50 to the second
    // character. After the move west, the world awaits the second character
    // twice in a row. The stranger walks a loop back to the start tile, and
    // the second character strikes it there.
    for direction in [
        Direction::South,
        Direction::East,
        Direction::West,
        Direction::North,
    ] {
        let seen = session.controller().len();
        let moved = session.command(stranger, Action::Move(direction));
        let mut expected = session.changes_since(seen);
        expected.push(session.awaited(stranger));
        assert_eq!(moved, expected, "{direction:?}");
    }
}

#[test]
fn a_command_for_the_dead_character_is_refused_and_every_count_resumes_through_two_deaths() {
    let address = start_server();
    let (mut session, first) = open(address);
    let (_, lethal) = session.wait_until_dead(first);
    let stranger = session.world.stranger_of(first).expect("a stranger");

    // D6, R10: a command that names the dead character is refused. Nothing
    // advanced: a connection that holds every change gets none, and the
    // same snapshot and turn as the reply to the lethal command.
    assert_eq!(
        session.command(first, Action::Wait),
        [ServerMessage::Refused]
    );
    let held = session.controller().len();
    session.socket = connect(address, held);
    assert_eq!(reply(&mut session.socket), lethal[lethal.len() - 2..]);

    // R17, D11: a connection that holds no change receives every change from
    // the first, then the snapshot of the stranger and its turn.
    session.socket = connect(address, 0);
    let mut expected = session.changes_since(0);
    expected.extend_from_slice(&lethal[lethal.len() - 2..]);
    assert_eq!(reply(&mut session.socket), expected);

    // D13: the stranger dies in turn, and the client controls a second
    // stranger.
    let (seen, lethal) = session.wait_until_dead(stranger);
    let second_stranger = session.world.stranger_of(stranger).expect("a stranger");
    let after = assert_died_waiting(
        &session.controller()[seen..],
        play().stranger_died,
        (stranger, session.second, second_stranger),
    );
    // D9: the second character, due at the arrival, misses the second
    // stranger, which keeps a whole body (B38).
    assert_eq!(
        after
            .iter()
            .map(|change| (change.entity, change.kind))
            .collect::<Vec<_>>(),
        [(
            session.second,
            ChangeKind::Act(Outcome::Missed(second_stranger))
        )]
    );
    let changes = session.changes_since(seen);
    assert_eq!(lethal[..changes.len()], changes);
    let snapshot_of_second = snapshot(&lethal[changes.len()]).clone();
    assert_eq!(
        snapshot_of_second.entities,
        arrived(second_stranger, session.second, body::whole())
    );
    assert_eq!(
        snapshot_of_second.corpses,
        [UNNAMED_CHARACTER_CORPSE, UNNAMED_CHARACTER_CORPSE]
    );
    assert_eq!(
        lethal[changes.len() + 1..],
        [session.awaited(second_stranger)]
    );
    for dead in [first, stranger] {
        assert_eq!(
            session.command(dead, Action::Wait),
            [ServerMessage::Refused],
            "{dead:?}"
        );
    }
    let seen = session.controller().len();
    let waited = session.command(second_stranger, Action::Wait);
    let mut expected = session.changes_since(seen);
    expected.push(session.awaited(second_stranger));
    assert_eq!(waited, expected);

    // R17: a connection at each count receives exactly the rest of the
    // changes, then the snapshot of the second stranger and its turn. The
    // counts stand before each lethal hit, after each death and after each
    // arrival, and at both ends.
    let all = session.controller().to_vec();
    let after = |found: &dyn Fn(&PerceivedChange) -> bool| {
        all.iter()
            .enumerate()
            .filter(|(_, change)| found(change))
            .map(|(index, _)| index + 1)
            .collect::<Vec<_>>()
    };
    let deaths = after(&|change| change.kind == ChangeKind::Death);
    let arrivals = after(&|change| matches!(change.kind, ChangeKind::Arrival(_)));
    let lethal_hits: Vec<usize> = deaths.iter().map(|&after_death| after_death - 2).collect();
    assert_eq!((deaths.len(), arrivals.len()), (2, 2));
    let counts = [vec![0, all.len()], lethal_hits, deaths, arrivals].concat();
    session.socket = connect(address, all.len());
    let greeting = reply(&mut session.socket);
    let [ServerMessage::Snapshot(now), turn] = &greeting[..] else {
        panic!("{greeting:?}");
    };
    // D2, D4: both corpses cross as a character's, which the second stranger
    // does not recognize.
    assert_eq!(
        now.corpses,
        [UNNAMED_CHARACTER_CORPSE, UNNAMED_CHARACTER_CORPSE]
    );
    assert_eq!(*turn, session.awaited(second_stranger));
    for received in counts {
        session.socket = connect(address, received);
        let mut expected = session.changes_since(received);
        expected.extend_from_slice(&greeting);
        assert_eq!(reply(&mut session.socket), expected, "{received} held");
    }
    // The replay agrees with the server on the clock it reached.
    assert_eq!(now.time, session.world.clock());
}
