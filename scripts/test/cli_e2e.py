#!/usr/bin/env python3
"""Real compiled euv-agent-cli binary end-to-end verification suite.

Spawns the real compiled `euv-agent-cli` binary against isolated temporary
`--config-dir` and `--workspace` directories plus deterministic local loopback
mock OpenAI SSE HTTP servers and a real two-process peer bridge host daemon.
"""

from __future__ import annotations

from collections import deque
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import queue
import re
import signal
import subprocess
import tempfile
import threading
import time
import tomllib
import unittest
from typing import Any
from urllib.parse import parse_qsl, urlencode, urlsplit, urlunsplit


REPO_ROOT = Path(__file__).resolve().parents[2]
_RESOLVED_CLI_BIN: Path | None = None


def resolve_cli_binary() -> Path:
    """Resolve `EUV_AGENT_CLI_BIN` or build `euv-agent-cli` once with `--profile fast`."""
    global _RESOLVED_CLI_BIN
    if _RESOLVED_CLI_BIN is not None and _RESOLVED_CLI_BIN.is_file():
        return _RESOLVED_CLI_BIN

    env_override = os.environ.get("EUV_AGENT_CLI_BIN", "").strip()
    if env_override:
        candidate = Path(env_override).expanduser().resolve()
        if candidate.is_file() and os.access(candidate, os.X_OK):
            _RESOLVED_CLI_BIN = candidate
            return candidate
        raise RuntimeError(f"EUV_AGENT_CLI_BIN is set but not executable: {candidate}")

    exe_name = "euv-agent-cli.exe" if os.name == "nt" else "euv-agent-cli"
    target_root = Path(os.environ.get("CARGO_TARGET_DIR", str(REPO_ROOT / "target")))
    if not target_root.is_absolute():
        target_root = REPO_ROOT / target_root
    build_env = os.environ.copy()
    build_env["CARGO_INCREMENTAL"] = "0"
    proc = subprocess.run(
        [
            "cargo",
            "build",
            "--profile",
            "fast",
            "-p",
            "euv-agent-cli",
            "--bin",
            "euv-agent-cli",
        ],
        cwd=REPO_ROOT,
        env=build_env,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        timeout=300,
        check=False,
    )
    if proc.returncode != 0:
        raise RuntimeError(
            f"failed to build euv-agent-cli (exit {proc.returncode}):\n{proc.stdout}"
        )
    built = target_root / "fast" / exe_name
    if not built.is_file():
        raise RuntimeError(f"euv-agent-cli build succeeded but binary missing at {built}")
    _RESOLVED_CLI_BIN = built
    return built


def workspace_version() -> str:
    with (REPO_ROOT / "Cargo.toml").open("rb") as fh:
        data = tomllib.load(fh)
    return str(data["workspace"]["package"]["version"])


def make_sse_text_chunks(reply_id: str, parts: list[str]) -> list[str]:
    frames: list[str] = []
    for idx, piece in enumerate(parts):
        delta: dict[str, Any] = {"content": piece}
        if idx == 0:
            delta["role"] = "assistant"
        is_last = idx == len(parts) - 1
        payload: dict[str, Any] = {
            "id": reply_id,
            "choices": [
                {
                    "index": 0,
                    "delta": delta,
                    "finish_reason": "stop" if is_last else None,
                }
            ],
        }
        if is_last:
            payload["usage"] = {"prompt_tokens": 12, "completion_tokens": 6}
        frames.append(f"data: {json.dumps(payload)}\n\n")
    frames.append("data: [DONE]\n\n")
    return frames


