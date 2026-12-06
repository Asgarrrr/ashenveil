//! Spec 0001, slice S4: decoding never panics on any input.

use ash_core::entity::EntityId;
use ash_core::rng::Rng;
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::{ActionCost, Time};
use ash_protocol::message::{
    Action, BodyPlan, Carried, ChangeKind, ClientMessage, Condition, Died, Disposition, Function,
    Offer, Outcome, OwnHealth, Part, PartPoints, PartSigns, PartState, PerceivedBody,
    PerceivedChange, PerceivedCorpse, PerceivedEntity, PerceivedHealth, ResumeToken, SensedHealth,
    ServerMessage, Snapshot, Terrain,
};

const SAMPLES: usize = 200_000;

/// B6: the parts of the biped plan, in plan order, each with the tag the
/// wire gives it. Every body of this test is a biped.
const BIPED: [(Part, u8); 7] = [
    (Part::Head, 0),
    (Part::Eyes, 1),
    (Part::Torso, 2),
    (Part::RightArm, 3),
    (Part::LeftArm, 4),
    (Part::RightLeg, 5),
    (Part::LeftLeg, 6),
];

/// The bytes of a biped body: the tag of its plan, the count of its parts,
/// then one entry per part in plan order, each its own tag and what
/// `perceived` gives it.
fn body_bytes(perceived: impl Fn(u8) -> Vec<u8>) -> Vec<u8> {
    let mut bytes = vec![0];
    bytes.extend(
        u32::try_from(BIPED.len())
            .expect("seven parts")
            .to_le_bytes(),
    );
    for (_, tag) in BIPED {
        bytes.push(tag);
        bytes.extend(perceived(tag));
    }
    bytes
}

/// The bytes of the points of one part: the current ones, then the most.
fn points_bytes(tag: u8) -> Vec<u8> {
    [u32::from(tag).to_le_bytes(), 10_u32.to_le_bytes()].concat()
}

/// The bytes of a character's own biped body: each part at its own tag of
/// 10 points, then its blood, 15 of 20, then its bleeding, 2 per 100 time
/// units, and the 5 blood its wounds will still drain.
fn own_body_bytes() -> Vec<u8> {
    let mut bytes = body_bytes(points_bytes);
    bytes.extend(15_u32.to_le_bytes());
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(2_u64.to_le_bytes());
    bytes.extend(5_u32.to_le_bytes());
    bytes
}

/// What `own_body_bytes` decodes to.
fn own_body() -> OwnHealth {
    OwnHealth {
        body: PerceivedBody::of_plan(BodyPlan::Biped, |part| PartPoints {
            current: u32::from(tag_of(part)),
            max: 10,
        }),
        blood: 15,
        blood_max: 20,
        bleeding: 2,
        still_to_drain: 5,
    }
}

/// The bytes of the signs one part shows: its state, then one byte per
/// function of B3, live and walk alone.
const SIGNS: [u8; 7] = [1, 1, 1, 0, 0, 0, 0];

/// The bytes of the signs a biped body shows: every part hurt, carrying
/// live and walk, the body bleeding, the whole body wounded, and it strikes
/// nothing (B45).
fn sensed_body_bytes() -> Vec<u8> {
    let mut bytes = body_bytes(|_| SIGNS.to_vec());
    bytes.push(1);
    bytes.push(1);
    bytes.push(0);
    bytes
}

/// What `sensed_body_bytes` decodes to.
fn sensed_body() -> SensedHealth {
    let mut held = [false; 6];
    held[0] = true;
    held[1] = true;
    SensedHealth {
        body: PerceivedBody::of_plan(BodyPlan::Biped, |_| PartSigns {
            state: PartState::Hurt,
            carries: Carried::of(held),
        }),
        bleeds: true,
        condition: Condition::Wounded,
        can_strike: false,
    }
}

/// The tag the wire gives `part`.
fn tag_of(part: Part) -> u8 {
    BIPED
        .into_iter()
        .find_map(|(planned, tag)| (planned == part).then_some(tag))
        .expect("a part of the biped plan")
}

fn byte(rng: &mut Rng) -> u8 {
    rng.next_u64().to_le_bytes()[0]
}

fn below(rng: &mut Rng, bound: u64) -> usize {
    usize::try_from(rng.next_u64() % bound).expect("a small bound fits in usize")
}

fn decode_both(bytes: &[u8]) {
    let _ = ClientMessage::decode(bytes);
    let _ = ServerMessage::decode(bytes);
}

fn client_messages() -> Vec<ClientMessage> {
    vec![
        ClientMessage::Hello {
            token: ResumeToken(u128::MAX - 7),
            received: u64::MAX - 3,
        },
        ClientMessage::Command {
            entity: EntityId::new(3),
            action: Action::Move(Direction::NorthWest),
        },
        ClientMessage::Command {
            entity: EntityId::new(u32::MAX),
            action: Action::Wait,
        },
        ClientMessage::Command {
            entity: EntityId::new(0),
            action: Action::Attack {
                direction: Direction::SouthWest,
                aim: None,
            },
        },
        // B26: an aimed attack carries the part it names.
        ClientMessage::Command {
            entity: EntityId::new(1),
            action: Action::Attack {
                direction: Direction::North,
                aim: Some(Part::RearLeftLeg),
            },
        },
    ]
}

