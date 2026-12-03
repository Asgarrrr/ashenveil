//! The web client's codec: `ash-protocol` compiled to WASM, so the browser
//! and the server share one codec.
//!
//! Only free functions cross the boundary. A decoded message crosses as JSON
//! text; `web/src/protocol.ts` declares its shape. Times and costs become
//! JSON numbers, exact up to 2^53 time units.

use ash_protocol::message::{
    Action, ChangeKind, ClientMessage, Condition, Died, Direction, Disposition, EntityId, Offer,
    Outcome, PerceivedChange, PerceivedCorpse, PerceivedEntity, PerceivedHealth, ResumeToken,
    ServerMessage, Snapshot, Terrain,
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
    named_direction(direction).map(|direction| command(entity, Action::Attack(direction)))
}

fn named_direction(name: &str) -> Option<Direction> {
    Direction::ALL
        .into_iter()
        .find(|candidate| direction_name(*candidate) == name)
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
            time_to_full_hit_points,
        } => format!(
            concat!(
                r#"{{"kind":"awaited","time":{},"entity":{},"actions":[{}],"#,
                r#""healing_time":{},"waiting_time":{},"time_to_full_hit_points":{}}}"#
            ),
            time.units(),
            entity.get(),
            list(offers, offer_json),
            healing_time,
            waiting_time,
            time_to_full_hit_points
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
            let health = match *health {
                PerceivedHealth::HitPoints { current, max } => {
                    format!(r#"{{"kind":"hit_points","current":{current},"max":{max}}}"#)
                }
                PerceivedHealth::Condition(condition) => format!(
                    r#"{{"kind":"condition","condition":"{}"}}"#,
                    condition_name(condition)
                ),
            };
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
    format!(
        r#"{{"kind":"snapshot","time":{},"width":{},"terrain":[{terrain}],"entities":[{entities}],"corpses":[{corpses}]}}"#,
        snapshot.time.units(),
        snapshot.width
    )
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
        Action::Attack(direction) => format!(
            r#"{{"kind":"attack","direction":"{}"}}"#,
            direction_name(direction)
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
        ChangeKind::HitPoints { current, max } => {
            ("hit_points", format!(r#","current":{current},"max":{max}"#))
        }
        ChangeKind::Wound(part) => {
            let part = match part {
                ash_protocol::message::Part::Head => "head",
                ash_protocol::message::Part::Torso => "torso",
                ash_protocol::message::Part::Arm => "arm",
                ash_protocol::message::Part::Leg => "leg",
            };
            ("wound", format!(r#","part":"{part}""#))
        }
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
        Outcome::Hit(hit) => target("hit", hit),
        Outcome::Missed(missed) => target("missed", missed),
    }
}

/// The JSON of each item, comma-separated.
fn list<T>(items: &[T], json: impl Fn(&T) -> String) -> String {
    items.iter().map(json).collect::<Vec<_>>().join(",")
}

#[cfg(test)]
mod tests;
