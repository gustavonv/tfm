"""Two agents sharing one durable sequence of interactions."""
import argparse
import json
import os
import sqlite3
import subprocess
from contextlib import closing
from pathlib import Path

import httpx
import uvicorn
from fastapi import FastAPI, HTTPException
from mcp.server.fastmcp import FastMCP
from pydantic import BaseModel, ConfigDict, Field, StrictBool
from starlette.middleware.trustedhost import TrustedHostMiddleware

ROOT = Path(__file__).resolve().parents[1]
DB = Path(os.environ.get("TFM_DB", ROOT / ".tfm/history.sqlite3"))
PAIR = ROOT / "target/debug/examples/pair"
api = FastAPI(title="TFM", version="0.3.0")
api.add_middleware(TrustedHostMiddleware, allowed_hosts=["127.0.0.1", "localhost", "testserver"])
mcp = FastMCP("TFM")


class Interaction(BaseModel):
    model_config = ConfigDict(extra="forbid", strict=True)
    expected_tick: int = Field(ge=0)
    a: bool | None = None
    b: bool | None = None


def connect():
    DB.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    db = sqlite3.connect(DB)
    # Decimal strings preserve every bit in JavaScript and SQLite.
    initial = {"tick": 0, "states": ["1", "3"], "conclusions": None}
    with db:
        db.execute("CREATE TABLE IF NOT EXISTS history(tick INTEGER PRIMARY KEY, data TEXT NOT NULL)")
        db.execute("INSERT OR IGNORE INTO history VALUES(0, ?)", (json.dumps(initial),))
    return db


@mcp.tool()
@api.get("/state")
def state() -> dict[str, object]:
    """Return the latest committed pair without advancing it."""
    with closing(connect()) as db:
        return json.loads(db.execute("SELECT data FROM history ORDER BY tick DESC LIMIT 1").fetchone()[0])


def conclude(bits, supplied, model):
    if supplied is not None:
        return supplied, "client"
    if not model:
        return bool(int(bits) & 1), "low-bit"
    response = httpx.post(
        "http://127.0.0.1:11434/api/generate",
        json={"model": model, "stream": False, "format": "json",
              "prompt": f'Is the last bit of {int(bits):064b} set? Return {{"answer": true}} or {{"answer": false}}.'},
        timeout=60, trust_env=False,
    )
    response.raise_for_status()
    answer = json.loads(response.json()["response"])["answer"]
    if type(answer) is not bool:
        raise ValueError("expected a boolean")
    return answer, "ollama:" + model


def advance(request):
    current = state()
    if current["tick"] != request.expected_tick:
        raise HTTPException(409, "Read the latest tick before advancing")
    model = os.getenv("TFM_MODEL")
    try:
        decisions = [conclude(bits, supplied, model) for bits, supplied in
                     zip(current["states"], (request.a, request.b))]
    except (httpx.HTTPError, ValueError, KeyError, TypeError) as error:
        raise HTTPException(502, "Local model failed to return a boolean") from error
    answers, sources = zip(*decisions)
    result = subprocess.run(
        [PAIR, *current["states"], *(str(x).lower() for x in answers)],
        check=True, capture_output=True, text=True, timeout=5,
    )
    updated = {"tick": current["tick"] + 1, "states": result.stdout.split(),
               "conclusions": list(answers), "sources": list(sources)}
    # Competing clients can compute concurrently. Only one can commit this tick.
    with closing(connect()) as db, db:
        try:
            db.execute("INSERT INTO history VALUES(?, ?)", (updated["tick"], json.dumps(updated)))
        except sqlite3.IntegrityError as error:
            raise HTTPException(409, "Tick already committed") from error
    return updated


@api.post("/step")
def step(request: Interaction) -> dict[str, object]:
    """Commit one interaction using the tick returned by GET /state."""
    return advance(request)


@mcp.tool(name="step")
def mcp_step(expected_tick: int, a: StrictBool | None = None, b: StrictBool | None = None) -> dict[str, object]:
    """Advance both agents once. Omit either conclusion to use its configured observer."""
    return advance(Interaction(expected_tick=expected_tick, a=a, b=b))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["http", "mcp", "state", "step"])
    mode = parser.parse_args().mode
    if mode == "http":
        uvicorn.run(api, host="127.0.0.1", port=8030)
    elif mode == "mcp":
        mcp.run(transport="stdio")
    elif mode == "state":
        print(json.dumps(state()))
    else:
        print(json.dumps(advance(Interaction(expected_tick=state()["tick"]))))
