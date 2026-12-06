//! What the server and a client say to each other.
//!
//! Nothing here can carry another entity's speed, cost or next turn (R18):
//! only the awaited entity's own costs and healing numbers, sent to its
//! controller (R9, H7). A disposition, a condition and the state of a part
//! are kinds, never numbers. The server sends the numbers of a body to its
//! own character alone, in its snapshot and in a perceived change (B33);
//! these types do not enforce it.

use alloc::vec::Vec;

use ash_core::time::{ActionCost, Time};

// A client builds commands from these, and may depend on this crate alone.
pub use ash_core::entity::EntityId;
pub use ash_core::tile::{Direction, Terrain, TilePosition};

use crate::wire::{self, Reader, Wire};

/// Identifies one controller of one world across connections. The client
/// chooses it; an unknown token starts a new world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ResumeToken(pub u128);

/// An action an entity can take (R4, A3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Move(Direction),
    Wait,
    /// A3, B26: a strike on the adjacent tile in a direction. `aim` names
    /// the part the blow lands on: an aimed attack (B26). A plain attack
    /// names none.
    Attack {
        direction: Direction,
        aim: Option<Part>,
    },
}

/// An action offered to the awaited entity, with the cost it would pay (R9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Offer {
    pub action: Action,
    pub cost: ActionCost,
}

/// How a creature stands toward the character (A4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// A move into the creature is an attack on it (A1).
    Hostile,
    /// A move into the creature is a bump (A2).
    Neutral,
    /// The creature intends to warn the character (C5, C25). A move into it
    /// is a bump (A2).
    Warning,
}

/// What the character perceives of another entity's body besides the state
/// of its parts (B35): a kind, never a number (R18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    /// Its body is whole (B38).
    Unhurt,
    /// Any other state.
    Wounded,
    /// Twice its blood is less than its maximum.
    BadlyWounded,
    /// Four times its blood is less than its maximum.
    Dying,
}

/// B6: the body plan of a species, which its body follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BodyPlan {
    Biped,
    Quadruped,
}

/// The parts of the union of the plans: the slots of a perceived body.
pub const PARTS: usize = 12;

impl BodyPlan {
    /// B6: the parts it holds, in plan order. Plan order is a rule, not a
    /// layout: B39 breaks a healing tie by it.
    pub fn parts(self) -> &'static [Part] {
        const BIPED: &[Part] = &[
            Part::Head,
            Part::Eyes,
            Part::Torso,
            Part::RightArm,
            Part::LeftArm,
            Part::RightLeg,
            Part::LeftLeg,
        ];
        const QUADRUPED: &[Part] = &[
            Part::Head,
            Part::Eyes,
            Part::Jaws,
            Part::Torso,
            Part::FrontRightLeg,
            Part::FrontLeftLeg,
            Part::RearRightLeg,
            Part::RearLeftLeg,
        ];
        match self {
            Self::Biped => BIPED,
            Self::Quadruped => QUADRUPED,
        }
    }
}

/// B2: one part of a body, addressed by this id and never by its position
/// in a plan. The union of the two plans of this version (B6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Head,
    Eyes,
    Torso,
    RightArm,
    LeftArm,
    RightLeg,
    LeftLeg,
    Jaws,
    FrontRightLeg,
    FrontLeftLeg,
    RearRightLeg,
    RearLeftLeg,
}

impl Part {
    /// Its slot in a perceived body. A `match`, never a cast: the workspace
    /// denies `as` conversions in every crate.
    fn slot(self) -> usize {
        match self {
            Self::Head => 0,
            Self::Eyes => 1,
            Self::Torso => 2,
            Self::RightArm => 3,
            Self::LeftArm => 4,
            Self::RightLeg => 5,
            Self::LeftLeg => 6,
            Self::Jaws => 7,
            Self::FrontRightLeg => 8,
            Self::FrontLeftLeg => 9,
            Self::RearRightLeg => 10,
            Self::RearLeftLeg => 11,
        }
    }
}

/// B9: the state of one part, a kind and never its points (R18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartState {
    Unhurt,
    Hurt,
    OutOfUse,
}

/// B3: a function a part of a body carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    Live,
    Walk,
    Strike,
    See,
    Think,
    Retain,
}

/// The functions of this version: one slot each in a set of carried
/// functions.
pub const FUNCTIONS: usize = 6;

