# True / False / Maybe

**Program the conditions. Let behavior emerge.**

True / False / Maybe (TFM) is an experimental language design for AI agents that need to exchange the evidence behind a decision. Its first implementation is a small Rust library. A `Maybe` holds state that can keep changing. Ask it a question and you get `true` or `false`. Ask a different question and you can get a different answer from the same evidence.

[The Tea Principle](docs/tea-principle.md) · [Experiments](docs/experiments.md) · [Contributing](CONTRIBUTING.md) · [Proprietary license](LICENSE)

## The Tea Principle

> The tea is still just tea. 🍵

Steep the same leaves twice in fresh water. The first infusion changes what the second can extract. The leaves carry that history in what remains. They need no record of the ceremony and no goal to make a particular cup.

In this model, the leaves start with 80 units. Each infusion transfers half of the remaining units to a fresh cup, rounding up. Two observers use different thresholds.

| Cup | Extracted | Left in the leaves | At least 30? | At least 15? |
| --- | ---: | ---: | :---: | :---: |
| First | 40 | 40 | `true` | `true` |
| Second | 20 | 20 | `false` | `true` |
| Third | 10 | 10 | `false` | `false` |

The second cup is the interesting one. Both observers agree on the evidence. Each answers a different question.

## Try it locally

The source is public under a [proprietary license](LICENSE). Obtain written permission before use. Authorized users need [stable Rust and Cargo](https://www.rust-lang.org/tools/install). The prototype has no third-party crate dependencies.

```sh
git clone https://github.com/gustavonv/tfm.git
cd tfm
cargo run --locked
```

Here is the second infusion in Rust.

```rust
use tfm::{tea::steep, Maybe};

let mut leaves = Maybe::new(80);
let first = steep(&mut leaves);
let second = steep(&mut leaves);

assert!(first.observe(|&units| units >= 30));
assert!(!second.observe(|&units| units >= 30));
assert!(second.observe(|&units| units >= 15));
assert_eq!(*second.evidence(), 20);
```

## Persistent agents in 0.3.0

The [two-agent experiment](docs/agents.md) feeds each conclusion back into both 64-bit states. A Rust example computes the transition. An optional Python host shares a SQLite history across CLI, MCP and HTTP clients. Run it with deterministic observers or connect a local Ollama model.

## Open-ended evolution in 0.2.0

Run `cargo run --locked --example evolve` and stop with Ctrl+C. Each line shows one generation of 64 cells in a ring. Try `cargo run --locked --example evolve -- 12 1` to see a single active cell spread across the boundary. The [experiment notes](docs/experiments.md#open-ended-evolution) explain the rule and the two observers.

## Explore the experiments

| Question | Command |
| --- | --- |
| Can two light histories end at 60 and trigger different actions? | `cargo run --example luz` |
| What gets lost when a signal is reduced to its mean? | `cargo run --example trace` |
| How do “both” and “either” change an answer about recorded intervals? | `cargo run --example intervals` |
| Can two states with equal measurement probabilities evolve differently? | `cargo run --example quantum` |

The [experiment notes](docs/experiments.md) explain the models, sources, assumptions and expected results. All examples run locally. The Rust library supports `no_std` builds for embedded experiments.

## Research direction

The [core](src/lib.rs) lets a model evolve without a built-in reward, objective or requirement to answer a question. The [tests](tests/principle.rs) check how earlier interactions affect later ones. The demonstrations use deterministic rules, recorded data and an ideal one-qubit simulation.

The next question is how two agents can exchange enough evidence to reinterpret an observation under different conditions. A standalone TFM interpreter and physical hardware interfaces remain proposals. Whether consciousness can emerge from interactions is an open research question. This prototype makes no claim of consciousness.

## Use and licensing

**Copyright © 2026 Gustavo das Neves Vargas. All rights reserved.**

Read the [license](LICENSE) before using, modifying, integrating or redistributing the software. For research, technical evaluation or commercial licensing, contact [Gustavo das Neves Vargas](https://github.com/gustavonv). You can [open a licensing inquiry](https://github.com/gustavonv/tfm/issues/new?title=Licensing%20inquiry) with a brief, nonconfidential description of the intended use. Wait for written authorization. Keep personal and commercial details out of public issues.

Design questions are welcome. See [contribution terms](CONTRIBUTING.md) before submitting code.
