//! Bytes per type, per tile, per entity, per world, and their growth with
//! play. Live bytes come from the counting allocator: deterministic.
//!
//! `cargo run --release --bin memory`

use ash_core::entity::Speed;
use ash_perf_harness::world_setup::{self, Scenario, Setup};
use ash_perf_harness::{heap, load_average};
use ash_sim::action::Action;
use ash_sim::world::World;

fn live() -> i64 {
    heap().live_bytes
}

fn sizes() {
    println!("## Type sizes (bytes)");
    for (name, size) in World::measured_sizes() {
        println!("{name:40} {size:>5}");
    }
    use std::mem::size_of;
    let protocol = [
        (
            "protocol ServerMessage",
            size_of::<ash_protocol::message::ServerMessage>(),
        ),
        (
            "protocol PerceivedChange",
            size_of::<ash_protocol::message::PerceivedChange>(),
        ),
        (
            "protocol PerceivedEntity",
            size_of::<ash_protocol::message::PerceivedEntity>(),
        ),
        ("sim World (inline part)", size_of::<World>()),
        (
            "sim Snapshot (inline part)",
            size_of::<ash_sim::perception::Snapshot>(),
        ),
    ];
    for (name, size) in protocol {
        println!("{name:40} {size:>5}");
    }
}

fn per_tile() {
    println!("## Bytes per tile: a measured map, no creature");
    for side in [64_u32, 256, 1024, 2048] {
        let before = live();
        let world = World::measured(1, Speed::new(1), side, side, 16);
        let bytes = live() - before;
        let tiles = u64::from(side) * u64::from(side);
        println!(
            "side {side:>5} tiles {tiles:>8}: world {bytes:>9} B, {:.3} B/tile",
            bytes as f64 / tiles as f64
        );
        drop(world);
    }
}

fn per_entity() {
    println!("## Bytes per entity: creatures created, no turn played");
    for creatures in [100_u32, 1000, 10000] {
        let empty = {
            let before = live();
            let built = world_setup::build(Setup {
                width: 256,
                height: 256,
                room: 16,
                creatures: 0,
                scenario: Scenario::Roam,
                seed: 7,
            });
            let bytes = live() - before;
            drop(built);
            bytes
        };
        let before = live();
        let built = world_setup::build(Setup {
            width: 256,
            height: 256,
            room: 16,
            creatures,
            scenario: Scenario::Roam,
            seed: 7,
        });
        let bytes = live() - before - empty;
        println!(
            "creatures {creatures:>6}: +{bytes:>9} B, {:.1} B/entity (rows and scheduler entries, Vec capacity included)",
            bytes as f64 / f64::from(creatures)
        );
        drop(built);
    }
}

fn skeleton() {
    println!("## The production world (`World::skeleton`), played by waits");
    let before = live();
    let mut world = World::skeleton(1);
    println!("new skeleton world: {} B", live() - before);
    let mut commands = 0_u64;
    for checkpoint in [1_000_u64, 10_000, 100_000] {
        while commands < checkpoint {
            world.submit(Action::Wait).expect("a wait is never refused");
            commands += 1;
        }
        let lengths = world.measured_lengths();
        println!(
            "after {commands:>7} commands: {:>10} B live; perceived changes {}, command log {}, draw counts {}",
            live() - before,
            lengths[6].1,
            lengths[7].1,
            lengths[3].1,
        );
    }
}

fn growth(scenario: Scenario, creatures: u32, commands: u64) {
    println!("## Growth with play: {scenario:?}, {creatures} creatures, map 256 x 256");
    let before = live();
    let mut built = world_setup::build(Setup {
        width: 256,
        height: 256,
        room: 16,
        creatures,
        scenario,
        seed: 3,
    });
    let start = live() - before;
    let mut turns = 0_u64;
    let step = commands / 5;
    for chunk in 1..=5 {
        for _ in 0..step {
            turns += world_setup::wait(&mut built);
        }
        let lengths = built.world.measured_lengths();
        let bytes = live() - before;
        println!(
            "after {:>7} commands, {turns:>8} creature turns: {bytes:>11} B live, +{:.1} B per creature turn; entities {}, perceived changes {}, draw counts {}, corpses {}, scheduler {}",
            chunk * step,
            (bytes - start) as f64 / turns as f64,
            lengths[1].1,
            lengths[6].1,
            lengths[3].1,
            lengths[4].1,
            lengths[2].1,
        );
    }
}

fn main() {
    println!("# memory, load average at start: {}", load_average());
    sizes();
    per_tile();
    per_entity();
    skeleton();
    growth(Scenario::Roam, 1000, 10_000);
    growth(Scenario::Melee, 2000, 2_000);
}
