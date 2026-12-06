use core::num::NonZeroU64;

use ash_core::tile::Direction;

use ash_core::draw;
use ash_core::time::ActionCost;

use super::*;
use crate::body::PartState;
use crate::body::mark::BloodMark;
use crate::body::plan::{BodyPlan, Part};
use crate::combat::Condition;
use crate::controller::Choice;
use crate::death::Corpse;
use crate::drive::Drive;
use crate::healing;
use crate::intention::{Answer, Intention};
use crate::perception::{Disposition, Outcome};
use crate::regard::{Duration, MemoryOfAHarm, Regard};

/// The parameters of `species`, at speed `speed`, with a healing time
/// of `healing_time` (C2).
fn authored(species: Species, speed: u64, healing_time: u64) -> Parameters {
    Parameters {
        healing_time: NonZeroU64::new(healing_time).expect("a healing time"),
        ..species.parameters().with_speed(Speed::new(speed))
    }
}

/// The seeds `reseed` tries. A predicate that none of them accepts fails
/// the test by name instead of hanging it.
const SEARCHED: u64 = 10_000;

/// A6: whether the draw number `index` of `seed` for the attacks of
/// `attacker` hits: mapped to one of 100 values, it leaves less than 70.
fn strike_hits(seed: u64, attacker: EntityId, index: u64) -> bool {
    let percent = NonZeroU64::new(100).expect("100 is not zero");
    draw::below(draw::draw(seed, Purpose::Attack, attacker, index), percent) < 70
}

/// A6: whether the first strike of `attacker` hits on `seed`.
fn first_strike_hits(seed: u64, attacker: EntityId) -> bool {
    strike_hits(seed, attacker, 0)
}

/// B25: the part the hit number `index` of `attacker` lands on, in a target
/// of `plan`, on the world of `seed`. Only a hit draws a location, so
/// `index` counts the hits of `attacker`, never its attacks.
fn lands_on(seed: u64, attacker: EntityId, index: u64, plan: BodyPlan) -> Part {
    let drawn = draw::draw(seed, Purpose::HitLocation, attacker, index);
    plan.part_of_a_hit(draw::below(drawn, plan.total_weight()))
}

/// Gives `world` the first seed that `wanted` accepts. The world has not
/// drawn yet, so the world created from that seed would be the same.
fn reseed(world: &mut World, wanted: impl Fn(u64) -> bool) {
    assert!(
        world.store().draw_counts.is_empty(),
        "the world drew before its seed"
    );
    world.seed = Seed(
        (0..SEARCHED)
            .find(|&seed| wanted(seed))
            .unwrap_or_else(|| panic!("no seed below {SEARCHED} serves the test")),
    );
}

/// ADR 0006, clause 4: a handle installed after the counts it read moved
/// would consume their keys again. A test build crashes.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "invariant violated")]
fn a_handle_that_draws_a_consumed_key_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let subject = world.awaited();
    let (mut first, mut stale) = (world.draws_of(subject), world.draws_of(subject));
    first.next(Purpose::Attack);
    stale.next(Purpose::Attack);
    world.install(first);
    world.install(stale);
}

/// ADR 0006, clause 3: a count is the number of draws consumed. A handle
/// whose range starts above the saved count skips keys that no draw
/// consumed. A test build crashes.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "invariant violated")]
fn a_handle_that_skips_keys_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let subject = world.awaited();
    let mut ahead = Draws::new(world.seed.0, subject, |_| 1);
    ahead.next(Purpose::Attack);
    world.install(ahead);
}

/// ADR 0006, clauses 3 and 5: `apply` installs the count the handle
/// consumed, however many draws of one purpose it took, and the next
/// handle draws on from there.
#[test]
fn apply_installs_every_index_a_handle_consumed_for_one_purpose() {
    let mut world = World::new(0, Speed::new(1));
    let subject = world.awaited();
    for installed in [2, 4] {
        let mut draws = world.draws_of(subject);
        draws.next(Purpose::Attack);
        draws.next(Purpose::Attack);
        world.apply(Effects {
            in_order: Vec::new(),
            draws: Some(draws),
        });
        assert_eq!(
            Purpose::ALL.map(|purpose| world.draw_count(subject, purpose)),
            [installed, 0, 0, 0, 0, 0]
        );
    }
}

/// ADR 0006, clauses 4 and 5, issue #98: the world installs the counts of
/// the handle it lends a turn, whatever the rule returns. A rule returns its
/// effects alone, so it has no handle to drop and leave its keys to a
/// later turn.
#[test]
fn a_turn_whose_rule_returns_no_handle_draws_no_key_twice() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        TilePosition { x: 3, y: 1, z: 0 },
        Controller::Simulation,
    );
    let mut drawn = Vec::new();
    for subject in [character, creature, character] {
        world
            .take_turn(subject, |_, draws| {
                drawn.push((subject, draws.next(Purpose::Attack)));
                Ok(Vec::new())
            })
            .expect("the rule refuses nothing");
    }

    let key = |subject, index| {
        (
            subject,
            draw::draw(world.seed.0, Purpose::Attack, subject, index),
        )
    };
    assert_eq!(
        drawn,
        [key(character, 0), key(creature, 0), key(character, 1)]
    );
    assert_eq!(world.draw_count(character, Purpose::Attack), 2);
    assert_eq!(world.draw_count(creature, Purpose::Attack), 1);
}

/// ADR 0006, clause 6, issue #98: a refusal consumes no index, so the world
/// installs nothing for it. A rule that drew before it refused would leave
/// those keys to a later turn, and a refused command would read a draw for
/// free: it crashes.
#[test]
#[should_panic(expected = "invariant violated")]
fn a_refusal_whose_rule_drew_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let subject = world.awaited();
    let _ = world.take_turn(subject, |_, draws| {
        draws.next(Purpose::Attack);
        Err(Refused)
    });
}

/// Issue #99, ADR 0006, clause 5: no rule holds the seed. Code that holds
/// `&World` can print it, then compute its next draws from the seed and
/// `draw_count`. So the debug form of a world, and of the setup that holds
/// it, shows no seed, in any notation. A search for each notation misses
/// some, such as binary or the bytes, so two worlds that differ only by
/// their seed must also print the same.
#[test]
fn the_debug_form_of_a_world_shows_no_seed() {
    let shown = |seed: u64| {
        let setup = Setup::new(seed, Speed::new(1));
        let world = World::skeleton(seed);
        [
            format!("{setup:?}"),
            format!("{setup:#?}"),
            format!("{world:?}"),
            format!("{world:#?}"),
            format!("{world:x?}"),
            format!("{world:X?}"),
        ]
    };
    let [first, second] = [u64::MAX, 0xa409_3822_299f_31d0];
    for seed in [first, second] {
        for shown in shown(seed) {
            for notation in [format!("{seed}"), format!("{seed:x}"), format!("{seed:X}")] {
                assert!(!shown.contains(&notation), "{shown}");
            }
        }
    }
    assert_eq!(shown(first), shown(second), "the seed shows");
}

/// ADR 0008, clauses 1 and 5: the store holds no seed, under any field
/// name. The two worlds differ, so their seeds are compared somewhere: in
/// the world, outside the store.
#[test]
fn two_worlds_that_differ_only_by_their_seed_start_with_equal_stores() {
    let [first, second] = [World::skeleton(0), World::skeleton(u64::MAX)];
    assert_ne!(first, second, "the world compares no seed");
    assert_eq!(first.store(), second.store(), "the store holds the seed");
}

/// ADR 0008, clause 5, spec 0006 S1: the equality of the store compares
/// every field. The test above proves no seed in the store only through
/// it: a field it skipped could hold the seed. No edit covers the map: it
/// has no second constructor.
#[test]
fn two_stores_that_differ_by_one_field_differ() {
    let world = World::skeleton(0);
    let entity = world.awaited();
    type Edit = fn(&mut Store, EntityId);
    let edits: [(&str, Edit); 7] = [
        ("issued id", |store, _| {
            store.ids.issue();
        }),
        ("entity", |store, _| store.entities[0].waiting_time += 1),
        ("scheduled entry", |store, entity| {
            store.scheduler.schedule(Entry::Turn(entity), Time::new(50));
        }),
        ("draw count", |store, entity| {
            store.draw_counts.push((entity, Purpose::Attack, 1));
        }),
        ("corpse", |store, entity| {
            store.corpses.push((
                0,
                Corpse {
                    entity,
                    position: CHARACTER_START,
                    died: death::Died::Character,
                    cause: death::Cause::Hit,
                },
            ));
        }),
        ("stranger", |store, entity| {
            store.strangers.push(Stranger {
                dead: entity,
                id: entity,
                first_recognized_corpse: 0,
            });
        }),
        ("blood mark", |store, _| {
            store.blood_marks.push(BloodMark {
                position: CHARACTER_START,
            });
        }),
    ];
    for (field, edit) in edits {
        let mut edited = world.store().clone();
        edit(&mut edited, entity);
        assert_ne!(&edited, world.store(), "the store compares no {field}");
    }
}

#[test]
#[should_panic(expected = "invariant violated")]
fn an_entity_created_on_another_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let creature = Species::NeutralCreature.parameters();
    world.create_entity(creature, CHARACTER_START, Controller::Simulation);
}

#[test]
#[should_panic(expected = "invariant violated")]
fn an_entity_created_on_a_wall_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let wall = TilePosition { x: 0, y: 0, z: 0 };
    let creature = Species::NeutralCreature.parameters();
    world.create_entity(creature, wall, Controller::Simulation);
}

#[test]
fn a_removed_entity_is_issued_but_not_embodied_and_stays_scheduled() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let [removed, second, third] = [2, 4, 6].map(|x| {
        world.create_entity(
            Species::BeingHostileByNature.parameters(),
            TilePosition { x, y: 1, z: 0 },
            Controller::Simulation,
        )
    });
    let scheduled = world.store().scheduler.clone();

    world.apply(Effects {
        in_order: alloc::vec![Effect::Remove { entity: removed }],
        draws: None,
    });

    // F3: the two cases of a total lookup.
    assert!(matches!(world.lookup(removed), Lookup::NotEmbodied));
    assert!(matches!(world.lookup(character), Lookup::Embodied(_)));
    // The others stay in creation order.
    let embodied: Vec<EntityId> = world.store().entities().collect();
    assert_eq!(embodied, [character, second, third]);
    // The entry outlives the embodiment: `advance` drops it later.
    assert_eq!(world.store().scheduler, scheduled);
}

