//! Acceptance of spec 0004, slice S2, over WebSocket: the controller of a
//! dead character perceives nothing of its ellipsis (D10, D17).
//!
//! The client walks the character of the skeleton world, its only
//! character, to the hostile creature, and waits next to it until it dies.
//! A play on the simulation plans the commands; the client sends them and
//! checks each reply against a replay of the world, which gives every
//! message the server must send.

use std::net::SocketAddr;
use std::sync::OnceLock;

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_core::time::{ActionCost, Time};
use ash_protocol::message::{
    Action, ChangeKind as WireKind, ClientMessage, Died, Offer, Outcome as WireOutcome,
    PerceivedCorpse, PerceivedEntity, ResumeToken, ServerMessage, Snapshot,
};
use ash_sim::action::Action as SimAction;
use ash_sim::body::Body;
use ash_sim::body::plan::BodyPlan;
use ash_sim::death::Died as SimDied;
use ash_sim::perception::{ChangeKind, Outcome, PerceivedChange};
use ash_sim::world::World;

use connection::{Socket, send};
use perceived_message::perceived;
use reply::reply;
use server::start_server;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/approach.rs"]
mod approach;
#[path = "websocket/change.rs"]
mod change;
#[path = "websocket/chase.rs"]
mod chase;
#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/disposition.rs"]
mod disposition;
#[path = "websocket/health.rs"]
mod health;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/perceived_message.rs"]
mod perceived_message;
#[path = "websocket/reply.rs"]
mod reply;
#[path = "websocket/server.rs"]
mod server;
#[path = "websocket/token.rs"]
mod token;

/// D18, B42: a stranger holds 50 points over its blood and its parts, at a
/// healing time of 200.
const ELLIPSIS: u64 = 10_000;

/// The commands after which a character that has not died fails the test.
const MOST_COMMANDS: usize = 200;

/// B27: the extra base cost of an action that names no part.
const NO_EXTRA: ActionCost = ActionCost::new(0);

/// B6: the plan of both creatures, whose costs this target prices.
const QUADRUPED: BodyPlan = BodyPlan::Quadruped;

/// The token of a world where the character of the test dies, and no
/// entity is due at the arrival, after it, before the stranger: the arrival
/// is the last change its controller perceives. A predicate on the run
/// (ADR 0006, Consequences).
fn token() -> ResumeToken {
    // Each connection of the test names it: the search runs once.
    static TOKEN: OnceLock<ResumeToken> = OnceLock::new();
    *TOKEN.get_or_init(|| token::token_where(|seed| play(seed).is_some()))
}

/// The play of the test on the skeleton world of `seed`: the character
/// walks to the hostile creature and waits next to it until it dies.
/// Returns the commands, the last one lethal, when the arrival is the last
/// change the controller perceives; `None` otherwise.
fn play(seed: u64) -> Option<Vec<Action>> {
    let mut world = World::skeleton(seed);
    let first = world.awaited();
    let hostile = EntityId::new(1);
    let mut commands = Vec::new();
    for _ in 0..MOST_COMMANDS {
        if let Some(stranger) = world.stranger_of(first) {
            let last = world
                .perceived_changes_of(first)
                .chain(world.perceived_changes_of(stranger))
                .last()
                .is_some_and(|change| {
                    change.entity == stranger && matches!(change.kind, ChangeKind::Arrival(_))
                });
            return last.then_some(commands);
        }
        let action = approach::toward_the_hostile(&world, first, hostile);
        assert_eq!(world.submit(action::to_sim(action)), Ok(()), "{action:?}");
        commands.push(action);
    }
    None
}

fn connect(address: SocketAddr, received: usize) -> Socket {
    let received = u64::try_from(received).expect("a small count");
    connection::connect(address, token(), received)
}

/// R6: the cost of the act of a creature at `speed` that had `outcome`. The
/// direction of a move or an attack changes no cost (R5, A5). B14, B17: the
/// seed pins every hit of this run on a torso, which carries neither think
/// nor walk, so no factor of the body of either creature moves its costs and
/// a whole body prices them.
///
/// B27, B43, B44: a creature that aims names the part of its hit, a part of
/// the biped it strikes, and pays the extra base cost of that part; this
/// target reads no miss of a creature that aims.
fn cost_of(outcome: Outcome, speed: Speed, aims: bool) -> u64 {
    let (action, extra) = match outcome {
        Outcome::Hit { part, .. } if aims => {
            let Some(planned) = BodyPlan::Biped.planned(part) else {
                panic!("a biped holds no {part:?}")
            };
            (
                SimAction::Attack {
                    direction: Direction::North,
                    aim: Some(part),
                },
                planned.extra_base_cost(),
            )
        }
        Outcome::Missed(_) if aims => panic!("a missed aim names no part"),
        Outcome::Waited => (SimAction::Wait, NO_EXTRA),
        Outcome::Stepped(direction) => (SimAction::Move(direction), NO_EXTRA),
        Outcome::Bumped(_) => (SimAction::Move(Direction::North), NO_EXTRA),
        Outcome::Hit { .. } | Outcome::Missed(_) => (SimAction::attack(Direction::North), NO_EXTRA),
        Outcome::Warned(target) => (SimAction::Warn(target), NO_EXTRA),
    };
    action
        .cost(QUADRUPED, Body::whole(QUADRUPED, 0), speed, extra)
        .units()
}

