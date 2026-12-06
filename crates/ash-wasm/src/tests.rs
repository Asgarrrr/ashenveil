use ash_protocol::message::{PartSigns, PerceivedBody, TilePosition};

use super::*;

/// B6, B33: the bytes of a character's own biped body: the tag of its plan,
/// the count of its parts, then its seven parts in plan order, each its own
/// tag, its points — its tag plus one — and a maximum of 10; then its
/// blood, 15 of 20, its bleeding of 2 per 100 time units and the 5 blood its
/// wounds will still drain. The points pin the plan order against the part
/// tags.
fn own_body_bytes() -> Vec<u8> {
    let mut bytes = vec![0];
    bytes.extend(7_u32.to_le_bytes());
    for tag in 0..7_u8 {
        bytes.push(tag);
        bytes.extend(u32::from(tag + 1).to_le_bytes());
        bytes.extend(10_u32.to_le_bytes());
    }
    bytes.extend(15_u32.to_le_bytes());
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(2_u64.to_le_bytes());
    bytes.extend(5_u32.to_le_bytes());
    bytes
}

/// The JSON `own_body_bytes` crosses as.
const OWN_BODY_JSON: &str = concat!(
    r#"{"kind":"own","plan":"biped","parts":["#,
    r#"{"part":"head","current":1,"max":10},"#,
    r#"{"part":"eyes","current":2,"max":10},"#,
    r#"{"part":"torso","current":3,"max":10},"#,
    r#"{"part":"right_arm","current":4,"max":10},"#,
    r#"{"part":"left_arm","current":5,"max":10},"#,
    r#"{"part":"right_leg","current":6,"max":10},"#,
    r#"{"part":"left_leg","current":7,"max":10}"#,
    r#"],"blood":15,"blood_max":20,"bleeding":2,"still_to_drain":5}"#,
);

#[test]
fn each_direction_name_encodes_the_move_and_the_attack_it_names() {
    let names = [
        ("north", Direction::North),
        ("northeast", Direction::NorthEast),
        ("east", Direction::East),
        ("southeast", Direction::SouthEast),
        ("south", Direction::South),
        ("southwest", Direction::SouthWest),
        ("west", Direction::West),
        ("northwest", Direction::NorthWest),
    ];
    for (name, direction) in names {
        let bytes = encode_move(7, name).unwrap_or_else(|| panic!("{name} is unknown"));
        assert_eq!(
            ClientMessage::decode(&bytes),
            Ok(ClientMessage::Command {
                entity: EntityId::new(7),
                action: Action::Move(direction),
            }),
            "{name}"
        );
        let bytes = encode_attack(7, name).unwrap_or_else(|| panic!("{name} is unknown"));
        assert_eq!(
            ClientMessage::decode(&bytes),
            Ok(ClientMessage::Command {
                entity: EntityId::new(7),
                action: Action::Attack {
                    direction,
                    aim: None
                },
            }),
            "{name}"
        );
    }
    assert_eq!(encode_move(7, "up"), None);
    assert_eq!(encode_attack(7, "up"), None);
}

/// The web client steps a perceived move with its own copy of the
/// offsets, `STEPS` in `web/src/model.ts`. A copy that drifts would
/// draw every mover off its true tile.
#[test]
fn the_web_client_steps_each_direction_by_the_same_offset() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/src/model.ts");
    let model = std::fs::read_to_string(path).expect("the web model is readable");
    let table = model
        .split_once("const STEPS")
        .and_then(|(_, rest)| rest.split_once("};"))
        .map(|(table, _)| table)
        .expect("the web model declares STEPS");
    // One `name: [east, south],` per line.
    let mut steps: Vec<(String, (i64, i64))> = table
        .lines()
        .filter_map(|line| {
            let (name, offset) = line.trim().split_once(": [")?;
            let (east, south) = offset.strip_suffix("],")?.split_once(", ")?;
            Some((name.to_owned(), (east.parse().ok()?, south.parse().ok()?)))
        })
        .collect();
    steps.sort();
    let origin = TilePosition { x: 1, y: 1, z: 0 };
    let mut expected: Vec<(String, (i64, i64))> = Direction::ALL
        .into_iter()
        .map(|direction| {
            let to = origin.step(direction);
            let offset = (
                i64::from(to.x) - i64::from(origin.x),
                i64::from(to.y) - i64::from(origin.y),
            );
            (direction_name(direction).to_owned(), offset)
        })
        .collect();
    expected.sort();
    assert_eq!(steps, expected);
}