fn server_messages() -> Vec<ServerMessage> {
    vec![
        ServerMessage::Snapshot(Snapshot {
            time: Time::new(250),
            width: 3,
            terrain: vec![
                Terrain::Wall,
                Terrain::Floor,
                Terrain::Wall,
                Terrain::Floor,
                Terrain::Floor,
                Terrain::Wall,
            ],
            entities: vec![
                PerceivedEntity {
                    entity: EntityId::new(0),
                    position: TilePosition { x: 1, y: 1, z: 0 },
                    disposition: None,
                    health: PerceivedHealth::Own(own_body()),
                },
                PerceivedEntity {
                    entity: EntityId::new(1),
                    position: TilePosition {
                        x: u32::MAX,
                        y: 2,
                        z: 7,
                    },
                    disposition: Some(Disposition::Hostile),
                    health: PerceivedHealth::Sensed(SensedHealth {
                        condition: Condition::Unhurt,
                        ..sensed_body()
                    }),
                },
                PerceivedEntity {
                    entity: EntityId::new(2),
                    position: TilePosition { x: 1, y: 0, z: 0 },
                    disposition: Some(Disposition::Neutral),
                    health: PerceivedHealth::Sensed(SensedHealth {
                        condition: Condition::Dying,
                        ..sensed_body()
                    }),
                },
                PerceivedEntity {
                    entity: EntityId::new(3),
                    position: TilePosition { x: 0, y: 0, z: 0 },
                    disposition: Some(Disposition::Warning),
                    health: PerceivedHealth::Sensed(sensed_body()),
                },
            ],
            corpses: vec![
                PerceivedCorpse {
                    position: TilePosition { x: 1, y: 1, z: 0 },
                    died: Died::Creature,
                    entity: Some(EntityId::new(u32::MAX)),
                },
                PerceivedCorpse {
                    position: TilePosition {
                        x: 2,
                        y: u32::MAX,
                        z: 3,
                    },
                    died: Died::Character,
                    entity: None,
                },
            ],
            blood_marks: vec![
                TilePosition { x: 2, y: 0, z: 0 },
                TilePosition {
                    x: u32::MAX,
                    y: 1,
                    z: u32::MAX,
                },
            ],
        }),
        ServerMessage::Awaited {
            time: Time::new(u64::MAX),
            entity: EntityId::new(0),
            offers: Direction::ALL
                .into_iter()
                .map(Action::Move)
                .chain([
                    Action::Wait,
                    Action::Attack {
                        direction: Direction::East,
                        aim: None,
                    },
                ])
                .map(|action| Offer {
                    action,
                    cost: ActionCost::new(100),
                })
                .collect(),
            healing_time: 1000,
            waiting_time: u64::MAX - 1,
            time_to_a_whole_body: u64::MAX,
        },
        ServerMessage::Awaited {
            time: Time::new(50),
            entity: EntityId::new(u32::MAX),
            offers: Vec::new(),
            healing_time: u64::MAX,
            waiting_time: 0,
            time_to_a_whole_body: 2000,
        },
        perceived(100, 2, Outcome::Stepped(Direction::South)),
        perceived(125, 2, Outcome::Waited),
        perceived(150, 1, Outcome::Bumped(EntityId::new(u32::MAX))),
        perceived(
            200,
            0,
            Outcome::Hit {
                target: EntityId::new(1),
                part: Part::Torso,
            },
        ),
        perceived(
            201,
            0,
            Outcome::Hit {
                target: EntityId::new(1),
                part: Part::RearLeftLeg,
            },
        ),
        perceived(u64::MAX, 0, Outcome::Missed(EntityId::new(1))),
        perceived(250, 1, Outcome::Warned(EntityId::new(0))),
        perceived(
            u64::MAX,
            u32::MAX,
            Outcome::Warned(EntityId::new(u32::MAX - 1)),
        ),
        ServerMessage::Perceived(PerceivedChange {
            time: Time::new(u64::MAX),
            entity: EntityId::new(u32::MAX),
            kind: ChangeKind::Death,
        }),
        condition_change(0, 3, Condition::Unhurt),
        condition_change(300, 1, Condition::Wounded),
        condition_change(u64::MAX, u32::MAX, Condition::BadlyWounded),
        condition_change(301, 0, Condition::Dying),
        disposition_change(400, 2, Disposition::Hostile),
        disposition_change(u64::MAX, u32::MAX, Disposition::Neutral),
        disposition_change(500, 1, Disposition::Warning),
        arrival(150, 4, TilePosition { x: 1, y: 2, z: 3 }),
        arrival(
            u64::MAX,
            u32::MAX,
            TilePosition {
                x: u32::MAX,
                y: 0,
                z: u32::MAX,
            },
        ),
        health_change(200, 0),
        health_change(u64::MAX, u32::MAX),
        part_state_change(200, 0, Part::Torso, PartState::Hurt),
        part_state_change(u64::MAX, u32::MAX, Part::RearLeftLeg, PartState::OutOfUse),
        bleeds_change(200, 1, true),
        bleeds_change(u64::MAX, u32::MAX, false),
        strikes_change(200, 1, false),
        strikes_change(u64::MAX, u32::MAX, true),
        blood_mark_change(200, 1, TilePosition { x: 3, y: 1, z: 0 }),
        blood_mark_change(
            u64::MAX,
            u32::MAX,
            TilePosition {
                x: u32::MAX,
                y: 0,
                z: u32::MAX,
            },
        ),
        ServerMessage::Refused,
        ServerMessage::Quarantined,
        ServerMessage::ControllerTaken,
    ]
}

fn perceived(time: u64, entity: u32, outcome: Outcome) -> ServerMessage {
    ServerMessage::Perceived(PerceivedChange {
        time: Time::new(time),
        entity: EntityId::new(entity),
        kind: ChangeKind::Act(outcome),
    })
}

