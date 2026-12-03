//! Bytes, time and allocations of each message: the binary codec of
//! `ash-protocol`, and the JSON text that `ash-wasm` hands to the page,
//! run natively here (the browser runs the same code compiled to WASM).
//!
//! `cargo run --release --bin codec`

use ash_core::time::{ActionCost, Time};
use ash_perf_harness::{load_average, measure, spread};
use ash_protocol::message::{
    Action, ChangeKind, Condition, Direction, Disposition, EntityId, Offer, Outcome,
    PerceivedChange, PerceivedEntity, PerceivedHealth, ServerMessage, Snapshot, Terrain,
    TilePosition,
};

fn row(name: &str, message: &ServerMessage) {
    let bytes = message.encode();
    // The page-side harness (`web-client.mjs`) parses these samples.
    if let Some(directory) = std::env::var_os("DUMP_JSON") {
        let file: String = name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let text = ash_wasm::decode_server_message(&bytes).expect("decodes");
        std::fs::write(
            std::path::Path::new(&directory).join(format!("{file}.json")),
            text,
        )
        .expect("write a JSON sample");
    }
    let repetitions = if bytes.len() > 100_000 { 11 } else { 201 };
    let mut encode_ns = Vec::new();
    let mut decode_ns = Vec::new();
    let mut json_ns = Vec::new();
    let mut costs = (0, 0, 0);
    let mut json_bytes = 0;
    for _ in 0..repetitions {
        let (encode, _) = measure(|| message.encode());
        let (decode, _) = measure(|| ServerMessage::decode(&bytes).expect("decodes"));
        let (json, text) = measure(|| ash_wasm::decode_server_message(&bytes).expect("decodes"));
        json_bytes = text.len();
        encode_ns.push(encode.nanos as f64);
        decode_ns.push(decode.nanos as f64);
        json_ns.push(json.nanos as f64);
        costs = (encode.allocations, decode.allocations, json.allocations);
    }
    let us = |values: &[f64]| spread(values).0 / 1e3;
    println!(
        "{name:44} | wire {:>9} B | JSON {:>10} B | encode {:>9.2} us ({:>6} allocs) | decode {:>9.2} us ({:>6} allocs) | bytes to JSON {:>9.2} us ({:>7} allocs)",
        bytes.len(),
        json_bytes,
        us(&encode_ns),
        costs.0,
        us(&decode_ns),
        costs.1,
        us(&json_ns),
        costs.2,
    );
}

fn snapshot(side: u32, entities: u32) -> ServerMessage {
    let tiles = (side * side) as usize;
    ServerMessage::Snapshot(Snapshot {
        time: Time::new(123_456),
        width: side,
        terrain: (0..tiles)
            .map(|index| {
                if index % 7 == 0 {
                    Terrain::Wall
                } else {
                    Terrain::Floor
                }
            })
            .collect(),
        entities: (0..entities)
            .map(|index| PerceivedEntity {
                entity: EntityId::new(index),
                position: TilePosition {
                    x: index % side,
                    y: index / side,
                    z: 0,
                },
                disposition: (index > 0).then_some(Disposition::Neutral),
                health: PerceivedHealth::Condition(Condition::Unhurt),
            })
            .collect(),
        corpses: Vec::new(),
    })
}

fn main() {
    println!("# codec, load average at start: {}", load_average());
    println!("# medians of 201 runs (11 above 100 kB); allocations of the last run");
    let stepped = ServerMessage::Perceived(PerceivedChange {
        time: Time::new(123_456),
        entity: EntityId::new(7),
        kind: ChangeKind::Act(Outcome::Stepped(Direction::NorthEast)),
    });
    row("perceived change: stepped", &stepped);
    let hit = ServerMessage::Perceived(PerceivedChange {
        time: Time::new(123_456),
        entity: EntityId::new(7),
        kind: ChangeKind::Act(Outcome::Hit(EntityId::new(0))),
    });
    row("perceived change: hit", &hit);
    let awaited = ServerMessage::Awaited {
        time: Time::new(123_456),
        entity: EntityId::new(0),
        offers: std::iter::once(Action::Wait)
            .chain(Direction::ALL.map(Action::Move))
            .map(|action| Offer {
                action,
                cost: ActionCost::new(100),
            })
            .collect(),
        healing_time: 1000,
        waiting_time: 0,
        time_to_full_hit_points: 0,
    };
    row("awaited, 9 offers", &awaited);
    row("snapshot: skeleton map 30x20, 3 entities", &{
        let ServerMessage::Snapshot(mut snapshot) = snapshot(30, 3) else {
            unreachable!()
        };
        snapshot.terrain.truncate(600);
        ServerMessage::Snapshot(snapshot)
    });
    for (side, entities) in [(64, 100), (256, 1000), (256, 10000), (1024, 10000)] {
        row(
            &format!("snapshot: {side}x{side} tiles, {entities} entities"),
            &snapshot(side, entities),
        );
    }
}
