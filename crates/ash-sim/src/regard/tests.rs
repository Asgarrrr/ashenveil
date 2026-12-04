use super::*;

/// The memory of a harm by the species of the characters at `time`.
fn harm_at(time: u64) -> Option<MemoryOfAHarm> {
    Some(MemoryOfAHarm {
        species: Species::Character,
        time: Time::new(time),
    })
}

/// C13, spec 0005, S8, amendment 4: a memory lasts while its age is at
/// most its duration, and fades when more has passed. A harm at 500 with a
/// duration of 20 000 holds at 20 500 and fades at 20 501: the regard
/// returns to the base regard.
#[test]
fn a_memory_holds_at_an_age_equal_to_its_duration_and_fades_one_time_unit_later() {
    let duration = Duration::TimeUnits(20_000);
    let at = |now| regard(Regard::Indifferent, harm_at(500), duration, Time::new(now));

    assert_eq!(at(20_500), Regard::Threat);
    assert_eq!(at(20_501), Regard::Indifferent);
}

/// C9, C12, C13: a faded memory leaves the base regard, whatever it is. A
/// species the holder regards as a threat by its base regard stays a threat
/// after the memory of a harm by it fades.
#[test]
fn a_faded_memory_leaves_a_base_regard_of_threat() {
    let duration = Duration::TimeUnits(20_000);

    assert_eq!(
        regard(Regard::Threat, harm_at(500), duration, Time::new(20_501)),
        Regard::Threat
    );
}

/// C13: "never fades" is a duration. A memory of a harm at zero that never
/// fades holds at the last time.
#[test]
fn a_memory_that_never_fades_holds_at_the_last_time() {
    let last = Time::new(u64::MAX);

    assert_eq!(
        regard(Regard::Indifferent, harm_at(0), Duration::NeverFades, last),
        Regard::Threat
    );
}

/// C34, spec 0005, S8, amendment 3: the neutral creature forgets a harm
/// after 20 000; the being hostile by nature and the characters never do.
#[test]
fn each_species_gives_the_duration_of_its_memory_of_a_harm() {
    let duration = |species: Species| species.parameters().memory_duration;

    assert_eq!(
        duration(Species::NeutralCreature),
        Duration::TimeUnits(20_000)
    );
    assert_eq!(
        duration(Species::BeingHostileByNature),
        Duration::NeverFades
    );
    assert_eq!(duration(Species::Character), Duration::NeverFades);
}