fn condition_change(time: u64, entity: u32, condition: Condition) -> ServerMessage {
    ServerMessage::Perceived(PerceivedChange {
        time: Time::new(time),
        entity: EntityId::new(entity),
        kind: ChangeKind::Condition(condition),
    })
}

fn disposition_change(time: u64, entity: u32, disposition: Disposition) -> ServerMessage {
    ServerMessage::Perceived(PerceivedChange {
        time: Time::new(time),
        entity: EntityId::new(entity),
        kind: ChangeKind::Disposition(disposition),
    })
}

fn arrival(time: u64, entity: u32, position: TilePosition) -> ServerMessage {
    ServerMessage::Perceived(PerceivedChange {
        time: Time::new(time),
        entity: EntityId::new(entity),
        kind: ChangeKind::Arrival(position),
    })
}

fn health_change(time: u64, entity: u32) -> ServerMessage {
    ServerMessage::Perceived(PerceivedChange {
        time: Time::new(time),
        entity: EntityId::new(entity),
        kind: ChangeKind::Health(own_body()),
    })
}

fn part_state_change(time: u64, entity: u32, part: Part, state: PartState) -> ServerMessage {
    ServerMessage::Perceived(PerceivedChange {
        time: Time::new(time),
        entity: EntityId::new(entity),
        kind: ChangeKind::PartState { part, state },
    })
}

fn bleeds_change(time: u64, entity: u32, bleeds: bool) -> ServerMessage {
    ServerMessage::Perceived(PerceivedChange {
        time: Time::new(time),
        entity: EntityId::new(entity),
        kind: ChangeKind::Bleeds(bleeds),
    })
}

fn strikes_change(time: u64, entity: u32, strikes: bool) -> ServerMessage {
    ServerMessage::Perceived(PerceivedChange {
        time: Time::new(time),
        entity: EntityId::new(entity),
        kind: ChangeKind::Strikes(strikes),
    })
}

fn blood_mark_change(time: u64, entity: u32, position: TilePosition) -> ServerMessage {
    ServerMessage::Perceived(PerceivedChange {
        time: Time::new(time),
        entity: EntityId::new(entity),
        kind: ChangeKind::BloodMark(position),
    })
}

fn valid_encodings() -> Vec<Vec<u8>> {
    client_messages()
        .iter()
        .map(ClientMessage::encode)
        .chain(server_messages().iter().map(ServerMessage::encode))
        .collect()
}

#[test]
fn every_message_survives_a_round_trip() {
    for message in client_messages() {
        assert_eq!(ClientMessage::decode(&message.encode()), Ok(message));
    }
    for message in server_messages() {
        assert_eq!(ServerMessage::decode(&message.encode()), Ok(message));
    }
}

/// Every strict prefix of `bytes`, and `bytes` with one more byte.
fn truncated_or_extended(bytes: Vec<u8>) -> impl Iterator<Item = Vec<u8>> {
    let mut extended = bytes.clone();
    extended.push(0);
    (0..bytes.len())
        .map(move |length| bytes[..length].to_vec())
        .chain([extended])
}

#[test]
fn a_truncated_or_extended_message_is_refused() {
    for message in client_messages() {
        for bytes in truncated_or_extended(message.encode()) {
            assert!(ClientMessage::decode(&bytes).is_err(), "{bytes:?}");
        }
    }
    for message in server_messages() {
        for bytes in truncated_or_extended(message.encode()) {
            assert!(ServerMessage::decode(&bytes).is_err(), "{bytes:?}");
        }
    }
}

#[test]
fn random_bytes_never_panic_the_decoders() {
    let mut rng = Rng::new(0x5eed);
    for _ in 0..SAMPLES {
        // A small first byte reaches past the message tag most of the time.
        let mut bytes = vec![byte(&mut rng) % 6];
        let length = below(&mut rng, 96);
        bytes.extend((0..length).map(|_| byte(&mut rng)));
        decode_both(&bytes);
    }
}

#[test]
fn mutated_messages_never_panic_the_decoders() {
    let mut rng = Rng::new(0xf00d);
    let encodings = valid_encodings();
    for _ in 0..SAMPLES {
        let mut bytes = encodings[below(&mut rng, 1 << 16) % encodings.len()].clone();
        for _ in 0..=below(&mut rng, 4) {
            let index = below(&mut rng, 64) % bytes.len();
            bytes[index] = byte(&mut rng);
        }
        bytes.truncate(below(&mut rng, 128));
        decode_both(&bytes);
    }
}

/// The bytes of a perceived change of kind `tag` at time 100 naming entity
/// 2, then `rest`.
fn change_bytes(tag: u8, rest: &[u8]) -> Vec<u8> {
    let mut bytes = vec![2, tag];
    bytes.extend(100_u64.to_le_bytes());
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend(rest);
    bytes
}

/// The bytes of an act at time 100 by entity 2, its outcome already encoded
/// in `outcome`.
fn perceived_bytes(outcome: &[u8]) -> Vec<u8> {
    change_bytes(0, outcome)
}

