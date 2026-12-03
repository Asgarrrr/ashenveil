//! One command end to end over WebSocket, as a world ages, with many
//! connections and many worlds; and the replay of a command log.
//!
//! `cargo run --release --bin server_e2e -- age|connections|worlds|replay`
//!
//! The server runs in this process on an ephemeral port, as the tests start
//! it. Instructions and allocations count the whole process: server,
//! client and their codecs.

use std::net::{TcpListener, TcpStream};
use std::time::Instant;

use ash_core::entity::EntityId;
use ash_perf_harness::{heap, load_average, measure, spread};
use ash_protocol::message::{Action, ClientMessage, ResumeToken, ServerMessage};
use tungstenite::{Message, WebSocket, stream::MaybeTlsStream};

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

fn start_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral port");
    let address = listener.local_addr().expect("a local address");
    std::thread::spawn(move || ash_server::serve(listener));
    format!("ws://{address}")
}

#[derive(Default, Clone, Copy)]
struct Received {
    frames: u64,
    bytes: u64,
    snapshot_bytes: u64,
    perceived: u64,
}

struct Client {
    socket: Socket,
    entity: EntityId,
}

/// Reads messages until the awaited turn; returns what came.
fn read_reply(socket: &mut Socket, received: &mut Received) -> EntityId {
    loop {
        let Message::Binary(bytes) = socket.read().expect("a server message") else {
            continue;
        };
        received.frames += 1;
        received.bytes += bytes.len() as u64;
        match ServerMessage::decode(&bytes).expect("a well-formed message") {
            ServerMessage::Awaited { entity, .. } => return entity,
            ServerMessage::Snapshot(_) => received.snapshot_bytes += bytes.len() as u64,
            ServerMessage::Perceived(_) => received.perceived += 1,
            other => panic!("unexpected {other:?}"),
        }
    }
}

fn connect(url: &str, token: u128) -> (Client, Received) {
    let (mut socket, _) = tungstenite::connect(url).expect("connect");
    let hello = ClientMessage::Hello {
        token: ResumeToken(token),
        received: 0,
    };
    socket
        .send(Message::binary(hello.encode()))
        .expect("send hello");
    let mut received = Received::default();
    let entity = read_reply(&mut socket, &mut received);
    (Client { socket, entity }, received)
}

fn command(client: &mut Client, received: &mut Received) {
    let message = ClientMessage::Command {
        entity: client.entity,
        action: Action::Wait,
    };
    client
        .socket
        .send(Message::binary(message.encode()))
        .expect("send command");
    client.entity = read_reply(&mut client.socket, received);
}

/// The latency of one command as the world ages: the server walks every
/// perceived change of the controller on each command (issue #61).
fn age(url: &str) {
    println!("## One command as the world ages (skeleton world, the character waits)");
    let (mut client, greeting) = connect(url, 0xa9e);
    println!(
        "greeting: {} frames, {} bytes, snapshot {} bytes",
        greeting.frames, greeting.bytes, greeting.snapshot_bytes
    );
    let window = 2_000;
    let mut commands = 0;
    for _ in 0..15 {
        let mut nanos = Vec::with_capacity(window);
        let mut received = Received::default();
        let (cost, ()) = measure(|| {
            for _ in 0..window {
                let start = Instant::now();
                command(&mut client, &mut received);
                nanos.push(start.elapsed().as_nanos() as f64);
            }
        });
        commands += window;
        let (median, low, high) = spread(&nanos);
        let mut sorted = nanos.clone();
        sorted.sort_by(f64::total_cmp);
        let p99 = sorted[sorted.len() * 99 / 100];
        println!(
            "after {commands:>6} commands: latency median {:>7.1} us [min {:>6.1}, p99 {:>7.1}, max {:>8.1}] | {:>9.0} instr/command | {:>5.1} allocs/command | {:.2} frames, {:.1} bytes, {:.2} perceived changes per reply",
            median / 1e3,
            low / 1e3,
            p99 / 1e3,
            high / 1e3,
            cost.instructions as f64 / window as f64,
            cost.allocations as f64 / window as f64,
            received.frames as f64 / window as f64,
            received.bytes as f64 / window as f64,
            received.perceived as f64 / window as f64,
        );
        println!("    driven character now: {:?} (a new id is a stranger: the chain grew)", client.entity);
    }
    // A reconnection resends every change: the cost of a `Hello` with a
    // count of zero after that many commands.
    let start = Instant::now();
    let (_, again) = connect(url, 0xa9e);
    println!(
        "reconnect with received = 0 after {commands} commands: {:.1} ms, {} frames, {} bytes",
        start.elapsed().as_secs_f64() * 1e3,
        again.frames,
        again.bytes
    );
}