impl Function {
    /// Every function, in the order of B3.
    pub const ALL: [Self; FUNCTIONS] = [
        Self::Live,
        Self::Walk,
        Self::Strike,
        Self::See,
        Self::Think,
        Self::Retain,
    ];

    fn slot(self) -> usize {
        match self {
            Self::Live => 0,
            Self::Walk => 1,
            Self::Strike => 2,
            Self::See => 3,
            Self::Think => 4,
            Self::Retain => 5,
        }
    }
}

/// B2, B34: the set of functions one part carries. A fixed size: the wire
/// carries one byte per function, so no length it chooses reaches an
/// allocation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Carried([bool; FUNCTIONS]);

impl Carried {
    /// The set holding each function whose slot is true, in the order of
    /// `Function::ALL`.
    pub fn of(held: [bool; FUNCTIONS]) -> Self {
        Self(held)
    }

    pub fn holds(self, function: Function) -> bool {
        self.0[function.slot()]
    }

    /// The functions it carries, in the order of `Function::ALL`.
    pub fn functions(self) -> impl Iterator<Item = Function> {
        Function::ALL
            .into_iter()
            .filter(move |&function| self.holds(function))
    }
}

/// Reading 12: what the character perceives of one body: its plan, and one
/// slot for each part of the union of the plans, addressed by `Part` and
/// empty for a part the plan does not hold. A fixed size, so
/// `PerceivedChange` and `PerceivedEntity` keep `Copy`, and the decoder
/// reads a count the plan bounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerceivedBody<T: Copy> {
    plan: BodyPlan,
    slots: [Option<T>; PARTS],
}

impl<T: Copy> PerceivedBody<T> {
    /// The body of `plan` whose each part holds what `perceived` gives it.
    pub fn of_plan(plan: BodyPlan, perceived: impl Fn(Part) -> T) -> Self {
        let mut slots = [None; PARTS];
        for &part in plan.parts() {
            slots[part.slot()] = Some(perceived(part));
        }
        Self { plan, slots }
    }

    pub fn plan(&self) -> BodyPlan {
        self.plan
    }

    /// What is perceived of `part`; `None` for a part its plan does not
    /// hold.
    pub fn part(&self, part: Part) -> Option<T> {
        self.slots[part.slot()]
    }

    /// Each part of its plan, in plan order, with what is perceived of it.
    pub fn parts(&self) -> impl Iterator<Item = (Part, T)> + '_ {
        self.plan
            .parts()
            .iter()
            .filter_map(|&part| self.part(part).map(|perceived| (part, perceived)))
    }
}

/// B33: the points of one part of the character's own body, and its maximum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartPoints {
    pub current: u32,
    pub max: u32,
}

/// B34: the signs one part of another body shows: its state and the
/// functions it carries. The carriers travel with the body, so the client
/// holds no table of the plans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartSigns {
    pub state: PartState,
    pub carries: Carried,
}

/// B33: what the character perceives of its own body: the points and the
/// maximum of each part of its plan, its blood, and what its wounds drain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnHealth {
    pub body: PerceivedBody<PartPoints>,
    pub blood: u32,
    pub blood_max: u32,
    /// B33: the blood it loses per 100 time units.
    pub bleeding: u64,
    /// B33: the blood its wounds will still drain at its present value of
    /// retain.
    pub still_to_drain: u32,
}

/// B34, B35: what the character perceives of another body: the state of
/// each part of its plan, what each part carries, whether it bleeds, and its
/// condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SensedHealth {
    pub body: PerceivedBody<PartSigns>,
    /// B34: whether it bleeds, a sign and no number.
    pub bleeds: bool,
    pub condition: Condition,
    /// B45, H9: whether it can strike. What each part carries comes with the
    /// body, but no combine does, so the client cannot derive it: the
    /// simulation derives it and the wire carries the sign (R18).
    pub can_strike: bool,
}

/// What the character perceives of the body of an entity: its own in
/// numbers (B33), any other entity's as signs (B34, B35, R18).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PerceivedHealth {
    /// The body of the character itself, in numbers.
    Own(OwnHealth),
    /// The signs of another entity's body.
    Sensed(SensedHealth),
}

/// An entity the character perceives: where it stands, the numbers or the
/// signs of its body and, for a creature, its disposition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerceivedEntity {
    pub entity: EntityId,
    pub position: TilePosition,
    /// `None` for a character: it has no disposition.
    pub disposition: Option<Disposition>,
    pub health: PerceivedHealth,
}

