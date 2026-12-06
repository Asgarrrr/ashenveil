//! Acceptance of spec 0003, slice S6, over WebSocket: the hostile creature
//! of the skeleton world strikes the client's character, and kills it (A13,
//! D9).
//!
//! The client walks its character to the hostile creature and keeps it
//! there, waiting. A play on the simulation plans the commands; the client
//! sends them and checks each reply against a replay of the world, which
//! gives every message the server must send.

use std::net::SocketAddr;

use ash_core::entity::EntityId;
use ash_core::tile::Direction;
use ash_core::time::Time;
use ash_protocol::message::{
    Action, ChangeKind as WireKind, ClientMessage, Died, Offer, Outcome as WireOutcome,
    Part as WirePart, PerceivedChange as WireChange, PerceivedCorpse, PerceivedEntity, ResumeToken,
    ServerMessage, Snapshot,
};
use ash_sim::body::plan::Part;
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
#[path = "websocket/body.rs"]
#[expect(dead_code, reason = "the test pins one hurt part: only `with`")]
mod body;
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

/// The commands after which a character that has not died fails the test.
const MOST_COMMANDS: usize = 200;

/// The token of a world where the character of the test dies, and the
/// neutral creature, due at the time of the stranger's arrival, acts before
/// the stranger (D9): the last change its controller perceives before the
/// stranger's turn. A predicate on the run (ADR 0006, Consequences).
fn token() -> ResumeToken {
    token::token_where(|seed| play(seed).is_some())
}

/// The commands of the test.
struct Play {
    /// `toward_the_hostile` for the first character, up to the command
    /// that kills it.
    commands: Vec<Action>,
    /// The rank in `commands` of the first command whose reply holds a hit
    /// of the hostile creature on the character.
    first_hit: usize,
    /// The step the stranger takes then, onto a tile no creature holds.
    step: Direction,
}

/// The play of the test on the skeleton world of `seed`. `None` on a world
/// where the character does not die, where the first hit on it lands
/// anywhere but its torso, or where the stranger's turn is not the one the
/// token asks for.
fn play(seed: u64) -> Option<Play> {
    let mut world = World::skeleton(seed);
    let first = world.awaited();
    let (hostile, neutral) = (EntityId::new(1), EntityId::new(2));
    let mut commands = Vec::new();
    let mut first_hit = None;
    for _ in 0..MOST_COMMANDS {
        if let Some(stranger) = world.stranger_of(first) {
            let controller: Vec<PerceivedChange> = world
                .perceived_changes_of(first)
                .chain(world.perceived_changes_of(stranger))
                .collect();
            let ordered = matches!(
                controller[..],
                [.., arrival, act] if arrival.entity == stranger
                    && matches!(arrival.kind, ChangeKind::Arrival(_))
                    && act.entity == neutral
                    && act.time == arrival.time
                    && matches!(act.kind, ChangeKind::Act(_))
            );
            let from = world.position(stranger);
            let held = [world.position(hostile), world.position(neutral)];
            let step = world
                .offers()
                .into_iter()
                .find_map(|offer| match offer.action {
                    ash_sim::action::Action::Move(direction)
                        if !held.contains(&from.step(direction)) =>
                    {
                        Some(direction)
                    }
                    _ => None,
                })?;
            // B25: the first hit lands on the torso, so the numbers the
            // test pins are literal.
            let (first_hit, part) = first_hit?;
            return (ordered && part == Part::Torso).then_some(Play {
                commands,
                first_hit,
                step,
            });
        }
        let seen = world.perceived_changes_of(first).count();
        let action = approach::toward_the_hostile(&world, first, hostile);
        assert_eq!(world.submit(action::to_sim(action)), Ok(()), "{action:?}");
        let hit = world
            .perceived_changes_of(first)
            .skip(seen)
            .find_map(|change| match change.kind {
                ChangeKind::Act(Outcome::Hit { target, part })
                    if (change.entity, target) == (hostile, first) =>
                {
                    Some(part)
                }
                _ => None,
            });
        if let Some(part) = hit
            && first_hit.is_none()
        {
            first_hit = Some((commands.len(), part));
        }
        commands.push(action);
    }
    None
}

fn connect(address: SocketAddr, token: ResumeToken) -> Socket {
    connection::connect(address, token, 0)
}

/// The client's side of the session and the replay that predicts it.
struct Session {
    socket: Socket,
    world: World,
    /// The first character the client's controller drove.
    first: EntityId,
    /// The creatures of the skeleton world, hostile then neutral.
    hostile: EntityId,
    neutral: EntityId,
}

impl Session {
    /// Opens the session: the greeting is the snapshot of the character and
    /// its turn. Returns it with the play of the test on its world.
    fn open(address: SocketAddr) -> (Self, Play) {
        let token = token();
        let seed = ash_server::world_seed(token);
        let play = play(seed).expect("the world of the token plays the test");
        let world = World::skeleton(seed);
        let first = world.awaited();
        // F2: the creatures in their order of creation. Both start neutral
        // (C5), so no disposition names them.
        let (hostile, neutral) = (EntityId::new(1), EntityId::new(2));
        let mut socket = connect(address, token);
        let greeting = reply(&mut socket);
        let session = Self {
            socket,
            world,
            first,
            hostile,
            neutral,
        };
        assert_eq!(greeting, [session.snapshot(first), session.awaited()]);
        (session, play)
    }

