//! Cost of one creature turn as the entity count and the map grow.
//!
//! `cargo run --release --bin sim_scaling -- entities|map|quick`
//!
//! Each run builds a reference world (`world_setup`), runs a warm-up, then
//! measures whole commands of the character (a wait of one time unit) until
//! it has seen enough creature turns. A creature turn is one change of kind
//! act. Instructions and allocations are counted, so they hold under load;
//! times are reported as median, minimum and maximum over the repetitions.

use ash_perf_harness::world_setup::{self, SPREAD, Scenario, Setup};
use ash_perf_harness::{Cost, growth_exponent, load_average, measure, spread};

struct Sample {
    turns: u64,
    commands: u64,
    live_creatures: usize,
    cost: Cost,
}

fn run(setup: Setup, target_turns: u64, warm_up: u64) -> Sample {
    let mut built = world_setup::build(setup);
    for _ in 0..warm_up {
        world_setup::wait(&mut built);
    }
    // Commands go in batches of about 50 creature turns: one measure per
    // batch keeps the cost of the counters out of the numbers.
    let batch = (50 * SPREAD / u64::from(setup.creatures).max(1)).max(1);
    let mut turns = 0;
    let mut commands = 0;
    let mut total = Cost::default();
    while turns < target_turns {
        let (cost, ran) = measure(|| {
            (0..batch)
                .map(|_| world_setup::wait(&mut built))
                .sum::<u64>()
        });
        turns += ran;
        commands += batch;
        total.nanos += cost.nanos;
        total.instructions += cost.instructions;
        total.cycles += cost.cycles;
        total.allocations += cost.allocations;
        total.allocated_bytes += cost.allocated_bytes;
    }
    let live_creatures = built.world.measured_lengths()[1].1 - 1;
    Sample {
        turns,
        commands,
        live_creatures,
        cost: total,
    }
}

/// The cost of one command of the character alone, on the map of `setup`
/// with no creature: subtracted from every sample, so that a creature turn
/// does not carry the command that ran it.
fn baseline(setup: Setup) -> [f64; 4] {
    let mut built = world_setup::build(Setup {
        creatures: 0,
        scenario: Scenario::Roam,
        ..setup
    });
    let commands = 20_000;
    let (cost, _) = measure(|| {
        for _ in 0..commands {
            world_setup::wait(&mut built);
        }
    });
    let per = |value: u64| value as f64 / f64::from(commands);
    [
        per(cost.instructions),
        per(u64::try_from(cost.nanos).unwrap_or(u64::MAX)),
        per(cost.allocations),
        per(cost.allocated_bytes),
    ]
}

struct Row {
    x: u64,
    instructions_per_turn: f64,
    nanos: (f64, f64, f64),
}

fn report(label: &str, x_name: &str, x: u64, setup: Setup, repetitions: u32) -> Row {
    let creatures = u64::from(setup.creatures);
    let (target, warm_up) = match (setup.scenario, creatures) {
        // A fight is a transient: two hits kill. Measure its first round,
        // after the first tenth of it, while most creatures still live.
        (Scenario::Melee, _) => (creatures.clamp(300, 3000), SPREAD / 10),
        (_, 0..=1000) => (3000, SPREAD),
        (_, 1001..=3000) => (1000, 20),
        _ => (300, 2),
    };
    let samples: Vec<Sample> = (0..repetitions)
        .map(|repetition| {
            run(
                Setup {
                    seed: setup.seed + u64::from(repetition),
                    ..setup
                },
                target,
                warm_up,
            )
        })
        .collect();
    let base = baseline(setup);
    let per_turn = |value: fn(&Sample) -> f64, base: f64| -> Vec<f64> {
        samples
            .iter()
            .map(|s| (value(s) - base * s.commands as f64) / s.turns as f64)
            .collect()
    };
    let instructions = spread(&per_turn(|s| s.cost.instructions as f64, base[0]));
    let nanos = spread(&per_turn(|s| s.cost.nanos as f64, base[1]));
    let allocations = spread(&per_turn(|s| s.cost.allocations as f64, base[2]));
    let bytes = spread(&per_turn(|s| s.cost.allocated_bytes as f64, base[3]));
    let turns: u64 = samples.iter().map(|s| s.turns).sum();
    let live = samples.iter().map(|s| s.live_creatures).min().unwrap_or(0);
    println!(
        "{label:6} base/command: {:.0} instr, {:.0} ns, {:.1} allocs, {:.0} bytes",
        base[0], base[1], base[2], base[3]
    );
    println!(
        "{label:6} {x_name}={x:>8} | turns {turns:>6} live>={live:>6} | instr/turn {:>12.0} | ns/turn median {:>11.0} [{:>11.0} .. {:>11.0}] | allocs/turn {:>7.1} | bytes/turn {:>10.0}",
        instructions.0, nanos.0, nanos.1, nanos.2, allocations.0, bytes.0
    );
    Row {
        x,
        instructions_per_turn: instructions.0,
        nanos,
    }
}