/// One change to `entity`, stamped with the time it happened (R17, A11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerceivedChange {
    pub time: Time,
    pub entity: EntityId,
    pub kind: ChangeKind,
}

/// What a perceived change says of its entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// What the entity did.
    Act(Outcome),
    /// The entity died and left the world (A8). Its lethal hit is the change
    /// before, at the same time.
    Death,
    /// A hit or a wait left the entity in another condition (B35, H6). That
    /// hit, or that wait and the point it gave, are the changes before, at
    /// the same time.
    Condition(Condition),
    /// A character's attack left the creature in this disposition (A4): the
    /// last change of that attack, at the same time (A11).
    Disposition(Disposition),
    /// The stranger arrived on this tile, at the time of the death it
    /// follows: the change after that death (D10). It is the first change
    /// the stranger perceives (D11).
    Arrival(TilePosition),
    /// A hit or a wait left the character with this body (B33, H6): the
    /// change after it, at the same time, before any change of a part state
    /// or of the condition (B36).
    Health(OwnHealth),
    /// A hit or a wait left this part of the entity in another state (B9,
    /// B36).
    PartState { part: Part, state: PartState },
    /// A hit left the entity bleeding, or the last of its wounds stopped
    /// (B20, B34, B36).
    Bleeds(bool),
    /// A hit left the entity striking nothing, or a wait gave it back a
    /// carrier of strike (B15, B45): the sign `SensedHealth::can_strike`
    /// shows, sent when it changes.
    Strikes(bool),
    /// The step of the entity, which bleeds, left a blood mark on this tile,
    /// the tile it left: the change right after that step (B24).
    BloodMark(TilePosition),
}

/// What an action did (A11), naming its target where it has one. Never the
/// odds of a hit (A12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A move reached the neighboring tile in this direction.
    Stepped(Direction),
    Waited,
    /// A move ran into this entity (R13): the mover stayed in place.
    Bumped(EntityId),
    /// An attack hit this entity on this part (A6, B7, B36).
    Hit {
        target: EntityId,
        part: Part,
    },
    /// An attack missed this entity (A6).
    Missed(EntityId),
    /// A warn told this entity that it stands too close (C29).
    Warned(EntityId),
}

/// What died: a character or a creature (D4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Died {
    Character,
    Creature,
}

/// A corpse the character perceives (D2, D4): where it lies, what died, and
/// the entity that died when the character recognizes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerceivedCorpse {
    pub position: TilePosition,
    pub died: Died,
    /// `None` when the character does not recognize the corpse.
    pub entity: Option<EntityId>,
}

/// Everything one character perceives at `time` (R16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub time: Time,
    /// The number of tiles in each row of `terrain`. Never zero.
    pub width: u32,
    /// Level 0, row by row from the north, each row from the west. Its
    /// length is a multiple of `width`.
    pub terrain: Vec<Terrain>,
    pub entities: Vec<PerceivedEntity>,
    /// In the order of the deaths.
    pub corpses: Vec<PerceivedCorpse>,
    /// The tile of each blood mark, row by row from the north, each row from
    /// the west (B24).
    pub blood_marks: Vec<TilePosition>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClientMessage {
    /// The first message of a connection: take the controller of the world
    /// this token names. `received` counts the perceived changes the client
    /// has received, those of each character its controller drove, so the
    /// server sends it the others (R17, D11).
    Hello { token: ResumeToken, received: u64 },
    /// `entity` takes `action`.
    Command { entity: EntityId, action: Action },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerMessage {
    Snapshot(Snapshot),
    /// The world waits for the controller of `entity` at `time` (R2). Sent
    /// only to that controller. The healing numbers of `entity` count time
    /// units of waiting (H7, H10).
    Awaited {
        time: Time,
        entity: EntityId,
        offers: Vec<Offer>,
        /// The waiting that gives `entity` one point (H2, B38).
        healing_time: u64,
        /// The waiting since its last point regained (H4).
        waiting_time: u64,
        /// The waiting that brings it to a whole body (H10, B41).
        time_to_a_whole_body: u64,
    },
    Perceived(PerceivedChange),
    /// The last command was refused. Nothing advanced (R10).
    Refused,
    /// The world hit a violated invariant: it is in quarantine and never
    /// steps again. The server closes the connection after this message,
    /// and answers every later `Hello` for the world with it.
    Quarantined,
    /// A newer connection took the controller of this character (R20). The
    /// server closes this connection after this message.
    ControllerTaken,
}

/// The bytes are not one well-formed message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeError;

impl ClientMessage {
    pub fn encode(&self) -> Vec<u8> {
        wire::encode(self)
    }

    /// Never panics, whatever the bytes.
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        wire::decode(bytes)
    }
}

