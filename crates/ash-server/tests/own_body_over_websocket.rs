//! Acceptance of spec 0003, slice S5, over WebSocket, as spec 0008, S2
//! amends it: a struck character perceives the numbers of its own body
//! (B33), and the client perceives the signs of the character it strikes,
//! never its numbers (B34, R18).
//!
//! On the test entry, the world of `token()` holds the client's character on
//! the start tile (1, 1), and a second character east of it that the server
//! drives: whenever the world awaits it, it attacks west, toward the start
//! tile, or waits when no entity stands there. The test plays the same rule
//! on a replay of the world. The changes the server must send are those of
//! the characters the client's controller drove, never the list of the
//! world.

use std::net::SocketAddr;

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::Time;

use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Condition, Offer, Outcome, Part, PartState, PerceivedChange,
    ResumeToken, ServerMessage,
};
use ash_sim::action::Action as SimAction;
use ash_sim::body::plan::{BodyPlan, Part as SimPart};
use ash_sim::controller::Controller;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

use connection::{Socket, send};
use location::lands_on;
use reply_or_refusal::reply;
use struck::start_struck_server;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/body.rs"]
#[expect(dead_code, reason = "the test pins one hurt part: only `with`")]
mod body;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/location.rs"]
mod location;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/reply_or_refusal.rs"]
mod reply_or_refusal;
#[path = "websocket/strike.rs"]
mod strike;
#[path = "websocket/struck.rs"]
mod struck;
#[path = "websocket/token.rs"]
mod token;

/// The client's character and the second character, in their order of
/// creation (F2).
const FIRST: EntityId = EntityId::new(0);
const SECOND: EntityId = EntityId::new(1);

/// The token of a world where the first four strikes of the second
/// character hit (A6) and each lands on the torso of its target (B25), and
/// the first strike of the client hits. A biped torso holds 8 points and a
/// hit takes 3 (B6, B8): the second character hits the torso twice, the
/// client's strike hits, the third hit takes the torso out of use and kills
/// the client's character, and the fourth strikes its stranger. A strike
/// hits at 0.7 and a torso weighs 7 of the 20 weights of a biped, so a
/// token serves at about one in four hundred: the search scans 10 000.
fn token() -> ResumeToken {
    token::token_where(|seed| {
        (0..4).all(|index| {
            strike::strikes(seed, SECOND, index)
                && lands_on(seed, SECOND, index, BodyPlan::Biped) == SimPart::Torso
        }) && strike::strikes(seed, FIRST, 0)
    })
}
/// The waits after which a character whose torso has not fallen fails the
/// test.
const MOST_WAITS: usize = 50;

/// Where the second character stands, east of the start tile.
const EAST_OF_START: TilePosition = TilePosition { x: 2, y: 1, z: 0 };

fn start_server() -> SocketAddr {
    start_struck_server(token())
}

fn connect(address: SocketAddr, received: usize) -> Socket {
    let received = u64::try_from(received).expect("a small count");
    connection::connect(address, token(), received)
}

/// The perceived changes `messages` hold, in order.
fn changes(messages: &[ServerMessage]) -> Vec<PerceivedChange> {
    messages
        .iter()
        .filter_map(|message| match message {
            ServerMessage::Perceived(change) => Some(*change),
            _ => None,
        })
        .collect()
}

/// The client's side of the session and the replay that predicts it.
struct Session {
    address: SocketAddr,
    socket: Socket,
    world: World,
    first: EntityId,
    second: EntityId,
    /// Every message the server sent on any connection of the session.
    received: Vec<ServerMessage>,
}

impl Session {
    /// The replay of the test entry, and a first connection that holds no
    /// change: its greeting is the snapshot of the client's character and
    /// its turn.
    fn open() -> Self {
        let address = start_server();
        let mut world = Setup::new(ash_server::world_seed(token()), Speed::new(1));
        let first = world.awaited();
        let second = world.create_entity(
            Species::Character.parameters(),
            EAST_OF_START,
            Controller::Player,
        );
        assert_eq!((first, second), (FIRST, SECOND));
        let mut session = Self {
            address,
            socket: connect(address, 0),
            world: world.start(),
            first,
            second,
            received: Vec::new(),
        };
        let greeting = session.read();
        assert!(
            matches!(&greeting[..], [ServerMessage::Snapshot(_), ServerMessage::Awaited { entity, .. }] if *entity == first),
            "{greeting:?}"
        );
        session
    }

    /// The next greeting or reply, kept among the messages received.
    fn read(&mut self) -> Vec<ServerMessage> {
        let messages = reply(&mut self.socket);
        self.received.extend_from_slice(&messages);
        messages
    }