#[test]
fn a_passed_dead_entry_acts_nothing_and_leaves_one_entry_per_embodied_entity() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let [dead, wounded] = [2, 4].map(|x| {
        world.create_entity(
            Species::BeingHostileByNature.parameters(),
            TilePosition { x, y: 1, z: 0 },
            Controller::Simulation,
        )
    });
    // One creature left the world, as at its death (A8). A hit wounded
    // the other, which lives (A6).
    world.apply(Effects {
        in_order: alloc::vec![
            Effect::Remove { entity: dead },
            Effect::Damage {
                entity: wounded,
                body: struck(BodyPlan::Quadruped, 16, Part::Torso, 1),
                remainder: Remainder::none_at(Time::ZERO),
            },
        ],
        draws: None,
    });

    // The entries of both creatures are due before the next turn of the
    // character.
    assert_eq!(world.submit(Action::Wait), Ok(()));

    let acted = |entity| {
        world
            .perceived_changes
            .iter()
            .any(|change| change.entity == entity && matches!(change.kind, ChangeKind::Act(_)))
    };
    assert!(acted(wounded));
    assert!(!acted(dead));
    // From the next to act: the awaited character, then the creature.
    let mut rest = world.store().scheduler.clone();
    let scheduled: Vec<Entry> = core::iter::from_fn(|| rest.pop())
        .map(|(_, entry)| entry)
        .collect();
    assert_eq!(scheduled, [character, wounded].map(Entry::Turn));
}

/// B35, B36, B38: a hit is followed by a change of condition only when it
/// leaves a whole body. The struck character perceives its own numbers at
/// each hit (B33); their place among the other signs is the claim of
/// `a_hit_shows_its_numbers_to_the_struck_character_alone`. Two hits on the
/// torso of a biped: 8 points, then 5, which is still unhurt, then 2, which
/// is hurt (B9).
#[test]
fn a_hit_adds_the_condition_only_when_it_leaves_a_whole_body() {
    // The target is a character, so the world stops at its turn.
    let mut world = World::new(0, Speed::new(1));
    let attacker = world.awaited();
    reseed(&mut world, |seed| {
        (0..2).all(|index| {
            strike_hits(seed, attacker, index)
                && lands_on(seed, attacker, index, BodyPlan::Biped) == Part::Torso
        })
    });
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let target = world.create_entity(Species::Character.parameters(), east, Controller::Player);
    let hit = |time| PerceivedChange {
        time,
        entity: attacker,
        kind: ChangeKind::Act(Outcome::Hit {
            target,
            part: Part::Torso,
        }),
    };
    let of_target = |time, kind| PerceivedChange {
        time,
        entity: target,
        kind,
    };

    // B38, B40: a character heals one point every 200 time units of
    // waiting, so the two waits of 50 the target takes between the blows
    // leave it short, and the second hit reads the first.
    let mut times = alloc::vec![];
    for _ in 0..2 {
        while world.awaited() != attacker {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        times.push(world.clock());
        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));
    }

    // B20, B23: the wound of the first hit drains blood, and that body event
    // gives the target its numbers again before the turns of its time, so the
    // numbers a hit left are the last ones of its time. `bleeding.rs` pins
    // the times of the losses.
    let own = |time| {
        world
            .perceived_changes
            .iter()
            .filter(|change| change.time == time && change.entity == target)
            .filter_map(|change| match change.kind {
                ChangeKind::Health(own) => Some(own),
                _ => None,
            })
            .next_back()
            .unwrap_or_else(|| panic!("the target perceives no numbers at {time:?}"))
    };
    let (first, second) = (times[0], times[1]);
    assert_ne!(first, second);
    let waited = ChangeKind::Act(Outcome::Waited);
    // Without the numbers and the bleeding of the body: this claim is the
    // place of the condition among the signs of the two hits.
    let signs: Vec<PerceivedChange> = world
        .perceived_changes
        .iter()
        .filter(|change| !matches!(change.kind, ChangeKind::Health(_) | ChangeKind::Bleeds(_)))
        .copied()
        .collect();
    assert_eq!(
        signs,
        [
            hit(first),
            of_target(first, ChangeKind::Condition(Condition::Wounded)),
            // The two waits of the target, which leave it short of a point.
            of_target(first, waited),
            of_target(Time::new(50), waited),
            hit(second),
            of_target(
                second,
                ChangeKind::PartState {
                    part: Part::Torso,
                    state: PartState::Hurt,
                }
            ),
        ]
    );
    // B33: the numbers each hit left, which the target alone perceives.
    let points = |time| {
        own(time)
            .body
            .part(Part::Torso)
            .map(|points| (points.current, points.max))
    };
    assert_eq!(
        (points(first), points(second)),
        (Some((5, 8)), Some((2, 8)))
    );
}

/// B33, R18: the numbers of a hit reach the struck character alone, and the
/// state of the part and the condition reach every other character.
#[test]
fn a_hit_shows_its_numbers_to_the_struck_character_alone() {
    // The target is a character, so the world stops at its turn.
    let mut world = World::new(0, Speed::new(1));
    let attacker = world.awaited();
    reseed(&mut world, |seed| {
        first_strike_hits(seed, attacker)
            && lands_on(seed, attacker, 0, BodyPlan::Biped) == Part::Torso
    });
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let target = world.create_entity(Species::Character.parameters(), east, Controller::Player);

    assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

    let hit = PerceivedChange {
        time: Time::ZERO,
        entity: attacker,
        kind: ChangeKind::Act(Outcome::Hit {
            target,
            part: Part::Torso,
        }),
    };
    let numbers = world.perceived_changes[1];
    let of_target = |kind| PerceivedChange {
        time: Time::ZERO,
        entity: target,
        kind,
    };
    // B20, B34: the sign of a body that bleeds reaches the other characters,
    // where the struck one reads its drain among its numbers.
    let bleeds = of_target(ChangeKind::Bleeds(true));
    let condition = of_target(ChangeKind::Condition(Condition::Wounded));
    assert!(
        matches!(numbers.kind, ChangeKind::Health(_)) && numbers.entity == target,
        "{numbers:?}"
    );
    assert_eq!(world.perceived_changes, [hit, numbers, bleeds, condition]);
    assert_eq!(
        world.perceived_changes_of(target).collect::<Vec<_>>(),
        [hit, numbers]
    );
    assert_eq!(
        world.perceived_changes_of(attacker).collect::<Vec<_>>(),
        [hit, bleeds, condition]
    );
}

/// B9, B36: a hit that takes a part from unhurt to out of use shows the
/// state it reached, never the hurt it skipped. The eyes of a biped hold 2
/// points, and a hit removes 3.
#[test]
fn a_hit_across_two_states_shows_the_state_the_part_reached() {
    // The target is a character, so the world stops at its turn.
    let mut world = World::new(0, Speed::new(1));
    let attacker = world.awaited();
    reseed(&mut world, |seed| {
        first_strike_hits(seed, attacker)
            && lands_on(seed, attacker, 0, BodyPlan::Biped) == Part::Eyes
    });
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let target = world.create_entity(Species::Character.parameters(), east, Controller::Player);

    assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

    let of_target = |kind| PerceivedChange {
        time: Time::ZERO,
        entity: target,
        kind,
    };
    let numbers = world.perceived_changes[1];
    assert!(
        matches!(numbers.kind, ChangeKind::Health(_)) && numbers.entity == target,
        "{numbers:?}"
    );
    assert_eq!(
        world.perceived_changes,
        [
            PerceivedChange {
                time: Time::ZERO,
                entity: attacker,
                kind: ChangeKind::Act(Outcome::Hit {
                    target,
                    part: Part::Eyes,
                }),
            },
            numbers,
            of_target(ChangeKind::PartState {
                part: Part::Eyes,
                state: PartState::OutOfUse,
            }),
            // B20, B22: the wound makes the body bleed, before its condition.
            of_target(ChangeKind::Bleeds(true)),
            of_target(ChangeKind::Condition(Condition::Wounded)),
        ]
    );
}

/// A11: a creature that dies of the attack does not change disposition.
/// No play reaches this case: the first attack on a neutral creature
/// provokes it, and no single hit kills a whole body (B5).
#[test]
fn a_neutral_creature_that_the_hit_kills_changes_no_disposition() {
    // B6, B13: the head of a quadruped holds 4 points, so a hit on a head
    // already at 1 takes it out of use and live becomes nothing.
    let mut world = World::new(0, Speed::new(1));
    let attacker = world.awaited();
    reseed(&mut world, |seed| {
        first_strike_hits(seed, attacker)
            && lands_on(seed, attacker, 0, BodyPlan::Quadruped) == Part::Head
    });
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let target = create(
        &mut world,
        Species::NeutralCreature.parameters(),
        east,
        Controller::Simulation,
        struck(BodyPlan::Quadruped, 16, Part::Head, 1),
    );

    assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

    // The hit, then the death: the attacker alone is left, and awaited.
    assert_eq!(
        world.perceived_changes,
        [
            PerceivedChange {
                time: Time::ZERO,
                entity: attacker,
                kind: ChangeKind::Act(Outcome::Hit {
                    target,
                    part: Part::Head,
                }),
            },
            PerceivedChange {
                time: Time::ZERO,
                entity: target,
                kind: ChangeKind::Death,
            },
        ]
    );
    // D6: a dead creature has no stranger.
    let embodied: Vec<EntityId> = world.store().entities().collect();
    assert_eq!(embodied, [attacker]);
    assert_eq!(world.awaited(), attacker);
}

/// D1, B22: a death carries its cause. A hit that leaves the value of live
/// nothing gives the hit; blood that reaches zero gives blood. Each arm
/// kills one neutral creature the other way, so the two causes cannot be
/// swapped.
#[test]
fn a_death_by_a_hit_carries_the_hit_and_a_death_by_blood_carries_blood() {
    let plan = BodyPlan::Quadruped;
    let causes = |blood, hits| {
        let mut world = World::new(0, Speed::new(1));
        let attacker = world.awaited();
        reseed(&mut world, |seed| {
            first_strike_hits(seed, attacker) && lands_on(seed, attacker, 0, plan) == Part::Head
        });
        create(
            &mut world,
            Species::NeutralCreature.parameters(),
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Simulation,
            struck(plan, blood, Part::Head, hits),
        );

        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

        world
            .store()
            .corpses()
            .iter()
            .map(|corpse| corpse.cause)
            .collect::<Vec<death::Cause>>()
    };

    // B6, B13: the head of a quadruped holds 4 points, so a hit on a head
    // already at 1 takes it out of use and live becomes nothing.
    assert_eq!(causes(16, 1), [death::Cause::Hit]);
    // B20 to B22: a whole quadruped lives through the hit, and the wound it
    // opened drains its last blood point at 100, before the turns of that
    // time.
    assert_eq!(causes(1, 0), [death::Cause::Blood]);
}

