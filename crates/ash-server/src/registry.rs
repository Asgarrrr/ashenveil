//! Maps each resume token to the one world it controls, and records the
//! connection that controls its character.

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::io;
use std::net::{Shutdown, TcpStream};
use std::ptr;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_protocol::message::ResumeToken;
use ash_sim::action::Action;
use ash_sim::controller::Controller;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

use crate::perception;
use crate::quarantine::{self, Quarantined};

/// The seed that the test entries give the world `token` starts, so a test
/// finds its token by a predicate on the draws of its world. A client knows
/// its token, so `serve` never uses it (ADR 0006, clause 5).
pub fn world_seed(token: ResumeToken) -> u64 {
    let bytes = token.0.to_le_bytes();
    let half = |start: usize| u64::from_le_bytes(std::array::from_fn(|byte| bytes[start + byte]));
    half(0) ^ half(8)
}

/// Where a registry takes the seed of each world it starts.
#[derive(Clone, Copy, Default)]
enum Seeds {
    /// The entry `serve`: a seed that no controller can derive.
    #[default]
    Secret,
    /// The test entries: `world_seed(token)`.
    OfToken,
}

impl Seeds {
    fn seed(self, token: ResumeToken) -> u64 {
        match self {
            // Three assumptions, which std does not promise: its keys are
            // "best-effort" and its algorithm "not specified". Std draws the
            // keys of `RandomState` from the secure randomness of the host
            // once per thread, then adds one to a key at each `new`. Each
            // connection runs on its own thread and starts at most one
            // world, so no two seeds share the keys of a thread. The keyed
            // hash of nothing hides its keys. Recheck the three at each
            // toolchain bump, and move to `std::random` once it is stable
            // (rust-lang/rust#130703). A crate of randomness would be a new
            // dependency.
            Self::Secret => RandomState::new().hash_one(()),
            Self::OfToken => world_seed(token),
        }
    }
}

/// One player connection: a clone of its stream, so a newer connection can
/// interrupt its blocking read (R20). The clone closes when the connection
/// drops it.
pub struct PlayerConnection(Arc<TcpStream>);

impl PlayerConnection {
    pub fn new(stream: &TcpStream) -> io::Result<Self> {
        stream.try_clone().map(|clone| Self(Arc::new(clone)))
    }

    /// Ends the connection both ways: the bytes the server wrote, its close
    /// frame included, leave before the end. A drop alone would reset a
    /// connection with unread bytes and discard what is still unsent.
    pub fn close(&self) {
        let _ = self.0.shutdown(Shutdown::Both);
    }
}

/// A world and the connection that controls its character.
pub struct Controlled {
    pub world: World,
    /// Weak: the world outlives its connections (R19). A strong clone would
    /// keep the socket of its last connection open while the world is hosted.
    controller: Option<Weak<TcpStream>>,
}

impl Controlled {
    /// `controller` takes the controller of the character (R20). The read
    /// of the older connection, if it has not ended, ends; it can still
    /// write its farewell.
    pub fn take(&mut self, controller: &PlayerConnection) {
        let older = self.controller.replace(Arc::downgrade(&controller.0));
        if let Some(older) = older.as_ref().and_then(Weak::upgrade) {
            let _ = older.shutdown(Shutdown::Read);
        }
    }

    /// The stored `Weak` keeps the allocation of its connection, so no newer
    /// connection can reuse its address.
    pub fn is_controlled_by(&self, controller: &PlayerConnection) -> bool {
        self.controller
            .as_ref()
            .is_some_and(|current| ptr::eq(current.as_ptr(), Arc::as_ptr(&controller.0)))
    }
}

/// One world and the first character its controller drove.
pub struct HostedWorld {
    /// Its own lock: stepping one world never waits on another.
    controlled: Mutex<Controlled>,
    /// Never changes: the world records the stranger of each dead
    /// character, so it tells the character the controller drives now (D6).
    pub character: EntityId,
    /// The seed the world started from. With the command log of the world,
    /// it replays the world, even in quarantine. No message carries it.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "only the tests replay a world so far")
    )]
    seed: u64,
    /// The world violates an invariant once it accepts a command. Only
    /// `Registry::with_fault` sets it; no message can.
    pub faulty: bool,
    /// The second character of the test entry, which the server drives,
    /// then each stranger that follows it (`strike`). Only
    /// `Registry::with_struck_character` sets it; no message can.
    pub striker: Option<EntityId>,
}

