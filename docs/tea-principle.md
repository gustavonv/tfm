# The Tea Principle

> O chá continua sendo apenas chá. 🍵

The person preparing tea may be following a ritual. The leaves have no instructions about the ritual. Water meets leaves, something changes, and the same leaves will behave differently the next time.

That observation motivates the central design choice in True / False / Maybe. A programmer supplies initial conditions and rules of interaction. The core leaves the question of purpose open. Even the ambition to study consciousness belongs to the researcher.

## What the program can express

| Concept | In the Rust prototype | In the tea example |
| --- | --- | --- |
| Possibility | `Maybe<S>` retains a model's current state | Units still available in the leaves |
| Interaction | `interact` applies a transition | Water removes some of those units |
| Observation | `observe` evaluates a predicate | Does the cup contain at least 30 units? |
| Evidence | `evidence` borrows the underlying data | The amount in the cup |
| Outcome | A Boolean answers the stated question | The second cup answers `false` at 30 and `true` at 15 |

The leaves can change without any observer. The model needs no `exists` flag or target flavor. Its history can survive as a change to its current state. Another model, such as the light experiment, can keep an explicit window of readings instead.

## When a question stays open

The early TFM experiment used a third label for mixed evidence. The current model keeps the evidence in a `Maybe` so an observer can ask more than one question. Consider a signal ending in `0101`.

- “Is the latest sample high?” has the answer `true`.
- “Were all four samples high?” has the answer `false`.
- “Which stable level has the signal reached?” stays open under a rule requiring four matching readings.

The [trace example](../examples/trace.rs) expresses that last case with `None` in a local decision policy. The next sample can arrive without any policy being invoked. A program with too few samples can also postpone the question, as the [light example](../examples/luz.rs) does.

## Limits and open questions

The current Rust API lends the state to an observer through a shared reference. The examples use plain values and pure predicates. Models where a measurement changes the system should represent the measurement as an interaction.

We can test whether observers preserve evidence, how much a model remembers and which transitions conserve quantities. Those tests leave larger questions about intelligence and subjective experience open.

### Next experiment

Give two observers the same three light readings. Let the first transmit only its answer. Then let it transmit the readings, their order and the threshold it used. Measure how often the second observer can answer a different question in each case.

[Return to the project](../README.md)