#[test]
fn a_change_the_simulation_cannot_make_is_refused() {
    let targeting = |tag: u8, entity: u32| [vec![tag], entity.to_le_bytes().to_vec()].concat();
    // B7, B36: a hit names the part it landed on, after its target.
    let hitting = |entity: u32, part: u8| [targeting(3, entity), vec![part]].concat();
    // The controls: a bump and a miss of another entity decode, and a hit of
    // another entity on its torso.
    for bytes in [targeting(2, 1), hitting(1, 2), targeting(4, 1)] {
        assert!(
            ServerMessage::decode(&perceived_bytes(&bytes)).is_ok(),
            "{bytes:?}"
        );
    }
    // The control: tag 5 is a warn of the entity that follows.
    assert_eq!(
        ServerMessage::decode(&perceived_bytes(&targeting(5, 1))),
        Ok(ServerMessage::Perceived(PerceivedChange {
            time: Time::new(100),
            entity: EntityId::new(2),
            kind: ChangeKind::Act(Outcome::Warned(EntityId::new(1))),
        }))
    );

    let warn = targeting(5, 1);
    let refused = [
        ("a bump into its mover", perceived_bytes(&targeting(2, 2))),
        ("a hit on its attacker", perceived_bytes(&hitting(2, 2))),
        ("a miss of its attacker", perceived_bytes(&targeting(4, 2))),
        ("a hit with no part", perceived_bytes(&targeting(3, 1))),
        (
            "a hit on a part tag of 12",
            perceived_bytes(&hitting(1, 12)),
        ),
        ("a warn of its warner", perceived_bytes(&targeting(5, 2))),
        ("an outcome tag of 6", perceived_bytes(&[6])),
        (
            "an outcome tag of 6 with a target",
            perceived_bytes(&targeting(6, 1)),
        ),
        // Entity 2 acts: a missing target read as entity 0 is not its own
        // actor, so only the missing bytes refuse these.
        ("a bump with no target", perceived_bytes(&[2])),
        ("a hit with no target", perceived_bytes(&[3])),
        ("a miss with no target", perceived_bytes(&[4])),
        ("a warn with no target", perceived_bytes(&warn[..1])),
        ("a warn with 1 byte of target", perceived_bytes(&warn[..2])),
        ("a warn with 3 bytes of target", perceived_bytes(&warn[..4])),
        ("a step toward no direction", perceived_bytes(&[0, 8])),
    ];
    for (what, bytes) in refused {
        assert!(ServerMessage::decode(&bytes).is_err(), "{what} decodes");
    }
}

#[test]
fn a_malformed_death_is_refused() {
    // The control: a change of kind 1 is the death of the entity it names,
    // at its time, and nothing more.
    assert_eq!(
        ServerMessage::decode(&change_bytes(1, &[])),
        Ok(ServerMessage::Perceived(PerceivedChange {
            time: Time::new(100),
            entity: EntityId::new(2),
            kind: ChangeKind::Death,
        }))
    );

    // A death carries no outcome: not a wait, a step north or a hit on the
    // torso of entity 1.
    for outcome in [&[1][..], &[0, 0], &[3, 1, 0, 0, 0, 2]] {
        assert!(
            ServerMessage::decode(&change_bytes(1, outcome)).is_err(),
            "a death with the outcome {outcome:?} decodes"
        );
    }
    // A death cut short, down to its kind alone.
    let death = change_bytes(1, &[]);
    for length in 2..death.len() {
        assert!(
            ServerMessage::decode(&death[..length]).is_err(),
            "a death of {length} bytes decodes"
        );
    }
}

#[test]
fn a_malformed_change_of_condition_is_refused() {
    // The controls: a change of kind 2 is the entity it names coming, at its
    // time, to the condition its one tag names.
    let known = [
        (0, Condition::Unhurt),
        (1, Condition::Wounded),
        (2, Condition::BadlyWounded),
        (3, Condition::Dying),
    ];
    for (tag, condition) in known {
        assert_eq!(
            ServerMessage::decode(&change_bytes(2, &[tag])),
            Ok(ServerMessage::Perceived(PerceivedChange {
                time: Time::new(100),
                entity: EntityId::new(2),
                kind: ChangeKind::Condition(condition),
            })),
            "tag {tag}"
        );
    }

    for tag in 4..=u8::MAX {
        assert!(
            ServerMessage::decode(&change_bytes(2, &[tag])).is_err(),
            "a condition tag of {tag} decodes"
        );
    }
    // A change of condition carries one condition: not none, and no part
    // state after it.
    for rest in [&[][..], &[1, 3, 0, 0, 0], &[1, 2, 1]] {
        assert!(
            ServerMessage::decode(&change_bytes(2, rest)).is_err(),
            "a change of condition with {rest:?} decodes"
        );
    }
    // No kind follows a blood mark, with the bytes of a death, of a wounded
    // entity, of a part and its state or of a tile.
    for tag in 10..=u8::MAX {
        for rest in [&[][..], &[1], &[2; 8], &[2; 12]] {
            assert!(
                ServerMessage::decode(&change_bytes(tag, rest)).is_err(),
                "a change of kind {tag} decodes"
            );
        }
    }
}

#[test]
fn a_malformed_change_of_disposition_is_refused() {
    // The controls: a change of kind 3 is the creature it names coming, at
    // its time, to the disposition its one tag names, the tag a snapshot
    // gives it.
    let known = [
        (1, Disposition::Hostile),
        (2, Disposition::Neutral),
        (3, Disposition::Warning),
    ];
    for (tag, disposition) in known {
        assert_eq!(
            ServerMessage::decode(&change_bytes(3, &[tag])),
            Ok(ServerMessage::Perceived(PerceivedChange {
                time: Time::new(100),
                entity: EntityId::new(2),
                kind: ChangeKind::Disposition(disposition),
            })),
            "tag {tag}"
        );
    }

    // Tag 0 is the absence of a disposition: a character has none, so no
    // change leaves it one, or none.
    for tag in [0].into_iter().chain(4..=u8::MAX) {
        assert!(
            ServerMessage::decode(&change_bytes(3, &[tag])).is_err(),
            "a disposition tag of {tag} decodes"
        );
    }
    // A change of disposition carries one disposition: not none, not two,
    // and no condition after it.
    for rest in [&[][..], &[1, 1], &[1, 2], &[1, 1, 1]] {
        assert!(
            ServerMessage::decode(&change_bytes(3, rest)).is_err(),
            "a change of disposition with {rest:?} decodes"
        );
    }
}

