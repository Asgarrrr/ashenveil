//! Prints `case digest` for the first cases, as `digest.mjs` does.

fn main() {
    let cases: u64 = std::env::args()
        .nth(1)
        .and_then(|count| count.parse().ok())
        .unwrap_or(300);
    for number in 0..cases {
        println!("{number} {:016x}", sim_digest::digest_of(number));
    }
}
