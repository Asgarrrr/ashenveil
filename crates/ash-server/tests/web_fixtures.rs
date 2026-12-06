//! The fixtures of the web client's `web_model` test, in
//! `web/tests/fixtures/`, are recordings of this server. Each test records
//! its session again and compares the bytes with the fixture. A change of
//! what a world sends, such as its seed derivation or its creature start,
//! then fails here instead of leaving `web_model` green on stale bytes.
//! When the change is meant, write the new recording into the fixture.
//!
//! The fixtures `walk`, `reconnected`, `bump`, `attack` and `death` are
//! recordings of the near entry: on the larger map of spec 0005, S2, the
//! creatures of `serve` start too far for a creature to reach the character
//! in a few commands. `stranger` is a recording of the struck entry.

use std::net::SocketAddr;

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_protocol::message::{Action, ClientMessage, Direction, ResumeToken, ServerMessage};
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::perception::{ChangeKind, Outcome};
use ash_sim::world::World;
use tungstenite::Message;

use Direction::{East, North, NorthWest, South, SouthEast};

use connection::{Socket, send};
use location::lands_on;
use near::start_near_server;
use struck::start_struck_server;

#[path = "websocket/action.rs"]
mod action;
#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/location.rs"]
mod location;
#[path = "websocket/near.rs"]
mod near;
#[path = "websocket/strike.rs"]
mod strike;
#[path = "websocket/struck.rs"]
mod struck;
#[path = "websocket/token.rs"]
mod token;

/// The entities of the near world, in their order of creation (F2).
const CHARACTER: EntityId = EntityId::new(0);
const HOSTILE: EntityId = EntityId::new(1);
const NEUTRAL: EntityId = EntityId::new(2);

/// `world` after each of `commands` it accepts.
fn played(mut world: World, commands: &[Action]) -> World {
    for &command in commands {
        // A refused command advances nothing, as on the server (R10).
        let _ = world.submit(action::to_sim(command));
    }
    world
}

/// The time and the outcome of each act of `entity` on `world`.
fn acts(world: &World, entity: EntityId) -> Vec<(u64, Outcome)> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity)
        .filter_map(|change| match change.kind {
            ChangeKind::Act(outcome) => Some((change.time.units(), outcome)),
            _ => None,
        })
        .collect()
}

/// Whether `entity` stands next to the character of `world`.
fn next_to_the_character(world: &World, entity: EntityId) -> bool {
    let (from, to): (TilePosition, TilePosition) =
        (world.position(CHARACTER), world.position(entity));
    from.x.abs_diff(to.x).max(from.y.abs_diff(to.y)) == 1
}

/// The commands of the walk fixture, before a second connection takes the
/// controller.
const WALK: [Action; 4] = [
    Action::Move(East),
    Action::Move(North),
    Action::Wait,
    Action::Move(SouthEast),
];

/// The token of the walk fixture: the character steps east, north is a
/// wall, it waits, then steps southeast; a creature bumps into it on the
/// way (A13), and one creature stands next to it at the end. A predicate on
/// the run (ADR 0006, Consequences).
fn walk_token() -> ResumeToken {
    token::token_where(|seed| {
        let world = played(near::world(seed), &WALK);
        let character = acts(&world, CHARACTER);
        let bumps = |creature| {
            acts(&world, creature)
                .iter()
                .any(|&(_, outcome)| outcome == Outcome::Bumped(CHARACTER))
        };
        character.iter().map(|&(_, outcome)| outcome).eq([
            Outcome::Stepped(East),
            Outcome::Waited,
            Outcome::Stepped(SouthEast),
        ]) && (bumps(HOSTILE) || bumps(NEUTRAL))
            && [HOSTILE, NEUTRAL]
                .iter()
                .filter(|&&creature| next_to_the_character(&world, creature))
                .count()
                == 1
    })
}

/// Two steps southeast, toward the neutral creature.
const TWO_STEPS: [Action; 2] = [Action::Move(SouthEast), Action::Move(SouthEast)];

