//! Replay light readings and trigger a simulated photograph on a rising edge.
//! Usage: cargo run --example luz -- 50 20 40 60 40 90 75 60 55 10
#![forbid(unsafe_code)]

use tfm::Maybe;

fn evaluate(light: &Maybe<[u8; 3]>, threshold: u8) -> (bool, bool) {
    let on = light.observe(|s| s[2] >= threshold);
    let sustained = light.observe(|s| s.iter().all(|&x| x >= threshold));
    (on, sustained)
}

fn replay(threshold: u8, samples: &[u8], mut emit: impl FnMut([u8; 3], bool, bool, bool)) {
    let [a, b, c, rest @ ..] = samples else {
        return;
    };
    let mut light = Maybe::new([*a, *b, *c]);
    let mut previous = false;
    let mut next = rest.iter();
    loop {
        let (on, sustained) = evaluate(&light, threshold);
        emit(*light.evidence(), on, sustained, sustained && !previous);
        previous = sustained;
        let Some(&value) = next.next() else { break };
        light.interact(|s| *s = [s[1], s[2], value]);
    }
}

fn main() -> Result<(), &'static str> {
    let mut args: Vec<u8> = std::env::args()
        .skip(1)
        .map(|s| {
            s.parse::<u8>()
                .ok()
                .filter(|&x| x <= 100)
                .ok_or("Use integers from 0 to 100.")
        })
        .collect::<Result<_, _>>()?;
    if args.is_empty() {
        args.extend([50, 20, 40, 60, 40, 90, 75, 60, 55, 10]);
    }
    if args.len() < 4 {
        return Err("Expected a threshold and at least three readings.");
    }
    println!(
        "Simulated light | threshold = {} | three readings per window",
        args[0]
    );
    println!("Window           On now?   Sustained?    Simulated action");
    replay(args[0], &args[1..], |[a, b, c], on, sustained, fire| {
        let action = if fire { "Photograph" } else { "Wait" };
        println!("[{a:3}, {b:3}, {c:3}]  {on:<10}{sustained:<14}{action}");
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn change_the_question() {
        let light = Maybe::new([20, 40, 60]);
        assert_eq!(evaluate(&light, 50), (true, false));
        assert_eq!(evaluate(&light, 70), (false, false));
        assert_eq!(evaluate(&light, 20), (true, true));
    }

    #[test]
    fn equal_final_values_can_produce_different_actions() {
        let mut shots = Vec::new();
        replay(
            50,
            &[20, 40, 60, 40, 90, 75, 60, 55, 10],
            |w, _, _, fire| {
                if fire {
                    shots.push(w)
                }
            },
        );
        assert_eq!(shots, [[90, 75, 60]]);
    }

    #[test]
    fn incomplete_window_produces_no_observation() {
        replay(50, &[80, 90], |_, _, _, _| panic!("incomplete window"));
    }

    #[test]
    fn one_shot_per_continuous_period() {
        let mut n = 0;
        replay(
            50,
            &[50, 50, 50, 51, 49, 100, 90, 80, 70],
            |_, _, _, fire| {
                n += usize::from(fire);
            },
        );
        assert_eq!(n, 2);
    }
}
