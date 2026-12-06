//! The web client's codec: `ash-protocol` compiled to WASM, so the browser
//! and the server share one codec.
//!
//! Only free functions cross the boundary. A decoded message crosses as JSON
//! text; `web/src/protocol.ts` declares its shape. Times and costs become
//! JSON numbers, exact up to 2^53 time units.

use ash_protocol::message::{
    Action, BodyPlan, Carried, ChangeKind, ClientMessage, Condition, Died, Direction, Disposition,
    EntityId, Function, Offer, Outcome, OwnHealth, Part, PartState, PerceivedChange,
    PerceivedCorpse, PerceivedEntity, PerceivedHealth, ResumeToken, SensedHealth, ServerMessage,
    Snapshot, Terrain,
};
use wasm_bindgen::prelude::wasm_bindgen;

/// The server message `bytes` hold, as JSON; `None` when they do not decode.
#[wasm_bindgen]
pub fn decode_server_message(bytes: &[u8]) -> Option<String> {
    ServerMessage::decode(bytes)
        .ok()
        .map(|message| message_json(&message))
}

/// The first message of a connection: take the controller of the world
/// `token` names, having received `received` of its perceived changes.
#[wasm_bindgen]
pub fn encode_hello(token: u128, received: u64) -> Vec<u8> {
    ClientMessage::Hello {
        token: ResumeToken(token),
        received,
    }
    .encode()
}

/// `entity` waits.
#[wasm_bindgen]
pub fn encode_wait(entity: u32) -> Vec<u8> {
    command(entity, Action::Wait)
}

/// `entity` moves toward `direction`, a name the decoded JSON uses; `None`
/// for any other name.
#[wasm_bindgen]
pub fn encode_move(entity: u32, direction: &str) -> Option<Vec<u8>> {
    named_direction(direction).map(|direction| command(entity, Action::Move(direction)))
}

/// `entity` attacks toward `direction`, a name the decoded JSON uses; `None`
/// for any other name.
#[wasm_bindgen]
pub fn encode_attack(entity: u32, direction: &str) -> Option<Vec<u8>> {
    named_direction(direction).map(|direction| {
        command(
            entity,
            Action::Attack {
                direction,
                aim: None,
            },
        )
    })
}

/// B26: `entity` attacks toward `direction` and names `part`, both names the
/// decoded JSON uses; `None` for any other name.
#[wasm_bindgen]
pub fn encode_aimed_attack(entity: u32, direction: &str, part: &str) -> Option<Vec<u8>> {
    let direction = named_direction(direction)?;
    let aim = named_part(part)?;
    Some(command(
        entity,
        Action::Attack {
            direction,
            aim: Some(aim),
        },
    ))
}

fn named_direction(name: &str) -> Option<Direction> {
    Direction::ALL
        .into_iter()
        .find(|candidate| direction_name(*candidate) == name)
}

/// Reading 12: the parts of this version are the union of the two plans, so
/// a name the JSON uses names a part of one of them.
fn named_part(name: &str) -> Option<Part> {
    [BodyPlan::Biped, BodyPlan::Quadruped]
        .into_iter()
        .flat_map(BodyPlan::parts)
        .copied()
        .find(|candidate| part_name(*candidate) == name)
}

fn command(entity: u32, action: Action) -> Vec<u8> {
    ClientMessage::Command {
        entity: EntityId::new(entity),
        action,
    }
    .encode()
}

fn direction_name(direction: Direction) -> &'static str {
    match direction {
        Direction::North => "north",
        Direction::NorthEast => "northeast",
        Direction::East => "east",
        Direction::SouthEast => "southeast",
        Direction::South => "south",
        Direction::SouthWest => "southwest",
        Direction::West => "west",
        Direction::NorthWest => "northwest",
    }
}

fn message_json(message: &ServerMessage) -> String {
    match message {
        ServerMessage::Snapshot(snapshot) => snapshot_json(snapshot),
        ServerMessage::Awaited {
            time,
            entity,
            offers,
            healing_time,
            waiting_time,
            time_to_a_whole_body,
        } => format!(
            concat!(
                r#"{{"kind":"awaited","time":{},"entity":{},"actions":[{}],"#,
                r#""healing_time":{},"waiting_time":{},"time_to_a_whole_body":{}}}"#
            ),
            time.units(),
            entity.get(),
            list(offers, offer_json),
            healing_time,
            waiting_time,
            time_to_a_whole_body
        ),
        ServerMessage::Perceived(change) => format!(
            r#"{{"kind":"perceived","change":{}}}"#,
            change_json(*change)
        ),
        ServerMessage::Refused => r#"{"kind":"refused"}"#.to_owned(),
        ServerMessage::Quarantined => r#"{"kind":"quarantined"}"#.to_owned(),
        ServerMessage::ControllerTaken => r#"{"kind":"controller_taken"}"#.to_owned(),
    }
}

