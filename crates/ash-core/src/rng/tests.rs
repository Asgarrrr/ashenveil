use super::*;

/// The first outputs of the reference `splitmix64.c` for seed 1234567.
#[test]
fn matches_the_reference_sequence() {
    let mut rng = Rng::new(1_234_567);
    let outputs: Vec<u64> = (0..5).map(|_| rng.next_u64()).collect();
    assert_eq!(
        outputs,
        [
            6_457_827_717_110_365_317,
            3_203_168_211_198_807_973,
            9_817_491_932_198_370_423,
            4_593_380_528_125_082_431,
            16_408_922_859_458_223_821,
        ]
    );
}