/// F4: `apply` writes the body a damage carries, as carried, and decides
/// nothing. The rule returns the state of the part and the condition.
#[test]
fn a_damage_writes_the_body_it_carries_and_perceives_nothing() {
    let plan = BodyPlan::Quadruped;
    let mut world = World::new(0, Speed::new(1));
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        TilePosition { x: 2, y: 1, z: 0 },
        Controller::Simulation,
    );
    // Two parts short at once, which no single hit leaves (B8).
    let body = Body::whole(plan, 16)
        .hit(plan, Part::Head)
        .hit(plan, Part::FrontRightLeg);

    world.apply(Effects {
        in_order: alloc::vec![Effect::Damage {
            entity: creature,
            body,
            remainder: Remainder::none_at(Time::ZERO),
        }],
        draws: None,
    });

    assert_eq!(world.store().body(creature), body);
    assert_eq!(world.perceived_changes, []);
}

#[test]
#[should_panic(expected = "invariant violated")]
fn a_lookup_of_an_id_the_world_never_issued_crashes() {
    // The world issued one id, the character's: the next one is the
    // nearest id it never issued.
    let world = World::new(0, Speed::new(1));
    let _ = world.lookup(EntityId::new(1));
}

/// F3: `stranger_of` answers for an id the world issued, never with a
/// bare absence for another.
#[test]
#[should_panic(expected = "this world never issued")]
fn the_stranger_of_an_id_the_world_never_issued_crashes_as_never_issued() {
    let world = World::new(0, Speed::new(1));
    let _ = world.stranger_of(EntityId::new(1));
}

/// F3: the changes of an id the world never issued crash, never come
/// back as those of a character created with its world.
#[test]
#[should_panic(expected = "this world never issued")]
fn the_changes_of_an_id_the_world_never_issued_crash_as_never_issued() {
    let world = World::new(0, Speed::new(1));
    let _ = world.perceived_changes_of(EntityId::new(1));
}

/// A count past every change of the world was never a count of this
/// world: it crashes, never comes back as no change.
#[test]
#[should_panic(expected = "this world holds fewer than 1 changes")]
fn the_changes_after_a_count_past_every_change_crash() {
    let world = World::new(0, Speed::new(1));
    let character = world.awaited();
    assert_eq!(world.perceived_changes, []);
    let _ = world.perceived_changes_of_after(character, ChangeCount(1));
}

/// F3: a write names which of the two failures it met.
#[test]
#[should_panic(expected = "this world never issued")]
fn a_damage_to_an_id_the_world_never_issued_crashes_as_never_issued() {
    let mut world = World::new(0, Speed::new(1));
    world.apply(Effects {
        in_order: alloc::vec![Effect::Damage {
            entity: EntityId::new(1),
            body: struck(BodyPlan::Quadruped, 16, Part::Torso, 1),
            remainder: Remainder::none_at(Time::ZERO),
        }],
        draws: None,
    });
}

#[test]
#[should_panic(expected = "this world never issued")]
fn a_removal_of_an_id_the_world_never_issued_crashes_as_never_issued() {
    let mut world = World::new(0, Speed::new(1));
    world.apply(Effects {
        in_order: alloc::vec![Effect::Remove {
            entity: EntityId::new(1),
        }],
        draws: None,
    });
}

#[test]
fn a_neutral_creature_next_to_an_entity_is_offered_the_attack() {
    // R3: the offers do not depend on the controller. The roam sets the
    // attack aside itself (C22).
    let mut world = World::new(0, Speed::new(1));
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        east,
        Controller::Simulation,
    );
    let attacks: Vec<Action> = world
        .offers_of(creature)
        .into_iter()
        .map(|offer| offer.action)
        .filter(|action| matches!(action, Action::Attack { .. }))
        .collect();
    // R3, B30: the plain attack on the character, then one aimed attack per
    // part of its plan, in plan order.
    let west = |aim| Action::Attack {
        direction: Direction::West,
        aim,
    };
    let mut expected = alloc::vec![west(None)];
    expected.extend(
        BodyPlan::Biped
            .parts()
            .iter()
            .map(|planned| west(Some(planned.part()))),
    );
    assert_eq!(attacks, expected);
}

/// R9 checks each offer of the awaited entity on these seeds, for these
/// turns of each.
const PRICED_SEEDS: u64 = 32;
const PRICED_TURNS: usize = 200;

/// R9: an offer shows the time its entity pays when it submits it, whatever
/// the action becomes (A1, A5) and whatever the species and its speed (R3,
/// R6). The character and a creature of each other species under a
/// player's controller are awaited; a being hostile by nature under the
/// simulation pursues the character. Each awaited entity submits its offers
/// in turn, so it moves, waits, bumps and strikes. A guard: some move was a
/// hit or a miss, so the check met A1.
#[test]
fn every_offer_costs_the_time_its_submission_charges() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut moves_that_struck = 0;
    for seed in 0..PRICED_SEEDS {
        let mut setup = Setup::new(seed, Speed::new(1));
        for (species, position, controller) in [
            (Species::BeingHostileByNature, at(7, 1), Controller::Player),
            (Species::NeutralCreature, at(3, 3), Controller::Player),
            (
                Species::BeingHostileByNature,
                at(7, 4),
                Controller::Simulation,
            ),
        ] {
            setup.create_entity(species.parameters(), position, controller);
        }
        let mut world = setup.start();
        for turn in 0..PRICED_TURNS {
            let actor = world.awaited();
            let species = world.store().species(actor);
            let perception = Perception::of(world.store(), actor);
            let offers = world.offers();
            for offer in &offers {
                let choice = Choice {
                    action: offer.action,
                    intention: None,
                    ignored: Vec::new(),
                };
                // A handle of its own per offer, never installed: the
                // preview consumes no draw of the world.
                let mut draws = world.draws_of(actor);
                let Ok(effects) =
                    action::resolve(world.store(), &perception, actor, choice, &mut draws)
                else {
                    panic!("seed {seed}: {species:?} is refused its offer {offer:?}");
                };
                let mut ends = effects.iter().filter_map(|effect| match effect {
                    Effect::EndTurn { due } => Some(*due),
                    _ => None,
                });
                assert_eq!(
                    ends.next(),
                    Some(world.clock().after(offer.cost)),
                    "seed {seed}: {species:?} offered {offer:?}"
                );
                let struck = effects.iter().any(|effect| {
                    matches!(
                        effect,
                        Effect::Perceive(PerceivedChange {
                            entity,
                            kind: ChangeKind::Act(Outcome::Hit { .. } | Outcome::Missed(_)),
                            ..
                        }) if *entity == actor
                    )
                });
                if matches!(offer.action, Action::Move(_)) && struck {
                    moves_that_struck += 1;
                }
            }
            let Some(offer) = offers.get(turn % offers.len()) else {
                panic!("seed {seed}: {species:?} has no offer, not even the wait");
            };
            assert_eq!(world.submit(offer.action), Ok(()));
        }
    }
    assert!(moves_that_struck > 0, "no move was a hit or a miss");
}

/// The move of `mover` toward `direction` into `target`, resolved on the
/// turn of `mover` at time zero: a bump that draws nothing, costs 50, 100
/// divided by the speed of 2 of the mover (R6), and writes nothing but the
/// contact that `target` senses (C14).
fn assert_bump(mut world: World, mover: EntityId, direction: Direction, target: EntityId) {
    // The character's turn ends, so the mover's comes at zero.
    world.apply(Effects {
        in_order: alloc::vec![Effect::EndTurn {
            due: Time::new(100),
        }],
        draws: None,
    });
    assert_eq!(world.store().head(), (Time::ZERO, Entry::Turn(mover)));
    let controller = world.store().species(mover);

    let perception = Perception::of(world.store(), mover);
    let mut draws = world.draws_of(mover);
    let Ok(effects) = action::resolve(
        world.store(),
        &perception,
        mover,
        Choice {
            action: Action::Move(direction),
            intention: None,
            ignored: Vec::new(),
        },
        &mut draws,
    ) else {
        panic!("{controller:?}: the rules refuse the move");
    };

    // A move draws nothing: each range is empty and starts at the saved
    // count, as on a handle the world just gave.
    assert!(
        draws.consumed().eq(world.draws_of(mover).consumed()),
        "{controller:?}: a move consumed {draws:?}"
    );
    let mut changes = Vec::new();
    let mut ends = Vec::new();
    let mut contacts = Vec::new();
    for effect in effects {
        match effect {
            Effect::Perceive(change) => changes.push(change),
            Effect::EndTurn { due } => ends.push(due),
            Effect::Contact { entity, contact } => contacts.push((entity, contact)),
            _ => panic!("{controller:?}: an effect besides the bump"),
        }
    }
    // C14: a bump writes nothing but the contact, from the tile of the
    // mover.
    assert_eq!(
        contacts,
        [(
            target,
            sense::Contact {
                entity: mover,
                tile: world.store().position(mover),
                kind: sense::ContactKind::Bump,
            }
        )],
        "{controller:?}"
    );
    assert_eq!(
        changes,
        [PerceivedChange {
            time: Time::ZERO,
            entity: mover,
            kind: ChangeKind::Act(Outcome::Bumped(target)),
        }],
        "{controller:?}"
    );
    assert_eq!(ends, [Time::new(50)], "{controller:?}");
}

/// A13: whatever its disposition, a creature's move into a character is
/// a bump (R13), never the attack of A1. A neutral creature can draw
/// that move; a hostile one never does: it attacks instead.
#[test]
fn the_move_of_a_creature_into_a_character_is_a_bump_whatever_its_disposition() {
    for species in [Species::NeutralCreature, Species::BeingHostileByNature] {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let parameters = species.parameters().with_speed(Speed::new(2));
        let creature = world.create_entity(parameters, east, Controller::Simulation);
        assert_bump(world, creature, Direction::West, character);
    }
}

/// R13, A1: a creature's move into another entity is a bump, even into
/// a hostile creature, whatever its own disposition.
#[test]
fn the_move_of_a_creature_into_a_hostile_creature_is_a_bump_whatever_its_disposition() {
    for species in [Species::NeutralCreature, Species::BeingHostileByNature] {
        let mut world = World::new(0, Speed::new(1));
        let at = |x| TilePosition { x, y: 1, z: 0 };
        let simulation = Controller::Simulation;
        let parameters = species.parameters().with_speed(Speed::new(2));
        let mover = world.create_entity(parameters, at(3), simulation);
        let hostile = Species::BeingHostileByNature.parameters();
        let target = world.create_entity(hostile, at(4), simulation);
        assert_bump(world, mover, Direction::East, target);
    }
}

