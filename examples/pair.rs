//! One synchronous interaction. The host persists both results together.
#![forbid(unsafe_code)]
use tfm::Maybe;

fn step(bits: u64, own: bool, peer: bool) -> u64 {
    let mut state = Maybe::new(bits);
    state.interact(|row| {
        let previous = *row;
        let next = previous.rotate_right(1) ^ (previous | previous.rotate_left(1));
        *row = next ^ u64::from(own) ^ (u64::from(peer) << 32);
    });
    *state.evidence()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let usage = "expected two u64 states and two boolean conclusions";
    let a = args.next().ok_or(usage)?.parse()?;
    let b = args.next().ok_or(usage)?.parse()?;
    let x = args.next().ok_or(usage)?.parse()?;
    let y = args.next().ok_or(usage)?.parse()?;
    if args.next().is_some() {
        return Err(usage.into());
    }
    println!("{} {}", step(a, x, y), step(b, y, x));
    Ok(())
}

#[test]
fn conclusions_have_distinct_effects_that_survive_a_second_step() {
    let baseline = step(1, false, false);
    let own = step(1, true, false);
    let peer = step(1, false, true);
    assert_eq!(baseline ^ own, 1);
    assert_eq!(baseline ^ peer, 1 << 32);
    assert_ne!(step(own, false, false), step(peer, false, false));
}