fn snapshot_json(snapshot: &Snapshot) -> String {
    let terrain = list(&snapshot.terrain, |terrain| {
        match terrain {
            Terrain::Floor => r#""floor""#,
            Terrain::Wall => r#""wall""#,
        }
        .to_owned()
    });
    let entities = list(
        &snapshot.entities,
        |PerceivedEntity {
             entity,
             position,
             disposition,
             health,
         }| {
            let disposition = disposition.map_or_else(
                || "null".to_owned(),
                |disposition| format!(r#""{}""#, disposition_name(disposition)),
            );
            let health = health_json(*health);
            format!(
                r#"{{"entity":{},"position":{{"x":{},"y":{},"z":{}}},"disposition":{disposition},"health":{health}}}"#,
                entity.get(),
                position.x,
                position.y,
                position.z
            )
        },
    );
    let corpses = list(
        &snapshot.corpses,
        |PerceivedCorpse {
             position,
             died,
             entity,
         }| {
            let died = match died {
                Died::Character => "character",
                Died::Creature => "creature",
            };
            let entity =
                entity.map_or_else(|| "null".to_owned(), |entity| entity.get().to_string());
            format!(
                r#"{{"position":{{"x":{},"y":{},"z":{}}},"died":"{died}","entity":{entity}}}"#,
                position.x, position.y, position.z
            )
        },
    );
    let blood_marks = list(&snapshot.blood_marks, |position| {
        format!(
            r#"{{"x":{},"y":{},"z":{}}}"#,
            position.x, position.y, position.z
        )
    });
    format!(
        r#"{{"kind":"snapshot","time":{},"width":{},"terrain":[{terrain}],"entities":[{entities}],"corpses":[{corpses}],"blood_marks":[{blood_marks}]}}"#,
        snapshot.time.units(),
        snapshot.width
    )
}

/// B33, B34: the numbers of the character's own body, or the signs another
/// body shows. The parts come in plan order, each named by its part.
fn health_json(health: PerceivedHealth) -> String {
    match health {
        PerceivedHealth::Own(OwnHealth {
            body,
            blood,
            blood_max,
            bleeding,
            still_to_drain,
        }) => {
            let parts = body
                .parts()
                .map(|(part, points)| {
                    format!(
                        r#"{{"part":"{}","current":{},"max":{}}}"#,
                        part_name(part),
                        points.current,
                        points.max
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                r#"{{"kind":"own","plan":"{}","parts":[{parts}],"blood":{blood},"blood_max":{blood_max},"bleeding":{bleeding},"still_to_drain":{still_to_drain}}}"#,
                plan_name(body.plan())
            )
        }
        PerceivedHealth::Sensed(SensedHealth {
            body,
            bleeds,
            condition,
            can_strike,
        }) => {
            let parts = body
                .parts()
                .map(|(part, signs)| {
                    format!(
                        r#"{{"part":"{}","state":"{}","carries":[{}]}}"#,
                        part_name(part),
                        part_state_name(signs.state),
                        carried_json(signs.carries)
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            format!(
                r#"{{"kind":"sensed","plan":"{}","parts":[{parts}],"bleeds":{bleeds},"condition":"{}","can_strike":{can_strike}}}"#,
                plan_name(body.plan()),
                condition_name(condition)
            )
        }
    }
}

/// B34: the functions a part carries, in the order of B3.
fn carried_json(carries: Carried) -> String {
    carries
        .functions()
        .map(|function| format!(r#""{}""#, function_name(function)))
        .collect::<Vec<_>>()
        .join(",")
}

fn plan_name(plan: BodyPlan) -> &'static str {
    match plan {
        BodyPlan::Biped => "biped",
        BodyPlan::Quadruped => "quadruped",
    }
}

fn part_name(part: Part) -> &'static str {
    match part {
        Part::Head => "head",
        Part::Eyes => "eyes",
        Part::Torso => "torso",
        Part::RightArm => "right_arm",
        Part::LeftArm => "left_arm",
        Part::RightLeg => "right_leg",
        Part::LeftLeg => "left_leg",
        Part::Jaws => "jaws",
        Part::FrontRightLeg => "front_right_leg",
        Part::FrontLeftLeg => "front_left_leg",
        Part::RearRightLeg => "rear_right_leg",
        Part::RearLeftLeg => "rear_left_leg",
    }
}

fn part_state_name(state: PartState) -> &'static str {
    match state {
        PartState::Unhurt => "unhurt",
        PartState::Hurt => "hurt",
        PartState::OutOfUse => "out_of_use",
    }
}

fn function_name(function: Function) -> &'static str {
    match function {
        Function::Live => "live",
        Function::Walk => "walk",
        Function::Strike => "strike",
        Function::See => "see",
        Function::Think => "think",
        Function::Retain => "retain",
    }
}

fn offer_json(offer: &Offer) -> String {
    format!(
        r#"{{"action":{},"cost":{}}}"#,
        action_json(offer.action),
        offer.cost.units()
    )
}

fn action_json(action: Action) -> String {
    match action {
        Action::Wait => r#"{"kind":"wait"}"#.to_owned(),
        Action::Move(direction) => format!(
            r#"{{"kind":"move","direction":"{}"}}"#,
            direction_name(direction)
        ),
        // B26: an aimed attack names the part it lands on; a plain attack
        // names none.
        Action::Attack { direction, aim } => format!(
            r#"{{"kind":"attack","direction":"{}","aim":{}}}"#,
            direction_name(direction),
            aim.map_or_else(
                || "null".to_owned(),
                |part| format!(r#""{}""#, part_name(part))
            )
        ),
    }
}

fn change_json(change: PerceivedChange) -> String {
    let (kind, field) = match change.kind {
        ChangeKind::Act(outcome) => ("act", format!(r#","outcome":{}"#, outcome_json(outcome))),
        ChangeKind::Death => ("death", String::new()),
        ChangeKind::Condition(condition) => (
            "condition",
            format!(r#","condition":"{}""#, condition_name(condition)),
        ),
        ChangeKind::Disposition(disposition) => (
            "disposition",
            format!(r#","disposition":"{}""#, disposition_name(disposition)),
        ),
        ChangeKind::Arrival(position) => (
            "arrival",
            format!(
                r#","position":{{"x":{},"y":{},"z":{}}}"#,
                position.x, position.y, position.z
            ),
        ),
        ChangeKind::Health(own) => (
            "health",
            format!(r#","health":{}"#, health_json(PerceivedHealth::Own(own))),
        ),
        ChangeKind::PartState { part, state } => (
            "part_state",
            format!(
                r#","part":"{}","state":"{}""#,
                part_name(part),
                part_state_name(state)
            ),
        ),
        ChangeKind::Bleeds(bleeds) => ("bleeds", format!(r#","bleeds":{bleeds}"#)),
        ChangeKind::Strikes(strikes) => ("strikes", format!(r#","strikes":{strikes}"#)),
        ChangeKind::BloodMark(position) => (
            "blood_mark",
            format!(
                r#","position":{{"x":{},"y":{},"z":{}}}"#,
                position.x, position.y, position.z
            ),
        ),
    };
    format!(
        r#"{{"kind":"{kind}","time":{},"entity":{}{field}}}"#,
        change.time.units(),
        change.entity.get()
    )
}

fn condition_name(condition: Condition) -> &'static str {
    match condition {
        Condition::Unhurt => "unhurt",
        Condition::Wounded => "wounded",
        Condition::BadlyWounded => "badly_wounded",
        Condition::Dying => "dying",
    }
}

fn disposition_name(disposition: Disposition) -> &'static str {
    match disposition {
        Disposition::Hostile => "hostile",
        Disposition::Neutral => "neutral",
        Disposition::Warning => "warning",
    }
}

fn outcome_json(outcome: Outcome) -> String {
    let target =
        |kind: &str, target: EntityId| format!(r#"{{"kind":"{kind}","target":{}}}"#, target.get());
    match outcome {
        Outcome::Stepped(direction) => format!(
            r#"{{"kind":"stepped","direction":"{}"}}"#,
            direction_name(direction)
        ),
        Outcome::Waited => r#"{"kind":"waited"}"#.to_owned(),
        Outcome::Bumped(bumped) => target("bumped", bumped),
        Outcome::Hit { target: hit, part } => format!(
            r#"{{"kind":"hit","target":{},"part":"{}"}}"#,
            hit.get(),
            part_name(part)
        ),
        Outcome::Missed(missed) => target("missed", missed),
        Outcome::Warned(warned) => target("warned", warned),
    }
}

/// The JSON of each item, comma-separated.
fn list<T>(items: &[T], json: impl Fn(&T) -> String) -> String {
    items.iter().map(json).collect::<Vec<_>>().join(",")
}

#[cfg(test)]
mod tests;