    /// D6: the character the controller of `first` drives now.
    fn driven(&self, first: EntityId) -> EntityId {
        let mut character = first;
        while let Some(stranger) = self.world.stranger_of(character) {
            character = stranger;
        }
        character
    }

    /// R17, D11: the changes of each character the client's controller
    /// drove, in turn, as the server must send them.
    fn controller_changes(&self) -> Vec<ServerMessage> {
        std::iter::successors(Some(self.first), |&character| {
            self.world.stranger_of(character)
        })
        .flat_map(|character| self.world.perceived_changes_of(character))
        .map(|change| ServerMessage::Perceived(change::to_wire(change)))
        .collect()
    }

    /// The driven character takes `action`; returns the reply. The replay
    /// takes it too, and the server's rule for the second character.
    /// Asserts the reply holds the controller's new changes, then the
    /// snapshot of a stranger that arrived meanwhile, then the next turn.
    fn command(&mut self, action: Action) -> Vec<ServerMessage> {
        let drove = self.driven(self.first);
        let seen = self.controller_changes().len();
        send(
            &mut self.socket,
            ClientMessage::Command {
                entity: drove,
                action,
            },
        );
        let reply = self.read();
        assert_eq!(self.world.submit(action::to_sim(action)), Ok(()));
        while self.world.awaited() == self.driven(self.second) {
            let attack = SimAction::Attack {
                direction: Direction::West,
                aim: None,
            };
            let offered = self
                .world
                .offers()
                .iter()
                .any(|offer| offer.action == attack);
            let action = if offered { attack } else { SimAction::Wait };
            assert_eq!(self.world.submit(action), Ok(()), "{action:?}");
        }

        let expected = &self.controller_changes()[seen..];
        assert_eq!(
            reply[..expected.len().min(reply.len())],
            *expected,
            "{reply:?}"
        );
        let rest = &reply[expected.len().min(reply.len())..];
        let driven = self.driven(self.first);
        let turn = self.awaited(driven);
        if driven == drove {
            assert_eq!(rest, [turn], "{reply:?}");
        } else {
            assert!(
                matches!(rest, [ServerMessage::Snapshot(_), last] if *last == turn),
                "{reply:?}"
            );
        }
        reply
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

/// Each hit on `target` among `changes`, with the change that follows it.
fn each_hit_on(
    target: EntityId,
    changes: &[PerceivedChange],
) -> Vec<(PerceivedChange, PerceivedChange)> {
    changes
        .windows(2)
        .filter(|pair| {
            matches!(
                pair[0].kind,
                ChangeKind::Act(Outcome::Hit { target: struck, .. }) if struck == target
            )
        })
        .map(|pair| (pair[0], pair[1]))
        .collect()
}

#[test]
fn the_client_perceives_the_numbers_of_its_own_body_and_the_signs_of_the_character_it_strikes() {
    let mut session = Session::open();
    let (first, second) = (session.first, session.second);
    // B20, B33: a body that bleeds gives its numbers again at each loss of
    // blood, so the points of the torso, and not the whole numbers, say what
    // a hit left.
    let torso_in = |change: &PerceivedChange| match change.kind {
        ChangeKind::Health(own) => Some(
            own.body
                .part(Part::Torso)
                .expect("a biped has a torso")
                .current,
        ),
        _ => None,
    };
    // B33: the client waits until the torso of its character holds 2 of its
    // 8 points, one hit from falling out of use. Each hit it survives is
    // followed by the numbers of its own body, at the time of the hit: the
    // torso at 5, then at 2 (B8).
    let left_two = |change: &PerceivedChange| torso_in(change) == Some(2);
    let mut waits = 0;
    while !changes(&session.received).iter().any(left_two) {
        assert!(
            waits < MOST_WAITS,
            "the torso of {first:?} holds more than 2 points after {MOST_WAITS} waits on the world of {:?}",
            token()
        );
        waits += 1;
        session.command(Action::Wait);
    }
    let waited = changes(&session.received);
    let hits = each_hit_on(first, &waited);
    let after_hits: Vec<_> = hits
        .iter()
        .map(|&(_, after)| (after.time, after.entity, torso_in(&after)))
        .collect();
    let expected: Vec<_> = hits
        .iter()
        .zip([5, 2])
        .map(|(&(hit, _), current)| (hit.time, first, Some(current)))
        .collect();
    assert_eq!((after_hits.len(), &after_hits), (2, &expected));
    // R18, B20: every reading of numbers in the window is of the client's own
    // body, and the torso leaves its points at the hits alone: the losses of
    // blood between them give the same torso again, at times `bleeding.rs`
    // pins.
    let mut given: Vec<_> = waited
        .iter()
        .filter(|change| matches!(change.kind, ChangeKind::Health(_)))
        .map(|change| (change.time, change.entity, torso_in(change)))
        .collect();
    given.dedup_by(|next, last| next.2 == last.2);
    assert_eq!(given, expected);

    // B34, R18: the client strikes the second character once and hits. It
    // receives the signs of that character, right after the hit: the state
    // of the part the hit landed on, then its condition. B36: the hit names
    // that part, whichever it is, and B9 the state of a part the points it
    // holds leaves it in.
    let struck = session.command(Action::Attack {
        direction: Direction::East,
        aim: None,
    });
    let struck = changes(&struck);
    let time = struck[0].time;
    let ChangeKind::Act(Outcome::Hit {
        target: hit,
        part: landed,
    }) = struck[0].kind
    else {
        panic!("the reply to the attack opens with no hit: {struck:?}");
    };
    assert_eq!(
        (struck[0].time, struck[0].entity, hit),
        (time, first, second)
    );
    let ChangeKind::PartState { part, state } = struck[1].kind else {
        panic!("the hit shows no sign of the part it landed on: {struck:?}");
    };
    assert_eq!(
        (struck[1].time, struck[1].entity, part),
        (time, second, landed)
    );
    assert_ne!(state, PartState::Unhurt, "{struck:?}");
    // B20, B22: the wound makes that body bleed, a sign before its condition.
    assert_eq!(
        struck[2..4],
        [
            PerceivedChange {
                time,
                entity: second,
                kind: ChangeKind::Bleeds(true),
            },
            PerceivedChange {
                time,
                entity: second,
                kind: ChangeKind::Condition(Condition::Wounded),
            },
        ]
    );

    // A11, B13, D10: the next hit takes the torso of the client's character
    // out of use and kills it, at 200. The death follows the lethal hit,
    // with no numbers, then the arrival, 10 000 later (D18). D9: the second
    // character, due then, hits the stranger before its turn, and the
    // stranger perceives the numbers of its own body: its torso at 5 of 8.
    if session.world.stranger_of(first).is_none() {
        session.command(Action::Wait);
    }
    let Some(stranger) = session.world.stranger_of(first) else {
        panic!("the client's character lives: {:?}", session.received);
    };
    let all = changes(&session.received);
    let lethal = all
        .iter()
        .rposition(|change| {
            matches!(
                change.kind,
                ChangeKind::Act(Outcome::Hit { target, .. }) if target == first
            )
        })
        .expect("a lethal hit");
    let (died, arrived) = (Time::new(200), Time::new(10_200));
    assert_eq!(
        all[lethal..],
        [
            PerceivedChange {
                time: died,
                entity: second,
                kind: ChangeKind::Act(Outcome::Hit {
                    target: first,
                    part: Part::Torso,
                }),
            },
            PerceivedChange {
                time: died,
                entity: first,
                kind: ChangeKind::Death,
            },
            PerceivedChange {
                time: arrived,
                entity: stranger,
                kind: ChangeKind::Arrival(TilePosition { x: 1, y: 1, z: 0 }),
            },
            PerceivedChange {
                time: arrived,
                entity: second,
                kind: ChangeKind::Act(Outcome::Hit {
                    target: stranger,
                    part: Part::Torso,
                }),
            },
            PerceivedChange {
                time: arrived,
                entity: stranger,
                // B20, B21: the wound on its unhurt torso drains 1 of blood
                // per 100 time units, 3 in all.
                kind: ChangeKind::Health(body::draining(
                    body::with(Part::Torso, 5),
                    body::BLOOD,
                    1,
                    3,
                )),
            },
        ]
    );

    // R17, D11: a connection at each count receives exactly the rest of the
    // changes of its controller, then the snapshot of the stranger and its
    // turn. The world holds more: the signs of the client's character and
    // the numbers of the second.
    let controller = session.controller_changes();
    assert!(
        controller.len() < session.world.perceived_changes().len(),
        "the world holds no change the controller lacks"
    );
    session.socket = connect(session.address, controller.len());
    let greeting = session.read();
    assert!(
        matches!(&greeting[..], [ServerMessage::Snapshot(_), turn] if *turn == session.awaited(stranger)),
        "{greeting:?}"
    );
    for received in 0..=controller.len() {
        session.socket = connect(session.address, received);
        let mut expected = controller[received..].to_vec();
        expected.extend_from_slice(&greeting);
        assert_eq!(session.read(), expected, "{received} held");
    }

    // B33, B34, R18: no message names a sign for the client's own
    // characters, or a number for the second character.
    let own = [first, stranger];
    let crossed: Vec<_> = changes(&session.received)
        .into_iter()
        .filter(|change| match change.kind {
            ChangeKind::Condition(_) | ChangeKind::PartState { .. } => own.contains(&change.entity),
            ChangeKind::Health(_) => change.entity == second,
            _ => false,
        })
        .collect();
    assert_eq!(crossed, []);
}