/// The bytes of a tile: x, then y, then z, each a little-endian `u32`.
fn tile_bytes(x: u32, y: u32, z: u32) -> Vec<u8> {
    [x, y, z]
        .iter()
        .flat_map(|axis| axis.to_le_bytes())
        .collect()
}

#[test]
fn a_malformed_arrival_is_refused() {
    // The controls: a change of kind 4 is the arrival of the stranger it
    // names, at its time, on the tile that follows, x first, then y and z.
    for (x, y, z) in [(2, 5, 1), (u32::MAX, 0, 7)] {
        assert_eq!(
            ServerMessage::decode(&change_bytes(4, &tile_bytes(x, y, z))),
            Ok(ServerMessage::Perceived(PerceivedChange {
                time: Time::new(100),
                entity: EntityId::new(2),
                kind: ChangeKind::Arrival(TilePosition { x, y, z }),
            })),
            "({x}, {y}, {z})"
        );
    }

    // An arrival carries one tile: not none, not part of one, and nothing
    // after it.
    let tile = tile_bytes(2, 5, 1);
    for length in 0..tile.len() {
        assert!(
            ServerMessage::decode(&change_bytes(4, &tile[..length])).is_err(),
            "an arrival with {length} bytes of tile decodes"
        );
    }
    for rest in [&[0][..], &[1, 0, 0, 0], &tile] {
        let bytes = change_bytes(4, &[&tile[..], rest].concat());
        assert!(
            ServerMessage::decode(&bytes).is_err(),
            "an arrival with {rest:?} after its tile decodes"
        );
    }
}

#[test]
fn a_malformed_blood_mark_is_refused() {
    // The controls: a change of kind 9 is the blood mark the step of the
    // entity it names left, at its time, on the tile that follows, x first,
    // then y and z (B24).
    for (x, y, z) in [(3, 1, 0), (0, u32::MAX, 7)] {
        assert_eq!(
            ServerMessage::decode(&change_bytes(9, &tile_bytes(x, y, z))),
            Ok(ServerMessage::Perceived(PerceivedChange {
                time: Time::new(100),
                entity: EntityId::new(2),
                kind: ChangeKind::BloodMark(TilePosition { x, y, z }),
            })),
            "({x}, {y}, {z})"
        );
    }

    // A blood mark carries one tile: not none, not part of one, and nothing
    // after it.
    let tile = tile_bytes(3, 1, 0);
    for length in 0..tile.len() {
        assert!(
            ServerMessage::decode(&change_bytes(9, &tile[..length])).is_err(),
            "a blood mark with {length} bytes of tile decodes"
        );
    }
    for rest in [&[0][..], &[1, 0, 0, 0], &tile] {
        let bytes = change_bytes(9, &[&tile[..], rest].concat());
        assert!(
            ServerMessage::decode(&bytes).is_err(),
            "a blood mark with {rest:?} after its tile decodes"
        );
    }
}

#[test]
fn a_malformed_own_body_is_refused() {
    // The control: a change of kind 5 is the body of the character it names,
    // at its time: its plan, its parts in plan order and its blood (B33).
    // The points of each part pin the plan order against the part tags.
    let whole = own_body_bytes();
    assert_eq!(
        ServerMessage::decode(&change_bytes(5, &whole)),
        Ok(ServerMessage::Perceived(PerceivedChange {
            time: Time::new(100),
            entity: EntityId::new(2),
            kind: ChangeKind::Health(own_body()),
        }))
    );
    assert_eq!(
        own_body()
            .body
            .parts()
            .map(|(part, points)| (part, points.current))
            .collect::<Vec<_>>(),
        [
            (Part::Head, 0),
            (Part::Eyes, 1),
            (Part::Torso, 2),
            (Part::RightArm, 3),
            (Part::LeftArm, 4),
            (Part::RightLeg, 5),
            (Part::LeftLeg, 6),
        ]
    );

    // A body carries its whole plan: not none, not part of it, and nothing
    // after it.
    for length in 0..whole.len() {
        assert!(
            ServerMessage::decode(&change_bytes(5, &whole[..length])).is_err(),
            "a body with {length} of its {} bytes decodes",
            whole.len()
        );
    }
    for rest in [&[0][..], &[1, 0, 0, 0], &whole] {
        let bytes = change_bytes(5, &[&whole[..], rest].concat());
        assert!(
            ServerMessage::decode(&bytes).is_err(),
            "a body with {rest:?} after it decodes"
        );
    }
}

#[test]
fn a_malformed_part_state_is_refused() {
    // The controls: a change of kind 6 is the state one part of the entity
    // it names reached, at its time: the tag of the part, then the tag of
    // its state (B9, B36).
    let known = [
        (0, PartState::Unhurt),
        (1, PartState::Hurt),
        (2, PartState::OutOfUse),
    ];
    for (tag, state) in known {
        assert_eq!(
            ServerMessage::decode(&change_bytes(6, &[2, tag])),
            Ok(ServerMessage::Perceived(PerceivedChange {
                time: Time::new(100),
                entity: EntityId::new(2),
                kind: ChangeKind::PartState {
                    part: Part::Torso,
                    state,
                },
            })),
            "state tag {tag}"
        );
    }
    // Every part of the union of the plans has its own tag, 0 to 11.
    for tag in 0..12 {
        assert!(
            ServerMessage::decode(&change_bytes(6, &[tag, 0])).is_ok(),
            "a part tag of {tag} is refused"
        );
    }

    for tag in 12..=u8::MAX {
        assert!(
            ServerMessage::decode(&change_bytes(6, &[tag, 0])).is_err(),
            "a part tag of {tag} decodes"
        );
    }
    for tag in 3..=u8::MAX {
        assert!(
            ServerMessage::decode(&change_bytes(6, &[2, tag])).is_err(),
            "a state tag of {tag} decodes"
        );
    }
    // A part state carries one part and one state: not none, not one of
    // them, and nothing after them.
    for rest in [&[][..], &[2], &[2, 1, 0], &[2, 1, 2, 1]] {
        assert!(
            ServerMessage::decode(&change_bytes(6, rest)).is_err(),
            "a part state with {rest:?} decodes"
        );
    }
}