/// A1, A13: only a character's move into a creature it perceives as
/// hostile is an attack. A creature's move into a creature hostile toward
/// it is a bump, whatever the species of the mover.
#[test]
fn the_move_of_a_creature_into_a_creature_hostile_toward_it_is_a_bump() {
    for species in [Species::NeutralCreature, Species::BeingHostileByNature] {
        let mut world = World::new(0, Speed::new(1));
        let at = |x| TilePosition { x, y: 1, z: 0 };
        let simulation = Controller::Simulation;
        let parameters = species.parameters().with_speed(Speed::new(2));
        let mover = world.create_entity(parameters, at(3), simulation);
        let hostile = Species::BeingHostileByNature.parameters();
        let target = world.create_entity(hostile, at(4), simulation);
        world.apply(Effects {
            in_order: alloc::vec![Effect::Intend {
                entity: target,
                intention: Some(Intention {
                    drive: Drive::AnswerAThreat,
                    target: mover,
                    began: world.clock(),
                    answer: Answer::Attack,
                    target_species: species,
                }),
            }],
            draws: None,
        });
        assert_eq!(
            Perception::of(world.store(), mover).disposition(target),
            Some(Disposition::Hostile),
            "{species:?}"
        );
        assert_bump(world, mover, Direction::East, target);
    }
}

/// A new entity at `position`, with `parameters`, as a creation writes
/// it, then left `body` by a damage (B7). `body` follows the plan of
/// `parameters`.
fn create(
    world: &mut World,
    parameters: Parameters,
    position: TilePosition,
    controller: Controller,
    body: Body,
) -> EntityId {
    world.apply(Effects {
        in_order: alloc::vec![Effect::Create {
            parameters,
            position,
            controller,
        }],
        draws: None,
    });
    let entity = world
        .store()
        .occupant(position)
        .expect("the entity stands there");
    world.apply(Effects {
        in_order: alloc::vec![Effect::Damage {
            entity,
            body,
            remainder: Remainder::none_at(Time::ZERO),
        }],
        draws: None,
    });
    entity
}

/// B8: the body of `plan`, with `blood` blood, that `hits` hits on `part`
/// leave. A test that needs a body short of points builds it from the hits
/// that lead to it: no point count is written directly.
fn struck(plan: BodyPlan, blood: u32, part: Part, hits: usize) -> Body {
    (0..hits).fold(Body::whole(plan, blood), |body, _| body.hit(plan, part))
}

/// The character `character` waits on its next turn, every other
/// character waiting up to it. Returns the changes of its wait, and
/// asserts it drew nothing.
fn wait_of(world: &mut World, character: EntityId) -> Vec<PerceivedChange> {
    while world.awaited() != character {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let (seen, counts) = (
        world.perceived_changes.len(),
        world.store().draw_counts.clone(),
    );
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.store().draw_counts, counts, "the wait drew");
    world.perceived_changes[seen..].to_vec()
}

/// B33: the one change of `changes` that carries the numbers of a body, and
/// the points of `part` it shows. A test builds no `OwnHealth`: the
/// perception alone fills it, for the character it belongs to (R18).
#[track_caller]
fn numbers(changes: &[PerceivedChange], part: Part) -> (PerceivedChange, (u32, u32)) {
    let carried: Vec<&PerceivedChange> = changes
        .iter()
        .filter(|change| matches!(change.kind, ChangeKind::Health(_)))
        .collect();
    let [change] = carried[..] else {
        panic!(
            "{} changes of {changes:?} carry numbers, not one",
            carried.len()
        )
    };
    let ChangeKind::Health(own) = change.kind else {
        panic!("{change:?} carries no numbers")
    };
    let points = own.body.part(part).expect("the plan holds the part");
    (*change, (points.current, points.max))
}

/// `entity` waits once, at its speed, its controller aside: the effects
/// of the wait alone, applied (H3 to H5).
fn heal_by_waiting(world: &mut World, entity: EntityId) {
    // B27: a wait names no part, so no extra base cost reaches it. B17: its
    // cost reads the body, which think raises.
    let cost = Action::Wait.cost(
        world.store().body_plan(entity),
        world.store().body(entity),
        world.store().speed(entity),
        ActionCost::new(0),
    );
    let effects = healing::waited(world.store(), entity, cost);
    world.apply(Effects {
        in_order: effects,
        draws: None,
    });
}

/// H2: the healing time a creation names stays through a change of
/// disposition, which writes the memory of a harm and the intention, and
/// the waiting time adds up across it (H4). The creature waits at speed 2,
/// 25 each (R6), so 40 waits make 1000. A guard: no code writes the
/// parameters after the creation, so a harm changes no parameter, the
/// healing time included (C39).
#[test]
fn a_creature_keeps_its_healing_numbers_through_a_change_of_disposition() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let wounded = struck(BodyPlan::Quadruped, 16, Part::Torso, 1);
    let neutral = authored(Species::NeutralCreature, 2, 1000);
    let creature = create(&mut world, neutral, east, Controller::Simulation, wounded);
    for _ in 0..20 {
        heal_by_waiting(&mut world, creature);
    }
    world.apply(Effects {
        in_order: alloc::vec![Effect::Remember {
            entity: creature,
            memory: MemoryOfAHarm {
                species: Species::Character,
                time: world.clock(),
            },
        }],
        draws: None,
    });
    world.apply(Effects {
        in_order: alloc::vec![Effect::Intend {
            entity: creature,
            intention: Some(Intention {
                drive: Drive::AnswerAThreat,
                target: character,
                began: world.clock(),
                answer: Answer::Attack,
                target_species: Species::Character,
            }),
        }],
        draws: None,
    });
    assert_eq!(
        Perception::of(world.store(), character).disposition(creature),
        Some(Disposition::Hostile)
    );
    assert_eq!(world.store().healing_time(creature).get(), 1000);
    assert_eq!(world.store().waiting_time(creature), 500);

    for count in 21..40 {
        heal_by_waiting(&mut world, creature);
        assert_eq!(world.store().body(creature), wounded, "wait {count}");
    }
    heal_by_waiting(&mut world, creature);
    // B39: the blood is at its maximum, so the point goes to the torso,
    // the only part short of points.
    assert_eq!(
        world
            .store()
            .body(creature)
            .points(BodyPlan::Quadruped, Part::Torso),
        4
    );
    assert_eq!(world.store().waiting_time(creature), 0);
}

/// C10, C11: past zero, at 50, the character strikes the neutral creature
/// east of it, created at 50. The creature remembers the harm by the
/// species of the characters at 50, hit or miss. C6, C7: its change of
/// disposition comes at its own turn, due at 50 after the strike, so it is
/// stamped 50 too.
#[test]
fn a_harm_past_zero_is_remembered_and_perceived_at_the_time_of_the_strike() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    assert_eq!(world.submit(Action::Wait), Ok(()));
    let strike = world.clock();
    assert_eq!(strike, Time::new(50));
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        TilePosition { x: 2, y: 1, z: 0 },
        Controller::Simulation,
    );

    assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

    assert_eq!(
        world
            .store()
            .own_state(creature)
            .memory_of_a_harm(Species::Character),
        Some(MemoryOfAHarm {
            species: Species::Character,
            time: strike,
        })
    );
    let dispositions: Vec<PerceivedChange> = world
        .perceived_changes
        .iter()
        .filter(|change| matches!(change.kind, ChangeKind::Disposition { .. }))
        .copied()
        .collect();
    assert_eq!(
        dispositions,
        [PerceivedChange {
            time: strike,
            entity: creature,
            kind: ChangeKind::Disposition {
                toward: character,
                disposition: Disposition::Hostile,
            },
        }]
    );
}

/// The memory of a harm by the species of the characters at `time`.
fn harm_by_a_character(time: u64) -> MemoryOfAHarm {
    MemoryOfAHarm {
        species: Species::Character,
        time: Time::new(time),
    }
}

/// `entity` remembers `memory`, as an attack it receives writes it.
fn remember(world: &mut World, entity: EntityId, memory: MemoryOfAHarm) {
    world.apply(Effects {
        in_order: alloc::vec![Effect::Remember { entity, memory }],
        draws: None,
    });
}

/// C11: an entity holds at most one memory of a harm per species, and a
/// new harm by that species sets the time again.
#[test]
fn a_second_harm_by_one_species_leaves_one_memory_with_the_later_time() {
    let mut world = World::new(0, Speed::new(1));
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        TilePosition { x: 2, y: 1, z: 0 },
        Controller::Simulation,
    );

    for time in [10, 20] {
        remember(&mut world, creature, harm_by_a_character(time));
    }

    assert_eq!(
        world.store().entity(creature).memories,
        [harm_by_a_character(20)]
    );
}

/// C13, C30, spec 0005, S8, amendments 4 and 5: the offer of a warn reads
/// the regard at the time of the turn. A neutral creature authored to forget
/// a harm after 30 (C2) stands 3 moves from the character, in its band, at
/// 50. With a memory of a harm by the characters at 20, 30 old, it holds the
/// offer of a warn at the character; at 19, 31 old, it does not.
#[test]
fn the_offer_of_a_warn_ends_one_time_unit_after_the_duration_of_the_memory() {
    let at = |x| TilePosition { x, y: 6, z: 0 };
    for (harm, offered) in [(20, true), (19, false)] {
        let mut world = World::new(0, Speed::new(1));
        let character =
            world.create_entity(Species::Character.parameters(), at(17), Controller::Player);
        let forgetful = Parameters {
            memory_duration: Duration::TimeUnits(30),
            ..Species::NeutralCreature.parameters()
        };
        let creature = world.create_entity(forgetful, at(20), Controller::Player);
        while world.clock() < Time::new(50) {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        assert_eq!(world.clock(), Time::new(50));
        remember(&mut world, creature, harm_by_a_character(harm));

        let warns = world
            .offers_of(creature)
            .iter()
            .any(|offer| offer.action == Action::Warn(character));

        assert_eq!(warns, offered, "a harm at {harm}");
    }
}

/// F6: the memories of a harm are saved world state. Two worlds that
/// differ by one memory alone differ.
#[test]
fn two_worlds_that_differ_by_one_memory_of_a_harm_differ() {
    let world = |remembers: bool| {
        let mut world = World::new(0, Speed::new(1));
        let creature = world.create_entity(
            Species::NeutralCreature.parameters(),
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Simulation,
        );
        if remembers {
            remember(&mut world, creature, harm_by_a_character(0));
        }
        world
    };
    assert_ne!(world(true), world(false));
}

/// F6, C2: the parameters of an entity are saved world state. Two
/// worlds that differ by one authored regard alone differ.
#[test]
fn two_worlds_that_differ_by_one_authored_regard_differ() {
    let world = |regard: Regard| {
        let mut world = World::new(0, Speed::new(1));
        let parameters = Species::NeutralCreature
            .parameters()
            .with_regard(Species::NeutralCreature, regard);
        world.create_entity(
            parameters,
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Simulation,
        );
        world
    };
    assert_ne!(world(Regard::Threat), world(Regard::Indifferent));
}

/// H2: a creature created hostile has the healing time of a creature,
/// as a neutral one has.
#[test]
fn a_creature_created_hostile_has_the_healing_time_of_a_creature() {
    let mut world = World::new(0, Speed::new(1));
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        east,
        Controller::Simulation,
    );
    assert_eq!(world.store().healing_time(creature).get(), 20);
}

