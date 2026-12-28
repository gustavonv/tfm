import os
import sys
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from threading import Barrier
from unittest.mock import patch

import httpx
from fastapi.testclient import TestClient
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

import server


class AgentTests(unittest.IsolatedAsyncioTestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        path = Path(directory.name) / "test.db"
        self.enterContext(patch.object(server, "DB", path))
        self.enterContext(patch.dict(os.environ, TFM_DB=str(path), TFM_MODEL=""))
        self.client = self.enterContext(TestClient(server.api))

    def test_same_question_after_different_feedback(self):
        for initial, expected in [(True, False), (False, True)]:
            with patch.object(server, "DB", server.DB.with_name(f"{initial}.db")):
                server.advance(server.Interaction(expected_tick=0, a=initial))
                row = server.advance(server.Interaction(expected_tick=1))
                self.assertEqual(row["conclusions"], [expected, True])

    def test_model_failure_is_atomic(self):
        with patch.dict(os.environ, TFM_MODEL="fixture"), patch("server.httpx.post") as post:
            post.return_value.json.return_value = {"response": '{"answer":"false"}'}
            self.assertEqual(self.client.post("/step", json={"expected_tick": 0}).status_code, 502)
            self.assertEqual(server.state()["tick"], 0)
            post.return_value.json.return_value = {"response": '{"answer":false}'}
            row = self.client.post("/step", json={"expected_tick": 0}).json()
            self.assertEqual(row["conclusions"], [False, False])
            self.assertEqual(row["sources"], ["ollama:fixture"] * 2)

    def test_concurrent_steps(self):
        barrier = Barrier(2)
        run = server.subprocess.run

        def synchronized(*args, **kwargs):
            barrier.wait(timeout=5)
            return run(*args, **kwargs)

        def submit(_):
            return self.client.post("/step", json={"expected_tick": 0}).status_code

        server.state()
        with patch("server.subprocess.run", synchronized), ThreadPoolExecutor(2) as pool:
            self.assertEqual(sorted(pool.map(submit, range(2))), [200, 409])
        self.assertEqual(server.state()["tick"], 1)

    async def test_http_and_mcp_share_history(self):
        params = StdioServerParameters(command=sys.executable, args=[server.__file__, "mcp"],
                                       env={"TFM_DB": str(server.DB)})
        first = self.client.post("/step", json={"expected_tick": 0}).json()
        self.assertEqual(first["conclusions"], [True, True])
        async with stdio_client(params) as streams, ClientSession(*streams) as session:
            await session.initialize()
            observed = await session.call_tool("state", {})
            self.assertEqual(observed.structuredContent, first)
            result = await session.call_tool("step", {"expected_tick": 1, "a": True})
            self.assertFalse(result.isError)
        self.assertEqual(self.client.get("/state").json(), result.structuredContent)
        self.assertEqual(result.structuredContent["sources"], ["client", "low-bit"])
        self.assertEqual(self.client.post("/step", json={"expected_tick": 1}).status_code, 409)
        self.assertEqual(self.client.post("/step", json={"expected_tick": 2, "a": "false"}).status_code, 422)