impl ServerMessage {
    pub fn encode(&self) -> Vec<u8> {
        wire::encode(self)
    }

    /// Never panics, whatever the bytes.
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        wire::decode(bytes)
    }
}

impl Wire for ResumeToken {
    fn write(&self, out: &mut Vec<u8>) {
        self.0.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        u128::read(input).map(Self)
    }
}

impl Wire for Terrain {
    fn write(&self, out: &mut Vec<u8>) {
        let tag: u8 = match self {
            Self::Floor => 0,
            Self::Wall => 1,
        };
        tag.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Ok(Self::Floor),
            1 => Ok(Self::Wall),
            _ => Err(DecodeError),
        }
    }
}

/// One tag per action, and one more for the aimed attack: tag 2 is a plain
/// attack and its direction, tag 3 an aimed attack, its direction and the
/// part it names (B26). So an aim adds a tag instead of a byte to every
/// attack, and the bytes of a plain attack do not move.
impl Wire for Action {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Wait => 0_u8.write(out),
            Self::Move(direction) => {
                1_u8.write(out);
                direction.write(out);
            }
            Self::Attack { direction, aim } => {
                match aim {
                    None => 2_u8.write(out),
                    Some(_) => 3_u8.write(out),
                }
                direction.write(out);
                if let Some(part) = aim {
                    part.write(out);
                }
            }
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Ok(Self::Wait),
            1 => Direction::read(input).map(Self::Move),
            2 => Ok(Self::Attack {
                direction: Direction::read(input)?,
                aim: None,
            }),
            3 => Ok(Self::Attack {
                direction: Direction::read(input)?,
                aim: Some(Part::read(input)?),
            }),
            _ => Err(DecodeError),
        }
    }
}

impl Wire for Offer {
    fn write(&self, out: &mut Vec<u8>) {
        self.action.write(out);
        self.cost.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            action: Action::read(input)?,
            cost: ActionCost::read(input)?,
        })
    }
}

/// One tag: 0 for a character, which has no disposition, then one for each
/// disposition of a creature.
impl Wire for Option<Disposition> {
    fn write(&self, out: &mut Vec<u8>) {
        let tag: u8 = match self {
            None => 0,
            Some(Disposition::Hostile) => 1,
            Some(Disposition::Neutral) => 2,
            Some(Disposition::Warning) => 3,
        };
        tag.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Ok(None),
            1 => Ok(Some(Disposition::Hostile)),
            2 => Ok(Some(Disposition::Neutral)),
            3 => Ok(Some(Disposition::Warning)),
            _ => Err(DecodeError),
        }
    }
}

impl Wire for Condition {
    fn write(&self, out: &mut Vec<u8>) {
        let tag: u8 = match self {
            Self::Unhurt => 0,
            Self::Wounded => 1,
            Self::BadlyWounded => 2,
            Self::Dying => 3,
        };
        tag.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Ok(Self::Unhurt),
            1 => Ok(Self::Wounded),
            2 => Ok(Self::BadlyWounded),
            3 => Ok(Self::Dying),
            _ => Err(DecodeError),
        }
    }
}

impl Wire for BodyPlan {
    fn write(&self, out: &mut Vec<u8>) {
        let tag: u8 = match self {
            Self::Biped => 0,
            Self::Quadruped => 1,
        };
        tag.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Ok(Self::Biped),
            1 => Ok(Self::Quadruped),
            _ => Err(DecodeError),
        }
    }
}