/// C17, C34, C37, spec 0005, S5: "The sight reaches and the patiences are
/// those of C34." A creation receives them from its species: a character
/// perceives the whole map and holds no patience, the being hostile by
/// nature sees 8 tiles with a patience of 600, the neutral creature 6 tiles
/// with a patience of 200.
#[test]
fn each_species_gives_its_creations_the_sight_and_the_patience_of_c34() {
    let mut world = World::new(0, Speed::new(1));
    let species = [
        Species::Character,
        Species::BeingHostileByNature,
        Species::NeutralCreature,
    ];
    let held: Vec<(sense::Sight, Option<u64>)> = (2..)
        .zip(species)
        .map(|(x, species)| {
            let tile = TilePosition { x, y: 1, z: 0 };
            // The controller gives no parameter (C3): one serves all.
            let entity = world.create_entity(species.parameters(), tile, Controller::Simulation);
            (
                world.store().sight(entity),
                world.store().own_state(entity).patience(),
            )
        })
        .collect();
    assert_eq!(
        held,
        [
            (sense::Sight::WholeMap, None),
            (sense::Sight::Reach(8), Some(600)),
            (sense::Sight::Reach(6), Some(200)),
        ]
    );
}

/// H2, H4, B38, B39: a neutral creature struck on its torso regains one
/// point at each of its waits of 25, with the healing time of 20 its
/// species gives it, and keeps the remainder of that division. Its blood is
/// at its maximum, so every point goes to the torso.
#[test]
fn a_struck_creature_regains_a_point_at_each_wait_and_keeps_the_remainder() {
    let plan = BodyPlan::Quadruped;
    let mut world = World::new(0, Speed::new(1));
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        east,
        Controller::Simulation,
    );
    world.apply(Effects {
        in_order: alloc::vec![Effect::Damage {
            entity: creature,
            body: struck(plan, 16, Part::Torso, 1),
            remainder: Remainder::none_at(Time::ZERO),
        }],
        draws: None,
    });

    // B6: the torso of a quadruped holds 6 points, so a hit leaves 3.
    for (count, points, remainder) in [(1, 4, 5), (2, 5, 10), (3, 6, 15)] {
        heal_by_waiting(&mut world, creature);
        assert_eq!(
            (
                world.store().body(creature).points(plan, Part::Torso),
                world.store().waiting_time(creature)
            ),
            (points, remainder),
            "wait {count}"
        );
    }
    // H5, B40: a whole body adds up no waiting time, so the remainder of
    // the last wait stays.
    heal_by_waiting(&mut world, creature);
    assert!(world.store().body(creature).is_whole(plan));
    assert_eq!(world.store().waiting_time(creature), 15);
}

/// H2, H7, H10, B41: the turn of a character carries the healing time of
/// its creation, 100 here, and its time to a whole body counts with it: the
/// three points its torso misses, at 100 each.
#[test]
fn the_turn_of_a_character_carries_the_healing_time_of_its_creation() {
    let mut world = World::new(0, Speed::new(1));
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let character = create(
        &mut world,
        authored(Species::Character, 1, 100),
        east,
        Controller::Player,
        struck(BodyPlan::Biped, 20, Part::Torso, 1),
    );
    while world.awaited() != character {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let turn = world.turn(character).expect("its turn");
    assert_eq!(
        (
            turn.healing_time,
            turn.waiting_time,
            turn.time_to_a_whole_body
        ),
        (100, 0, 300)
    );
}

#[test]
fn the_turn_of_another_entity_is_hidden_from_this_character() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let other = world.create_entity(
        Species::Character.parameters().with_speed(Speed::new(2)),
        TilePosition { x: 3, y: 1, z: 0 },
        Controller::Player,
    );
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.awaited(), other);

    assert_eq!(world.turn(character), None);
    assert_eq!(
        world.turn(other).map(|turn| turn.offers),
        Some(world.offers())
    );
}

/// F3: a snapshot for an id the world never issued crashes as such. It
/// never comes back whole, with the body of no entity.
#[test]
#[should_panic(expected = "this world never issued")]
fn a_snapshot_for_an_id_the_world_never_issued_crashes_as_never_issued() {
    // The world issued one id, the character's: the next one is the
    // nearest id it never issued.
    let world = World::new(0, Speed::new(1));
    let _ = world.snapshot(EntityId::new(1));
}

/// H2, H4, B39: a character created with a healing time of 100 regains one
/// point on every 2nd wait of 50, which keeps no remainder. Its eyes, which
/// a hit took out of use, miss 2 points, so the body becomes whole on the
/// 4th wait and the others perceive it unhurt then (B35, B38).
#[test]
fn a_character_created_with_a_healing_time_of_100_regains_a_point_on_every_2nd_wait() {
    let mut world = World::new(0, Speed::new(1));
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let character = create(
        &mut world,
        authored(Species::Character, 1, 100),
        east,
        Controller::Player,
        struck(BodyPlan::Biped, 20, Part::Eyes, 1),
    );
    let change = |time, kind| PerceivedChange {
        time: Time::new(time),
        entity: character,
        kind,
    };
    let waited = ChangeKind::Act(Outcome::Waited);
    let state = |time, state| {
        change(
            time,
            ChangeKind::PartState {
                part: Part::Eyes,
                state,
            },
        )
    };

    // B6, B9: the eyes of a biped hold 2 points, so one is hurt.
    assert_eq!(wait_of(&mut world, character), [change(0, waited)]);
    assert_eq!(world.store().waiting_time(character), 50);
    let second = wait_of(&mut world, character);
    let (own, points) = numbers(&second, Part::Eyes);
    assert_eq!(
        second,
        [change(50, waited), own, state(50, PartState::Hurt)]
    );
    assert_eq!(points, (1, 2));
    assert_eq!(world.store().waiting_time(character), 0);

    assert_eq!(wait_of(&mut world, character), [change(100, waited)]);
    let fourth = wait_of(&mut world, character);
    let (own, points) = numbers(&fourth, Part::Eyes);
    assert_eq!(
        fourth,
        [
            change(150, waited),
            own,
            state(150, PartState::Unhurt),
            change(150, ChangeKind::Condition(Condition::Unhurt)),
        ]
    );
    assert_eq!(points, (2, 2));
    // H5: at a whole body, the waiting time does not move.
    assert_eq!(wait_of(&mut world, character), [change(200, waited)]);
    assert_eq!(world.store().waiting_time(character), 0);
}

/// H4, B39: a wait that reaches a healing time of 20 twice gives two
/// points, perceived as one change of the numbers.
#[test]
fn a_wait_that_reaches_the_healing_time_twice_gives_two_points_as_one_change() {
    let mut world = World::new(0, Speed::new(1));
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let character = create(
        &mut world,
        authored(Species::Character, 1, 20),
        east,
        Controller::Player,
        struck(BodyPlan::Biped, 20, Part::RightArm, 1),
    );

    // B6, B9: an arm of a biped holds 4 points, so a hit leaves 1, which is
    // hurt, and two points bring it back to unhurt. B17: an arm carries no
    // think, so the wait of this body costs the 50 of a whole one.
    let changes = wait_of(&mut world, character);
    let (own, points) = numbers(&changes, Part::RightArm);
    assert_eq!(
        changes,
        [
            PerceivedChange {
                time: Time::ZERO,
                entity: character,
                kind: ChangeKind::Act(Outcome::Waited),
            },
            own,
            PerceivedChange {
                time: Time::ZERO,
                entity: character,
                kind: ChangeKind::PartState {
                    part: Part::RightArm,
                    state: PartState::Unhurt,
                },
            },
        ]
    );
    assert_eq!(points, (3, 4));
    assert_eq!(world.store().waiting_time(character), 10);
}

/// H4, H5: a wait of 50 reaches a healing time of 30 twice, but only one
/// point is lacking. Each reach takes its healing time all the same: the
/// waiting time keeps 10, never the 40 a later hit would turn into two
/// points at once.
#[test]
fn a_wait_that_reaches_a_whole_body_keeps_less_than_the_healing_time() {
    let plan = BodyPlan::Biped;
    let mut world = World::new(0, Speed::new(1));
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let character = create(
        &mut world,
        authored(Species::Character, 1, 30),
        east,
        Controller::Player,
        struck(plan, 20, Part::Eyes, 1),
    );

    // The first wait of 50 gives one of the two points the eyes miss and
    // keeps 20; the second reaches 30 twice with one point left to give.
    wait_of(&mut world, character);
    assert_eq!(world.store().waiting_time(character), 20);
    let changes = wait_of(&mut world, character);
    let (own, points) = numbers(&changes, Part::Eyes);
    let change = |kind| PerceivedChange {
        time: Time::new(50),
        entity: character,
        kind,
    };
    assert_eq!(
        changes,
        [
            change(ChangeKind::Act(Outcome::Waited)),
            own,
            change(ChangeKind::PartState {
                part: Part::Eyes,
                state: PartState::Unhurt,
            }),
            change(ChangeKind::Condition(Condition::Unhurt)),
        ]
    );
    assert_eq!(points, (2, 2));
    assert!(world.store().body(character).is_whole(plan));
    assert_eq!(world.store().waiting_time(character), 10);
    // H10, B41: at a whole body, whatever the waiting time keeps.
    assert_eq!(healing::time_to_a_whole_body(world.store(), character), 0);
}

/// The character `victim`, whose head is one hit from out of use, east of
/// the awaited character, which strikes it: its first strike hits and lands
/// on that head (A6, B25), so live becomes nothing (B13).
fn strike_to_death_at_zero(world: &mut World, victim: EntityId) {
    let attacker = world.awaited();
    reseed(world, |seed| {
        first_strike_hits(seed, attacker)
            && lands_on(seed, attacker, 0, BodyPlan::Biped) == Part::Head
    });
    assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));
    assert!(!world.is_embodied(victim));
}