#[test]
fn a_malformed_bleeds_is_refused() {
    // The controls: a change of kind 7 is the entity it names starting to
    // bleed, byte 1, or stopping, byte 0 (B20, B34, B36).
    for (byte, bleeds) in [(0, false), (1, true)] {
        assert_eq!(
            ServerMessage::decode(&change_bytes(7, &[byte])),
            Ok(ServerMessage::Perceived(PerceivedChange {
                time: Time::new(100),
                entity: EntityId::new(2),
                kind: ChangeKind::Bleeds(bleeds),
            })),
            "bleeds byte {byte}"
        );
    }

    // One sign has one encoding: no other byte stands for either.
    for byte in 2..=u8::MAX {
        assert!(
            ServerMessage::decode(&change_bytes(7, &[byte])).is_err(),
            "a bleeds byte of {byte} decodes"
        );
    }
    // A bleeds carries one sign: not none, not two, and no condition after
    // it.
    for rest in [&[][..], &[1, 1], &[1, 0], &[1, 2, 1]] {
        assert!(
            ServerMessage::decode(&change_bytes(7, rest)).is_err(),
            "a bleeds with {rest:?} decodes"
        );
    }
}

#[test]
fn a_malformed_change_of_strike_is_refused() {
    // The controls: a change of kind 8 is the entity it names striking
    // again, byte 1, or striking nothing, byte 0 (B15, B45).
    for (byte, strikes) in [(0, false), (1, true)] {
        assert_eq!(
            ServerMessage::decode(&change_bytes(8, &[byte])),
            Ok(ServerMessage::Perceived(PerceivedChange {
                time: Time::new(100),
                entity: EntityId::new(2),
                kind: ChangeKind::Strikes(strikes),
            })),
            "strikes byte {byte}"
        );
    }

    // One sign has one encoding: no other byte stands for either.
    for byte in 2..=u8::MAX {
        assert!(
            ServerMessage::decode(&change_bytes(8, &[byte])).is_err(),
            "a strikes byte of {byte} decodes"
        );
    }
    // It carries one sign: not none, and not two.
    for rest in [&[][..], &[1, 1], &[1, 0]] {
        assert!(
            ServerMessage::decode(&change_bytes(8, rest)).is_err(),
            "a change of strike with {rest:?} decodes"
        );
    }
}

