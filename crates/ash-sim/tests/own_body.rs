//! Acceptance of spec 0003, slice S5, in the simulation: a struck character
//! perceives the numbers of its own body (A9, B33), and every other
//! character the state of the part and its condition (A10, B34).
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the first character of every world starts at (1, 1), the start tile.
//! The doors at (8, 4) and (4, 5) lead to the rest of the 30 by 20 map
//! (`crates/ash-sim/tests/fixed_map.rs`):
//!
//! ```text
//!   012345678
//! 0 #########
//! 1 #.......#
//! 2 #....#..#
//! 3 #.....#.#
//! 4 #........
//! 5 ####.####
//! ```

use ash_core::entity::Speed;
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::Time;
use ash_sim::action::Action;
use ash_sim::body::PartState;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome, PerceivedChange};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "draw/location.rs"]
mod location;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;

use location::lands_on;
use seed::seed_where;
use strike::strikes;

/// Turns after which a fight and the ellipsis after it, 200 waits of the
/// striker, have not ended fails.
const MOST_TURNS: usize = 300;

/// B13, B37: the hits on one torso that kill a biped.
const HITS: u64 = 3;

/// `changes` without the numbers of a body: no test builds them, and the
/// character they belong to is the only one that perceives them (B33, R18),
/// so a test reads the points beside the list it expects.
fn without_the_numbers(changes: &[PerceivedChange]) -> Vec<PerceivedChange> {
    changes
        .iter()
        .filter(|change| !matches!(change.kind, ChangeKind::Health(_)))
        .copied()
        .collect()
}

/// B33: the time, the points of the torso with its maximum, and the blood of
/// each change of numbers of `changes`.
fn torso_numbers(changes: &[PerceivedChange]) -> Vec<(u64, u32, u32, u32)> {
    changes
        .iter()
        .filter_map(|change| match change.kind {
            ChangeKind::Health(own) => {
                let points = own.body.part(Part::Torso).expect("a biped has a torso");
                Some((
                    change.time.units(),
                    points.current,
                    points.max,
                    own.blood.current,
                ))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_struck_character_perceives_its_numbers_and_the_striker_the_part_and_the_condition() {
    // The striker holds the start tile and strikes the character east of
    // it on each of its turns; the struck character waits on each of its
    // own. Both have speed 1: an attack costs 100, a wait 50 (R6, A5).
    // A6, B25: the first three strikes hit, each on the torso.
    let striker = World::new(0, Speed::new(1)).awaited();
    let seed = seed_where(|seed| {
        (0..HITS).all(|index| {
            strikes(seed, striker, index)
                && lands_on(seed, striker, index, BodyPlan::Biped) == Part::Torso
        })
    });
    let mut world = Setup::new(seed, Speed::new(1));
    let striker = world.awaited();
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let struck = world.create_entity(Species::Character.parameters(), east, Controller::Player);
    let mut world = world.start();
    for _ in 0..MOST_TURNS {
        if world.stranger_of(struck).is_some() {
            break;
        }
        let action = if world.awaited() == striker && world.is_embodied(struck) {
            Action::attack(Direction::East)
        } else {
            Action::Wait
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    let Some(stranger) = world.stranger_of(struck) else {
        panic!("the struck character lives after {MOST_TURNS} turns");
    };

    let change = |time, entity, kind| PerceivedChange {
        time: Time::new(time),
        entity,
        kind,
    };
    let hit = |time| {
        change(
            time,
            striker,
            ChangeKind::Act(Outcome::Hit {
                target: struck,
                part: Part::Torso,
            }),
        )
    };
    let waited = |time, entity| change(time, entity, ChangeKind::Act(Outcome::Waited));
    let hurt = change(
        100,
        struck,
        ChangeKind::PartState {
            part: Part::Torso,
            state: PartState::Hurt,
        },
    );
    let condition = |time, condition| change(time, struck, ChangeKind::Condition(condition));
    // B20, B34: the first hit opens the only wound this run shows, and the
    // struck character dies before it stops.
    let bleeds = change(0, struck, ChangeKind::Bleeds(true));
    let death = change(200, struck, ChangeKind::Death);
    // D19: the striker waits through the ellipsis. D8, D18: the striker
    // holds the start tile, and the struck character's tile is the nearest
    // free one, 10 000 after the death.
    let through_the_ellipsis = (300..10_200).step_by(50).map(|time| waited(time, striker));
    let arrival = change(10_200, stranger, ChangeKind::Arrival(east));

    // A9, A11, B33: each hit the struck character survives, then the numbers
    // of its body. H6: its 4th wait, at 150, gives it a point and its
    // numbers again. The lethal hit adds none: the death follows it. B33: it
    // perceives no sign of its own body, bleeding among them (R18).
    let own: Vec<PerceivedChange> = world.perceived_changes_of(struck).collect();
    assert_eq!(
        without_the_numbers(&own),
        [
            hit(0),
            waited(0, struck),
            waited(50, struck),
            hit(100),
            waited(100, struck),
            waited(150, struck),
            hit(200),
            death,
        ]
    );
    // B6, B8: the torso holds 8 points and a hit takes 3. B20, B21: the
    // wound of the first hit drains 1 blood per 100 time units, so a point
    // leaves at 100; the second hit leaves the torso hurt, which halves
    // retain, so the two wounds then drain 4 per 100 and a point leaves
    // every 25. B39: the point of the 4th wait, at 150, goes to the blood
    // before the torso. B22, B23: the body events of 100 and of 200 come
    // before the hits of those times.
    assert_eq!(
        torso_numbers(&own),
        [
            (0, 5, 8, 20),
            (100, 5, 8, 19),
            (100, 2, 8, 19),
            (125, 2, 8, 18),
            (150, 2, 8, 17),
            (150, 2, 8, 18),
            (175, 2, 8, 17),
            (200, 2, 8, 16),
        ]
    );
    // A10, R18, B34, B36: the striker perceives each hit, then the state the
    // part reached and the condition the body shows, and never a number.
    // B9: twice 5 is more than 8, so the first hit leaves the torso unhurt;
    // twice 2 is 8 or less, so the second leaves it hurt. B35: the body is
    // wounded from the first hit on, so the condition changes once.
    assert_eq!(
        world.perceived_changes_of(striker).collect::<Vec<_>>(),
        [
            hit(0),
            bleeds,
            condition(0, Condition::Wounded),
            waited(0, struck),
            waited(50, struck),
            hit(100),
            hurt,
            waited(100, struck),
            waited(150, struck),
            hit(200),
            death,
        ]
        .into_iter()
        .chain(through_the_ellipsis.clone())
        .chain([arrival])
        .collect::<Vec<_>>()
    );
    // A11, B36: the world holds both kinds. This list drops the numbers, so
    // it claims the acts alone; their order against the numbers is pinned by
    // `condition.rs` and by `world/tests.rs`.
    let all = world.perceived_changes().to_vec();
    assert_eq!(
        without_the_numbers(&all),
        [
            hit(0),
            bleeds,
            condition(0, Condition::Wounded),
            waited(0, struck),
            waited(50, struck),
            hit(100),
            hurt,
            waited(100, struck),
            waited(150, struck),
            hit(200),
            death,
        ]
        .into_iter()
        .chain(through_the_ellipsis)
        .chain([arrival])
        .collect::<Vec<_>>()
    );
    assert_eq!(torso_numbers(&all), torso_numbers(&own));
    // D11: the stranger perceives nothing of the hits before its arrival.
    assert_eq!(
        world.perceived_changes_of(stranger).collect::<Vec<_>>(),
        [arrival]
    );
}