/// Its own tag, never its slot: a part is addressed by its id (B2).
impl Wire for Part {
    fn write(&self, out: &mut Vec<u8>) {
        let tag: u8 = match self {
            Self::Head => 0,
            Self::Eyes => 1,
            Self::Torso => 2,
            Self::RightArm => 3,
            Self::LeftArm => 4,
            Self::RightLeg => 5,
            Self::LeftLeg => 6,
            Self::Jaws => 7,
            Self::FrontRightLeg => 8,
            Self::FrontLeftLeg => 9,
            Self::RearRightLeg => 10,
            Self::RearLeftLeg => 11,
        };
        tag.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Ok(Self::Head),
            1 => Ok(Self::Eyes),
            2 => Ok(Self::Torso),
            3 => Ok(Self::RightArm),
            4 => Ok(Self::LeftArm),
            5 => Ok(Self::RightLeg),
            6 => Ok(Self::LeftLeg),
            7 => Ok(Self::Jaws),
            8 => Ok(Self::FrontRightLeg),
            9 => Ok(Self::FrontLeftLeg),
            10 => Ok(Self::RearRightLeg),
            11 => Ok(Self::RearLeftLeg),
            _ => Err(DecodeError),
        }
    }
}

impl Wire for PartState {
    fn write(&self, out: &mut Vec<u8>) {
        let tag: u8 = match self {
            Self::Unhurt => 0,
            Self::Hurt => 1,
            Self::OutOfUse => 2,
        };
        tag.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Ok(Self::Unhurt),
            1 => Ok(Self::Hurt),
            2 => Ok(Self::OutOfUse),
            _ => Err(DecodeError),
        }
    }
}

/// One byte per function, in the order of `Function::ALL`: a fixed count,
/// so no length the wire chooses reaches an allocation. Any byte but 0 or 1
/// is refused.
impl Wire for Carried {
    fn write(&self, out: &mut Vec<u8>) {
        for function in Function::ALL {
            let held: u8 = u8::from(self.holds(function));
            held.write(out);
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let mut held = [false; FUNCTIONS];
        for slot in &mut held {
            *slot = match u8::read(input)? {
                0 => false,
                1 => true,
                _ => return Err(DecodeError),
            };
        }
        Ok(Self::of(held))
    }
}

impl Wire for PartPoints {
    fn write(&self, out: &mut Vec<u8>) {
        self.current.write(out);
        self.max.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            current: u32::read(input)?,
            max: u32::read(input)?,
        })
    }
}

impl Wire for PartSigns {
    fn write(&self, out: &mut Vec<u8>) {
        self.state.write(out);
        self.carries.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            state: PartState::read(input)?,
            carries: Carried::read(input)?,
        })
    }
}

/// Its plan, then the count of its parts, then one entry per part, in plan
/// order: the part and what is perceived of it. The plan bounds the count,
/// so a count that disagrees with it is refused, as is a part the plan does
/// not hold and a part twice (reading 12).
impl<T: Copy + Wire> Wire for PerceivedBody<T> {
    fn write(&self, out: &mut Vec<u8>) {
        self.plan.write(out);
        let parts = self.plan.parts();
        let Ok(count) = u32::try_from(parts.len()) else {
            ash_core::invariant!("a plan of {} parts does not fit a message", parts.len())
        };
        count.write(out);
        for (part, perceived) in self.parts() {
            part.write(out);
            perceived.write(out);
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let plan = BodyPlan::read(input)?;
        let expected = u32::try_from(plan.parts().len()).map_err(|_| DecodeError)?;
        if u32::read(input)? != expected {
            return Err(DecodeError);
        }
        let mut slots = [None; PARTS];
        for _ in plan.parts() {
            let part = Part::read(input)?;
            let slot = &mut slots[part.slot()];
            if !plan.parts().contains(&part) || slot.is_some() {
                return Err(DecodeError);
            }
            *slot = Some(T::read(input)?);
        }
        Ok(Self { plan, slots })
    }
}

impl Wire for OwnHealth {
    fn write(&self, out: &mut Vec<u8>) {
        self.body.write(out);
        self.blood.write(out);
        self.blood_max.write(out);
        self.bleeding.write(out);
        self.still_to_drain.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            body: PerceivedBody::read(input)?,
            blood: u32::read(input)?,
            blood_max: u32::read(input)?,
            bleeding: u64::read(input)?,
            still_to_drain: u32::read(input)?,
        })
    }
}

impl Wire for SensedHealth {
    fn write(&self, out: &mut Vec<u8>) {
        self.body.write(out);
        self.bleeds.write(out);
        self.condition.write(out);
        self.can_strike.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            body: PerceivedBody::read(input)?,
            bleeds: bool::read(input)?,
            condition: Condition::read(input)?,
            can_strike: bool::read(input)?,
        })
    }
}