def make_sse_tool_call_chunks(
    reply_id: str, call_id: str, tool_name: str, arguments: dict[str, Any]
) -> list[str]:
    first = {
        "id": reply_id,
        "choices": [
            {
                "index": 0,
                "delta": {
                    "role": "assistant",
                    "tool_calls": [
                        {
                            "index": 0,
                            "id": call_id,
                            "type": "function",
                            "function": {
                                "name": tool_name,
                                "arguments": json.dumps(arguments),
                            },
                        }
                    ],
                },
                "finish_reason": None,
            }
        ],
    }
    finish = {
        "id": reply_id,
        "choices": [
            {
                "index": 0,
                "delta": {},
                "finish_reason": "tool_calls",
            }
        ],
    }
    return [
        f"data: {json.dumps(first)}\n\n",
        f"data: {json.dumps(finish)}\n\n",
        "data: [DONE]\n\n",
    ]


class MockOpenAISseServer:
    """Deterministic local loopback OpenAI Chat Completions SSE server."""

    def __init__(self, responses: list[list[str]]) -> None:
        self._lock = threading.Lock()
        self._queue: deque[list[str]] = deque(responses)
        self.requests: list[dict[str, Any]] = []
        outer = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, format: str, *args: Any) -> None:
                return

            def do_POST(self) -> None:
                length = int(self.headers.get("Content-Length", "0") or "0")
                raw_body = self.rfile.read(length) if length > 0 else b""
                try:
                    parsed_body: Any = json.loads(raw_body.decode("utf-8", "replace"))
                except json.JSONDecodeError:
                    parsed_body = raw_body.decode("utf-8", "replace")
                with outer._lock:
                    outer.requests.append(
                        {
                            "path": self.path,
                            "headers": dict(self.headers.items()),
                            "body": parsed_body,
                        }
                    )
                    chunks = outer._queue.popleft() if outer._queue else None

                if chunks is None:
                    err = b'{"error":{"message":"unexpected extra request"}}\n'
                    self.send_response(500)
                    self.send_header("Content-Type", "application/json")
                    self.send_header("Content-Length", str(len(err)))
                    self.send_header("Connection", "close")
                    self.end_headers()
                    self.wfile.write(err)
                    self.wfile.flush()
                    return

                self.send_response(200)
                self.send_header("Content-Type", "text/event-stream")
                self.send_header("Cache-Control", "no-cache")
                self.send_header("Connection", "close")
                self.end_headers()
                for frame in chunks:
                    self.wfile.write(frame.encode("utf-8"))
                    self.wfile.flush()
                    time.sleep(0.002)

        self._server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self._server.daemon_threads = True
        self._thread = threading.Thread(target=self._server.serve_forever, daemon=True)
        self._thread.start()

    @property
    def base_url(self) -> str:
        host, port = self._server.server_address[:2]
        return f"http://{host}:{port}/v1"

    def close(self) -> None:
        self._server.shutdown()
        self._server.server_close()
        self._thread.join(timeout=5)