/// The client's side of the session and the replay that predicts it.
struct Session {
    socket: Socket,
    world: World,
    /// The first character the client's controller drove.
    first: EntityId,
    /// The creatures in their order of creation (F2), with their speeds
    /// (C34). Both start neutral (C5), so no disposition names them.
    hostile: (EntityId, Speed),
    neutral: (EntityId, Speed),
    /// The play of the test on the world of the token.
    commands: Vec<Action>,
}

impl Session {
    /// Opens the session: the greeting is the snapshot of the character and
    /// its turn.
    fn open(address: SocketAddr) -> Self {
        let seed = ash_server::world_seed(token());
        let commands = play(seed).expect("the world of the token plays the test");
        let world = World::skeleton(seed);
        let first = world.awaited();
        let mut socket = connect(address, 0);
        let greeting = reply(&mut socket);
        let session = Self {
            socket,
            world,
            first,
            hostile: (EntityId::new(1), Speed::new(1)),
            neutral: (EntityId::new(2), Speed::new(2)),
            commands,
        };
        assert_eq!(greeting, [session.snapshot(first), session.awaited(first)]);
        session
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
            .map(|&change| perceived(change))
            .collect()
    }

    /// The first character takes `action`. Returns the reply, after
    /// checking it against the replay: the changes since the command, the
    /// snapshot of a stranger that arrived meanwhile, then its turn.
    fn command(&mut self, action: Action) -> Vec<ServerMessage> {
        let entity = self.first;
        let seen = self.controller().len();
        send(&mut self.socket, ClientMessage::Command { entity, action });
        let reply = reply(&mut self.socket);
        assert_eq!(self.world.submit(action::to_sim(action)), Ok(()));
        let mut expected = self.changes_since(seen);
        let driven = self.world.stranger_of(entity).unwrap_or(entity);
        if driven != entity {
            expected.push(self.snapshot(driven));
        }
        expected.push(self.awaited(driven));
        assert_eq!(reply, expected, "after {action:?}");
        reply
    }