impl HostedWorld {
    /// Runs `step` under the world's lock. A panic inside `step` puts this
    /// world, and no other, in quarantine.
    pub fn run<R>(&self, step: impl FnOnce(&mut Controlled) -> R) -> Result<R, Quarantined> {
        quarantine::run(&self.controlled, step)
    }
}

#[derive(Default)]
pub struct Registry {
    worlds: Mutex<HashMap<ResumeToken, Arc<HostedWorld>>>,
    seeds: Seeds,
    fault: Option<ResumeToken>,
    struck: Option<ResumeToken>,
    near: Option<ResumeToken>,
}

impl Registry {
    /// A registry where the world of each token starts from
    /// `world_seed(token)`. Every test entry builds on it.
    pub fn with_token_seeds() -> Self {
        Self {
            seeds: Seeds::OfToken,
            ..Self::default()
        }
    }

    /// A registry where the world of `token` is faulty.
    pub fn with_fault(token: ResumeToken) -> Self {
        Self {
            fault: Some(token),
            ..Self::with_token_seeds()
        }
    }

    /// A registry where the world of `token` is the struck world of the
    /// test entry (`struck_world`).
    pub fn with_struck_character(token: ResumeToken) -> Self {
        Self {
            struck: Some(token),
            ..Self::with_token_seeds()
        }
    }

    /// A registry where the world of `token` is the near world of the test
    /// entry (`near_world`).
    pub fn with_near_creatures(token: ResumeToken) -> Self {
        Self {
            near: Some(token),
            ..Self::with_token_seeds()
        }
    }

    /// The world `token` controls, created on first use. The registry lock
    /// is released on return, so no world is stepped while it is held.
    pub fn world(&self, token: ResumeToken) -> Arc<HostedWorld> {
        // Built before the lock, so no simulation code runs while it is
        // held; dropped unused when the token already has a world.
        let seed = self.seeds.seed(token);
        let (world, striker) = if self.struck == Some(token) {
            let (world, striker) = struck_world(seed);
            (world, Some(striker))
        } else if self.near == Some(token) {
            (near_world(seed), None)
        } else {
            (World::skeleton(seed), None)
        };
        // R8: the character is created first, so it is the first awaited.
        let candidate = HostedWorld {
            character: world.awaited(),
            seed,
            controlled: Mutex::new(Controlled {
                world,
                controller: None,
            }),
            faulty: self.fault == Some(token),
            striker,
        };
        // Nothing panics between the reads and writes of the map, so a
        // poisoned lock still guards a consistent map.
        let mut worlds = self.worlds.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(worlds.entry(token).or_insert_with(|| Arc::new(candidate)))
    }
}

/// The world of the test entry: the character on the start tile, then a
/// second character east of it, both at speed 1, and no creature. Returns
/// the second, which no connection controls.
fn struck_world(seed: u64) -> (World, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let east = world.position(world.awaited()).step(Direction::East);
    let second = world.create_entity(Species::Character.parameters(), east, Controller::Player);
    (world.start(), second)
}

/// The world of the near entry: the skeleton world of `seed`, except that
/// the hostile creature stands at (7, 1), in sight of the start tile, and
/// the neutral one at (1, 4), its start tile before the map of spec 0005,
/// S2. Its creatures reach the character within a few commands, as the web
/// fixtures need.
fn near_world(seed: u64) -> World {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut world = Setup::new(seed, Speed::new(1));
    world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(7, 1),
        Controller::Simulation,
    );
    world.create_entity(
        Species::NeutralCreature.parameters(),
        at(1, 4),
        Controller::Simulation,
    );
    world.start()
}

/// The test entry: while `world` awaits the character the controller of
/// `striker` drives now, `striker` or the last stranger that followed it
/// (D6), that character attacks west, toward the start tile of the first
/// character, or waits when that attack is not offered (R14).
pub fn strike(world: &mut World, striker: EntityId) {
    let attack = Action::Attack(Direction::West);
    while world.awaited() == perception::driven(world, striker) {
        let actor = world.awaited();
        let offered = world.offers().iter().any(|offer| offer.action == attack);
        let action = if offered { attack } else { Action::Wait };
        if world.submit(action).is_err() {
            ash_core::invariant!("the world refused the offered {action:?} of {actor:?}");
        }
    }
}

#[cfg(test)]
mod tests;