/// Every awaited character waits until `done`.
fn wait_until(world: &mut World, done: impl Fn(&World) -> bool) {
    for _ in 0..1000 {
        if done(world) {
            return;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    panic!("not done after 1000 waits");
}

/// D9: `early` became due at 10 000 before the death at zero, the striker
/// after it. The arrival comes after the first and before the second,
/// and the stranger after both. No action costs 10 000: the end of the
/// turn of `early` is written here.
#[test]
fn an_entity_due_at_the_arrival_before_the_death_comes_before_the_arrival() {
    let mut world = World::new(0, Speed::new(1));
    let early = world.awaited();
    let character = Species::Character.parameters();
    let striker = create(
        &mut world,
        character,
        TilePosition { x: 2, y: 1, z: 0 },
        Controller::Player,
        Body::whole(character.body_plan, character.blood),
    );
    let victim = create(
        &mut world,
        character,
        TilePosition { x: 3, y: 1, z: 0 },
        Controller::Player,
        struck(character.body_plan, character.blood, Part::Head, 1),
    );
    world.apply(Effects {
        in_order: alloc::vec![Effect::EndTurn {
            due: Time::new(10_000),
        }],
        draws: None,
    });
    assert_eq!(world.awaited(), striker);
    strike_to_death_at_zero(&mut world, victim);

    let arrived_and_awaited = |world: &World| {
        world
            .stranger_of(victim)
            .is_some_and(|stranger| world.awaited() == stranger)
    };
    wait_until(&mut world, arrived_and_awaited);

    let stranger = world.awaited();
    let at_the_arrival: Vec<PerceivedChange> = world
        .perceived_changes
        .iter()
        .filter(|change| change.time == Time::new(10_000))
        .copied()
        .collect();
    let change = |entity, kind| PerceivedChange {
        time: Time::new(10_000),
        entity,
        kind,
    };
    let waited = ChangeKind::Act(Outcome::Waited);
    assert_eq!(
        at_the_arrival,
        [
            change(early, waited),
            change(
                stranger,
                ChangeKind::Arrival(TilePosition { x: 1, y: 2, z: 0 })
            ),
            change(striker, waited),
        ]
    );
}

/// D18, B42: the ellipsis reads the numbers of the arriving stranger, 20
/// blood over 30 points of parts and a healing time of 200, never those of
/// the dead character: 40 blood and a healing time of 100.
#[test]
fn the_ellipsis_lasts_10_000_whatever_the_numbers_of_the_dead_character() {
    let mut world = World::new(0, Speed::new(1));
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let dead = Parameters {
        blood: 40,
        ..authored(Species::Character, 1, 100)
    };
    let victim = create(
        &mut world,
        dead,
        east,
        Controller::Player,
        struck(dead.body_plan, dead.blood, Part::Head, 1),
    );
    strike_to_death_at_zero(&mut world, victim);

    wait_until(&mut world, |world| world.stranger_of(victim).is_some());

    let stranger = world.stranger_of(victim).expect("the stranger arrived");
    assert_eq!(
        world.perceived_changes_of(stranger).collect::<Vec<_>>(),
        [PerceivedChange {
            time: Time::new(10_000),
            entity: stranger,
            kind: ChangeKind::Arrival(east),
        }]
    );
}

/// D5, D11, issue #61: the changes of a character after a count read
/// none of the changes before it. Each earlier change is rewritten as an
/// arrival or a death of the character asked about, which a search from
/// the start of the list would take for its own: the answer stays. The
/// counts stand before the death of the victim and after it; the
/// stranger dies before its first turn (D1).
#[test]
fn the_changes_after_a_count_read_none_of_the_earlier_changes() {
    let mut world = World::new(0, Speed::new(1));
    let striker = world.awaited();
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let victim = create(
        &mut world,
        Species::Character.parameters(),
        east,
        Controller::Player,
        struck(BodyPlan::Biped, 20, Part::Head, 1),
    );
    for _ in 0..4 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    assert_eq!(world.awaited(), striker);
    let before_the_death = world.change_count();
    strike_to_death_at_zero(&mut world, victim);
    let after_the_death = world.change_count();
    let arrived_and_awaited = |world: &World| {
        world
            .stranger_of(victim)
            .is_some_and(|stranger| world.awaited() == stranger)
    };
    wait_until(&mut world, arrived_and_awaited);
    let stranger = world.awaited();
    world.apply(Effects {
        in_order: death::effects(world.store(), stranger, world.clock(), death::Cause::Hit),
        draws: None,
    });

    let of = |world: &World, character, earlier| {
        world
            .perceived_changes_of_after(character, earlier)
            .collect::<Vec<_>>()
    };
    let ended = |changes: &[PerceivedChange], character| {
        changes.last().map(|change| (change.entity, change.kind))
            == Some((character, ChangeKind::Death))
    };
    let victim_lived = of(&world, victim, before_the_death);
    assert!(ended(&victim_lived, victim), "{victim_lived:?}");
    assert_eq!(of(&world, victim, after_the_death), []);
    let stranger_lived = of(&world, stranger, before_the_death);
    assert!(
        matches!(stranger_lived.first(), Some(change) if change.kind == ChangeKind::Arrival(east))
            && ended(&stranger_lived, stranger),
        "{stranger_lived:?}"
    );
    for earlier in [before_the_death, after_the_death] {
        assert_ne!(earlier, ChangeCount(0));
        for character in [striker, victim, stranger] {
            let mut rewritten = world.clone();
            for (index, change) in rewritten.perceived_changes[..earlier.0]
                .iter_mut()
                .enumerate()
            {
                change.entity = character;
                change.kind = if index % 2 == 0 {
                    ChangeKind::Arrival(east)
                } else {
                    ChangeKind::Death
                };
            }
            assert_eq!(
                of(&rewritten, character, earlier),
                of(&world, character, earlier),
                "{character:?} after {earlier:?}"
            );
        }
    }
}

/// With no character embodied and no arrival pending, no entry would
/// ever stop the clock. The check comes before any entry runs: it fires
/// here before the dropped entry of the character empties the
/// scheduler.
#[test]
#[should_panic(expected = "no character is embodied and no arrival is pending")]
fn time_with_no_character_and_no_arrival_pending_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    world.apply(Effects {
        in_order: alloc::vec![Effect::Remove { entity: character }],
        draws: None,
    });
    world.advance();
}

/// D7: with no character embodied, a pending arrival keeps the clock
/// running: the stranger arrives when it is due, and the world awaits
/// it.
#[test]
fn with_no_character_embodied_a_pending_arrival_brings_the_stranger() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    world.apply(Effects {
        in_order: alloc::vec![
            Effect::Remove { entity: character },
            Effect::ScheduleArrival {
                dead: character,
                due: Time::new(10_000),
            },
        ],
        draws: None,
    });

    world.advance();

    let stranger = world.stranger_of(character);
    assert!(stranger.is_some(), "no stranger arrived");
    assert_eq!(world.awaited(), stranger.expect("asserted above"));
    assert_eq!(world.clock(), Time::new(10_000));
}

/// F2: after a removal, each creation issues an id never issued before. A
/// count of the embodied entities would give the id of the removed one.
#[test]
fn two_entities_created_after_a_removal_get_ids_never_issued_before() {
    let mut world = World::new(0, Speed::new(1));
    let neutral = Species::NeutralCreature.parameters();
    let at = |x| TilePosition { x, y: 1, z: 0 };
    let removed = world.create_entity(neutral, at(3), Controller::Simulation);
    world.apply(Effects {
        in_order: alloc::vec![Effect::Remove { entity: removed }],
        draws: None,
    });

    let first = world.create_entity(neutral, at(3), Controller::Simulation);
    let second = world.create_entity(neutral, at(4), Controller::Simulation);

    let issued = [world.awaited(), removed, first, second];
    for (index, id) in issued.iter().enumerate() {
        assert!(!issued[..index].contains(id), "{id:?} twice in {issued:?}");
    }
}

/// R8: an entity created after time zero is due now, at the time of
/// the turn being played, after the entity whose turn it is.
#[test]
fn an_entity_created_after_a_wait_is_due_at_the_clock_after_the_awaited_character() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.clock(), Time::new(50));

    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        TilePosition { x: 3, y: 1, z: 0 },
        Controller::Simulation,
    );

    assert_eq!(world.clock(), Time::new(50));
    assert_eq!(world.awaited(), character);
    // R14: from (3, 1), the creature may wait, or move east, south-east,
    // south, south-west or west. Its first draw picks the second of the
    // six: a move east, which costs 50 (R6).
    reseed(&mut world, |seed| {
        draw::draw(seed, Purpose::Roam, creature, 0) % 6 == 1
    });
    // The creature takes its turn at 50, right after the character's
    // wait then.
    assert_eq!(world.submit(Action::Wait), Ok(()));
    let act = |time, entity, outcome| PerceivedChange {
        time: Time::new(time),
        entity,
        kind: ChangeKind::Act(outcome),
    };
    assert_eq!(
        world.perceived_changes(),
        [
            act(0, character, Outcome::Waited),
            act(50, character, Outcome::Waited),
            act(50, creature, Outcome::Stepped(Direction::East)),
        ]
    );
    assert_eq!(world.clock(), Time::new(100));
    assert_eq!(world.awaited(), character);
}

/// F6, spec 0005 S4: the intention is saved world state. Two worlds that
/// differ by one intention alone differ.
#[test]
fn two_worlds_that_differ_by_one_intention_differ() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        TilePosition { x: 20, y: 6, z: 0 },
        Controller::Simulation,
    );
    let mut intending = world.clone();

    intending.apply(Effects {
        in_order: alloc::vec![Effect::Intend {
            entity: creature,
            intention: Some(Intention {
                drive: Drive::AnswerAThreat,
                target: character,
                began: world.clock(),
                answer: Answer::Attack,
                target_species: Species::Character,
            }),
        }],
        draws: None,
    });

    assert_ne!(intending, world);
}

/// F6, spec 0005 S5: the belief is saved world state. Two worlds that
/// differ by one belief alone differ.
#[test]
fn two_worlds_that_differ_by_one_belief_differ() {
    let mut world = World::new(0, Speed::new(1));
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        TilePosition { x: 20, y: 6, z: 0 },
        Controller::Simulation,
    );
    let mut believing = world.clone();

    believing.apply(Effects {
        in_order: alloc::vec![Effect::Believe {
            entity: creature,
            belief: Some(crate::belief::Belief {
                tile: TilePosition { x: 1, y: 1, z: 0 },
                time: world.clock(),
                target_died: false,
            }),
        }],
        draws: None,
    });

    assert_ne!(believing, world);
}

/// F6, spec 0005 S7, amendment 14: the ignored entities, the time of the
/// last attack and the contacts are saved world state. Two worlds that
/// differ by one of them alone differ.
#[test]
fn two_worlds_that_differ_by_one_ignored_entity_one_time_of_the_last_attack_or_one_contact_differ()
{
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        TilePosition { x: 20, y: 6, z: 0 },
        Controller::Simulation,
    );
    let edits = [
        (
            "ignored entity",
            Effect::Ignore {
                entity: creature,
                ignored: alloc::vec![character],
            },
        ),
        (
            "time of the last attack",
            Effect::LastAttack {
                entity: creature,
                time: world.clock(),
            },
        ),
        (
            "contact",
            Effect::Contact {
                entity: creature,
                contact: sense::Contact {
                    entity: character,
                    tile: CHARACTER_START,
                    kind: sense::ContactKind::Bump,
                },
            },
        ),
    ];
    for (field, edit) in edits {
        let mut edited = world.clone();
        edited.apply(Effects {
            in_order: alloc::vec![edit],
            draws: None,
        });
        assert_ne!(edited, world, "the world compares no {field}");
    }
}