/// The token of the bump and attack fixtures, one world. After two steps,
/// a move northwest bumps into the neutral creature (R13, A2): the first
/// bump of its recording. An attack there instead is the only attack
/// offered (A3) and the first strike of its recording; it hits, the
/// creature turns hostile at its next turn and strikes the character (C7,
/// A13), then a second attack misses. A predicate on the run (ADR 0006,
/// Consequences).
fn bump_and_attack_token() -> ResumeToken {
    token::token_where(|seed| {
        let outcomes = |world: &World| -> Vec<Outcome> {
            acts(world, CHARACTER)
                .into_iter()
                .map(|(_, outcome)| outcome)
                .collect()
        };
        // The entity and the outcome of the first act of `world` that
        // `found` accepts.
        let first = |world: &World, found: fn(Outcome) -> bool| {
            world
                .perceived_changes()
                .iter()
                .find_map(|change| match change.kind {
                    ChangeKind::Act(outcome) if found(outcome) => Some((change.entity, outcome)),
                    _ => None,
                })
        };
        let stepped = [Outcome::Stepped(SouthEast); 2];
        let before = played(near::world(seed), &TWO_STEPS);
        let bumped = played(before.clone(), &[Action::Move(NorthWest)]);
        let attacks: Vec<Action> = before
            .offers()
            .into_iter()
            .map(|offer| action::to_wire(offer.action))
            // B26: the aimed attacks offered toward the same tile are other
            // actions.
            .filter(|action| matches!(action, Action::Attack { aim: None, .. }))
            .collect();
        let attack = Action::Attack {
            direction: NorthWest,
            aim: None,
        };
        let attacked = played(before, &[attack, attack]);
        // B36: a hit names the part its draw landed on, whichever it is.
        let first_strike = first(&attacked, |outcome| {
            matches!(outcome, Outcome::Hit { .. } | Outcome::Missed(_))
        });
        outcomes(&bumped) == [stepped[0], stepped[1], Outcome::Bumped(NEUTRAL)]
            && first(&bumped, |outcome| matches!(outcome, Outcome::Bumped(_)))
                == Some((CHARACTER, Outcome::Bumped(NEUTRAL)))
            && matches!(
                first_strike,
                Some((actor, Outcome::Hit { target, .. })) if (actor, target) == (CHARACTER, NEUTRAL)
            )
            && attacks == [attack]
            && matches!(
                outcomes(&attacked)[..],
                [
                    Outcome::Stepped(SouthEast),
                    Outcome::Stepped(SouthEast),
                    Outcome::Hit { target: hit, .. },
                    Outcome::Missed(missed),
                ] if (hit, missed) == (NEUTRAL, NEUTRAL)
            )
            && acts(&attacked, NEUTRAL).iter().any(|&(_, outcome)| {
                matches!(
                    outcome,
                    Outcome::Hit { target, .. } | Outcome::Missed(target) if target == CHARACTER
                )
            })
    })
}

/// The commands of the death fixture: two steps toward the hostile
/// creature, a wait while it comes next to the character, two attacks on
/// it, then a step onto its tile.
const DEATH: [Action; 6] = [
    Action::Move(East),
    Action::Move(East),
    Action::Wait,
    Action::Attack {
        direction: East,
        aim: None,
    },
    Action::Attack {
        direction: East,
        aim: None,
    },
    Action::Move(East),
];

/// The token of the death fixture: both attacks hit the hostile creature,
/// the second kills it (A8), it strikes the character in between (A13),
/// then the character steps onto the tile it left, next to the neutral
/// creature. A predicate on the run (ADR 0006, Consequences).
///
/// Two hits kill a quadruped only when both land on the same part that
/// carries its life, the head of 4 points or the torso of 6, since a hit
/// takes 3 (B8, B13): the step onto the tile the creature left asks for it.
/// Both hits come at 0.7, and both land on one carrier at 0.1 squared plus
/// 0.4 squared, the weights of a head and a torso among the 20 of a
/// quadruped (B6): about 8 runs in 100, against the 10 000 tokens the
/// search scans.
fn death_token() -> ResumeToken {
    token::token_where(|seed| {
        let world = played(near::world(seed), &DEATH);
        let character = acts(&world, CHARACTER);
        // B36: each hit names the part its draw landed on, whichever it is.
        let hit_the_hostile =
            |outcome| matches!(outcome, Outcome::Hit { target, .. } if target == HOSTILE);
        let hits: Vec<u64> = character
            .iter()
            .filter(|&&(_, outcome)| hit_the_hostile(outcome))
            .map(|&(time, _)| time)
            .collect();
        matches!(
            character[..],
            [
                (_, Outcome::Stepped(East)),
                (_, Outcome::Stepped(East)),
                (_, Outcome::Waited),
                (_, first),
                (_, second),
                (_, Outcome::Stepped(East)),
            ] if hit_the_hostile(first) && hit_the_hostile(second)
        ) && acts(&world, HOSTILE).iter().any(|&(time, outcome)| {
            (hits[0]..hits[1]).contains(&time)
                && matches!(
                    outcome,
                    Outcome::Hit { target, .. } | Outcome::Missed(target) if target == CHARACTER
                )
        }) && next_to_the_character(&world, NEUTRAL)
    })
}

/// The token of the stranger fixture, on the test entry: the second
/// character strikes once each 100 while the client's character waits. Its
/// first three strikes hit and land on the torso of the client's character,
/// and its fourth hits (A6, B25). A biped torso holds 8 points and a hit
/// takes 3 (B6, B8): the client's character perceives its torso at 5, then
/// at 2, and the third hit takes it out of use and kills it (B13). The
/// fourth strike then lands on the stranger, which perceives the numbers of
/// its own body (B33). A strike hits at 0.7 and the torso weighs 7 of the
/// 20 weights of a biped: a token serves at about one in a hundred, against
/// the 10 000 the search scans.
fn stranger_token() -> ResumeToken {
    let second = EntityId::new(1);
    token::token_where(|seed| {
        (0..3).all(|index| {
            strike::strikes(seed, second, index)
                && lands_on(seed, second, index, BodyPlan::Biped) == Part::Torso
        }) && strike::strikes(seed, second, 3)
    })
}

