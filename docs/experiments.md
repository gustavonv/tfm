# Experiments

The [Tea Principle](tea-principle.md) asks how much of an interaction can survive a single yes/no answer. These examples explore different ways to preserve evidence. Each uses a deliberately small model. Commands are for users authorized under the [license](../LICENSE).

## Open-ended evolution

```sh
cargo run --locked --example evolve
cargo run --locked --example evolve -- 12 1
cargo run --locked --example evolve -- 12 0
```

The [experiment](../examples/evolve.rs) stores a ring of 64 cells in one `Maybe<u64>`. Each row displays the most significant bit first. A dot is inactive and a hash is active. The default initial state has only bit 31 active. The optional arguments specify the number of transitions and the initial state as an unsigned decimal integer. Row zero is always the initial state.

Every cell updates simultaneously using Rule 30. Its next bit is `left XOR (self OR right)`. The first and last cells are neighbors. With seed 1, both ends light up after one step. With seed 0, the ring stays dark. Neither outcome stops the simulation.

The center observer reads bit 31 (column 33). The majority observer asks whether more than 32 cells are active. Neither answer enters the update rule. There is no score, selection or target state. The finite deterministic ring eventually repeats.

The live run pauses 200 ms between rows until interrupted with Ctrl+C. Bounded runs skip the delay. Only the current state is kept in memory. Restart with the same seed to replay the same sequence.

## Light and time

```sh
cargo run --example luz -- 50 20 40 60 40 90 75 60 55 10
```

The first number is a threshold. The others are equally spaced simulated readings on a scale from 0 to 100. The observer waits for three samples. It takes one simulated photograph at the start of each run of three or more readings at or above the threshold.

| Window | On now? | On throughout? | Action |
| --- | --- | --- | --- |
| 20, 40, 60 | true | false | Wait |
| 90, 75, 60 | true | true | Photograph |
| 75, 60, 55 | true | true | Wait |

The last window overlaps the period that already triggered the photograph. Try changing 50 to 70. No camera is accessed.

## Switching and uncertainty

The project began with the question of what happens between 0 and 1 in a transistor circuit. A noisy signal near a switching threshold can cross it repeatedly. The [trace experiment](../examples/trace.rs) replays digital samples. Physical measurements would require an instrument with appropriate bandwidth.

```sh
cargo run --example trace
```

| Samples, oldest first | Mean | Observed transitions | High now? | Settled high? |
| --- | ---: | ---: | --- | --- |
| `00001111` | 0.5 | 1 | true | true |
| `11110000` | 0.5 | 1 | false | false |
| `01010101` | 0.5 | 7 | true | open |

The rule for settling requires four matching samples. Three more ones resolve the open question in the last row. A second agent could choose whether the extra evidence is worth the time and energy.

Rounding can hide uncertainty too. Both 0.4996 and 0.5004 round to 0.500 at three decimal places. The rounded number alone cannot tell us whether the original exceeded 0.500. An observer could preserve bounds or request more precision.

## Recorded intervals

```sh
cargo run --example intervals
```

The [interval example](../examples/intervals.rs) replays three published event times from AllenSDK, unit 951816951, output 21. The gaps are 389.73398 ms and 98.50017 ms. With an illustrative 200 ms cutoff, one interval qualifies. “Both” yields false and “either” yields true. This example performs arithmetic on an archived record and makes no biological inference.

## Phase and measurement

```sh
cargo run --example quantum
cargo run -q --example quantum -- qasm plus
cargo run -q --example quantum -- qasm minus
```

The first command models a single ideal qubit using real amplitudes. The other two write OpenQASM 3 for the Amazon Braket dialect to standard output. They submit no jobs.

The circuits start at `|0⟩`. One prepares `|+⟩` using H, the other prepares `|−⟩` using H followed by Z. Both assign probability 0.5 to measuring 1. A final H, with no intermediate measurement, changes those probabilities to 0 and 1 respectively. The model retains the relative sign that would be lost in a probability-only report.

A possible future comparison would vary the rotation angle and estimate outcome probabilities from repeated measurements. Electrical switching, rounding and quantum interference use distinct physical or mathematical models.

## Sources and further reading

- [Texas Instruments — Implications of Slow or Floating CMOS Inputs, section 2](https://www.ti.com/lit/an/scba004e/scba004e.pdf#page=3)
- [David Goldberg — What Every Computer Scientist Should Know About Floating-Point Arithmetic](https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html)
- [Allen Institute — EcephysSession, output 21](https://allensdk.readthedocs.io/en/latest/_static/examples/nb/ecephys_session.html)
- [IBM Quantum Learning — Quantum information](https://quantum.cloud.ibm.com/learning/en/courses/basics-of-quantum-information/single-systems/quantum-information)
- [IBM Quantum Learning — Nuclear magnetic resonance with Qiskit](https://quantum.cloud.ibm.com/learning/en/modules/quantum-mechanics/nmr-with-qiskit)

[Return to the project](../README.md)