impl Wire for PerceivedHealth {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Own(own) => {
                0_u8.write(out);
                own.write(out);
            }
            Self::Sensed(sensed) => {
                1_u8.write(out);
                sensed.write(out);
            }
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => OwnHealth::read(input).map(Self::Own),
            1 => SensedHealth::read(input).map(Self::Sensed),
            _ => Err(DecodeError),
        }
    }
}

impl Wire for PerceivedEntity {
    fn write(&self, out: &mut Vec<u8>) {
        self.entity.write(out);
        self.position.write(out);
        self.disposition.write(out);
        self.health.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            entity: EntityId::read(input)?,
            position: TilePosition::read(input)?,
            disposition: Option::read(input)?,
            health: PerceivedHealth::read(input)?,
        })
    }
}

impl Wire for Outcome {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Stepped(direction) => {
                0_u8.write(out);
                direction.write(out);
            }
            Self::Waited => 1_u8.write(out),
            Self::Bumped(target) => {
                2_u8.write(out);
                target.write(out);
            }
            Self::Hit { target, part } => {
                3_u8.write(out);
                target.write(out);
                part.write(out);
            }
            Self::Missed(target) => {
                4_u8.write(out);
                target.write(out);
            }
            Self::Warned(target) => {
                5_u8.write(out);
                target.write(out);
            }
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Direction::read(input).map(Self::Stepped),
            1 => Ok(Self::Waited),
            2 => EntityId::read(input).map(Self::Bumped),
            3 => Ok(Self::Hit {
                target: EntityId::read(input)?,
                part: Part::read(input)?,
            }),
            4 => EntityId::read(input).map(Self::Missed),
            5 => EntityId::read(input).map(Self::Warned),
            _ => Err(DecodeError),
        }
    }
}

impl Wire for PerceivedChange {
    fn write(&self, out: &mut Vec<u8>) {
        let tag: u8 = match self.kind {
            ChangeKind::Act(_) => 0,
            ChangeKind::Death => 1,
            ChangeKind::Condition(_) => 2,
            ChangeKind::Disposition(_) => 3,
            ChangeKind::Arrival(_) => 4,
            ChangeKind::Health(_) => 5,
            ChangeKind::PartState { .. } => 6,
            ChangeKind::Bleeds(_) => 7,
            ChangeKind::Strikes(_) => 8,
            ChangeKind::BloodMark(_) => 9,
        };
        tag.write(out);
        self.time.write(out);
        self.entity.write(out);
        match self.kind {
            ChangeKind::Act(outcome) => outcome.write(out),
            ChangeKind::Death => {}
            ChangeKind::Condition(condition) => condition.write(out),
            // The tags of a creature's disposition in a snapshot.
            ChangeKind::Disposition(disposition) => Some(disposition).write(out),
            ChangeKind::Arrival(position) => position.write(out),
            ChangeKind::Health(health) => health.write(out),
            ChangeKind::PartState { part, state } => {
                part.write(out);
                state.write(out);
            }
            ChangeKind::Bleeds(bleeds) => bleeds.write(out),
            ChangeKind::Strikes(strikes) => strikes.write(out),
            ChangeKind::BloodMark(position) => position.write(out),
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let tag = u8::read(input)?;
        let time = Time::read(input)?;
        let entity = EntityId::read(input)?;
        let kind = match tag {
            // No entity bumps, strikes or warns itself (R13, A3, C30).
            0 => match Outcome::read(input)? {
                Outcome::Bumped(target)
                | Outcome::Hit { target, .. }
                | Outcome::Missed(target)
                | Outcome::Warned(target)
                    if target == entity =>
                {
                    return Err(DecodeError);
                }
                outcome => ChangeKind::Act(outcome),
            },
            1 => ChangeKind::Death,
            2 => ChangeKind::Condition(Condition::read(input)?),
            // No disposition is a character's: no change leaves a creature
            // without one.
            3 => match Option::<Disposition>::read(input)? {
                Some(disposition) => ChangeKind::Disposition(disposition),
                None => return Err(DecodeError),
            },
            4 => ChangeKind::Arrival(TilePosition::read(input)?),
            5 => ChangeKind::Health(OwnHealth::read(input)?),
            6 => ChangeKind::PartState {
                part: Part::read(input)?,
                state: PartState::read(input)?,
            },
            7 => ChangeKind::Bleeds(bool::read(input)?),
            8 => ChangeKind::Strikes(bool::read(input)?),
            9 => ChangeKind::BloodMark(TilePosition::read(input)?),
            _ => return Err(DecodeError),
        };
        Ok(Self { time, entity, kind })
    }
}

impl Wire for Died {
    fn write(&self, out: &mut Vec<u8>) {
        let tag: u8 = match self {
            Self::Character => 0,
            Self::Creature => 1,
        };
        tag.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Ok(Self::Character),
            1 => Ok(Self::Creature),
            _ => Err(DecodeError),
        }
    }
}

