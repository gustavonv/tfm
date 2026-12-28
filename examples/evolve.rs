//! A local, open-ended Rule 30 experiment.
#![forbid(unsafe_code)]

use std::{
    env,
    io::{self, Write},
    thread,
    time::Duration,
};
use tfm::Maybe;

// Each bit is a cell. Rotations connect the two ends of the row.
// All three inputs come from the same generation.
fn advance(row: &mut u64) {
    let current = *row;
    *row = current.rotate_right(1) ^ (current | current.rotate_left(1));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let steps = args.next().map(|arg| arg.parse::<u64>()).transpose()?;
    let seed = args
        .next()
        .map(|arg| arg.parse::<u64>())
        .transpose()?
        .unwrap_or(1 << 31);
    if args.next().is_some() {
        return Err("usage: evolve [steps [initial_bits]]".into());
    }

    let mut ring = Maybe::new(seed);
    let mut tick = 0u64;
    let mut out = io::stdout().lock();
    loop {
        let row = format!("{:064b}", ring.evidence())
            .replace('0', ".")
            .replace('1', "#");
        let center = ring.observe(|bits| bits & (1 << 31) != 0);
        let majority = ring.observe(|bits| bits.count_ones() > 32);
        match writeln!(out, "{tick:6} {row} center={center} majority={majority}") {
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => break,
            result => result?,
        }
        if steps == Some(tick) {
            break;
        }
        if steps.is_none() {
            thread::sleep(Duration::from_millis(200));
        }
        ring.interact(advance);
        tick = tick.wrapping_add(1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_wrap_and_preserve_the_previous_generation_influence() {
        let mut ring = Maybe::new(1u64);
        ring.interact(advance);
        assert_eq!(*ring.evidence(), (1 << 63) | 3);
        ring.interact(advance);
        assert_eq!(*ring.evidence(), (1 << 62) | 0b110);
    }

    #[test]
    fn observations_do_not_steer_the_ring() {
        let mut watched = Maybe::new(1u64 << 31);
        let mut silent = watched.clone();
        assert!(watched.observe(|bits| bits & (1 << 31) != 0));
        assert!(!watched.observe(|bits| bits.count_ones() > 32));
        for _ in 0..100 {
            let _ = watched.observe(|bits| bits.count_ones() > 32);
            watched.interact(advance);
            silent.interact(advance);
            assert_eq!(watched, silent);
        }
    }
}
