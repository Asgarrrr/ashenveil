//! Maps each resume token to the one world it controls, and records the
//! connection that controls its character.

use std::collections::HashMap;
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
use ash_sim::world::World;

use crate::quarantine::{self, Quarantined};

/// The seed of the world `token` starts. The registry keeps every world
/// under its token, so it keeps the seed too: with the world's command log,
/// it replays the world.
pub fn world_seed(token: ResumeToken) -> u64 {
    let bytes = token.0.to_le_bytes();
    let half = |start: usize| u64::from_le_bytes(std::array::from_fn(|byte| bytes[start + byte]));
    half(0) ^ half(8)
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
    /// The world violates an invariant once it accepts a command. Only
    /// `Registry::with_fault` sets it; no message can.
    pub faulty: bool,
    /// The second character of the test entry, which the server drives
    /// (`strike`). Only `Registry::with_struck_character` sets it; no
    /// message can.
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
    fault: Option<ResumeToken>,
    struck: Option<ResumeToken>,
    near: Option<ResumeToken>,
}

impl Registry {
    /// A registry where the world of `token` is faulty.
    pub fn with_fault(token: ResumeToken) -> Self {
        Self {
            fault: Some(token),
            ..Self::default()
        }
    }

    /// A registry where the world of `token` is the struck world of the
    /// test entry (`struck_world`).
    pub fn with_struck_character(token: ResumeToken) -> Self {
        Self {
            struck: Some(token),
            ..Self::default()
        }
    }

    /// A registry where the world of `token` is the near world of the test
    /// entry (`near_world`).
    pub fn with_near_creatures(token: ResumeToken) -> Self {
        Self {
            near: Some(token),
            ..Self::default()
        }
    }

    /// The world `token` controls, created on first use. The registry lock
    /// is released on return, so no world is stepped while it is held.
    pub fn world(&self, token: ResumeToken) -> Arc<HostedWorld> {
        // Built before the lock, so no simulation code runs while it is
        // held; dropped unused when the token already has a world.
        let seed = world_seed(token);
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
    let mut world = World::new(seed, Speed::new(1));
    let east = world.position(world.awaited()).step(Direction::East);
    let second = world.create_entity(Species::Character.parameters(), east, Controller::Player);
    (world, second)
}

/// The world of the near entry: the skeleton world of `seed`, except that
/// the hostile creature stands at (7, 4) and the neutral one at (1, 4),
/// their start tiles before the map of spec 0005, S2. Its creatures reach
/// the character within a few commands, as the web fixtures need.
fn near_world(seed: u64) -> World {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut world = World::new(seed, Speed::new(1));
    world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(7, 4),
        Controller::Simulation,
    );
    world.create_entity(
        Species::NeutralCreature.parameters(),
        at(1, 4),
        Controller::Simulation,
    );
    world
}

/// The test entry: while `world` awaits `striker`, it attacks west, toward
/// the start tile of the first character, or waits when that attack is not
/// offered (R14).
pub fn strike(world: &mut World, striker: EntityId) {
    let attack = Action::Attack(Direction::West);
    while world.awaited() == striker {
        let offered = world.offers().iter().any(|offer| offer.action == attack);
        let action = if offered { attack } else { Action::Wait };
        if world.submit(action).is_err() {
            ash_core::invariant!("the world refused the offered {action:?} of {striker:?}");
        }
    }
}

#[cfg(test)]
mod tests;