/// Its tile, what died, then one tag: 0 for an unrecognized corpse, 1
/// followed by the entity that died.
impl Wire for PerceivedCorpse {
    fn write(&self, out: &mut Vec<u8>) {
        self.position.write(out);
        self.died.write(out);
        match self.entity {
            None => 0_u8.write(out),
            Some(entity) => {
                1_u8.write(out);
                entity.write(out);
            }
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        Ok(Self {
            position: TilePosition::read(input)?,
            died: Died::read(input)?,
            entity: match u8::read(input)? {
                0 => None,
                1 => Some(EntityId::read(input)?),
                _ => return Err(DecodeError),
            },
        })
    }
}

impl Wire for Snapshot {
    fn write(&self, out: &mut Vec<u8>) {
        self.time.write(out);
        self.width.write(out);
        self.terrain.write(out);
        self.entities.write(out);
        self.corpses.write(out);
        self.blood_marks.write(out);
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        let snapshot = Self {
            time: Time::read(input)?,
            width: u32::read(input)?,
            terrain: Vec::read(input)?,
            entities: Vec::read(input)?,
            corpses: Vec::read(input)?,
            blood_marks: Vec::read(input)?,
        };
        let width = usize::try_from(snapshot.width).map_err(|_| DecodeError)?;
        // A zero width has no remainder: it is refused with the ragged rows.
        match snapshot.terrain.len().checked_rem(width) {
            Some(0) => Ok(snapshot),
            _ => Err(DecodeError),
        }
    }
}

impl Wire for ClientMessage {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Hello { token, received } => {
                0_u8.write(out);
                token.write(out);
                received.write(out);
            }
            Self::Command { entity, action } => {
                1_u8.write(out);
                entity.write(out);
                action.write(out);
            }
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Ok(Self::Hello {
                token: ResumeToken::read(input)?,
                received: u64::read(input)?,
            }),
            1 => Ok(Self::Command {
                entity: EntityId::read(input)?,
                action: Action::read(input)?,
            }),
            _ => Err(DecodeError),
        }
    }
}

impl Wire for ServerMessage {
    fn write(&self, out: &mut Vec<u8>) {
        match self {
            Self::Snapshot(snapshot) => {
                0_u8.write(out);
                snapshot.write(out);
            }
            Self::Awaited {
                time,
                entity,
                offers,
                healing_time,
                waiting_time,
                time_to_a_whole_body,
            } => {
                1_u8.write(out);
                time.write(out);
                entity.write(out);
                offers.write(out);
                healing_time.write(out);
                waiting_time.write(out);
                time_to_a_whole_body.write(out);
            }
            Self::Perceived(change) => {
                2_u8.write(out);
                change.write(out);
            }
            Self::Refused => 3_u8.write(out),
            Self::Quarantined => 4_u8.write(out),
            Self::ControllerTaken => 5_u8.write(out),
        }
    }

    fn read(input: &mut Reader<'_>) -> Result<Self, DecodeError> {
        match u8::read(input)? {
            0 => Snapshot::read(input).map(Self::Snapshot),
            1 => Ok(Self::Awaited {
                time: Time::read(input)?,
                entity: EntityId::read(input)?,
                offers: Vec::read(input)?,
                healing_time: u64::read(input)?,
                waiting_time: u64::read(input)?,
                time_to_a_whole_body: u64::read(input)?,
            }),
            2 => PerceivedChange::read(input).map(Self::Perceived),
            3 => Ok(Self::Refused),
            4 => Ok(Self::Quarantined),
            5 => Ok(Self::ControllerTaken),
            _ => Err(DecodeError),
        }
    }
}