/// C33, C34, C37, spec 0005 S7, amendment 5: the being hostile by nature
/// has a give-up time of 800; the neutral creature and a character have
/// none. An individual can deviate (C2).
#[test]
fn each_species_gives_its_creations_the_give_up_time_of_c34() {
    let mut world = World::new(0, Speed::new(1));
    let parameters = [
        Species::Character.parameters(),
        Species::BeingHostileByNature.parameters(),
        Species::NeutralCreature.parameters(),
        Species::BeingHostileByNature
            .parameters()
            .with_give_up_time(2000),
    ];
    let held: Vec<Option<u64>> = (2..)
        .zip(parameters)
        .map(|(x, parameters)| {
            let tile = TilePosition { x, y: 1, z: 0 };
            let entity = world.create_entity(parameters, tile, Controller::Simulation);
            world.store().own_state(entity).give_up_time()
        })
        .collect();
    assert_eq!(held, [None, Some(800), None, Some(2000)]);
}

/// C14, spec 0005 S7, amendments 3, 6 and 7: an entity senses the entity
/// that struck or bumped it since its last turn, on the tile it struck or
/// bumped from, and tells a strike from a bump. No attack is offered on
/// that tile on its account. The turn of another entity leaves the
/// contact; the end of the next turn of its holder clears it.
///
/// The holder, a neutral creature with a sight reach of 0 under a player's
/// controller, stands east of the first character. A second character
/// takes its turn between the strike or the bump and the holder's turn.
#[test]
fn a_contact_lasts_until_the_end_of_the_next_turn_of_its_holder_and_tells_a_strike_from_a_bump() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let made = [
        (Action::attack(Direction::East), sense::ContactKind::Strike),
        (Action::Move(Direction::East), sense::ContactKind::Bump),
    ];
    for (action, kind) in made {
        let mut world = World::new(0, Speed::new(1));
        let toucher = world.awaited();
        let other = world.create_entity(
            Species::Character.parameters(),
            at(20, 6),
            Controller::Player,
        );
        let holder = world.create_entity(
            Species::NeutralCreature.parameters().with_sight_reach(0),
            at(2, 1),
            Controller::Player,
        );
        assert_eq!(world.submit(action), Ok(()), "{kind:?}");
        // The toucher leaves, out of the sight of the holder and off every
        // tile next to it.
        world.apply(Effects {
            in_order: alloc::vec![Effect::Place {
                entity: toucher,
                position: at(4, 1),
            }],
            draws: None,
        });
        let sensed = |world: &World| {
            let perception = Perception::of(world.store(), holder);
            perception.perceives(toucher).then(|| {
                (
                    perception.position(toucher),
                    perception.occupant(CHARACTER_START),
                    perception.contact(toucher),
                )
            })
        };
        let by_contact = Some((CHARACTER_START, None, Some(kind)));
        assert_eq!(sensed(&world), by_contact, "{kind:?}");

        assert_eq!(world.awaited(), other, "{kind:?}");
        assert_eq!(world.submit(Action::Wait), Ok(()), "{kind:?}");
        assert_eq!(sensed(&world), by_contact, "{kind:?}");
        assert!(
            !world
                .offers_of(holder)
                .iter()
                .any(|offer| matches!(offer.action, Action::Attack { .. })),
            "{kind:?}: an attack is offered on the tile of the contact"
        );

        assert_eq!(world.awaited(), holder, "{kind:?}");
        assert_eq!(world.submit(Action::Wait), Ok(()), "{kind:?}");
        assert_eq!(sensed(&world), None, "{kind:?}");
    }
}

/// C15, C31, pillar 2, spec 0005 S7, amendment 3: a strike since its last
/// turn holds the striker on the tile it struck from, and gives no death.
/// The being hostile by nature, with a sight reach of 0 on (12, 6), targets
/// the character, which struck it from (13, 6). On (15, 6), 2 moves away,
/// the death of the character marks no belief: it dies out of the senses of
/// the creature, which loses it by its patience. On (13, 6), next to the
/// creature, the same death marks it.
#[test]
fn a_target_that_struck_the_creature_and_dies_out_of_its_senses_marks_no_belief() {
    let at = |x| TilePosition { x, y: 6, z: 0 };
    for (stands, marked) in [(at(15), false), (at(13), true)] {
        let mut world = World::new(0, Speed::new(1));
        let target =
            world.create_entity(Species::Character.parameters(), stands, Controller::Player);
        let creature = world.create_entity(
            Species::BeingHostileByNature
                .parameters()
                .with_sight_reach(0),
            at(12),
            Controller::Simulation,
        );
        let now = world.clock();
        world.apply(Effects {
            in_order: alloc::vec![
                Effect::Intend {
                    entity: creature,
                    intention: Some(Intention {
                        drive: Drive::AnswerAThreat,
                        target,
                        began: now,
                        answer: Answer::Attack,
                        target_species: Species::Character,
                    }),
                },
                Effect::Believe {
                    entity: creature,
                    belief: Some(crate::belief::Belief {
                        tile: at(13),
                        time: now,
                        target_died: false,
                    }),
                },
                Effect::Contact {
                    entity: creature,
                    contact: sense::Contact {
                        entity: target,
                        tile: at(13),
                        kind: sense::ContactKind::Strike,
                    },
                },
            ],
            draws: None,
        });

        let died = crate::belief::died(world.store(), target);

        assert_eq!(!died.is_empty(), marked, "{stands:?}");
    }
}

/// C14, C33, spec 0005 S7, amendment 3: an entity that struck and bumped
/// the holder since its last turn, in either order, struck it, and its
/// senses give the tile of the last contact. The holder, a neutral creature
/// with a sight reach of 0 on (2, 1), senses the toucher on (5, 1) only by
/// these contacts, from (3, 1) then from (3, 2).
#[test]
fn of_several_contacts_by_one_entity_a_strike_outweighs_a_bump_and_the_last_gives_the_tile() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let orders = [
        [sense::ContactKind::Strike, sense::ContactKind::Bump],
        [sense::ContactKind::Bump, sense::ContactKind::Strike],
    ];
    for kinds in orders {
        let mut world = World::new(0, Speed::new(1));
        let toucher = world.create_entity(
            Species::Character.parameters(),
            at(5, 1),
            Controller::Player,
        );
        let holder = world.create_entity(
            Species::NeutralCreature.parameters().with_sight_reach(0),
            at(2, 1),
            Controller::Player,
        );
        world.apply(Effects {
            in_order: [at(3, 1), at(3, 2)]
                .into_iter()
                .zip(kinds)
                .map(|(tile, kind)| Effect::Contact {
                    entity: holder,
                    contact: sense::Contact {
                        entity: toucher,
                        tile,
                        kind,
                    },
                })
                .collect(),
            draws: None,
        });

        let perception = Perception::of(world.store(), holder);

        assert_eq!(
            (perception.contact(toucher), perception.position(toucher)),
            (Some(sense::ContactKind::Strike), at(3, 2)),
            "{kinds:?}"
        );
    }
}

/// C31 to C33: a fruitless pursuit of a target the creature does not sense
/// ends the intention and ignores nothing: one end of the ignoring already
/// holds. The being hostile by nature, with an authored give-up time of 40,
/// joins at 50 on (12, 6) with an intention to attack begun at 0 toward the
/// character on (22, 6), 10 moves away, out of its sight. Its belief puts
/// the character on (18, 6), 6 moves away, within the exit value 8 of its
/// critical distance and its patience: only the give-up ends the intention.
/// Before its next turn the character stands 3 moves east of it: it pursues
/// it again.
#[test]
fn a_fruitless_pursuit_of_a_target_out_of_the_senses_ignores_nothing() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let target = world.create_entity(
        Species::Character.parameters(),
        at(22, 6),
        Controller::Player,
    );
    for _ in 0..2 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    assert_eq!(world.clock(), Time::new(50));
    let creature = world.create_entity(
        Species::BeingHostileByNature
            .parameters()
            .with_give_up_time(40),
        at(12, 6),
        Controller::Simulation,
    );
    world.apply(Effects {
        in_order: alloc::vec![
            Effect::Intend {
                entity: creature,
                intention: Some(Intention {
                    drive: Drive::AnswerAThreat,
                    target,
                    began: Time::ZERO,
                    answer: Answer::Attack,
                    target_species: Species::Character,
                }),
            },
            Effect::Believe {
                entity: creature,
                belief: Some(crate::belief::Belief {
                    tile: at(18, 6),
                    time: Time::ZERO,
                    target_died: false,
                }),
            },
        ],
        draws: None,
    });
    let acts = |world: &World| {
        world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == creature)
            .filter(|change| matches!(change.kind, ChangeKind::Act(_)))
            .map(|change| change.time)
            .collect::<Vec<_>>()
    };
    wait_until(&mut world, |world| !acts(world).is_empty());
    assert_eq!(acts(&world), [Time::new(50)]);
    let gave_up = world.store().own_state(creature);
    assert_eq!((gave_up.intention(), gave_up.ignored()), (None, &[][..]));

    let near = world.position(creature);
    world.apply(Effects {
        in_order: alloc::vec![Effect::Place {
            entity: target,
            position: at(near.x + 3, near.y),
        }],
        draws: None,
    });
    wait_until(&mut world, |world| acts(world).len() >= 2);

    assert_eq!(
        world.store().own_state(creature).intention(),
        Some(Intention {
            drive: Drive::AnswerAThreat,
            target,
            began: acts(&world)[1],
            answer: Answer::Attack,
            target_species: Species::Character,
        })
    );
}

