use ash_core::entity::Speed;

use super::*;
use crate::action::Action;
use crate::controller::Controller;
use crate::perception::ChangeKind;
use crate::species::Species;
use crate::world::World;

/// The commands a run may take before it fails its test.
const COMMANDS: usize = 400;

/// C18: a creature holds a belief about the target of its intention, and
/// only while it holds one. In the hall, the being hostile by nature
/// strikes the character next to it until it dies; its belief then marks
/// the death (C31). At its next turn the intention ends, and so does the
/// belief.
#[test]
fn an_entity_whose_intention_ended_holds_no_belief() {
    for seed in 0..16 {
        let mut world = World::new(seed, Speed::new(1));
        let at = |x| TilePosition { x, y: 6, z: 0 };
        let character =
            world.create_entity(Species::Character.parameters(), at(13), Controller::Player);
        let hostile = Species::BeingHostileByNature.parameters();
        let creature = world.create_entity(hostile, at(14), Controller::Simulation);
        let acts = |world: &World| {
            world
                .perceived_changes()
                .iter()
                .filter(|change| change.entity == creature)
                .filter(|change| matches!(change.kind, ChangeKind::Act(_)))
                .count()
        };
        let wait_until = |world: &mut World, done: &dyn Fn(&World) -> bool| {
            for _ in 0..COMMANDS {
                if done(world) {
                    return;
                }
                assert_eq!(world.submit(Action::Wait), Ok(()), "seed {seed}");
            }
            assert!(done(world), "seed {seed}: the run does not end");
        };

        wait_until(&mut world, &|world| !world.is_embodied(character));
        let own_state = |world: &World| {
            let own_state = world.store().own_state(creature);
            (own_state.intention().is_some(), own_state.belief())
        };
        let (intends, belief) = own_state(&world);
        assert!(intends, "seed {seed}");
        assert!(
            belief.is_some_and(|belief| belief.target_died),
            "seed {seed}: {belief:?}"
        );

        let acted = acts(&world);
        wait_until(&mut world, &|world| acts(world) > acted);

        assert_eq!(own_state(&world), (false, None), "seed {seed}");
    }
}