    /// The snapshot of `character` as the server must send it.
    fn snapshot(&self, character: EntityId) -> ServerMessage {
        let snapshot = self.world.snapshot(character);
        ServerMessage::Snapshot(Snapshot {
            time: snapshot.time,
            width: snapshot.width,
            terrain: snapshot.terrain,
            entities: snapshot
                .entities
                .into_iter()
                .map(|perceived| PerceivedEntity {
                    entity: perceived.entity,
                    position: perceived.position,
                    disposition: perceived.disposition.map(disposition::to_wire),
                    health: health::to_wire(perceived.health),
                })
                .collect(),
            corpses: snapshot
                .corpses
                .into_iter()
                .map(|corpse| PerceivedCorpse {
                    position: corpse.position,
                    died: match corpse.died {
                        SimDied::Character => Died::Character,
                        SimDied::Creature => Died::Creature,
                    },
                    entity: corpse.entity,
                })
                .collect(),
            blood_marks: snapshot
                .blood_marks
                .into_iter()
                .map(|mark| mark.position)
                .collect(),
        })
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

    /// The client sends the commands of the play, the last one lethal.
    /// Returns the count of changes before the lethal command, and the
    /// reply to it.
    fn until_dead(&mut self) -> (usize, Vec<ServerMessage>) {
        let mut lethal = (0, Vec::new());
        for action in self.commands.clone() {
            let seen = self.controller().len();
            lethal = (seen, self.command(action));
        }
        lethal
    }
}

#[test]
fn the_lethal_reply_holds_the_hit_the_death_the_arrival_10_000_later_and_the_stranger() {
    let mut session = Session::open(start_server());
    let first = session.first;
    let (seen, lethal) = session.until_dead();
    let stranger = session.world.stranger_of(first).expect("a stranger");

    // D10, D17: the changes since the command end with the lethal hit, the
    // death and the arrival, stamped 10 000 later. The snapshot of the
    // stranger and its turn follow. Nothing between the death and the
    // arrival reaches the client.
    let died = session
        .world
        .perceived_changes()
        .iter()
        .find(|change| change.entity == first && change.kind == ChangeKind::Death)
        .map(|change| change.time.units())
        .expect("the character died");
    let arrival = session.world.position(stranger);
    let mut expected = session.changes_since(seen);
    expected.push(session.snapshot(stranger));
    expected.push(session.awaited(stranger));
    assert_eq!(lethal, expected);
    // B36: the lethal hit names the part its draw landed on, whichever it
    // is: no play of this test pins it.
    let hit = &lethal[lethal.len() - 5];
    assert!(
        matches!(hit, ServerMessage::Perceived(change)
            if change.time == Time::new(died)
                && change.entity == session.hostile.0
                && matches!(change.kind, WireKind::Act(WireOutcome::Hit { target, .. })
                    if target == first)),
        "{hit:?}"
    );
    assert_eq!(
        lethal[lethal.len() - 4..lethal.len() - 2],
        [
            perceived(PerceivedChange {
                time: Time::new(died),
                entity: first,
                kind: ChangeKind::Death,
            }),
            perceived(PerceivedChange {
                time: Time::new(died + ELLIPSIS),
                entity: stranger,
                kind: ChangeKind::Arrival(arrival),
            }),
        ]
    );
    // D19: the world ran meanwhile. Each creature acted when due through
    // the ellipsis: from the cost of a move after the death at the latest,
    // or of the lethal blow for the hostile creature, never more than the
    // cost of a move apart, at its speed (R6, B27). C34, B44: the hostile
    // creature aims, the neutral one does not.
    let span = |entity| {
        let times: Vec<u64> = session
            .world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == entity)
            .map(|change| change.time.units())
            .filter(|time| (died + 1..died + ELLIPSIS).contains(time))
            .collect();
        let longest = times
            .windows(2)
            .map(|pair| match pair[1].checked_sub(pair[0]) {
                Some(gap) => gap,
                None => panic!("the time went back: {pair:?}"),
            })
            .max();
        (times.first().copied(), times.last().copied(), longest)
    };
    let creatures = [(session.hostile, true), (session.neutral, false)];
    let ChangeKind::Act(blow) = session
        .world
        .perceived_changes()
        .iter()
        .find(|change| change.entity == session.hostile.0 && change.time == Time::new(died))
        .map(|change| change.kind)
        .expect("the lethal blow of the hostile creature")
    else {
        panic!("the lethal blow is an act")
    };
    for ((entity, speed), aims) in creatures {
        let (first_act, _, longest) = span(entity);
        let most = SimAction::Move(Direction::North)
            .cost(QUADRUPED, Body::whole(QUADRUPED, 0), speed, NO_EXTRA)
            .units();
        let reach = if aims {
            cost_of(blow, speed, aims)
        } else {
            most
        };
        assert!(
            first_act.is_some_and(|time| time <= died + reach)
                && longest.is_some_and(|gap| gap <= most),
            "{entity:?}: {:?}",
            span(entity)
        );
    }
    // R6: from its last act at the death at the latest, each act of a
    // creature follows the one before it by the cost of that one. Its last
    // act before the arrival leaves it due at the arrival or later, so it
    // lost no turn before the arrival. The hostile creature struck at the
    // death, so its first act after it comes the cost of an attack later.
    let acts = |entity| -> Vec<(u64, Outcome)> {
        session
            .world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == entity)
            .filter_map(|change| match change.kind {
                ChangeKind::Act(outcome) => Some((change.time.units(), outcome)),
                _ => None,
            })
            .collect()
    };
    for ((entity, speed), aims) in creatures {
        let acts = acts(entity);
        let from = acts
            .iter()
            .rposition(|&(time, _)| time <= died)
            .expect("an act before the death");
        for pair in acts[from..].windows(2) {
            let [(time, outcome), (next, _)] = [pair[0], pair[1]];
            assert_eq!(
                next - time,
                cost_of(outcome, speed, aims),
                "{entity:?}: {pair:?}"
            );
        }
        let &(last, outcome) = acts
            .iter()
            .rev()
            .find(|&&(time, _)| time < died + ELLIPSIS)
            .expect("an act before the arrival");
        assert!(
            last + cost_of(outcome, speed, aims) >= died + ELLIPSIS,
            "{entity:?}: {:?}",
            (last, outcome)
        );
    }
    let (hostile, speed) = session.hostile;
    let acts = acts(hostile);
    // B36, B27: the lethal hit names the part its aim drew, whose weight
    // prices the blow, so the test takes the outcome the world holds.
    let &(_, lethal) = acts
        .iter()
        .find(|&&(time, _)| time == died)
        .expect("the lethal hit of the hostile creature");
    let after_the_death = acts
        .into_iter()
        .find(|&(time, _)| time > died)
        .map(|(time, _)| time);
    assert_eq!(after_the_death, Some(died + cost_of(lethal, speed, true)));
}

#[test]
fn a_later_connection_at_each_count_receives_the_rest_through_the_arrival() {
    let address = start_server();
    let mut session = Session::open(address);
    let first = session.first;
    let (_, lethal) = session.until_dead();
    let stranger = session.world.stranger_of(first).expect("a stranger");
    let now = &lethal[lethal.len() - 2..];

    // R17, D11: at each count, the rest of the changes, the last of them
    // the arrival, then the snapshot of the stranger and its turn.
    let all = session.controller();
    assert!(
        matches!(all.last(), Some(change) if change.entity == stranger
            && matches!(change.kind, ChangeKind::Arrival(_))),
        "{all:?}"
    );
    for received in 0..=all.len() {
        session.socket = connect(address, received);
        let mut expected = session.changes_since(received);
        expected.extend_from_slice(now);
        assert_eq!(reply(&mut session.socket), expected, "{received} held");
    }
}