fn fit(label: &str, rows: &[Row]) {
    let instructions: Vec<(f64, f64)> = rows
        .iter()
        .map(|row| (row.x as f64, row.instructions_per_turn))
        .collect();
    let nanos: Vec<(f64, f64)> = rows.iter().map(|row| (row.x as f64, row.nanos.0)).collect();
    println!(
        "fit {label}: instr/turn ~ x^{:.2}, ns/turn ~ x^{:.2} (all points); upper half: instr ~ x^{:.2}",
        growth_exponent(&instructions),
        growth_exponent(&nanos),
        growth_exponent(&instructions[instructions.len() / 2..]),
    );
}

fn entities(counts: &[u32], repetitions: u32) {
    for scenario in [Scenario::Roam, Scenario::Melee] {
        let rows: Vec<Row> = counts
            .iter()
            .map(|&creatures| {
                let reps = if creatures > 1000 { 3 } else { repetitions };
                report(
                    &format!("{scenario:?}"),
                    "creatures",
                    u64::from(creatures),
                    Setup {
                        width: 256,
                        height: 256,
                        room: 16,
                        creatures,
                        scenario,
                        seed: 1,
                    },
                    reps,
                )
            })
            .collect();
        fit(&format!("{scenario:?} by creatures"), &rows);
    }
}

fn map(sides: &[u32], repetitions: u32) {
    let rows: Vec<Row> = sides
        .iter()
        .map(|&side| {
            report(
                "Melee",
                "tiles",
                u64::from(side) * u64::from(side),
                Setup {
                    width: side,
                    height: side,
                    room: 0,
                    creatures: 200,
                    scenario: Scenario::Melee,
                    seed: 1,
                },
                repetitions,
            )
        })
        .collect();
    fit("Melee of 200 by tiles", &rows);
}

fn main() {
    let experiment = std::env::args().nth(1).unwrap_or_else(|| "quick".into());
    println!(
        "# sim_scaling {experiment}, load average at start: {}",
        load_average()
    );
    match experiment.as_str() {
        "entities" => entities(&[10, 30, 100, 300, 1000, 3000, 10000], 5),
        "map" => map(&[64, 128, 256, 512, 1024, 2048], 5),
        "quick" => {
            entities(&[10, 100, 1000], 3);
            map(&[64, 256, 1024], 3);
        }
        // A digest of every perceived change of reference runs: equal
        // digests before and after a prototype show it changed no outcome.
        "digest" => {
            for (scenario, creatures) in [
                (Scenario::Roam, 10),
                (Scenario::Roam, 300),
                (Scenario::Melee, 10),
                (Scenario::Melee, 100),
                (Scenario::Melee, 1000),
            ] {
                let mut built = world_setup::build(Setup {
                    width: 128,
                    height: 128,
                    room: 16,
                    creatures,
                    scenario,
                    seed: 11,
                });
                for _ in 0..400 {
                    world_setup::wait(&mut built);
                }
                println!(
                    "{scenario:?} {creatures:>5}: {} changes, digest {:016x}, lengths {:?}",
                    built.world.perceived_changes().len(),
                    digest(&format!("{:?}", built.world.perceived_changes())),
                    built.world.measured_lengths()
                );
            }
            // The production world, with every kind of offer taken in turn.
            let mut world = ash_sim::world::World::skeleton(5);
            for index in 0..20_000_usize {
                let offers = world.offers();
                let action = offers[index * 7 % offers.len()].action;
                world.submit(action).expect("an offer is never refused");
            }
            println!(
                "skeleton 20000 commands: {} changes, digest {:016x}, lengths {:?}",
                world.perceived_changes().len(),
                digest(&format!("{:?}", world.perceived_changes())),
                world.measured_lengths()
            );
        }
        // A long run for a sampling profiler (`sample <pid>`), no report.
        "soak" => {
            let mut args = std::env::args().skip(2);
            let scenario = match args.next().as_deref() {
                Some("melee") => Scenario::Melee,
                _ => Scenario::Roam,
            };
            let creatures = args.next().and_then(|n| n.parse().ok()).unwrap_or(1000);
            let seconds = args.next().and_then(|n| n.parse().ok()).unwrap_or(20);
            let start = std::time::Instant::now();
            let mut seed = 1;
            while start.elapsed().as_secs() < seconds {
                let mut built = world_setup::build(Setup {
                    width: 256,
                    height: 256,
                    room: 16,
                    creatures,
                    scenario,
                    seed,
                });
                for _ in 0..SPREAD {
                    world_setup::wait(&mut built);
                }
                seed += 1;
            }
        }
        other => panic!("unknown experiment {other}"),
    }
    println!("# load average at end: {}", load_average());
}

/// FNV-1a over `text`.
fn digest(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}