/// The bytes of a snapshot at time 0 of one floor tile: its tag, its time,
/// a width of 1, then one tile: floor.
fn floor_snapshot_bytes() -> Vec<u8> {
    let mut bytes = vec![0];
    bytes.extend(0_u64.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.push(0);
    bytes
}

/// The bytes of a snapshot at time 0 of one floor tile, holding entity 1 at
/// (0, 0, 0), its disposition and its health, body or signs, already
/// encoded in `disposition` and `health`, no corpse and no blood mark.
fn snapshot_bytes(disposition: &[u8], health: &[u8]) -> Vec<u8> {
    let mut bytes = floor_snapshot_bytes();
    // One entity: its id, then its position.
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([0; 12]);
    bytes.extend(disposition);
    bytes.extend(health);
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(NO_BLOOD_MARK);
    bytes
}

/// The count of the blood marks of a snapshot that holds none: the last
/// bytes of a snapshot.
const NO_BLOOD_MARK: [u8; 4] = 0_u32.to_le_bytes();

/// The bytes of a snapshot at time 0 of one floor tile, holding no entity,
/// one corpse at (0, 0, 0), what died and its entity already encoded in
/// `rest`, and no blood mark.
fn corpse_snapshot_bytes(rest: &[u8]) -> Vec<u8> {
    let mut bytes = floor_snapshot_bytes();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([0; 12]);
    bytes.extend(rest);
    bytes.extend(NO_BLOOD_MARK);
    bytes
}

#[test]
fn a_malformed_corpse_is_refused() {
    // The controls: what died is tag 0 for a character, 1 for a creature;
    // then tag 0 for an unrecognized corpse, or tag 1 and the dead entity.
    let at_origin = TilePosition { x: 0, y: 0, z: 0 };
    let known = [
        (&[0, 0][..], Died::Character, None),
        (&[1, 0], Died::Creature, None),
        (&[0, 1, 7, 0, 0, 0], Died::Character, Some(EntityId::new(7))),
        (&[1, 1, 7, 0, 0, 0], Died::Creature, Some(EntityId::new(7))),
    ];
    for (rest, died, entity) in known {
        match ServerMessage::decode(&corpse_snapshot_bytes(rest)) {
            Ok(ServerMessage::Snapshot(snapshot)) => assert_eq!(
                snapshot.corpses,
                [PerceivedCorpse {
                    position: at_origin,
                    died,
                    entity,
                }],
                "{rest:?}"
            ),
            other => panic!("{rest:?} give {other:?}"),
        }
    }

    for tag in 2..=u8::MAX {
        for rest in [[tag, 0], [0, tag], [1, tag]] {
            assert!(
                ServerMessage::decode(&corpse_snapshot_bytes(&rest)).is_err(),
                "a corpse of {rest:?} decodes"
            );
        }
        // Only tag 1 is followed by the dead entity.
        for died in [0, 1] {
            let rest = [died, tag, 7, 0, 0, 0];
            assert!(
                ServerMessage::decode(&corpse_snapshot_bytes(&rest)).is_err(),
                "a corpse of {rest:?} decodes"
            );
        }
    }
    let refused = [
        ("a corpse with nothing after its tile", &[][..]),
        ("a corpse with no tag for its entity", &[1]),
        ("a recognized corpse with no entity", &[1, 1]),
        (
            "a recognized corpse with three bytes of entity",
            &[1, 1, 7, 0, 0],
        ),
        ("an unrecognized corpse with an entity", &[1, 0, 7, 0, 0, 0]),
    ];
    for (what, rest) in refused {
        assert!(
            ServerMessage::decode(&corpse_snapshot_bytes(rest)).is_err(),
            "{what} decodes"
        );
    }
    // A corpse cut short inside its tile, which its two tags and the count
    // of the blood marks follow.
    let whole = corpse_snapshot_bytes(&[1, 0]);
    let tile_end = whole.len() - 2 - NO_BLOOD_MARK.len();
    for cut in 1..=12 {
        let mut bytes = whole.clone();
        bytes.drain(tile_end - cut..tile_end);
        assert!(
            ServerMessage::decode(&bytes).is_err(),
            "a corpse with {cut} bytes fewer in its tile decodes"
        );
    }
}

/// The entities of the snapshot `bytes` hold.
fn snapshot_entities(bytes: &[u8]) -> Vec<PerceivedEntity> {
    match ServerMessage::decode(bytes) {
        Ok(ServerMessage::Snapshot(snapshot)) => snapshot.entities,
        other => panic!("{bytes:?} give {other:?}"),
    }
}

/// The bytes of an entity another character senses: the tag of the signs of
/// a body, then the signs a biped shows.
fn sensed_bytes() -> Vec<u8> {
    [&[1][..], &sensed_body_bytes()].concat()
}

#[test]
fn an_unknown_disposition_is_refused() {
    // The controls: no disposition, hostile, neutral and warning decode,
    // each from its own tag.
    let known = [
        (0, None),
        (1, Some(Disposition::Hostile)),
        (2, Some(Disposition::Neutral)),
        (3, Some(Disposition::Warning)),
    ];
    for (tag, disposition) in known {
        let decoded = snapshot_entities(&snapshot_bytes(&[tag], &sensed_bytes()));
        let dispositions: Vec<_> = decoded.iter().map(|entity| entity.disposition).collect();
        assert_eq!(dispositions, [disposition], "tag {tag}");
    }

    for tag in 4..=u8::MAX {
        assert!(
            ServerMessage::decode(&snapshot_bytes(&[tag], &sensed_bytes())).is_err(),
            "a disposition tag of {tag} decodes"
        );
    }
}

#[test]
fn a_malformed_health_is_refused() {
    // The controls: tag 0 is the body of the character the snapshot is for,
    // in numbers (B33); tag 1 is the signs another body shows (B34, B35).
    let own = [&[0][..], &own_body_bytes()].concat();
    let known = [
        (own.clone(), PerceivedHealth::Own(own_body())),
        (sensed_bytes(), PerceivedHealth::Sensed(sensed_body())),
    ];
    for (bytes, health) in known {
        let decoded = snapshot_entities(&snapshot_bytes(&[0], &bytes));
        let healths: Vec<_> = decoded.iter().map(|entity| entity.health).collect();
        assert_eq!(healths, [health], "{bytes:?}");
    }
    // B34: the signs name the functions each part carries, in the order of
    // B3, so the client holds no table of the plans.
    let PerceivedHealth::Sensed(sensed) = health_in(&sensed_bytes()) else {
        panic!("tag 1 gives signs");
    };
    let carried: Vec<_> = sensed
        .body
        .parts()
        .map(|(part, signs)| (part, signs.carries.functions().collect::<Vec<_>>()))
        .collect();
    assert_eq!(
        carried,
        BIPED.map(|(part, _)| (part, vec![Function::Live, Function::Walk]))
    );

    let sensed = sensed_bytes();
    let refused = [
        ("no numbers and no signs", vec![]),
        ("numbers with no body", vec![0]),
        ("signs with no body", vec![1]),
        ("numbers with no blood", own[..own.len() - 20].to_vec()),
        ("numbers with no drain", own[..own.len() - 12].to_vec()),
        (
            "numbers with no still to drain",
            own[..own.len() - 4].to_vec(),
        ),
        (
            "signs with no sign of a strike",
            sensed[..sensed.len() - 1].to_vec(),
        ),
        (
            "signs with no condition and no sign of a strike",
            sensed[..sensed.len() - 2].to_vec(),
        ),
        (
            "signs with no bleeds, no condition and no sign of a strike",
            sensed[..sensed.len() - 3].to_vec(),
        ),
        (
            "signs with a condition tag of 4",
            [&sensed[..sensed.len() - 2], &[4, 0]].concat(),
        ),
        ("numbers, then a condition", [&own[..], &[1]].concat()),
        ("signs, then numbers", [&sensed[..], &own].concat()),
    ];
    for (what, bytes) in refused {
        assert!(
            ServerMessage::decode(&snapshot_bytes(&[0], &bytes)).is_err(),
            "{what} decodes"
        );
    }
    // B34, B45: whether a body bleeds and whether it can strike are signs,
    // the byte before its condition and the byte after it. One sign has one
    // encoding: no other byte stands for either.
    for byte in 2..=u8::MAX {
        for (what, sign) in [("bleeds", sensed.len() - 3), ("strike", sensed.len() - 1)] {
            let mut signs = sensed.clone();
            signs[sign] = byte;
            assert!(
                ServerMessage::decode(&snapshot_bytes(&[0], &signs)).is_err(),
                "a {what} byte of {byte} decodes"
            );
        }
    }
    // Neither numbers nor signs: no kind follows them, with the bytes of
    // either.
    for tag in 2..=u8::MAX {
        for rest in [&own_body_bytes()[..], &sensed_body_bytes()] {
            let bytes = [&[tag][..], rest].concat();
            assert!(
                ServerMessage::decode(&snapshot_bytes(&[0], &bytes)).is_err(),
                "a tag of {tag} for the numbers or the signs of a body decodes"
            );
        }
    }
}

/// The health of the one entity of the snapshot whose health is `health`.
fn health_in(health: &[u8]) -> PerceivedHealth {
    let entities = snapshot_entities(&snapshot_bytes(&[0], health));
    match &entities[..] {
        [entity] => entity.health,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_part_count_the_plan_does_not_hold_is_refused() {
    // The control: the seven parts of a biped, in plan order (B6).
    let whole = sensed_bytes();
    assert!(ServerMessage::decode(&snapshot_bytes(&[0], &whole)).is_ok());

    // The count sits at bytes 2 to 5 of the signs: the tag of the signs,
    // then the tag of the plan, then the count as a little-endian `u32`.
    let with_count = |count: u32| {
        let mut bytes = whole.clone();
        bytes[2..6].copy_from_slice(&count.to_le_bytes());
        bytes
    };
    for count in [0, 1, 6, 8, 12, u32::MAX] {
        assert!(
            ServerMessage::decode(&snapshot_bytes(&[0], &with_count(count))).is_err(),
            "a biped of {count} parts decodes"
        );
    }

    // A part the plan does not hold: the jaws of a quadruped, tag 7, in the
    // place of the head.
    let mut foreign = whole.clone();
    foreign[6] = 7;
    assert!(
        ServerMessage::decode(&snapshot_bytes(&[0], &foreign)).is_err(),
        "a biped with jaws decodes"
    );
    // The same part twice: the torso in the place of the head.
    let mut twice = whole.clone();
    twice[6] = 2;
    assert!(
        ServerMessage::decode(&snapshot_bytes(&[0], &twice)).is_err(),
        "a biped with two torsos decodes"
    );
    // A plan the wire does not name.
    for tag in 2..=u8::MAX {
        let mut unknown = whole.clone();
        unknown[1] = tag;
        assert!(
            ServerMessage::decode(&snapshot_bytes(&[0], &unknown)).is_err(),
            "a plan tag of {tag} decodes"
        );
    }
    // A function carried by neither 0 nor 1: the first function of the
    // first part, at byte 8.
    for byte in 2..=u8::MAX {
        let mut held = whole.clone();
        held[8] = byte;
        assert!(
            ServerMessage::decode(&snapshot_bytes(&[0], &held)).is_err(),
            "a carried byte of {byte} decodes"
        );
    }
}

/// The bytes of a turn at time 7 for entity 3 with no offer, its healing
/// numbers already encoded in `healing`.
fn turn_bytes(healing: &[u8]) -> Vec<u8> {
    let mut bytes = vec![1];
    bytes.extend(7_u64.to_le_bytes());
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(healing);
    bytes
}

#[test]
fn a_turn_cut_short_in_its_healing_numbers_is_refused() {
    // The control: after the offers, the healing time, the waiting time,
    // then the time to a whole body, each a little-endian `u64`.
    let healing = [1000_u64, 50, 2950].map(u64::to_le_bytes).concat();
    assert_eq!(
        ServerMessage::decode(&turn_bytes(&healing)),
        Ok(ServerMessage::Awaited {
            time: Time::new(7),
            entity: EntityId::new(3),
            offers: Vec::new(),
            healing_time: 1000,
            waiting_time: 50,
            time_to_a_whole_body: 2950,
        })
    );

    // Three numbers: not none, not part of them, and nothing after them.
    for length in 0..healing.len() {
        assert!(
            ServerMessage::decode(&turn_bytes(&healing[..length])).is_err(),
            "a turn with {length} bytes of healing numbers decodes"
        );
    }
    for rest in [&[0][..], &[1, 0, 0, 0], &[0; 8]] {
        let bytes = turn_bytes(&[&healing[..], rest].concat());
        assert!(
            ServerMessage::decode(&bytes).is_err(),
            "a turn with {rest:?} after its healing numbers decodes"
        );
    }
}

/// The bytes of a command of entity 3, its action already encoded in
/// `action`.
fn command_bytes(action: &[u8]) -> Vec<u8> {
    let mut bytes = vec![1];
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(action);
    bytes
}

#[test]
fn an_unknown_action_tag_is_refused() {
    // The controls: a wait, a move east, a plain attack east and, B26: an
    // aimed attack east at the head decode.
    for action in [&[0][..], &[1, 2], &[2, 2], &[3, 2, 0]] {
        assert!(
            ClientMessage::decode(&command_bytes(action)).is_ok(),
            "{action:?} is refused"
        );
    }
    // An action tag of 4; an aimed attack with no part, with no direction
    // and at a part tag the plan of no body holds.
    for action in [&[4][..], &[3, 2], &[3], &[3, 2, 12]] {
        assert!(
            ClientMessage::decode(&command_bytes(action)).is_err(),
            "{action:?} decodes"
        );
    }
}