/// C33: a fruitless pursuit ignores its target only when the creature
/// senses it at the exit value of its alert distance or less, not at its
/// enter value. The being hostile by nature, with an authored give-up time
/// of 40 and a sight reach of 20 (C2), joins at 50 on (12, 6) with an
/// intention to attack begun at 0 and a belief on the tile of the
/// character. On (20, 6), 8 moves away, the exit value, it ignores the
/// character; on (21, 6), 9 moves away, it ignores nothing. Both stand
/// beyond the enter value 6, so the new choice forms no intention (C32).
#[test]
fn a_fruitless_pursuit_ignores_its_target_at_the_exit_value_of_the_alert_distance_not_beyond() {
    let at = |x| TilePosition { x, y: 6, z: 0 };
    for (x, ignored) in [(20, true), (21, false)] {
        let mut world = World::new(0, Speed::new(1));
        let target =
            world.create_entity(Species::Character.parameters(), at(x), Controller::Player);
        for _ in 0..2 {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        assert_eq!(world.clock(), Time::new(50));
        let creature = world.create_entity(
            Species::BeingHostileByNature
                .parameters()
                .with_give_up_time(40)
                .with_sight_reach(20),
            at(12),
            Controller::Simulation,
        );
        world.apply(Effects {
            in_order: alloc::vec![
                Effect::Intend {
                    entity: creature,
                    intention: Some(Intention {
                        drive: Drive::AnswerAThreat,
                        target,
                        began: Time::ZERO,
                        answer: Answer::Attack,
                        target_species: Species::Character,
                    }),
                },
                Effect::Believe {
                    entity: creature,
                    belief: Some(crate::belief::Belief {
                        tile: at(x),
                        time: Time::ZERO,
                        target_died: false,
                    }),
                },
            ],
            draws: None,
        });

        wait_until(&mut world, |world| {
            world.perceived_changes().iter().any(|change| {
                change.entity == creature && matches!(change.kind, ChangeKind::Act(_))
            })
        });

        let gave_up = world.store().own_state(creature);
        assert_eq!(gave_up.intention(), None, "{x}");
        assert_eq!(gave_up.ignored().contains(&target), ignored, "{x}");
    }
}

/// C32, C33: a fruitless pursuit that ignores nothing chooses again at that
/// turn, and an intention it forms again toward the same target begins at
/// that turn. The being hostile by nature, with an authored give-up time of
/// 100, joins at 150 on (12, 6) with an intention to attack begun at 0
/// toward the character on (13, 6). At 150 the character strikes it, an end
/// of the ignoring, and stands on (15, 6), 3 moves away, before the turn of
/// the creature: a second character, on the start tile out of its senses,
/// waits in between. At that turn the creature ignores nothing and forms
/// an intention to attack the character again, begun at 150. At its turn
/// at 250 the pursuit is not fruitless: 100 is not more than 100.
#[test]
fn a_fruitless_pursuit_that_ignores_nothing_forms_its_intention_again_from_that_turn() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let target = world.awaited();
    let start = world.position(target);
    let place = |world: &mut World, position| {
        world.apply(Effects {
            in_order: alloc::vec![Effect::Place {
                entity: target,
                position,
            }],
            draws: None,
        });
    };
    place(&mut world, at(13, 6));
    let watcher = world.create_entity(Species::Character.parameters(), start, Controller::Player);
    while world.clock() < Time::new(150) {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    assert_eq!(world.awaited(), target);
    let creature = world.create_entity(
        Species::BeingHostileByNature
            .parameters()
            .with_give_up_time(100),
        at(12, 6),
        Controller::Simulation,
    );
    world.apply(Effects {
        in_order: alloc::vec![
            Effect::Intend {
                entity: creature,
                intention: Some(Intention {
                    drive: Drive::AnswerAThreat,
                    target,
                    began: Time::ZERO,
                    answer: Answer::Attack,
                    target_species: Species::Character,
                }),
            },
            Effect::Believe {
                entity: creature,
                belief: Some(crate::belief::Belief {
                    tile: at(13, 6),
                    time: Time::ZERO,
                    target_died: false,
                }),
            },
        ],
        draws: None,
    });
    assert_eq!(world.submit(Action::attack(Direction::West)), Ok(()));
    assert_eq!(world.awaited(), watcher);
    place(&mut world, at(15, 6));
    let acts = |world: &World| {
        world
            .perceived_changes()
            .iter()
            .filter(|change| change.entity == creature)
            .filter(|change| matches!(change.kind, ChangeKind::Act(_)))
            .map(|change| change.time)
            .collect::<Vec<_>>()
    };
    let again = Some(Intention {
        drive: Drive::AnswerAThreat,
        target,
        began: Time::new(150),
        answer: Answer::Attack,
        target_species: Species::Character,
    });

    wait_until(&mut world, |world| !acts(world).is_empty());
    assert_eq!(acts(&world), [Time::new(150)]);
    assert_eq!(world.store().own_state(creature).intention(), again);

    wait_until(&mut world, |world| acts(world).len() >= 2);
    assert_eq!(acts(&world), [Time::new(150), Time::new(250)]);
    assert_eq!(world.store().own_state(creature).intention(), again);
}

/// ADR 0007, clause 3, spec 0005 S7, amendment 14: a refused choice writes
/// no ignored entity. A being hostile by nature under a player's controller
/// ignores the first character. A command of a player ignores no entity
/// (C37), so an accepted one would empty the set. Its move into the wall
/// west of it is refused, and the world stays as it was.
#[test]
fn a_refused_choice_writes_no_ignored_entity() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        TilePosition { x: 1, y: 2, z: 0 },
        Controller::Player,
    );
    world.apply(Effects {
        in_order: alloc::vec![Effect::Ignore {
            entity: creature,
            ignored: alloc::vec![character],
        }],
        draws: None,
    });
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.awaited(), creature);
    let before = world.clone();

    assert_eq!(world.submit(Action::Move(Direction::West)), Err(Refused));

    assert_eq!(world, before);
}

/// C33, spec 0005 S7, amendment 12: the exit value of the alert distance,
/// not of the critical distance, bounds the ignoring. The being hostile by
/// nature has 6 / 8 for both, so the test authors an alert distance of
/// 6 / 10 and a sight reach of 20 (C2, C24). In the corridor at y 18, it
/// stands on (12, 18) and ignores the character: 10 moves away, the
/// ignoring holds; 11 moves away, it ends.
#[test]
fn the_ignoring_ends_beyond_the_exit_value_of_the_alert_distance() {
    let at = |x| TilePosition { x, y: 18, z: 0 };
    let parameters = Parameters {
        alert_distance: Some(crate::intention::Distance::new(6, 10)),
        ..Species::BeingHostileByNature
            .parameters()
            .with_sight_reach(20)
    };
    for (x, ignored) in [(22, true), (23, false)] {
        let mut world = World::new(0, Speed::new(1));
        let character =
            world.create_entity(Species::Character.parameters(), at(x), Controller::Player);
        let creature = world.create_entity(parameters, at(12), Controller::Simulation);
        world.apply(Effects {
            in_order: alloc::vec![Effect::Ignore {
                entity: creature,
                ignored: alloc::vec![character],
            }],
            draws: None,
        });

        let still = crate::intention::still_ignored(
            &Perception::of(world.store(), creature),
            &world.store().own_state(creature),
        );

        assert_eq!(still.contains(&character), ignored, "{x}");
    }
}

/// C33, C23, spec 0005 S7, amendment 12: the exit value of the alert
/// distance counts moves around the walls, not tiles. The being hostile by
/// nature on (11, 7) sees the character on (5, 1) through the door at
/// (8, 4): 6 tiles away, in its sight reach of 8, but 9 moves away, beyond
/// the exit value 8. The ignoring ends.
#[test]
fn the_ignoring_ends_beyond_the_exit_value_of_the_alert_distance_in_moves_not_tiles() {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let character = world.create_entity(
        Species::Character.parameters(),
        at(5, 1),
        Controller::Player,
    );
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(11, 7),
        Controller::Simulation,
    );
    world.apply(Effects {
        in_order: alloc::vec![Effect::Ignore {
            entity: creature,
            ignored: alloc::vec![character],
        }],
        draws: None,
    });
    let perception = Perception::of(world.store(), creature);
    let walk = world.store().map().moves_from(at(11, 7));
    assert!(perception.perceives(character));
    assert_eq!(
        walk.into_iter().find(|&(tile, _)| tile == at(5, 1)),
        Some((at(5, 1), 9))
    );

    let still = crate::intention::still_ignored(&perception, &world.store().own_state(creature));

    assert_eq!(still, []);
}

/// C33, spec 0005 S7, amendment 12: the ignoring of each entity ends on its
/// own, and the set keeps the order in which the creature began to ignore
/// them. In the corridor at y 18, the being hostile by nature with a sight
/// reach of 20 on (12, 18) ignores three characters, in an order that is
/// not their creation order: on (16, 18), 4 moves away, on (25, 18), 13
/// moves away, beyond the exit value 8, and on (14, 18), 2 moves away.
#[test]
fn the_ignoring_of_each_entity_ends_on_its_own_and_the_rest_keeps_its_order() {
    let at = |x| TilePosition { x, y: 18, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let [near, far, middle] = [14, 25, 16]
        .map(|x| world.create_entity(Species::Character.parameters(), at(x), Controller::Player));
    let creature = world.create_entity(
        Species::BeingHostileByNature
            .parameters()
            .with_sight_reach(20),
        at(12),
        Controller::Simulation,
    );
    world.apply(Effects {
        in_order: alloc::vec![Effect::Ignore {
            entity: creature,
            ignored: alloc::vec![middle, far, near],
        }],
        draws: None,
    });

    let still = crate::intention::still_ignored(
        &Perception::of(world.store(), creature),
        &world.store().own_state(creature),
    );

    assert_eq!(still, [middle, near]);
}

/// C25, C33, spec 0005 S7, amendment 13: a creature forms no intention
/// toward an entity it ignores, a warn included. The neutral creature on
/// (20, 6), authored to regard the characters as a threat with a give-up
/// time of 100 (C2), ignores the character on (17, 6), 3 moves away: in its
/// band, sensed and within the exit value 4 of its alert distance, so the
/// ignoring holds. It neither warns nor holds an intention at its turn at
/// 0, nor at any turn before the next turn of the characters.
#[test]
fn a_creature_warns_no_entity_it_ignores_in_its_band() {
    let at = |x| TilePosition { x, y: 6, z: 0 };
    let mut world = World::new(0, Speed::new(1));
    let character =
        world.create_entity(Species::Character.parameters(), at(17), Controller::Player);
    let wary = Species::NeutralCreature
        .parameters()
        .with_regard(Species::Character, Regard::Threat)
        .with_give_up_time(100);
    let creature = world.create_entity(wary, at(20), Controller::Simulation);
    world.apply(Effects {
        in_order: alloc::vec![Effect::Ignore {
            entity: creature,
            ignored: alloc::vec![character],
        }],
        draws: None,
    });

    for _ in 0..2 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }

    let acts: Vec<Outcome> = world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == creature)
        .filter_map(|change| match change.kind {
            ChangeKind::Act(outcome) => Some(outcome),
            _ => None,
        })
        .collect();
    assert!(!acts.is_empty());
    assert!(!acts.contains(&Outcome::Warned(character)), "{acts:?}");
    let own_state = world.store().own_state(creature);
    assert_eq!(
        (own_state.intention(), own_state.ignored()),
        (None, [character].as_slice())
    );
}
