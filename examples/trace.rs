//! The same evidence can answer different questions for two observers.
#![forbid(unsafe_code)]

use tfm::Maybe;

fn changes(bits: u8) -> u32 {
    ((bits ^ (bits >> 1)) & 0x7f).count_ones()
}

fn settled_high(history: &Maybe<u8>) -> Option<bool> {
    if history.observe(|x| x & 0xf == 0xf) {
        Some(true)
    } else if history.observe(|x| x & 0xf == 0) {
        Some(false)
    } else {
        None // This question stays open. The history remains available.
    }
}

fn main() {
    for bits in [0b00001111, 0b11110000, 0b01010101] {
        let history = Maybe::new(bits);
        let latest = history.observe(|x| x & 1 == 1);
        let answer = match settled_high(&history) {
            Some(true) => "true",
            Some(false) => "false",
            None => "open",
        };
        println!(
            "{bits:08b}  transitions={}  high now={latest}  settled high={answer}",
            changes(bits)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_all_histories_with_a_text_reference() {
        for n in 0..=255u8 {
            let s = format!("{n:08b}");
            let count = s.as_bytes().windows(2).filter(|w| w[0] != w[1]).count();
            let answer = match &s[4..] {
                "0000" => Some(false),
                "1111" => Some(true),
                _ => None,
            };
            assert_eq!(changes(n), count as u32);
            assert_eq!(settled_high(&Maybe::new(n)), answer);
        }
    }

    #[test]
    fn further_samples_can_resolve_an_open_question() {
        let mut history = Maybe::new(0b01010101u8);
        for _ in 0..3 {
            assert_eq!(settled_high(&history), None);
            history.interact(|x| *x = (*x << 1) | 1);
        }
        assert_eq!(settled_high(&history), Some(true));
    }
}
