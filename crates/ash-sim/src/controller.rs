//! What drives an entity: a player connection or the simulation. Every
//! controller chooses under the same rules (R3).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Controller {
    /// A player connection: the entity is a character. Time stops while the
    /// world awaits its command (R2).
    Player,
    /// The simulation, for a neutral creature (A13): a random wander among
    /// the actions the rules allow, except attacks (R14). It chooses at
    /// once, so time never waits for it.
    Wander,
    /// The simulation, for a hostile creature (A13): it attacks a character
    /// on an adjacent tile, and otherwise chooses as the wander does. It
    /// chooses at once, so time never waits for it.
    Aggression,
}

impl Controller {
    /// A4, A13: the disposition of the creature this controller drives,
    /// derived and never stored apart from it. `None` for a character: it
    /// has no disposition.
    pub(crate) fn disposition(self) -> Option<Disposition> {
        match self {
            Self::Player => None,
            Self::Wander => Some(Disposition::Neutral),
            Self::Aggression => Some(Disposition::Hostile),
        }
    }

    /// A4, A13: the controller of a creature in `disposition`.
    pub(crate) fn of(disposition: Disposition) -> Self {
        match disposition {
            Disposition::Hostile => Self::Aggression,
            Disposition::Neutral => Self::Wander,
        }
    }
}

/// A4: how a creature stands toward characters. A kind, never a number
/// (R18). It changes only from neutral to hostile, at a character's attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Disposition {
    /// A character's move into the creature is an attack on it (A1).
    Hostile,
    /// A character's move into the creature is a bump (A2).
    Neutral,
}
