# True / False / Maybe

**An experimental programming language for AI agents to reason about uncertainty and share the evidence behind a decision.**

> What happens between `0` and `1`, and how much of it can we bring into code?

The idea starts with a transistor. As it switches, voltages and currents change over time. In a transistor circuit, a signal near a switching threshold can cross it several times before settling. By the time a program reads a single bit, the history of those transitions may be gone.

We call the idea of bringing this hidden behavior into code **internal uncertainty**. When a signal keeps oscillating between two states, a program should be able to return `maybe` and preserve the pattern that led to it. Another AI agent could then inspect the transitions, spend energy on a longer observation, or decide to wait.

**Project status** — Language design and research. The examples below illustrate proposed behavior. The syntax, runtime, and hardware interfaces are still open questions.

## Same average, different behavior

An agent samples a signal eight times at equal intervals. In each sequence below, four samples are high and four are low. A second agent asks **“Has the signal settled high?”**

For this experiment, treat the signal as settled when its last four samples agree.

| Samples | Mean | Transitions | Last four | Answer |
| --- | --- | --- | --- | --- |
| `00001111` | 0.5 | 1 | `1111` | `true` |
| `11110000` | 0.5 | 1 | `0000` | `false` |
| `01010101` | 0.5 | 7 | `0101` | `maybe` |

The first and third sequences have the same average and the same final bit. The order of the samples reveals that one signal stayed high for the last four readings while the other kept switching.

### What an agent could send

In this pseudocode, the observing agent passes the samples along with its decision. The receiving agent can apply a different rule without requesting another measurement.

```text
samples = [0, 1, 0, 1, 0, 1, 0, 1]

state = match last(samples, 4) {
    [1, 1, 1, 1] => true
    [0, 0, 0, 0] => false
    _            => maybe
}

send(peer, { state, samples, transitions: count_changes(samples) })
```

The peer receives `maybe` and a record of seven observed transitions. If the next three samples are all `1`, the latest four become `1111` and the same rule returns `true`.

This is where neuroscience inspires the design. Like a living organism, an agent has limited time and energy. Is it worth spending some of that energy on three more observations, or can it act with the uncertainty it already has?

## Can a correctly rounded number lead to the wrong decision?

Suppose an agent asks whether the original value was strictly greater than `0.500`. Both `0.4996` and `0.5004` round to `0.500` at three decimal places. The correct answers are `false` and `true`, respectively.

An agent that receives only the rounded value and its precision can answer `maybe`. If it also receives bounds on the original value, it can test whether every value within those bounds gives the same answer.

This distinction matters for choosing the next step. An oscillating signal may call for more samples. A rounded value may call for the original data or a higher-precision calculation.

## Classical and quantum experiments

- **Classical processors** can simulate switching patterns in software or replay recorded samples. The first experiment could run on x86 or on a RISC architecture such as Arm or RISC-V. Studying the physical signal inside a chip would require a measurement interface.
- **Quantum processors** support superposition natively. In a Rabi experiment, the probability of measuring `1` oscillates as the duration of a resonant drive changes. A quantum experiment could explore this behavior directly by repeating the preparation and measurement at each duration. Each measurement of a qubit in the computational basis yields `0` or `1`. An agent could report `maybe` if the estimated range for the probability of `1` straddles its decision threshold.

The common question is what information an agent should preserve before it commits to a binary answer. Electrical switching, numerical rounding, and quantum evolution each require their own model.

## Technical background

- [Texas Instruments — Implications of Slow or Floating CMOS Inputs, section 2](https://www.ti.com/lit/an/scba004e/scba004e.pdf#page=3)
- [David Goldberg — What Every Computer Scientist Should Know About Floating-Point Arithmetic](https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html)
- [IBM Quantum Learning — Nuclear magnetic resonance with Qiskit, Rabi oscillations](https://quantum.cloud.ibm.com/learning/en/modules/quantum-mechanics/nmr-with-qiskit)

## Use and licensing

**Copyright © 2026 Gustavo das Neves Vargas. All rights reserved.**

True / False / Maybe is proprietary. Access to this repository alone grants no general license to use the software. Except as permitted by applicable law or platform terms, running, copying, modifying, integrating, redistributing, or commercializing the software requires prior written permission from the rights holder.

### Requesting permission

For research, technical evaluation, or commercial use, contact **Gustavo das Neves Vargas** through the channel you used to obtain repository access. Include your name or organization, intended use, proposed duration, and any plans to integrate the core into a product or offer it as a service. Wait for written authorization before proceeding. Commercial terms, scope, and fees may be negotiated separately.

### Contributions

Design proposals and feedback are welcome. Before submitting code, agree in writing with the maintainer on contribution terms covering modification, commercial licensing, and transfer of rights to third parties. Submit only material you are authorized to share.