fn connect(address: SocketAddr, token: ResumeToken) -> Socket {
    connection::connect(address, token, 0)
}

/// The next message from the server.
fn receive(socket: &mut Socket) -> Vec<u8> {
    loop {
        match socket.read() {
            Ok(Message::Binary(bytes)) => return bytes.to_vec(),
            Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => {}
            other => panic!("expected a message, got {other:?}"),
        }
    }
}

/// The greeting, then each of `commands` for the entity of the last turn
/// with every message up to the turn or the refusal it causes. After a
/// death, that turn is the stranger's (D6).
fn record(socket: &mut Socket, commands: &[Action]) -> Vec<Vec<u8>> {
    let mut messages = vec![receive(socket)];
    let awaited = receive(socket);
    let mut entity = match ServerMessage::decode(&awaited) {
        Ok(ServerMessage::Awaited { entity, .. }) => entity,
        other => panic!("expected the first turn, got {other:?}"),
    };
    messages.push(awaited);
    for &action in commands {
        send(socket, ClientMessage::Command { entity, action });
        loop {
            let message = receive(socket);
            let decoded = ServerMessage::decode(&message);
            messages.push(message);
            match decoded {
                Ok(ServerMessage::Perceived(_) | ServerMessage::Snapshot(_)) => {}
                Ok(ServerMessage::Awaited { entity: next, .. }) => {
                    entity = next;
                    break;
                }
                _ => break,
            }
        }
    }
    messages
}

/// Each message as hex, the form the fixtures hold.
fn hex(messages: &[Vec<u8>]) -> Vec<String> {
    messages
        .iter()
        .map(|bytes| bytes.iter().map(|byte| format!("{byte:02x}")).collect())
        .collect()
}

/// The messages fixture `name` holds: a JSON array of hex strings.
fn fixture(name: &str) -> Vec<String> {
    let path = format!(
        "{}/../../web/tests/fixtures/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let json = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    json.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

// The fixtures do not hold the Hello: each token below is the one its
// recording used, found by the predicate of its fixture. To re-record after
// a deliberate change, paste the left side of the failing `assert_eq!` into
// the fixture file: it prints valid JSON.

#[test]
fn the_walk_fixture_is_what_the_server_sends() {
    let token = walk_token();
    let address = start_near_server(token);
    let mut socket = connect(address, token);
    let mut messages = record(&mut socket, &WALK);
    let _newer = connect(address, token);
    messages.push(receive(&mut socket));
    assert_eq!(hex(&messages), fixture("walk.json"));
}

/// The greeting of a reconnection after the walk, from what the first
/// connection received on: the snapshot alone, where the hostile creature
/// targets the character (C5).
#[test]
fn the_reconnected_fixture_is_what_the_server_sends() {
    let token = walk_token();
    let address = start_near_server(token);
    let messages = record(&mut connect(address, token), &WALK);
    let perceived = messages
        .iter()
        .filter(|bytes| {
            matches!(
                ServerMessage::decode(bytes),
                Ok(ServerMessage::Perceived(_))
            )
        })
        .count();
    let received = u64::try_from(perceived).expect("a count");
    let mut newer = connection::connect(address, token, received);
    assert_eq!(hex(&[receive(&mut newer)]), fixture("reconnected.json"));
}

#[test]
fn the_bump_fixture_is_what_the_server_sends() {
    let token = bump_and_attack_token();
    let address = start_near_server(token);
    let mut socket = connect(address, token);
    let messages = record(
        &mut socket,
        &[TWO_STEPS[0], TWO_STEPS[1], Action::Move(NorthWest)],
    );
    assert_eq!(hex(&messages), fixture("bump.json"));
}

#[test]
fn the_attack_fixture_is_what_the_server_sends() {
    let token = bump_and_attack_token();
    let address = start_near_server(token);
    let mut socket = connect(address, token);
    let messages = record(
        &mut socket,
        &[
            TWO_STEPS[0],
            TWO_STEPS[1],
            Action::Attack {
                direction: NorthWest,
                aim: None,
            },
            Action::Attack {
                direction: NorthWest,
                aim: None,
            },
        ],
    );
    assert_eq!(hex(&messages), fixture("attack.json"));
}

#[test]
fn the_death_fixture_is_what_the_server_sends() {
    let token = death_token();
    let address = start_near_server(token);
    let mut socket = connect(address, token);
    let messages = record(&mut socket, &DEATH);
    assert_eq!(hex(&messages), fixture("death.json"));
}

#[test]
fn the_stranger_fixture_is_what_the_server_sends() {
    let token = stranger_token();
    // On this world, the third hit lands on the fourth wait and kills the
    // client's character; the stranger then takes the move south.
    const WAITS: usize = 4;
    let address = start_struck_server(token);
    let mut socket = connect(address, token);
    let mut commands = vec![Action::Wait; WAITS];
    commands.push(Action::Move(South));
    let messages = record(&mut socket, &commands);
    assert_eq!(hex(&messages), fixture("stranger.json"));
}
