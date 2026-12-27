//! Two ideal circuits with real amplitudes. No external jobs or credentials.
//! Export the Braket OpenQASM 3 dialect with `cargo run -q --example quantum -- qasm plus`.
#![forbid(unsafe_code)]

use tfm::Maybe;

type Amplitudes = [f64; 2];

fn h([a, b]: &mut Amplitudes) {
    let k = core::f64::consts::FRAC_1_SQRT_2;
    (*a, *b) = ((*a + *b) * k, (*a - *b) * k);
}

fn z([_, b]: &mut Amplitudes) {
    *b = -*b;
}

fn prepared(minus: bool) -> Maybe<Amplitudes> {
    let mut q = Maybe::new([1.0, 0.0]);
    q.interact(h);
    if minus {
        q.interact(z);
    }
    q
}

// This inspects simulator state. Only the exported circuit measures a qubit.
fn probability_one(q: &Maybe<Amplitudes>) -> f64 {
    let b = q.evidence()[1];
    b * b
}

fn qasm(minus: bool) -> String {
    let phase = if minus { "z q[0];\n" } else { "" };
    format!("OPENQASM 3;\nqubit[1] q;\nbit[1] c;\nh q[0];\n{phase}h q[0];\nc = measure q;\n")
}

fn main() -> Result<(), &'static str> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {}
        [cmd, sign] if cmd == "qasm" && (sign == "plus" || sign == "minus") => {
            print!("{}", qasm(sign == "minus"));
            return Ok(());
        }
        _ => return Err("Expected no arguments or qasm plus|minus"),
    }
    println!("Ideal one-qubit model | no intermediate measurement");
    for (name, minus) in [("|+>", false), ("|->", true)] {
        let mut q = prepared(minus);
        let before = probability_one(&q);
        q.interact(h);
        println!(
            "{name}  P(1)={before:.2}  -> H ->  P(1)={:.2}",
            probability_one(&q)
        );
    }
    Ok(())
}

#[test]
fn phase_changes_the_next_observation() {
    for (minus, expected) in [(false, 0.0), (true, 1.0)] {
        let mut q = prepared(minus);
        assert!((probability_one(&q) - 0.5).abs() < 1e-12);
        q.interact(h);
        assert!((probability_one(&q) - expected).abs() < 1e-12);
    }
}

#[test]
fn generated_circuits_measure_only_at_the_end() {
    for minus in [false, true] {
        let source = qasm(minus);
        assert_eq!(source.matches("measure").count(), 1);
        assert!(source.ends_with("c = measure q;\n"));
        assert_eq!(source.matches("h q[0];").count(), 2);
        assert_eq!(source.contains("z q[0];"), minus);
    }
}