/// Many clients at once, each on its own world.
fn connections(url: &str) {
    println!("## Many connections, one world each, 2000 commands each");
    for clients in [1_u32, 4, 16, 64, 256] {
        let before = heap().live_bytes;
        let mut connected: Vec<Client> = (0..clients)
            .map(|index| {
                connect(
                    url,
                    0xc0_0000 + u128::from(clients) * 1000 + u128::from(index),
                )
                .0
            })
            .collect();
        let per_connection = (heap().live_bytes - before) as f64 / f64::from(clients);
        let commands = 2_000;
        let start = Instant::now();
        let latencies: Vec<Vec<f64>> = std::thread::scope(|scope| {
            let handles: Vec<_> = connected
                .iter_mut()
                .map(|client| {
                    scope.spawn(move || {
                        let mut received = Received::default();
                        (0..commands)
                            .map(|_| {
                                let start = Instant::now();
                                command(client, &mut received);
                                start.elapsed().as_nanos() as f64
                            })
                            .collect::<Vec<f64>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().expect("a client thread"))
                .collect()
        });
        let elapsed = start.elapsed().as_secs_f64();
        let mut all: Vec<f64> = latencies.into_iter().flatten().collect();
        all.sort_by(f64::total_cmp);
        let p50 = all[all.len() / 2];
        let p99 = all[all.len() * 99 / 100];
        println!(
            "clients {clients:>4}: {:>8.0} commands/s total | latency p50 {:>7.1} us, p99 {:>8.1} us | {:>8.0} live bytes per connection and world",
            f64::from(clients) * commands as f64 / elapsed,
            p50 / 1e3,
            p99 / 1e3,
            per_connection,
        );
        drop(connected);
    }
}

/// Worlds the registry keeps after their connection left (issue #15).
fn worlds(url: &str) {
    println!("## Worlds held after their connection closed");
    let before = heap().live_bytes;
    let count = 2_000_u32;
    for index in 0..count {
        let (client, _) = connect(url, 0x3_0000_0000 + u128::from(index));
        drop(client);
    }
    // Let the server threads end.
    std::thread::sleep(std::time::Duration::from_millis(500));
    let bytes = heap().live_bytes - before;
    println!(
        "{count} worlds created then left: +{bytes} live bytes, {:.0} B per held world",
        bytes as f64 / f64::from(count)
    );
}

/// The replay of a world from its seed and command log (`command_log`):
/// the cost of a catch-up or an audit by replay.
fn replay() {
    use ash_sim::world::World;
    println!("## Replay of the skeleton world from its command log");
    for commands in [1_000_usize, 10_000, 100_000] {
        let mut world = World::skeleton(42);
        for _ in 0..commands {
            world
                .submit(ash_sim::action::Action::Wait)
                .expect("a wait is never refused");
        }
        let log = world.command_log().to_vec();
        let mut times = Vec::new();
        for _ in 0..5 {
            let (cost, replayed) = measure(|| {
                let mut replayed = World::skeleton(42);
                for &action in &log {
                    replayed.submit(action).expect("a logged action replays");
                }
                replayed
            });
            assert!(replayed == world, "the replay differs");
            times.push(cost.nanos as f64);
        }
        let (median, low, high) = spread(&times);
        println!(
            "{commands:>7} commands: replay {:>9.2} ms median [{:.2} .. {:.2}], {:.0} ns per command, equality check included",
            median / 1e6,
            low / 1e6,
            high / 1e6,
            median / commands as f64
        );
    }
}

fn main() {
    let experiment = std::env::args().nth(1).unwrap_or_else(|| "age".into());
    println!(
        "# server_e2e {experiment}, load average at start: {}",
        load_average()
    );
    match experiment.as_str() {
        "age" => age(&start_server()),
        "connections" => connections(&start_server()),
        "worlds" => worlds(&start_server()),
        "replay" => replay(),
        other => panic!("unknown experiment {other}"),
    }
    println!("# load average at end: {}", load_average());
}
