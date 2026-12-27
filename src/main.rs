//! Run the Tea Principle demonstration with `cargo run`.
#![forbid(unsafe_code)]

use tfm::{tea::steep, Maybe};

fn main() {
    let mut leaves = Maybe::new(80);
    println!("True / False / Maybe  |  The Tea Principle");
    println!(
        "Same leaves, fresh water. Starting units: {}",
        leaves.evidence()
    );
    println!("Cup   Extracted   Remaining   At least 30?   At least 15?");
    for cup_number in 1..=3 {
        let cup = steep(&mut leaves);
        let strong = cup.observe(|&units| units >= 30);
        let mild = cup.observe(|&units| units >= 15);
        println!(
            "{cup_number:>3}   {:>9}   {:>9}   {strong:<14} {mild}",
            cup.evidence(),
            leaves.evidence()
        );
    }
}
