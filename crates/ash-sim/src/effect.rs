//! Effects: the changes a rule returns (ADR 0001, F4). The world adds the
//! draw handle of the turn, and `World::apply` alone writes them.

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_core::time::Time;

use crate::belief::Belief;
use crate::body::Body;
use crate::body::blood::Remainder;
use crate::body::mark::BloodMark;
use crate::body::wound::Wound;
use crate::controller::Controller;
use crate::death::Corpse;
use crate::intention::Intention;
use crate::perception::PerceivedChange;
use crate::regard::MemoryOfAHarm;
use crate::sense::Contact;
use crate::species::Parameters;
use crate::world::Draws;

/// Everything one resolution changes, applied once.
pub(crate) struct Effects {
    /// Written in this order.
    pub(crate) in_order: Vec<Effect>,
    /// The handle of the subject whose turn drew for these effects, with
    /// the counts it consumed (ADR 0006, clause 5). `None` when nothing could
    /// draw.
    pub(crate) draws: Option<Draws>,
}

/// One change to the world.
pub(crate) enum Effect {
    /// `entity` now stands at `position` (R4).
    Place {
        entity: EntityId,
        position: TilePosition,
    },
    /// A hit leaves `entity` this body and this remainder of its bleeding:
    /// every change of a body counts the loss up to its time first (B7, B8,
    /// B21, reading 9).
    Damage {
        entity: EntityId,
        body: Body,
        remainder: Remainder,
    },
    /// The wait of `entity` leaves it this body, often unchanged, this
    /// remainder of its bleeding and this waiting time (H3 to H5, B21, B38,
    /// B39).
    Wait {
        entity: EntityId,
        body: Body,
        remainder: Remainder,
        waiting_time: u64,
    },
    /// The loss of the bleeding of `entity`, counted up to the time of the
    /// event of its body, leaves it this body and this remainder (B21).
    Bleed {
        entity: EntityId,
        body: Body,
        remainder: Remainder,
    },
    /// A hit opened this wound on `entity` (B7, B11): it joins the wounds it
    /// holds, after those that opened before.
    Wound { entity: EntityId, wound: Wound },
    /// The wounds of `entity` that stop at `at` leave it: no rule reads a
    /// wound that stopped (B20, reading 7).
    StopWounds { entity: EntityId, at: Time },
    /// The next event of the body of `entity` is due at `due`, in place of
    /// the entry its body holds now; `None` leaves it no entry (B23,
    /// reading 8).
    ScheduleBody { entity: EntityId, due: Option<Time> },
    /// `entity` leaves the world: it is no longer embodied (A8). Its id
    /// stays issued, and the scheduler keeps its entry (F2, F3).
    Remove { entity: EntityId },
    /// An attack on `entity` leaves it this memory of a harm, in place of
    /// the one it held of the same species (C10, C11). Never the choice of
    /// `entity` (C39).
    Remember {
        entity: EntityId,
        memory: MemoryOfAHarm,
    },
    /// The choice of `entity` leaves it this intention, or none (C4, ADR
    /// 0007, clause 3). Never written by a rule of its own (C39).
    Intend {
        entity: EntityId,
        intention: Option<Intention>,
    },
    /// A rule leaves `entity` this belief, or none (C18, C31). Never the
    /// choice of `entity` (C39).
    Believe {
        entity: EntityId,
        belief: Option<Belief>,
    },
    /// The choice of `entity` leaves it these ignored entities, the whole
    /// set (C33, ADR 0007, clause 3). Never written by a rule of its own
    /// (C39).
    Ignore {
        entity: EntityId,
        ignored: Vec<EntityId>,
    },
    /// The attack that `entity` makes, hit or miss, leaves this time of its
    /// last attack (C33, C39). Never the choice of `entity`.
    LastAttack { entity: EntityId, time: Time },
    /// A strike or a bump leaves `entity`, which lives on, this contact,
    /// after those it received since its last turn (C14, ADR 0007, clause
    /// 5).
    Contact { entity: EntityId, contact: Contact },
    /// The turn of `entity` ends: it holds no contact any more (C14).
    EndContacts { entity: EntityId },
    /// A death leaves this corpse, after every corpse of an earlier death
    /// (D2). No effect removes or moves a corpse.
    LeaveCorpse(Corpse),
    /// A step left this blood mark on a tile that holds none (B24). No
    /// effect removes a mark.
    LeaveBloodMark(BloodMark),
    /// Every character perceives `change` (R16, R17).
    Perceive(PerceivedChange),
    /// The turn of the scheduler's next entity ends: it is due again at
    /// `due`, after every entity already due then (R7, R8). The clock and
    /// the awaited entity follow the scheduler.
    EndTurn { due: Time },
    /// The scheduler's next entry leaves it: the turn of an entity that is
    /// not embodied, which has no turn to take (F3), or an arrival that
    /// comes now (D9).
    Unschedule,
    /// The death of the character `dead` opened an ellipsis: the arrival of
    /// its stranger is pending, due at `due`, after every entry already due
    /// then (D9, D17).
    ScheduleArrival { dead: EntityId, due: Time },
    /// A new entity at `position`, due now: at time zero when it is the
    /// first of its world. The world issues its id as it writes this (F2).
    /// It has its own copy of `parameters` (C2), has waited for no time yet
    /// (H2, H4) and remembers no harm (C11).
    Create {
        parameters: Parameters,
        position: TilePosition,
        controller: Controller,
    },
    /// The stranger of the dead character `dead`: a new character at
    /// `position`, due at `time`, after every entity already due then (D6,
    /// D9). The world issues its id as it writes this, records it as the
    /// stranger of `dead` with the count of the corpses (F2, D11), and every
    /// character perceives its arrival at `time` (D10).
    CreateStranger {
        dead: EntityId,
        time: Time,
        parameters: Parameters,
        position: TilePosition,
    },
}