    /// The character the client's controller drives now (D6).
    fn driven(&self) -> EntityId {
        let mut character = self.first;
        while let Some(stranger) = self.world.stranger_of(character) {
            character = stranger;
        }
        character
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

    /// The driven character takes `action`. Returns the reply, after
    /// checking it against the replay: the changes since the command, the
    /// snapshot of a stranger that arrived meanwhile, then its turn.
    fn command(&mut self, action: Action) -> Vec<ServerMessage> {
        let entity = self.driven();
        let seen = self.controller().len();
        send(&mut self.socket, ClientMessage::Command { entity, action });
        let reply = reply(&mut self.socket);
        assert_eq!(self.world.submit(action::to_sim(action)), Ok(()));

        let mut expected: Vec<ServerMessage> = self.controller()[seen..]
            .iter()
            .map(|&change| ServerMessage::Perceived(change::to_wire(change)))
            .collect();
        let driven = self.driven();
        if driven != entity {
            expected.push(self.snapshot(driven));
        }
        expected.push(self.awaited());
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

    /// The turn of the driven character as the server must send it.
    fn awaited(&self) -> ServerMessage {
        let character = self.driven();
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

#[test]
fn a_reply_holds_a_hit_by_the_creature_then_the_numbers_of_the_body_of_the_character() {
    let (mut session, play) = Session::open(start_server());
    let (character, hostile) = (session.first, session.hostile);
    // B36: a hit names the part its draw landed on; the play requires the
    // torso for the first one.
    let is_hit = |message: &ServerMessage| {
        matches!(message, ServerMessage::Perceived(change)
            if change.entity == hostile
                && matches!(change.kind, WireKind::Act(WireOutcome::Hit { target, .. })
                    if target == character))
    };

    let mut reply = Vec::new();
    for &action in &play.commands[..=play.first_hit] {
        reply = session.command(action);
    }

    // A precondition, not a claim: the token search already requires this
    // hit, and each reply equals the replay.
    let hit = reply.iter().position(is_hit);
    assert!(hit.is_some(), "the creature did not hit the character");
    let hit = hit.expect("asserted above");
    // A11, B6, B8, B33: right after the first hit, the numbers of its own
    // body, at the time of the hit: its torso at 5 of 8, every other part
    // whole, whole blood, and the drain of the one wound it carries, 1 per
    // 100 time units and 3 in all (B20, B21).
    let ServerMessage::Perceived(hit_change) = reply[hit] else {
        unreachable!("the position matched a perceived change");
    };
    assert_eq!(
        reply[hit + 1],
        ServerMessage::Perceived(WireChange {
            time: hit_change.time,
            entity: character,
            kind: WireKind::Health(body::draining(
                body::with(WirePart::Torso, 5),
                body::BLOOD,
                1,
                3
            )),
        }),
        "{reply:?}"
    );
}

#[test]
fn the_lethal_reply_holds_the_act_of_the_neutral_creature_before_the_turn_of_the_stranger() {
    let (mut session, play) = Session::open(start_server());
    let character = session.first;

    let mut reply = Vec::new();
    for action in play.commands {
        reply = session.command(action);
    }
    let stranger = session.driven();

    // D9, D10: the lethal hit and the death at one time, the arrival 10 000
    // later (D18), then the act of the neutral creature, due at the time of
    // the arrival. The snapshot of the stranger and its turn come last.
    let died = session
        .world
        .perceived_changes()
        .iter()
        .find(|change| (change.entity, change.kind) == (character, ChangeKind::Death))
        .map(|change| change.time)
        .expect("the character died");
    let time = Time::new(died.units() + 10_000);
    assert_eq!(session.world.clock(), time);
    let arrival = session.world.position(stranger);
    let [.., hit, death, arrived, neutral_act, snapshot, turn] = &reply[..] else {
        panic!("{reply:?}");
    };
    // B36: the lethal hit names the part its draw landed on, whichever it
    // is: no play of this test pins the last one.
    assert!(
        matches!(hit, ServerMessage::Perceived(change)
            if change.time == died
                && change.entity == session.hostile
                && matches!(change.kind, WireKind::Act(WireOutcome::Hit { target, .. })
                    if target == character)),
        "{hit:?}"
    );
    assert_eq!(
        [death, arrived],
        [
            &perceived(PerceivedChange {
                time: died,
                entity: character,
                kind: ChangeKind::Death,
            }),
            &perceived(PerceivedChange {
                time,
                entity: stranger,
                kind: ChangeKind::Arrival(arrival),
            }),
        ]
    );
    assert!(
        matches!(neutral_act, ServerMessage::Perceived(change)
            if change.time == time
                && change.entity == session.neutral
                && matches!(change.kind, WireKind::Act(_))),
        "{neutral_act:?}"
    );
    assert_eq!(snapshot, &session.snapshot(stranger));
    assert!(
        matches!(turn, ServerMessage::Awaited { entity, .. } if *entity == stranger),
        "{turn:?}"
    );

    // The next command moves the stranger.
    let reply = session.command(Action::Move(play.step));
    assert_eq!(
        reply.first(),
        Some(&perceived(PerceivedChange {
            time,
            entity: stranger,
            kind: ChangeKind::Act(Outcome::Stepped(play.step)),
        })),
        "{reply:?}"
    );
    assert_eq!(session.world.position(stranger), arrival.step(play.step));
}
