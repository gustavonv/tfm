# Two agents with persistent feedback

Can the same question produce a different answer because of a previous answer?
Start two rings at 1 and 3. Each default observer asks whether its own least
significant bit is set. Both initially answer true. On the second interaction
A answers false and B answers true. Compare with a fresh run in which A's
first answer is forced to false. Its next answer changes to true.

The [Rust transition](../examples/pair.rs) applies Rule 30 to both old rings.
A true answer flips bit 0 in the answering ring and bit 32 in its peer after
Rule 30. False leaves those positions unchanged. Both agents use the same
snapshot. This is a fixed feedback rule without a score or training step.
The read-only observers in the original evolve example remain unchanged.

## Reproduce the experiment

Use stable Rust and Python 3.12 on macOS or Linux, from the repository root.
The optional host expects the default Cargo target directory. Rebuild the
example after changing the Rust code.

```sh
cargo build --locked --example pair
python3.12 -m venv .venv
.venv/bin/python -m pip install -r agents/requirements.txt
.venv/bin/python -m unittest discover -s agents
.venv/bin/python agents/server.py step
.venv/bin/python agents/server.py step
.venv/bin/python agents/server.py state
```

Each step commits one row containing both new states, the answers used to
produce them and their sources. States are decimal strings to preserve all
64 bits. The host reopens the latest row on restart. History grows by one
row per successful step. Set TFM_DB to a new absolute file path for a separate
experiment. The default .tfm/history.sqlite3 is ignored by Git. Keep custom
databases outside the checkout. GitHub distributes the code, not live memory.

## HTTP and OpenAPI

Start the service in a separate terminal with an unused database.

```sh
TFM_DB="$PWD/.tfm/comparison.sqlite3" .venv/bin/python agents/server.py http
```

Read the current tick before each write. On a fresh database, try the
counterfactual first answer and then let both observers answer automatically.

```sh
curl http://127.0.0.1:8030/state
curl -H 'Content-Type: application/json' -d '{"expected_tick":0,"a":false}' http://127.0.0.1:8030/step
curl -H 'Content-Type: application/json' -d '{"expected_tick":1}' http://127.0.0.1:8030/step
```

The schema is at /openapi.json and interactive documentation at /docs.
An outdated tick returns HTTP 409. Read again before deciding whether to
retry. Only one write can commit for a given tick. The API binds to loopback
and has no authentication. Keep it on a trusted host. Stop with Ctrl+C.

## MCP over standard input and output

Configure a trusted MCP client with the following server entry, replacing
both paths. Use the same absolute TFM_DB in both processes to share a custom
history. The default database is resolved relative to the repository.

```json
{
  "mcpServers": {
    "tfm": {
      "command": "/absolute/path/tfm/.venv/bin/python",
      "args": ["/absolute/path/tfm/agents/server.py", "mcp"]
    }
  }
}
```

Call state with an empty object, then step with the returned expected tick,
for example `{"expected_tick":0,"b":false}`. Each step advances both agents.
A client may supply either or both boolean conclusions. Omitted values use
the configured observer. The two agents share a host and a transaction.
There is no cross-machine replication or automatic peer discovery.

## Optional Ollama observer

Set TFM_MODEL to the name of a model already installed on your local Ollama
server before starting the host. For example, if llama3.2 is installed, run
`TFM_MODEL=llama3.2 .venv/bin/python agents/server.py step`.

Each unspecified answer sends that ring's 64 bits and a fixed question to
127.0.0.1:11434/api/generate. The host accepts a JSON boolean in the answer
field. Invalid output or connection failure aborts the step without a partial
write. A valid answer can still be wrong. The stored answers allow replay
using explicit inputs. Automated tests simulate model responses.