class CliBinaryE2ETests(unittest.TestCase):
    cli_bin: Path
    version: str

    @classmethod
    def setUpClass(cls) -> None:
        cls.cli_bin = resolve_cli_binary()
        cls.version = workspace_version()

    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="euv-agent-cli-e2e-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.home_dir = self.root / "home"
        self.cfg_dir = self.root / "config"
        self.ws_dir = self.root / "workspace"
        for directory in (self.home_dir, self.cfg_dir, self.ws_dir):
            directory.mkdir(parents=True, exist_ok=True)

    def _clean_env(self) -> dict[str, str]:
        env = os.environ.copy()
        for proxy_key in (
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "http_proxy",
            "https_proxy",
            "all_proxy",
        ):
            env.pop(proxy_key, None)
        env["NO_PROXY"] = "127.0.0.1,localhost"
        env["no_proxy"] = "127.0.0.1,localhost"
        env["HOME"] = str(self.home_dir)
        env["USERPROFILE"] = str(self.home_dir)
        env["EUV_AGENT_HOME"] = str(self.cfg_dir)
        env["XDG_CONFIG_HOME"] = str(self.home_dir / ".config")
        env["XDG_DATA_HOME"] = str(self.home_dir / ".local" / "share")
        env["XDG_CACHE_HOME"] = str(self.home_dir / ".cache")
        env["NO_COLOR"] = "1"
        return env

    def _run_cli(
        self,
        args: list[str],
        *,
        cfg_dir: Path | None = None,
        ws_dir: Path | None = None,
        stdin_text: str | None = None,
        include_paths: bool = True,
        timeout: float = 30.0,
    ) -> subprocess.CompletedProcess[str]:
        cmd = [str(self.cli_bin), *args]
        if include_paths:
            cmd.extend(
                [
                    "--config-dir",
                    str(cfg_dir or self.cfg_dir),
                    "--workspace",
                    str(ws_dir or self.ws_dir),
                ]
            )
        return subprocess.run(
            cmd,
            cwd=ws_dir or self.ws_dir,
            env=self._clean_env(),
            input=stdin_text,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            timeout=timeout,
            check=False,
        )

    def _add_mock_model(
        self,
        base_url: str,
        *,
        model_id: str = "gpt-e2e-mock",
        api_key: str = "sk-e2e-mock-secret-42",
        cfg_dir: Path | None = None,
        ws_dir: Path | None = None,
    ) -> dict[str, Any]:
        proc = self._run_cli(
            [
                "models",
                "add",
                base_url,
                model_id,
                api_key,
                "--wire-api",
                "openai_chat",
                "--json",
            ],
            cfg_dir=cfg_dir,
            ws_dir=ws_dir,
        )
        self.assertEqual(proc.returncode, 0, f"models add failed: {proc.stderr}\n{proc.stdout}")
        self.assertNotIn(api_key, proc.stdout)
        self.assertNotIn(api_key, proc.stderr)
        return json.loads(proc.stdout)

    def test_01_version_help_invalid_flag_and_status_json_schema(self) -> None:
        ver = self._run_cli(["--version"], include_paths=False)
        self.assertEqual(ver.returncode, 0, ver.stderr)
        self.assertIn("euv-agent-cli", ver.stdout)
        self.assertIn(self.version, ver.stdout)

        hlp = self._run_cli(["--help"], include_paths=False)
        self.assertEqual(hlp.returncode, 0, hlp.stderr)
        for section in ("USAGE:", "COMMANDS:", "GLOBAL FLAGS:", "EXIT CODES:"):
            self.assertIn(section, hlp.stdout)

        bad = self._run_cli(["--totally-invalid-cli-flag"], include_paths=False)
        self.assertEqual(bad.returncode, 2, f"expected exit 2, got {bad.returncode}: {bad.stderr}")
        self.assertIn("error:", bad.stderr)

        status = self._run_cli(["status", "--json"])
        self.assertEqual(status.returncode, 0, status.stderr)
        payload = json.loads(status.stdout)
        required_keys = {
            "active_thread_id",
            "active_thread_title",
            "thread_count",
            "workspace_path",
            "permission_mode",
            "sandbox_mode",
            "chat_execution_mode",
            "active_model_profile_id",
            "active_model_id",
            "active_model_source",
            "execution_target",
            "paired_peer_count",
            "local_host_running",
            "is_running",
            "pending_approval_count",
            "enabled_plugins_count",
        }
        self.assertTrue(
            required_keys.issubset(payload.keys()),
            f"missing status keys: {required_keys - set(payload.keys())}",
        )
        self.assertEqual(payload["workspace_path"], str(self.ws_dir))
        self.assertGreaterEqual(int(payload["thread_count"]), 1)
        self.assertGreater(int(payload["enabled_plugins_count"]), 0)

    def test_02_models_threads_sandbox_plugins_mcp_disk_persistence(self) -> None:
        secret = "sk-disk-persist-secret-never-leak-31415"
        added = self._add_mock_model(
            "http://127.0.0.1:18123/v1",
            model_id="gpt-persist-check",
            api_key=secret,
        )
        self.assertTrue(added["ok"])
        profile_id = added["profile_id"]
        self.assertTrue((self.cfg_dir / "config.json").is_file())
        self.assertTrue((self.cfg_dir / "secrets.json").is_file())
        config_raw = (self.cfg_dir / "config.json").read_text(encoding="utf-8")
        self.assertNotIn(secret, config_raw)

        listed = self._run_cli(["models", "list", "--json"])
        self.assertEqual(listed.returncode, 0, listed.stderr)
        self.assertNotIn(secret, listed.stdout)
        listed_json = json.loads(listed.stdout)
        self.assertEqual(len(listed_json["local_models"]), 1)
        self.assertEqual(listed_json["local_models"][0]["profile_id"], profile_id)
        self.assertEqual(listed_json["local_models"][0]["model_id"], "gpt-persist-check")

        used = self._run_cli(["models", "use", profile_id, "--json"])
        self.assertEqual(used.returncode, 0, used.stderr)
        self.assertEqual(json.loads(used.stdout)["profile_id"], profile_id)

        removed = self._run_cli(["models", "remove", profile_id, "--json"])
        self.assertEqual(removed.returncode, 0, removed.stderr)
        self.assertTrue(json.loads(removed.stdout)["ok"])
        listed_after = json.loads(self._run_cli(["models", "list", "--json"]).stdout)
        self.assertEqual(listed_after["local_models"], [])

        created = self._run_cli(["threads", "new", "Persisted CLI Thread", "--json"])
        self.assertEqual(created.returncode, 0, created.stderr)
        tid = json.loads(created.stdout)["thread_id"]
        self.assertTrue((self.cfg_dir / "threads.json").is_file())

        tlist = json.loads(self._run_cli(["threads", "list", "--json"]).stdout)
        self.assertIn(tid, [item["id"] for item in tlist["threads"]])

        shown = self._run_cli(["threads", "show", tid, "--json"])
        self.assertEqual(shown.returncode, 0, shown.stderr)
        self.assertEqual(json.loads(shown.stdout)["title"], "Persisted CLI Thread")

        exported_md = self._run_cli(["threads", "export", tid, "--format", "markdown"])
        self.assertEqual(exported_md.returncode, 0, exported_md.stderr)
        self.assertIn("Persisted CLI Thread", exported_md.stdout)
        self.assertNotIn(secret, exported_md.stdout)

        deleted = self._run_cli(["threads", "delete", tid, "--json"])
        self.assertEqual(deleted.returncode, 0, deleted.stderr)
        tlist_after = json.loads(self._run_cli(["threads", "list", "--json"]).stdout)
        self.assertNotIn(tid, [item["id"] for item in tlist_after["threads"]])

        sb_before = json.loads(self._run_cli(["sandbox", "status", "--json"]).stdout)
        self.assertEqual(sb_before["policy"]["mode"], "WorkspaceWrite")

        sb_set = self._run_cli(["sandbox", "set", "read_only", "--json"])
        self.assertEqual(sb_set.returncode, 0, sb_set.stderr)
        self.assertEqual(json.loads(sb_set.stdout)["mode"], "read_only")

        # Verify persisted sandbox preference on disk (inside config.json preferences)
        config_data = json.loads((self.cfg_dir / "config.json").read_text(encoding="utf-8"))
        self.assertEqual(config_data["preferences"]["sandbox_mode"], "read_only")
        sb_after = json.loads(self._run_cli(["sandbox", "status", "--json"]).stdout)
        self.assertEqual(sb_after["policy"]["mode"], "ReadOnly")

        plugins_proc = self._run_cli(["plugins", "list", "--json"])
        self.assertEqual(plugins_proc.returncode, 0, plugins_proc.stderr)
        plugins_list = json.loads(plugins_proc.stdout)["plugins"]
        self.assertGreater(len(plugins_list), 0)
        optional_plugin = next(p["id"] for p in plugins_list if not p["locked"])
        self.assertEqual(
            self._run_cli(["plugins", "disable", optional_plugin, "--json"]).returncode, 0
        )
        self.assertEqual(
            self._run_cli(["plugins", "enable", optional_plugin, "--json"]).returncode, 0
        )

        (self.ws_dir / ".mcp.json").write_text(
            json.dumps({"mcpServers": {"e2e-mcp": {"command": "echo", "args": ["ok"]}}}),
            encoding="utf-8",
        )
        mcp_proc = self._run_cli(["mcp", "status", "--json"])
        self.assertEqual(mcp_proc.returncode, 0, mcp_proc.stderr)
        mcp_json = json.loads(mcp_proc.stdout)
        self.assertGreaterEqual(mcp_json["count"], 1)
        self.assertIn("e2e-mcp", mcp_proc.stdout)

    def test_03_one_shot_run_json_continue_persistence_and_stream_json_stdin(self) -> None:
        server = MockOpenAISseServer(
            [
                make_sse_text_chunks("r1", ["Hello ", "world from JSON!"]),
                make_sse_text_chunks("r2", ["Continued ", "same thread!"]),
                make_sse_text_chunks("r3", ["Streamed ", "NDJSON via stdin!"]),
            ]
        )
        self.addCleanup(server.close)
        self._add_mock_model(server.base_url)

        run1 = self._run_cli(["run", "hello", "--json"])
        self.assertEqual(run1.returncode, 0, f"run1 err: {run1.stderr}\n{run1.stdout}")
        json1 = json.loads(run1.stdout)
        self.assertTrue(json1["ok"])
        self.assertIn("Hello world from JSON!", json1["content"])
        thread_id = json1["thread_id"]
        self.assertTrue(thread_id)
        self.assertTrue((self.cfg_dir / "threads.json").is_file())

        run2 = self._run_cli(["run", "follow up check", "--continue", "--json"])
        self.assertEqual(run2.returncode, 0, f"run2 err: {run2.stderr}\n{run2.stdout}")
        json2 = json.loads(run2.stdout)
        self.assertTrue(json2["ok"])
        self.assertEqual(json2["thread_id"], thread_id)
        self.assertIn("Continued same thread!", json2["content"])

        # Confirm persisted turn 1 message was included in turn 2 upstream payload
        self.assertGreaterEqual(len(server.requests), 2)
        second_body_text = json.dumps(server.requests[1]["body"])
        self.assertIn("hello", second_body_text)
        self.assertIn("Hello world from JSON!", second_body_text)

        run3 = self._run_cli(
            ["--stream-json", "-p", "-"],
            stdin_text="Piped prompt over stdin",
        )
        self.assertEqual(run3.returncode, 0, f"run3 err: {run3.stderr}\n{run3.stdout}")
        lines = [line for line in run3.stdout.splitlines() if line.strip()]
        self.assertGreaterEqual(len(lines), 3)
        frames = [json.loads(line) for line in lines]
        frame_types = {frame.get("type") for frame in frames}
        self.assertIn("turn_started", frame_types)
        self.assertIn("text_delta", frame_types)
        self.assertIn("turn_completed", frame_types)
        completed = [f for f in frames if f.get("type") == "turn_completed"]
        self.assertTrue(
            any("Streamed NDJSON via stdin!" in str(f.get("assistant_markdown", "")) for f in completed)
        )
        self.assertEqual(len(server.requests), 3)

    def test_04_interactive_repl_chat_slash_commands(self) -> None:
        repl = self._run_cli(
            ["chat", "--no-color"],
            stdin_text="/status\n/yolo\n/mode plan\n/new\n/exit\n",
        )
        self.assertEqual(repl.returncode, 0, f"repl err: {repl.stderr}\n{repl.stdout}")
        self.assertIn("Workspace:", repl.stdout)
        self.assertRegex(repl.stdout, r"(?i)yolo")
        self.assertRegex(repl.stdout, r"(?i)plan")
        self.assertTrue((self.cfg_dir / "threads.json").is_file())

        tlist = json.loads(self._run_cli(["threads", "list", "--json"]).stdout)
        self.assertGreaterEqual(len(tlist["threads"]), 2)

    def test_05_tool_call_approval_non_interactive_interactive_and_yolo(self) -> None:
        blocked_marker = self.ws_dir / "nonint_cmd.txt"
        approved_marker = self.ws_dir / "approved_cmd.txt"
        yolo_marker = self.ws_dir / "yolo_cmd.txt"

        server = MockOpenAISseServer(
            [
                make_sse_tool_call_chunks(
                    "ap-nonint-1",
                    "call_nonint",
                    "run_command",
                    {"command": f"printf blocked > {blocked_marker.name}"},
                ),
                make_sse_tool_call_chunks(
                    "ap-int-1",
                    "call_int",
                    "run_command",
                    {"command": f"printf approved-ok > {approved_marker.name}"},
                ),
                make_sse_text_chunks("ap-int-2", ["Interactive approval succeeded."]),
                make_sse_tool_call_chunks(
                    "ap-yolo-1",
                    "call_yolo",
                    "run_command",
                    {"command": f"printf yolo-ok > {yolo_marker.name}"},
                ),
                make_sse_text_chunks("ap-yolo-2", ["YOLO auto-approval succeeded."]),
            ]
        )
        self.addCleanup(server.close)
        self._add_mock_model(server.base_url)

        # 1. --non-interactive exits with code 3 on approval-gated run_command
        nonint = self._run_cli(
            ["--mode", "ask", "--non-interactive", "--json", "run", "Run blocked shell command"]
        )
        self.assertEqual(
            nonint.returncode,
            3,
            f"expected exit 3, got {nonint.returncode}\nstdout={nonint.stdout}\nstderr={nonint.stderr}",
        )
        nonint_json = json.loads(nonint.stdout)
        self.assertTrue(nonint_json["awaiting_approval"])
        self.assertGreaterEqual(len(nonint_json.get("pending_approvals", [])), 1)
        self.assertFalse(blocked_marker.exists())

        # 2. Interactive stdin "a\n" approves run_command and resumes to exit 0
        approved = self._run_cli(
            ["--mode", "ask", "--new", "--no-color", "run", "Run approved shell command"],
            stdin_text="a\n",
        )
        self.assertEqual(
            approved.returncode,
            0,
            f"expected exit 0 after approval, got {approved.returncode}\nstdout={approved.stdout}\nstderr={approved.stderr}",
        )
        self.assertIn("Interactive approval succeeded.", approved.stdout)
        self.assertTrue(approved_marker.is_file(), "approved run_command did not execute")
        self.assertEqual(approved_marker.read_text(encoding="utf-8"), "approved-ok")

        # 3. --yolo auto-approves run_command with zero stdin to exit 0
        yolo = self._run_cli(
            ["--yolo", "--new", "--json", "run", "Run yolo shell command"],
            stdin_text="",
        )
        self.assertEqual(
            yolo.returncode,
            0,
            f"expected exit 0 under --yolo, got {yolo.returncode}\nstdout={yolo.stdout}\nstderr={yolo.stderr}",
        )
        yolo_json = json.loads(yolo.stdout)
        self.assertTrue(yolo_json["ok"])
        self.assertIn("YOLO auto-approval succeeded.", yolo_json["content"])
        self.assertTrue(yolo_marker.is_file(), "yolo run_command did not execute")
        self.assertEqual(yolo_marker.read_text(encoding="utf-8"), "yolo-ok")

    def test_06_two_process_host_qr_peers_pair_categorized_models_and_signal_shutdown(self) -> None:
        host_cfg = self.root / "host-cfg"
        host_ws = self.root / "host-ws"
        client_cfg = self.root / "client-cfg"
        client_ws = self.root / "client-ws"
        for directory in (host_cfg, host_ws, client_cfg, client_ws):
            directory.mkdir(parents=True, exist_ok=True)

        host_secret = "sk-host-e2e-secret-never-leak-777"
        client_secret = "sk-client-e2e-secret-never-leak-888"
        pair_token = "pair-e2e-secret-token-999"

        self._add_mock_model(
            "http://127.0.0.1:19991/v1",
            model_id="gpt-5-host-remote",
            api_key=host_secret,
            cfg_dir=host_cfg,
            ws_dir=host_ws,
        )
        self._add_mock_model(
            "http://127.0.0.1:19992/v1",
            model_id="claude-client-local",
            api_key=client_secret,
            cfg_dir=client_cfg,
            ws_dir=client_ws,
        )

        host_cmd = [
            str(self.cli_bin),
            "host",
            "--bind",
            "127.0.0.1:0",
            "--token",
            pair_token,
            "--qr",
            "--no-color",
            "--config-dir",
            str(host_cfg),
            "--workspace",
            str(host_ws),
        ]
        host_proc = subprocess.Popen(
            host_cmd,
            cwd=host_ws,
            env=self._clean_env(),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )

        def cleanup_host() -> None:
            if host_proc.poll() is None:
                host_proc.terminate()
                try:
                    host_proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    host_proc.kill()
                    host_proc.wait(timeout=5)
            for stream in (host_proc.stdout, host_proc.stderr):
                if stream is not None:
                    stream.close()

        self.addCleanup(cleanup_host)

        out_queue: queue.Queue[str] = queue.Queue()

        def pump_stdout() -> None:
            assert host_proc.stdout is not None
            for line in host_proc.stdout:
                out_queue.put(line)

        reader = threading.Thread(target=pump_stdout, daemon=True)
        reader.start()

        captured_lines: list[str] = []
        listen_endpoint: str | None = None
        pairing_uri: str | None = None
        saw_qr = False
        deadline = time.monotonic() + 15.0
        while time.monotonic() < deadline:
            if host_proc.poll() is not None:
                err_tail = host_proc.stderr.read() if host_proc.stderr else ""
                self.fail(
                    f"host exited early with code {host_proc.returncode}\n"
                    f"stdout={''.join(captured_lines)}\nstderr={err_tail}"
                )
            try:
                line = out_queue.get(timeout=0.1)
            except queue.Empty:
                if listen_endpoint and pairing_uri and saw_qr:
                    break
                continue
            captured_lines.append(line)
            ep_match = re.search(r"listening on (http://127\.0\.0\.1:\d+)", line)
            if ep_match:
                listen_endpoint = ep_match.group(1)
            match = re.search(r"(euv-agent://pair\S+)", line)
            if match:
                pairing_uri = match.group(1)
            if any(ch in line for ch in ("█", "▀", "▄")):
                saw_qr = True
            if listen_endpoint and pairing_uri and saw_qr and out_queue.empty():
                # Drain briefly for remaining QR lines
                time.sleep(0.15)
                while not out_queue.empty():
                    captured_lines.append(out_queue.get_nowait())
                break

        host_banner = "".join(captured_lines)
        self.assertIsNotNone(listen_endpoint, f"missing loopback endpoint in host stdout:\n{host_banner}")
        self.assertIsNotNone(pairing_uri, f"missing pairing URI in host stdout:\n{host_banner}")
        self.assertTrue(saw_qr, f"missing ASCII QR blocks in host stdout:\n{host_banner}")
        self.assertNotIn(host_secret, host_banner)
        assert listen_endpoint is not None and pairing_uri is not None

        # Rewrite LAN-advertised url param in the emitted pairing URI to the bound loopback endpoint
        parsed_uri = urlsplit(pairing_uri)
        qparams = [
            (k, listen_endpoint if k == "url" else v)
            for k, v in parse_qsl(parsed_uri.query, keep_blank_values=True)
        ]
        loopback_pair_uri = urlunsplit(
            (parsed_uri.scheme, parsed_uri.netloc, parsed_uri.path, urlencode(qparams), parsed_uri.fragment)
        )

        # Pair client process with running host process
        pair_proc = self._run_cli(
            ["peers", "pair", loopback_pair_uri, "--json"],
            cfg_dir=client_cfg,
            ws_dir=client_ws,
        )
        self.assertEqual(pair_proc.returncode, 0, f"peers pair failed: {pair_proc.stderr}\n{pair_proc.stdout}")
        for forbidden in (host_secret, client_secret, pair_token):
            self.assertNotIn(forbidden, pair_proc.stdout)
            self.assertNotIn(forbidden, pair_proc.stderr)
        pair_json = json.loads(pair_proc.stdout)
        self.assertTrue(pair_json["ok"])
        self.assertGreaterEqual(int(pair_json["peer"]["cached_models_count"]), 1)

        # Verify remote models exposed by peers models --json (zero secret leak)
        peer_models_proc = self._run_cli(
            ["peers", "models", "--json"],
            cfg_dir=client_cfg,
            ws_dir=client_ws,
        )
        self.assertEqual(peer_models_proc.returncode, 0, peer_models_proc.stderr)
        for forbidden in (host_secret, client_secret, pair_token):
            self.assertNotIn(forbidden, peer_models_proc.stdout)
        peer_models_json = json.loads(peer_models_proc.stdout)
        self.assertTrue(
            any(m["model_id"] == "gpt-5-host-remote" for m in peer_models_json["models"]),
            f"remote host model missing: {peer_models_json}",
        )

        # Verify models list --json structure & zero secret leakage
        models_list_proc = self._run_cli(
            ["models", "list", "--json"],
            cfg_dir=client_cfg,
            ws_dir=client_ws,
        )
        self.assertEqual(models_list_proc.returncode, 0, models_list_proc.stderr)
        for forbidden in (host_secret, client_secret, pair_token):
            self.assertNotIn(forbidden, models_list_proc.stdout)
            self.assertNotIn(forbidden, models_list_proc.stderr)
        models_json = json.loads(models_list_proc.stdout)
        self.assertIn("local_models", models_json)
        self.assertIn("remote_models", models_json)
        self.assertTrue(
            any(m["model_id"] == "claude-client-local" for m in models_json["local_models"])
        )

        # Verify live categorized Local vs Remote model listing in a single client session
        chat_cat = self._run_cli(
            ["chat", "--no-color"],
            cfg_dir=client_cfg,
            ws_dir=client_ws,
            stdin_text=f"/connect {loopback_pair_uri}\n/models\n/exit\n",
        )
        self.assertEqual(chat_cat.returncode, 0, f"chat /models failed: {chat_cat.stderr}\n{chat_cat.stdout}")
        self.assertIn("Local models:", chat_cat.stdout)
        self.assertIn("Remote models", chat_cat.stdout)
        self.assertIn("claude-client-local", chat_cat.stdout)
        self.assertIn("gpt-5-host-remote", chat_cat.stdout)
        for forbidden in (host_secret, client_secret, pair_token):
            self.assertNotIn(forbidden, chat_cat.stdout)
            self.assertNotIn(forbidden, chat_cat.stderr)

        # Graceful SIGINT shutdown -> clean exit 0
        host_proc.send_signal(signal.SIGINT)
        exit_code = host_proc.wait(timeout=10)
        reader.join(timeout=5)
        self.assertEqual(exit_code, 0, f"host did not exit cleanly on SIGINT: exit={exit_code}")

        # Verify SIGTERM also stops a live host cleanly without hanging
        host_term = subprocess.Popen(
            host_cmd,
            cwd=host_ws,
            env=self._clean_env(),
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        try:
            assert host_term.stdout is not None
            first_line = host_term.stdout.readline()
            self.assertIn("listening on http://127.0.0.1:", first_line)
            host_term.send_signal(signal.SIGTERM)
            term_code = host_term.wait(timeout=10)
            self.assertIn(term_code, (0, -signal.SIGTERM, 128 + signal.SIGTERM))
        finally:
            if host_term.poll() is None:
                host_term.kill()
                host_term.wait(timeout=5)
            for stream in (host_term.stdout, host_term.stderr):
                if stream is not None:
                    stream.close()


if __name__ == "__main__":
    unittest.main(verbosity=2)