/// B45, H9: the web reads whether each entity of a snapshot can strike, the
/// sign a rest needs beside a hostile creature. It cannot derive it: B34
/// gives it what each part carries and no combine.
#[test]
fn the_snapshot_json_names_whether_each_entity_can_strike() {
    let json = sensed_snapshot_json(
        [true, false]
            .into_iter()
            .map(|can_strike| (Condition::Unhurt, can_strike)),
    );

    let named: Vec<&str> = json
        .split(r#""can_strike":"#)
        .skip(1)
        .filter_map(|rest| rest.split('}').next())
        .collect();
    assert_eq!(named, ["true", "false"]);
}

/// B35: the web shows the condition a snapshot names for each entity.
#[test]
fn the_snapshot_json_names_each_condition() {
    let names = [
        ("unhurt", Condition::Unhurt),
        ("wounded", Condition::Wounded),
        ("badly_wounded", Condition::BadlyWounded),
        ("dying", Condition::Dying),
    ];
    let json = sensed_snapshot_json(names.iter().map(|&(_, condition)| (condition, true)));

    let named: Vec<&str> = json
        .split(r#""condition":""#)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    assert_eq!(named, names.map(|(name, _)| name));
}

/// B24: the web draws each blood mark of a snapshot on its tile, x, y then
/// z, and replaces its marks from it.
#[test]
fn the_snapshot_json_names_the_tile_of_each_blood_mark() {
    let snapshot = Snapshot {
        blood_marks: vec![TilePosition { x: 3, y: 2, z: 1 }],
        ..empty_snapshot()
    };

    let json = decode_server_message(&ServerMessage::Snapshot(snapshot).encode())
        .expect("the snapshot decodes");
    assert!(
        json.ends_with(r#""blood_marks":[{"x":3,"y":2,"z":1}]}"#),
        "{json}"
    );
}

/// A snapshot of a width of 1, one tile, a floor, no entity, no corpse and
/// no blood mark.
fn empty_snapshot() -> Snapshot {
    // This crate cannot name a `Time`, so the snapshot starts from its
    // bytes: tag 0 and the time, then the fields above.
    let empty = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ];
    let Ok(ServerMessage::Snapshot(empty)) = ServerMessage::decode(&empty) else {
        panic!("the empty snapshot does not decode");
    };
    empty
}

/// The JSON of a snapshot whose entities each show the signs of a whole
/// quadruped body, with the condition and the strike of `signs` (B34, B35,
/// B45).
fn sensed_snapshot_json(signs: impl Iterator<Item = (Condition, bool)>) -> String {
    let snapshot = Snapshot {
        entities: signs
            .map(|(condition, can_strike)| PerceivedEntity {
                entity: EntityId::new(7),
                position: TilePosition { x: 0, y: 0, z: 0 },
                disposition: None,
                health: PerceivedHealth::Sensed(SensedHealth {
                    body: PerceivedBody::of_plan(BodyPlan::Quadruped, |_| PartSigns {
                        state: PartState::Unhurt,
                        carries: Carried::of([true, false, false, false, false, false]),
                    }),
                    bleeds: false,
                    condition,
                    can_strike,
                }),
            })
            .collect(),
        ..empty_snapshot()
    };

    decode_server_message(&ServerMessage::Snapshot(snapshot).encode())
        .expect("the snapshot decodes")
}

/// The JSON of the server message these fields hold, each field already
/// encoded. This crate cannot name a `Time`, so a message starts from
/// its bytes.
fn json(fields: &[&[u8]]) -> String {
    decode_server_message(&fields.concat()).expect("the message decodes")
}

#[test]
fn wait_encodes_the_wait_of_its_entity() {
    assert_eq!(
        ClientMessage::decode(&encode_wait(7)),
        Ok(ClientMessage::Command {
            entity: EntityId::new(7),
            action: Action::Wait,
        })
    );
}

/// R9, H7, H10: the web client reads the offers and the healing numbers
/// from this shape (`web/src/protocol.ts`).
#[test]
fn an_awaited_message_crosses_as_its_json() {
    let awaited = json(&[
        // Awaited at time 7, for entity 3, with four offers.
        &[1],
        &7_u64.to_le_bytes(),
        &3_u32.to_le_bytes(),
        &4_u32.to_le_bytes(),
        // Wait for 50, move northeast for 100, attack west for 100, and
        // B26: the aimed attack west at the torso for 250.
        &[0],
        &50_u64.to_le_bytes(),
        &[1, 1],
        &100_u64.to_le_bytes(),
        &[2, 6],
        &100_u64.to_le_bytes(),
        &[3, 6, 2],
        &250_u64.to_le_bytes(),
        // H7, H10, B41: a healing time of 1000, a waiting time of 50, and
        // 2950 to a whole body.
        &1000_u64.to_le_bytes(),
        &50_u64.to_le_bytes(),
        &2950_u64.to_le_bytes(),
    ]);
    assert_eq!(
        awaited,
        concat!(
            r#"{"kind":"awaited","time":7,"entity":3,"actions":["#,
            r#"{"action":{"kind":"wait"},"cost":50},"#,
            r#"{"action":{"kind":"move","direction":"northeast"},"cost":100},"#,
            r#"{"action":{"kind":"attack","direction":"west","aim":null},"cost":100},"#,
            r#"{"action":{"kind":"attack","direction":"west","aim":"torso"},"cost":250}],"#,
            r#""healing_time":1000,"waiting_time":50,"time_to_a_whole_body":2950}"#,
        )
    );
}

/// R17, A11: the web client reads each perceived change from these
/// shapes (`web/src/protocol.ts`).
#[test]
fn each_perceived_change_crosses_as_its_json() {
    let (time, entity, other) = (
        25_u64.to_le_bytes(),
        2_u32.to_le_bytes(),
        5_u32.to_le_bytes(),
    );
    let tile = [3_u32, 4, 1].map(u32::to_le_bytes).concat();
    // Tag 2 is a perceived change; its next tag is the kind of change.
    let own_body = own_body_bytes();
    let health = format!(r#"{{"kind":"health","time":25,"entity":2,"health":{OWN_BODY_JSON}}}"#);
    let changes: [(&[&[u8]], &str); 19] = [
        (
            &[&[2, 0], &time, &entity, &[0, 4]],
            r#"{"kind":"act","time":25,"entity":2,"outcome":{"kind":"stepped","direction":"south"}}"#,
        ),
        (
            &[&[2, 0], &time, &entity, &[1]],
            r#"{"kind":"act","time":25,"entity":2,"outcome":{"kind":"waited"}}"#,
        ),
        (
            &[&[2, 0], &time, &entity, &[2], &other],
            r#"{"kind":"act","time":25,"entity":2,"outcome":{"kind":"bumped","target":5}}"#,
        ),
        (
            &[&[2, 0], &time, &entity, &[3], &other, &[2]],
            r#"{"kind":"act","time":25,"entity":2,"outcome":{"kind":"hit","target":5,"part":"torso"}}"#,
        ),
        (
            &[&[2, 0], &time, &entity, &[3], &other, &[11]],
            r#"{"kind":"act","time":25,"entity":2,"outcome":{"kind":"hit","target":5,"part":"rear_left_leg"}}"#,
        ),
        (
            &[&[2, 0], &time, &entity, &[4], &other],
            r#"{"kind":"act","time":25,"entity":2,"outcome":{"kind":"missed","target":5}}"#,
        ),
        (
            &[&[2, 0], &time, &entity, &[5], &other],
            r#"{"kind":"act","time":25,"entity":2,"outcome":{"kind":"warned","target":5}}"#,
        ),
        (
            &[&[2, 1], &time, &entity],
            r#"{"kind":"death","time":25,"entity":2}"#,
        ),
        (
            &[&[2, 2], &time, &entity, &[2]],
            r#"{"kind":"condition","time":25,"entity":2,"condition":"badly_wounded"}"#,
        ),
        (
            &[&[2, 3], &time, &entity, &[1]],
            r#"{"kind":"disposition","time":25,"entity":2,"disposition":"hostile"}"#,
        ),
        (
            &[&[2, 3], &time, &entity, &[2]],
            r#"{"kind":"disposition","time":25,"entity":2,"disposition":"neutral"}"#,
        ),
        (
            &[&[2, 3], &time, &entity, &[3]],
            r#"{"kind":"disposition","time":25,"entity":2,"disposition":"warning"}"#,
        ),
        (
            &[&[2, 4], &time, &entity, &tile],
            r#"{"kind":"arrival","time":25,"entity":2,"position":{"x":3,"y":4,"z":1}}"#,
        ),
        (&[&[2, 5], &time, &entity, &own_body], &health),
        (
            &[&[2, 6], &time, &entity, &[2, 1]],
            r#"{"kind":"part_state","time":25,"entity":2,"part":"torso","state":"hurt"}"#,
        ),
        (
            &[&[2, 7], &time, &entity, &[1]],
            r#"{"kind":"bleeds","time":25,"entity":2,"bleeds":true}"#,
        ),
        (
            &[&[2, 7], &time, &entity, &[0]],
            r#"{"kind":"bleeds","time":25,"entity":2,"bleeds":false}"#,
        ),
        (
            &[&[2, 8], &time, &entity, &[1]],
            r#"{"kind":"strikes","time":25,"entity":2,"strikes":true}"#,
        ),
        (
            &[&[2, 8], &time, &entity, &[0]],
            r#"{"kind":"strikes","time":25,"entity":2,"strikes":false}"#,
        ),
    ];
    for (fields, change) in changes {
        assert_eq!(
            json(fields),
            format!(r#"{{"kind":"perceived","change":{change}}}"#)
        );
    }
}

#[test]
fn a_message_without_fields_crosses_as_its_kind() {
    assert_eq!(json(&[&[3]]), r#"{"kind":"refused"}"#);
    assert_eq!(json(&[&[4]]), r#"{"kind":"quarantined"}"#);
    assert_eq!(json(&[&[5]]), r#"{"kind":"controller_taken"}"#);
}

#[test]
fn hello_carries_the_whole_token_and_count() {
    let token = u128::MAX - 1;
    assert_eq!(
        ClientMessage::decode(&encode_hello(token, u64::MAX - 2)),
        Ok(ClientMessage::Hello {
            token: ResumeToken(token),
            received: u64::MAX - 2,
        })
    );
}
