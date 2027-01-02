#!/usr/bin/env python3
"""Hermetic fixtures for euv-agent local hooks and rust PR CI parity."""
from __future__ import annotations

import os
from pathlib import Path
import re
import runpy
import shutil
import stat
import subprocess
import sys
import tempfile
import tomllib
import unittest

REPO_ROOT = Path(__file__).resolve().parents[2]
PRE_COMMIT_HOOK = REPO_ROOT / ".githooks" / "pre-commit"
COMMIT_MSG_HOOK = REPO_ROOT / ".githooks" / "commit-msg"
RUST_WORKFLOW = REPO_ROOT / ".github" / "workflows" / "rust.yml"
ANDROID_TARGETS = (
    "aarch64-linux-android",
    "armv7-linux-androideabi",
    "x86_64-linux-android",
)
REQUIRED_TARGETS = (*ANDROID_TARGETS, "wasm32-unknown-unknown")


def make_executable(path: Path, content: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)


class AgentGitHooksTests(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory(prefix="euv-agent-githooks-test-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.repo = self.root / "repo"
        self.repo.mkdir()
        self.bin_dir = self.root / "fake-bin"
        self.bin_dir.mkdir()
        self.log_file = self.root / "commands.log"

        self.env = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        self.env["PYTHONDONTWRITEBYTECODE"] = "1"
        host_cargo_bin = str(Path.home() / ".cargo" / "bin")
        host_local_bin = str(Path.home() / ".local" / "bin")
        self.env["PATH"] = os.pathsep.join(
            [str(self.bin_dir)]
            + [
                part
                for part in self.env.get("PATH", "").split(os.pathsep)
                if part and part not in {host_cargo_bin, host_local_bin}
            ]
        )
        self.env["STUB_LOG"] = str(self.log_file)
        self.env["HOME"] = str(self.root / "home")
        self.env["TMPDIR"] = str(self.root)
        Path(self.env["HOME"]).mkdir()
        self.env["GLOBAL_PRE_COMMIT_ACTIVE"] = "1"
        for key in (
            "FAIL_PATTERN",
            "MISSING_TARGET",
            "EUV_GITHOOKS_SELF_TEST_ACTIVE",
            "CARGO_TARGET_DIR",
            "FAIL_WORKTREE_MARKER",
            "FAIL_STAGED_MARKER",
            "FORMAT_MARKER",
            "FORMAT_PATH",
        ):
            self.env.pop(key, None)

        self._install_crate_stub()
        self._install_cargo_stub()
        self._install_rustup_stub()
        self.git("init", "--initial-branch=master")
        self.write("Cargo.toml", '[workspace]\nmembers = ["app"]\n[profile.fast]\ninherits = "dev"\n')
        shutil.copyfile(REPO_ROOT / "scripts/test/workspace_tests.py", self.write("scripts/test/workspace_tests.py", ""))
        self.write("app/Cargo.toml", '[package]\nname = "euv-agent-app"\nversion = "0.6.0"\n')
        self.write("app/src/lib.rs", "//! agent fixture\n")
        self.write("README.md", "# Agent Fixture\n")
        self.write(".github/workflows/rust.yml", "name: rust\n")
        self.write(
            "../euv/scripts/test/coverage_runner.py",
            "import os, sys\n"
            "assert sys.argv[1:3] == ['crate', 'coverage']\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('coverage_runner.py\\n')\n"
            "os.execvp(sys.argv[1], sys.argv[1:])\n",
        )
        self.write(
            "../euv/scripts/test/ui_verify.py",
            "from pathlib import Path\nimport os, sys\n"
            "root = Path(__file__).resolve().parents[3]\n"
            "assert (root / 'euv/scripts/test/sibling-fixture.txt').read_text() == 'euv committed\\n'\n"
            "assert (root / 'hyperlane/constant/src/common/sibling-fixture.txt').read_text() == 'hyperlane committed\\n'\n"
            "assert not (root / 'euv/scripts/test/untracked.txt').exists()\n"
            "assert not (root / 'euv/ignored/bleed.txt').exists()\n"
            "assert not (root / 'hyperlane/constant/src/common/untracked.txt').exists()\n"
            "assert not (root / 'hyperlane/ignored/bleed.txt').exists()\n"
            "assert sys.argv[1:7] == ['agent', '--agent-root', '.', '--suite', 'quick', '--json-out']\n"
            "assert Path(sys.argv[7]).suffix == '.json'\n"
            "assert sys.argv[8:] == ['--timeout', '900']\n"
            "assert Path('app/Cargo.toml').is_file()\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('ui_verify.py agent --agent-root . --suite quick\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'ui_verify.py agent --agent-root . --suite quick':\n"
            "    sys.exit(1)\n",
        )
        shutil.copyfile(REPO_ROOT / "scripts/android_cargo.py", self.write("scripts/android_cargo.py", ""))
        self.write("../euv/.gitignore", "ignored/\n")
        self.write("../euv/scripts/test/sibling-fixture.txt", "euv committed\n")
        self.write("../hyperlane/.gitignore", "ignored/\n")
        self.write("../hyperlane/constant/src/common/const.rs", "pub const GB_4: u64 = 4294967296;\n")
        self.write("../hyperlane/constant/src/common/sibling-fixture.txt", "hyperlane committed\n")
        for script in (
            "scripts/test/test-githooks.py",
            "scripts/test/test-package-version.py",
            "scripts/test/test-android-cargo.py",
            "scripts/test/test-mobile-host-scripts.py",
            "scripts/test/test-cache-cargo.py",
            "scripts/test/test-staged-snapshot.py",
            "scripts/test/test-workspace-tests.py",
            "scripts/test/test-hot-update-e2e.py",
            "scripts/test/test-automation-suites.py",
        ):
            name = Path(script).name
            self.write(
                script,
                "import os, sys\n"
                "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
                f"    fh.write({name!r} + '\\n')\n"
                f"if os.environ.get('FAIL_PATTERN') == {name!r}:\n"
                "    sys.exit(1)\n",
            )
        self.write(
            "scripts/test/run_automation_suites.py",
            "from pathlib import Path\nimport os, sys\n"
            "assert sys.argv[1:4] == ['--mode', 'gate', '--json-out']\n"
            "assert Path(sys.argv[4]).suffix == '.json'\n"
            "assert sys.argv[5:] == ['--timeout', '900']\n"
            "Path(sys.argv[4]).parent.mkdir(parents=True, exist_ok=True)\n"
            "Path(sys.argv[4]).write_text('{\"schema_version\":1,\"ok\":true}\\n', encoding='utf-8')\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('run_automation_suites.py --mode gate\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'run_automation_suites.py --mode gate':\n"
            "    sys.exit(1)\n",
        )
        self.write(
            "scripts/package_version.py",
            "import os, sys\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('package_version.py\\n')\n"
            "if os.environ.get('FAIL_PATTERN') == 'package_version.py':\n"
            "    sys.exit(1)\n",
        )
        self.pins = {}
        for sibling in ("euv", "hyperlane"):
            sibling_root = self.root / sibling
            self.git("-C", str(sibling_root), "init", "--quiet", "--initial-branch=master")
            self.git("-C", str(sibling_root), "add", ".")
            sibling_tree = self.git("-C", str(sibling_root), "write-tree")
            sibling_commit = self.git(
                "-C", str(sibling_root),
                "-c", "user.name=Fixture Bot",
                "-c", "user.email=fixture@example.invalid",
                "commit-tree", sibling_tree,
                input_text=f"chore: {sibling} fixture baseline\n",
            )
            self.git("-C", str(sibling_root), "update-ref", "HEAD", sibling_commit)
            self.pins[sibling] = sibling_commit
        self.pin_path = ".github/actions/checkout-siblings/revisions.lock"
        self.write(self.pin_path, self.pin_text())
        self.write("../euv/scripts/test/coverage_runner.py", "raise SystemExit('live euv coverage runner must not run')\n")
        self.write("../euv/scripts/test/ui_verify.py", "raise SystemExit('live euv UI runner must not run')\n")
        self.write("../euv/scripts/test/sibling-fixture.txt", "euv dirty tracked\n")
        self.write("../euv/scripts/test/untracked.txt", "euv untracked\n")
        self.write("../euv/ignored/bleed.txt", "euv ignored\n")
        self.write("../hyperlane/constant/src/common/sibling-fixture.txt", "hyperlane dirty tracked\n")
        self.write("../hyperlane/constant/src/common/untracked.txt", "hyperlane untracked\n")
        self.write("../hyperlane/ignored/bleed.txt", "hyperlane ignored\n")
        self.git("add", ".")
        tree = self.git("write-tree")
        commit = self.git(
            "-c",
            "user.name=Fixture Bot",
            "-c",
            "user.email=fixture@example.invalid",
            "commit-tree",
            tree,
            input_text="chore: baseline fixture\n",
        )
        self.git("update-ref", "HEAD", commit)

    def _install_crate_stub(self) -> None:
        script = (
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            "CMD=\"crate $*\"\n"
            'if [[ "${CHECK_INCREMENTAL:-}" == 1 && "${CARGO_INCREMENTAL:-}" != 0 ]]; then echo "incremental compilation enabled" >&2; exit 91; fi\n'
            "printf '%s\\n' \"$CMD\" >> \"$STUB_LOG\"\n"
            "if [[ -n \"${FAIL_PATTERN:-}\" && \"$CMD\" == *\"${FAIL_PATTERN}\"* ]]; then exit 1; fi\n"
            "if [[ \"$CMD\" == crate\\ coverage* && \"${RUSTUP_TOOLCHAIN:-}\" != \"nightly\" ]]; then exit 1; fi\n"
            "prev=\"\"\n"
            "for arg in \"$@\"; do\n"
            "    if [[ \"$prev\" == \"--json-out\" ]]; then\n"
            "        mkdir -p \"$(dirname \"$arg\")\"\n"
            "        printf '%s\\n' '{\"inc_lines\":{\"covered\":95,\"total\":100,\"percent\":95.0},\"files\":[]}' > \"$arg\"\n"
            "    fi\n"
            "    prev=\"$arg\"\n"
            "done\n"
        )
        make_executable(self.bin_dir / "crate", script)

    def _install_cargo_stub(self) -> None:
        fake_app = self.bin_dir / "fake-app-tests"
        make_executable(
            fake_app,
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            "if [[ \"${1:-}\" == \"--list\" ]]; then\n"
            "    printf 'tests::demo::test_ok: test\\n1 test, 0 benchmarks\\n'\n"
            "    exit 0\n"
            "fi\n"
            "CMD=\"fake-app-tests $*\"\n"
            'if [[ "${CHECK_INCREMENTAL:-}" == 1 && "${CARGO_INCREMENTAL:-}" != 0 ]]; then echo "incremental compilation enabled" >&2; exit 91; fi\n'
            "printf '%s\\n' \"$CMD\" >> \"$STUB_LOG\"\n"
            "if [[ -n \"${FAIL_PATTERN:-}\" && \"$CMD\" == *\"${FAIL_PATTERN}\"* ]]; then exit 1; fi\n",
        )
        script = (
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            "CMD=\"cargo $*\"\n"
            'if [[ "${CHECK_INCREMENTAL:-}" == 1 && "${CARGO_INCREMENTAL:-}" != 0 ]]; then echo "incremental compilation enabled" >&2; exit 91; fi\n'
            "printf '%s\\n' \"$CMD\" >> \"$STUB_LOG\"\n"
            "if [[ -n \"${FAIL_PATTERN:-}\" && \"$CMD\" == *\"${FAIL_PATTERN}\"* ]]; then exit 1; fi\n"
            "if [[ \"${RUSTUP_TOOLCHAIN:-}\" != \"stable\" ]]; then exit 1; fi\n"
            "if [[ -f app/src/lib.rs ]]; then\n"
            "    if [[ -n \"${FAIL_WORKTREE_MARKER:-}\" ]] && grep -Fq -- \"$FAIL_WORKTREE_MARKER\" app/src/lib.rs; then exit 1; fi\n"
            "    if [[ -n \"${FAIL_STAGED_MARKER:-}\" ]] && grep -Fq -- \"$FAIL_STAGED_MARKER\" app/src/lib.rs; then exit 1; fi\n"
            "fi\n"
            "if [[ \"$*\" == *\"--target armv7-linux-androideabi\"* || \"$*\" == *\"--target aarch64-linux-android\"* || \"$*\" == *\"--target x86_64-linux-android\"* ]]; then\n"
            "    if [[ \"${RUSTFLAGS:-}\" != \"-D warnings\" ]]; then exit 1; fi\n"
            "fi\n"
            "if [[ \"$*\" == *\"--target wasm32-unknown-unknown\"* ]]; then\n"
            "    if [[ \"$*\" == *\"--features guest-wasm\"* ]]; then\n"
            "        if [[ \"${RUSTFLAGS:-}\" != \"-D warnings\" ]]; then exit 1; fi\n"
            "    elif [[ \"${RUSTFLAGS:-}\" != '-D warnings -C target-feature=+bulk-memory --cfg getrandom_backend=\"wasm_js\"' ]]; then exit 1; fi\n"
            "fi\n"
            "if [[ \"$*\" == *\"--no-run --message-format=json\"* ]]; then\n"
            f"    printf '{{\"reason\":\"compiler-artifact\",\"target\":{{\"name\":\"euv_agent_app\",\"kind\":[\"lib\"]}},\"profile\":{{\"test\":true}},\"executable\":\"{fake_app}\"}}\\n'\n"
            "fi\n"
            "if [[ \"${FORMAT_MARKER:-0}\" == \"1\" && \"$*\" == \"fmt --all\" && -n \"${FORMAT_PATH:-}\" && -f \"$FORMAT_PATH\" ]]; then\n"
            "    if ! grep -Fq '// formatted-by-hook' \"$FORMAT_PATH\"; then\n"
            "        printf '// formatted-by-hook\\n' >> \"$FORMAT_PATH\"\n"
            "    fi\n"
            "fi\n"
        )
        make_executable(self.bin_dir / "cargo", script)

    def _install_rustup_stub(self) -> None:
        script = (
            "#!/usr/bin/env bash\n"
            "set -euo pipefail\n"
            f"for target in {' '.join(REQUIRED_TARGETS)}; do\n"
            "    if [[ \"${MISSING_TARGET:-}\" != \"$target\" ]]; then printf '%s\\n' \"$target\"; fi\n"
            "done\n"
        )
        make_executable(self.bin_dir / "rustup", script)

    def git(self, *args: str, input_text: str | None = None) -> str:
        proc = subprocess.run(
            ["git", *args],
            cwd=self.repo,
            env=self.env,
            input=input_text,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=True,
        )
        return proc.stdout.strip()

    def write(self, rel_path: str, content: str) -> Path:
        path = self.repo / rel_path
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        return path

    def staged_content(self, rel_path: str) -> str:
        return self.git("show", f":{rel_path}")

    def commit_fixture(self) -> None:
        tree = self.git("write-tree")
        commit = self.git(
            "-c",
            "user.name=Fixture Bot",
            "-c",
            "user.email=fixture@example.invalid",
            "commit-tree",
            tree,
            "-p",
            "HEAD",
            input_text="chore: extend fixture\n",
        )
        self.git("update-ref", "HEAD", commit)

    def test_distribution_jobs_bind_to_the_verified_commit(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        for name in (
            "package-android",
            "package-native",
            "package-web-wasm",
            "package-apple",
            "release",
        ):
            job = re.split(r"^  [a-z0-9-]+:$", workflow.split(f"\n  {name}:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
            self.assertIn("ref: ${{ github.sha }}", job, name)
            self.assertNotIn("ref: ${{ github.ref }}", job, name)
        for wf in sorted(RUST_WORKFLOW.parent.glob("*.yml")):
            self.assertNotIn("fail-fast: false", wf.read_text(encoding="utf-8"), wf.name)
        self.assertEqual(workflow.count("runs-on: macos-15-intel"), 1)
        self.assertNotIn("runs-on: macos-latest", workflow)
        self.assertNotIn("os: macos-latest", workflow)
        clients_wf = (RUST_WORKFLOW.parent / "build-clients.yml").read_text(encoding="utf-8")
        self.assertEqual(clients_wf.count("runs-on: macos-15-intel"), 1)
        self.assertNotIn("runs-on: macos-latest", clients_wf)
        self.assertIn("CARGO_PROFILE_RELEASE_OPT_LEVEL: '1'", clients_wf)
        self.assertIn("CARGO_PROFILE_RELEASE_LTO: 'false'", clients_wf)
        package_apple_job = re.split(r"^  [a-z0-9-]+:$", workflow.split("\n  package-apple:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
        self.assertIn("timeout-minutes: 240", package_apple_job)
        self.assertIn("CARGO_PROFILE_RELEASE_CODEGEN_UNITS: '16'", package_apple_job)
        build_native_job = re.split(r"^  [a-z0-9-]+:$", clients_wf.split("\n  build-native:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
        self.assertIn('export EUV_BUILD_VERSION="$VERSION"', build_native_job)
        self.assertIn("euv/target/cli-fast/euv${{ matrix.ext }}", build_native_job)
        build_apple_job = re.split(r"^  [a-z0-9-]+:$", clients_wf.split("\n  build-apple:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
        self.assertIn("timeout-minutes: 240", build_apple_job)
        self.assertIn("euv/target/cli-fast/euv", build_apple_job)
        self.assertIn('export EUV_BUILD_VERSION="$VERSION"', build_apple_job)
        self.assertIn("CARGO_PROFILE_RELEASE_LTO: thin", build_apple_job)

    def test_release_never_replaces_an_existing_version(self) -> None:
        repo = "euv-agent"
        remote = str(self.root / "upstream.git")
        self.git("init", "--bare", remote)
        self.git("remote", "add", "origin", remote)
        head = self.git("rev-parse", "HEAD")
        assets = [
            "EuvAgent-1.2.3-android-arm64.apk",
            "EuvAgent-1.2.3-android-armeabi-v7a.apk",
            "EuvAgent-1.2.3-android-x86_64.apk",
            "EuvAgent-1.2.3-ios-sim.tar.gz",
            "EuvAgent-1.2.3-ios-arm64.tar.gz",
            "EuvAgent-1.2.3-ios-sim-x86_64.tar.gz",
            "EuvAgent-1.2.3-macos-arm64.dmg",
            "EuvAgent-1.2.3-macos-x86_64.dmg",
            "EuvAgent-1.2.3-windows-x86_64-setup.exe",
            "EuvAgent-1.2.3-windows-aarch64-setup.exe",
            "euv-agent-1.2.3-linux-amd64.deb",
            "euv-agent-1.2.3-linux-arm64.deb",
            f"{repo}-1.2.3-macos-arm64.tar.gz",
            f"{repo}-1.2.3-macos-x86_64.tar.gz",
            f"{repo}-1.2.3-windows-x86_64.zip",
            f"{repo}-1.2.3-windows-aarch64.zip",
            f"{repo}-1.2.3-linux-x86_64.tar.gz",
            f"{repo}-1.2.3-linux-aarch64.tar.gz",
            f"{repo}-cli-1.2.3-windows-x86_64.zip",
            f"{repo}-cli-1.2.3-windows-aarch64.zip",
            f"{repo}-cli-1.2.3-macos-arm64.tar.gz",
            f"{repo}-cli-1.2.3-macos-x86_64.tar.gz",
            f"{repo}-cli-1.2.3-linux-x86_64.tar.gz",
            f"{repo}-cli-1.2.3-linux-aarch64.tar.gz",
            f"{repo}-1.2.3-web-wasm.tar.gz",
            f"{repo}-1.2.3-dynamic.wasm",
            f"{repo}-1.2.3-guest.wasm",
            f"{repo}-1.2.3-guest.wasm.gz",
            f"{repo}-1.2.3.tar.gz",
        ]
        uploaded_assets = [*assets, "SHA256SUMS.txt"]
        for asset in assets:
            self.write(f"release-assets/{asset}", "fixture")
        release = RUST_WORKFLOW.read_text(encoding="utf-8").split("\n  release:\n", 1)[1]
        script = release.rsplit("        run: |\n", 1)[1]
        script = "\n".join(line.removeprefix("          ") for line in script.splitlines())
        script = script.replace("${{ github.event.repository.name }}", repo).replace("${{ github.repository }}", f"test/{repo}")
        script = script.replace("${{ needs.setup.outputs.version }}", "1.2.3").replace("${{ needs.setup.outputs.tag }}", "v1.2.3")
        self.assertNotIn("git push", script)
        make_executable(
            self.bin_dir / "gh",
            '#!/bin/sh\n'
            'printf "%s\\n" "$*" >> "$STUB_LOG"\n'
            'if [ "$1" = "release" ] && [ "$2" = "create" ]; then\n'
            '  tag="$3"\n'
            '  shift 3\n'
            '  target=""\n'
            '  while [ "$#" -gt 0 ]; do\n'
            '    if [ "$1" = "--target" ]; then\n'
            '      target="$2"\n'
            '      shift 2\n'
            '      continue\n'
            '    fi\n'
            '    shift\n'
            '  done\n'
            '  if [ -n "$target" ]; then\n'
            '    git push --no-follow-tags origin "$target:refs/tags/$tag" >/dev/null 2>&1 || exit 1\n'
            '  fi\n'
            'fi\n',
        )

        def publish(sha: str) -> subprocess.CompletedProcess[str]:
            self.log_file.unlink(missing_ok=True)
            env = dict(self.env, GITHUB_SHA=sha, GIT_ALLOW_PROTOCOL="file")
            return subprocess.run(["bash", "-c", script], cwd=self.repo, env=env, capture_output=True, text=True, timeout=10)

        missing = self.repo / "release-assets" / assets[0]
        missing.unlink()
        self.assertNotEqual(publish(head).returncode, 0)
        self.assertEqual(self.git("ls-remote", "origin", "refs/tags/v1.2.3"), "")
        self.assertEqual(self.logged_commands(), [])
        missing.write_text("fixture", encoding="utf-8")
        result = publish(head)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git("ls-remote", "origin", "refs/tags/v1.2.3"), f"{head}\trefs/tags/v1.2.3")
        commands = self.logged_commands()
        self.assertEqual(len(commands), 1)
        self.assertTrue(commands[0].startswith("release create v1.2.3 "))
        tokens = commands[0].split()
        self.assertIn("--target", tokens)
        self.assertEqual(tokens[tokens.index("--target") + 1], head)
        self.assertCountEqual([arg for arg in tokens if arg.startswith("release-assets/")],
                              [f"release-assets/{asset}" for asset in uploaded_assets])
        self.commit_fixture()
        for sha in (head, self.git("rev-parse", "HEAD")):
            with self.subTest(sha=sha):
                self.assertNotEqual(publish(sha).returncode, 0)
                self.assertEqual(self.logged_commands(), [])
                self.assertEqual(self.git("ls-remote", "origin", "refs/tags/v1.2.3"), f"{head}\trefs/tags/v1.2.3")

    def pin_text(self) -> str:
        return "".join(f"{name}={revision}\n" for name, revision in self.pins.items())

    def test_staged_pins_override_moving_remote_branches_and_dirty_files(self) -> None:
        self.write("app/src/lib.rs", "//! staged\n")
        self.git("add", "app/src/lib.rs")
        upstream = str(self.root / "euv")
        self.git("-C", upstream, "add", "scripts/test/ui_verify.py")
        newer = self.git(
            "-C", upstream, "-c", "user.name=Fixture Bot", "-c", "user.email=fixture@example.invalid",
            "commit-tree", self.git("-C", upstream, "write-tree"), "-p", "HEAD",
            input_text="test: moving upstream\n",
        )
        self.git("-C", upstream, "update-ref", "refs/remotes/origin/master", newer)
        self.write(self.pin_path, self.pin_text().replace(self.pins["euv"], newer))
        result = self.run_pre_commit()
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        for name, revision in self.pins.items():
            self.assertIn(f"pinned sibling {name} at {revision}", result.stdout)
        self.git("add", self.pin_path)
        changed = self.run_pre_commit()
        self.assertNotEqual(changed.returncode, 0)
        self.assertIn("live euv UI runner must not run", changed.stdout + changed.stderr)

    def test_commit_rejects_missing_malformed_or_unavailable_sibling_pins(self) -> None:
        for content in (None, "euv=master\n", self.pin_text() * 2, self.pin_text().replace(self.pins["euv"], "a" * 40)):
            with self.subTest(content=content):
                if content is None:
                    (self.repo / self.pin_path).unlink()
                else:
                    self.write(self.pin_path, content)
                self.git("add", "--", self.pin_path)
                result = self.run_pre_commit()
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("sibling", (result.stdout + result.stderr).lower())
                self.assertEqual(self.logged_commands(), [])

    def test_missing_pinned_sibling_cannot_reuse_a_warm_checkout(self) -> None:
        self.write("app/src/lib.rs", "//! pinned change\n")
        self.git("add", "app/src/lib.rs")
        first = self.run_pre_commit()
        self.assertEqual(first.returncode, 0, first.stderr)
        (self.root / "euv").rename(self.root / "unavailable-euv")
        self.write("euv/marker", "not a sibling repository\n")
        self.git("add", "euv/marker")
        result = self.run_pre_commit()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("sibling", result.stderr.lower())
        self.assertEqual(self.logged_commands(), [])

    def test_checkout_action_reads_committed_pins_and_verifies_both_heads(self) -> None:
        action = (REPO_ROOT / self.pin_path).with_name("action.yml").read_text(encoding="utf-8")
        for workflow in RUST_WORKFLOW.parent.glob("*.yml"):
            body = workflow.read_text(encoding="utf-8")
            self.assertNotIn("euv-ref:", body)
            self.assertNotIn("hyperlane-ref:", body)
        reader = REPO_ROOT / ".githooks" / "staged_snapshot.py"
        self.write(self.pin_path, "euv=uncommitted\n")
        result = subprocess.run([sys.executable, "-B", str(reader)], cwd=self.repo, env=self.env, check=True, capture_output=True, text=True)
        self.assertEqual(result.stdout, self.pin_text())
        self.assertIn(".githooks/staged_snapshot.py", action)
        for name in self.pins:
            ref = "${{ steps.pins.outputs." + name + " }}"
            self.assertIn("ref: " + ref, action)
            self.assertIn(f'git -C {name} rev-parse HEAD', action)

    def hook_sources(self) -> str:
        return "\n".join(
            path.read_text(encoding="utf-8")
            for path in [PRE_COMMIT_HOOK, *sorted((REPO_ROOT / ".githooks").glob("*.py"))]
        )

    def run_pre_commit(self, extra_env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
        if self.log_file.exists():
            self.log_file.unlink()
        env = dict(self.env)
        if extra_env:
            env.update(extra_env)
        return subprocess.run(
            ["bash", str(PRE_COMMIT_HOOK)],
            cwd=self.repo,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
        )

    def run_commit_msg(self, message: str) -> subprocess.CompletedProcess[str]:
        msg_file = self.root / "COMMIT_EDITMSG"
        msg_file.write_text(message, encoding="utf-8")
        return subprocess.run(
            ["bash", str(COMMIT_MSG_HOOK), str(msg_file)],
            cwd=self.repo,
            env=self.env,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            check=False,
        )

    def logged_commands(self) -> list[str]:
        if not self.log_file.exists():
            return []
        return self.log_file.read_text(encoding="utf-8").splitlines()

    def test_workspace_profiles_explicitly_disable_incremental_compilation(self) -> None:
        with (REPO_ROOT / "Cargo.toml").open("rb") as manifest:
            profiles = tomllib.load(manifest)["profile"]
        required = {"dev", "release", "test", "bench", "coverage", "fast"}
        self.assertFalse(required.difference(profiles))
        for name, profile in profiles.items():
            with self.subTest(profile=name):
                self.assertIs(profile.get("incremental"), False)

    def test_pre_commit_disables_incremental_even_when_shell_forces_it(self) -> None:
        self.write("app/src/lib.rs", "//! changed module\n")
        self.git("add", "app/src/lib.rs")
        result = self.run_pre_commit({"CARGO_INCREMENTAL": "1", "CHECK_INCREMENTAL": "1"})
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertTrue(any(cmd.startswith("cargo ") for cmd in self.logged_commands()))
        for name in ("rust.yml", "build-apk.yml", "build-clients.yml", "pages.yml"):
            with self.subTest(workflow=name):
                header = (RUST_WORKFLOW.parent / name).read_text(encoding="utf-8").split("\njobs:", 1)[0]
                self.assertRegex(header, r"(?m)^  CARGO_INCREMENTAL: (['\"])0\1$")

    def test_pre_commit_executes_every_rust_ci_gate(self) -> None:
        self.write("app/src/lib.rs", "//! agent updated\n")
        self.git("add", "app/src/lib.rs")
        res = self.run_pre_commit()
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        cmds = self.logged_commands()
        self.assertIn("coverage_runner.py", cmds)
        self.assertIn("python3 -B ../euv/scripts/test/coverage_runner.py crate coverage", RUST_WORKFLOW.read_text(encoding="utf-8"))
        expected = (
            "cargo fmt --all -- --check",
            "package_version.py",
            "test-githooks.py",
            "test-package-version.py",
            "test-android-cargo.py",
            "test-mobile-host-scripts.py",
            "test-hot-update-e2e.py",
            "test-automation-suites.py",
            "ui_verify.py agent --agent-root . --suite quick",
            "run_automation_suites.py --mode gate",
            "cargo clippy --workspace --all-targets -- -D warnings",
            "cargo test --profile fast -p euv-agent-app --lib --no-run --message-format=json",
            "fake-app-tests --nocapture --test-threads=1 --exact tests::demo::test_ok",
            "cargo test --profile fast -p euv-agent-runtime --lib -- --nocapture --test-threads=1 tests::http_retry:: tests::omni_tools:: tests::sandbox:: tests::voice:: tests::voice_backends_cov:: tests::voice_installer_cov::",
            "--skip tests::http_retry:: --skip tests::omni_tools:: --skip tests::sandbox:: --skip tests::voice:: --skip tests::voice_backends_cov:: --skip tests::voice_installer_cov::",
            "cargo test --profile fast --workspace --exclude euv-agent-app --exclude euv-agent-runtime --lib",
            "cargo run --profile fast -p euv-agent-app -- --headless --software --workspace .",
            "cargo run --profile fast -p euv-agent-cli -- --version",
            "cargo run --profile fast -p euv-agent-cli -- --help",
            "cargo run --profile fast -p euv-agent-cli -- status --json --workspace .",
            "crate coverage",
            "--line-threshold 78",
            "--branch-threshold 58",
            "--inc-line-threshold 90",
            "--inc-branch-threshold 70",
            "--show-missed -- --test-threads=1",
            "cargo check --workspace --lib --target aarch64-linux-android",
            "cargo check --workspace --lib --target armv7-linux-androideabi",
            "cargo check --workspace --lib --target x86_64-linux-android",
            "cargo check --workspace --lib --target wasm32-unknown-unknown",
            "cargo check -p euv-agent-session --lib --target wasm32-unknown-unknown --features guest-wasm",
            "cargo check -p euv-agent-app --lib --target wasm32-unknown-unknown --no-default-features --features guest-wasm",
        )
        for fragment in expected:
            self.assertTrue(any(fragment in command for command in cmds), f"missing {fragment}: {cmds}")
        self.assertFalse(any("crate fmt" in command for command in cmds))
        self.assertFalse((self.repo / "dist").exists())

    def test_pre_commit_blocks_on_every_failing_gate(self) -> None:
        self.write("app/src/lib.rs", "//! agent updated\n")
        self.git("add", "app/src/lib.rs")
        patterns = (
            "cargo fmt --all -- --check",
            "package_version.py",
            "test-githooks.py",
            "test-package-version.py",
            "test-android-cargo.py",
            "test-mobile-host-scripts.py",
            "test-hot-update-e2e.py",
            "test-automation-suites.py",
            "ui_verify.py agent --agent-root . --suite quick",
            "run_automation_suites.py --mode gate",
            "cargo clippy --workspace --all-targets",
            "cargo test --profile fast -p euv-agent-app --lib --no-run",
            "fake-app-tests",
            "cargo test --profile fast -p euv-agent-runtime --lib -- --nocapture --test-threads=1 tests::http_retry::",
            "--skip tests::http_retry::",
            "cargo test --profile fast --workspace --exclude euv-agent-app --exclude euv-agent-runtime --lib",
            "cargo run --profile fast -p euv-agent-app",
            "cargo run --profile fast -p euv-agent-cli -- --version",
            "cargo run --profile fast -p euv-agent-cli -- --help",
            "cargo run --profile fast -p euv-agent-cli -- status --json --workspace .",
            "crate coverage",
            "cargo check --workspace --lib --target aarch64-linux-android",
            "cargo check --workspace --lib --target armv7-linux-androideabi",
            "cargo check --workspace --lib --target x86_64-linux-android",
            "cargo check --workspace --lib --target wasm32-unknown-unknown",
            "cargo check -p euv-agent-session --lib --target wasm32-unknown-unknown --features guest-wasm",
            "cargo check -p euv-agent-app --lib --target wasm32-unknown-unknown --no-default-features --features guest-wasm",
        )
        for pattern in patterns:
            with self.subTest(pattern=pattern):
                res = self.run_pre_commit({"FAIL_PATTERN": pattern})
                self.assertNotEqual(res.returncode, 0, f"hook did not block {pattern}")

    def test_pre_commit_uses_the_active_commit_index(self) -> None:
        alternate = str(self.root / "index.commit")
        original = self.git("write-tree")
        self.write("app/src/lib.rs", "//! staged violation\n")
        self.env["GIT_INDEX_FILE"] = alternate
        self.git("read-tree", "HEAD")
        self.git("add", "app/src/lib.rs")
        self.write("app/src/lib.rs", "//! clean worktree\n")
        result = self.run_pre_commit({"FAIL_STAGED_MARKER": "staged violation"})
        self.assertNotEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("staged violation", self.staged_content("app/src/lib.rs"))
        del self.env["GIT_INDEX_FILE"]
        self.assertEqual(self.git("write-tree"), original)

    def test_pre_commit_checks_packaging_inputs_in_isolation(self) -> None:
        for path in ["scripts/package_version.py", "scripts/build-android-apk.py", ".github/actions/tools/action.yml"]:
            with self.subTest(path=path):
                self.write(path, "raise SystemExit(1)\n")
                self.git("add", path)
                blocked = self.run_pre_commit({"FAIL_PATTERN": "cargo fmt"})
                self.assertNotEqual(blocked.returncode, 0, blocked.stdout + blocked.stderr)
                self.git("restore", "--staged", "--", path)

    def test_pre_commit_checks_staged_snapshot_instead_of_worktree(self) -> None:
        self.write("app/src/lib.rs", "//! staged compliant\n")
        self.git("add", "app/src/lib.rs")
        partial = "//! staged compliant\n// worktree-only violation\n"
        self.write("app/src/lib.rs", partial)
        allowed = self.run_pre_commit({"FAIL_WORKTREE_MARKER": "worktree-only violation"})
        self.assertEqual(allowed.returncode, 0, allowed.stdout + allowed.stderr)
        self.assertEqual((self.repo / "app/src/lib.rs").read_text(encoding="utf-8"), partial)

        self.write("app/src/lib.rs", "//! staged violation\n")
        self.git("add", "app/src/lib.rs")
        self.write("app/src/lib.rs", "//! worktree compliant\n")
        blocked = self.run_pre_commit({"FAIL_STAGED_MARKER": "staged violation"})
        self.assertNotEqual(blocked.returncode, 0)
        self.assertEqual((self.repo / "app/src/lib.rs").read_text(encoding="utf-8"), "//! worktree compliant\n")

    def test_pre_commit_partial_staging_preserves_user_changes(self) -> None:
        self.write("app/src/lib.rs", "//! agent\n// staged hunk\n")
        self.git("add", "app/src/lib.rs")
        partial = "//! agent\n// staged hunk\n// unstaged user hunk\n"
        self.write("app/src/lib.rs", partial)
        dirty_readme = "# user docs\n"
        self.write("README.md", dirty_readme)
        untracked = self.write("scratch/untracked.rs", "// untracked\n")
        res = self.run_pre_commit({"FORMAT_MARKER": "1", "FORMAT_PATH": "app/src/lib.rs"})
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        staged = self.staged_content("app/src/lib.rs")
        self.assertIn("// formatted-by-hook", staged)
        self.assertNotIn("// unstaged user hunk", staged)
        self.assertEqual((self.repo / "app/src/lib.rs").read_text(encoding="utf-8"), partial)
        self.assertEqual((self.repo / "README.md").read_text(encoding="utf-8"), dirty_readme)
        self.assertEqual(untracked.read_text(encoding="utf-8"), "// untracked\n")
        self.assertNotIn("README.md", self.git("diff", "--cached", "--name-only"))
        self.assertIn("scratch/untracked.rs", self.git("ls-files", "--others", "--exclude-standard"))

    def test_pre_commit_formats_clean_staged_file_in_index_and_worktree(self) -> None:
        self.write("app/src/lib.rs", "//! agent needs formatting\n")
        self.git("add", "app/src/lib.rs")
        res = self.run_pre_commit({"FORMAT_MARKER": "1", "FORMAT_PATH": "app/src/lib.rs"})
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        self.assertIn("// formatted-by-hook", self.staged_content("app/src/lib.rs"))
        self.assertIn("// formatted-by-hook", (self.repo / "app/src/lib.rs").read_text(encoding="utf-8"))
        self.assertEqual(self.git("diff", "--name-only"), "")

    def test_pre_commit_staged_deletion_runs_gates_without_resurrection(self) -> None:
        self.write("app/src/deleted.rs", "// deleted from index\n")
        self.git("add", "app/src/deleted.rs")
        self.commit_fixture()
        self.git("rm", "--cached", "app/src/deleted.rs")
        res = self.run_pre_commit()
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        self.assertTrue(any("cargo test --profile fast" in command for command in self.logged_commands()))
        self.assertNotIn("app/src/deleted.rs", self.git("ls-files"))
        self.assertEqual((self.repo / "app/src/deleted.rs").read_text(encoding="utf-8"), "// deleted from index\n")
        self.assertIn("app/src/deleted.rs", self.git("ls-files", "--others", "--exclude-standard"))

    def test_pre_commit_ignores_untracked_rust_files(self) -> None:
        untracked = self.write("app/src/untracked.rs", "// untracked\n")
        res = self.run_pre_commit()
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        self.assertFalse(any("cargo test" in command for command in self.logged_commands()))
        self.assertEqual(untracked.read_text(encoding="utf-8"), "// untracked\n")

    def test_android_linker_configuration_covers_32_bit_abi(self) -> None:
        module = runpy.run_path(str(REPO_ROOT / ".githooks" / "pre_commit.py"))
        llvm_bin = self.root / "ndk" / "toolchains" / "llvm" / "prebuilt" / "linux-x86_64" / "bin"
        llvm_bin.mkdir(parents=True)
        for name in ("aarch64-linux-android35-clang", "armv7a-linux-androideabi35-clang", "x86_64-linux-android35-clang", "llvm-ar", "llvm-ranlib"):
            make_executable(llvm_bin / name, "#!/usr/bin/env bash\n")
        env = {"ANDROID_NDK_HOME": str(self.root / "ndk"), "PATH": str(self.bin_dir)}
        module["configure_android_linkers"](env, "euv-agent")
        expected = env["CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER"]
        self.assertTrue(expected.endswith("armv7a-linux-androideabi35-clang"))
        self.assertEqual(env["CC_armv7_linux_androideabi"], expected)
        self.assertEqual(env["AR_armv7_linux_androideabi"], str(llvm_bin / "llvm-ar"))

    def test_arm_check_refuses_an_unrecognized_overflowing_dependency(self) -> None:
        self.write("../hyperlane/constant/src/common/const.rs", "pub const GB_4: usize = 4294967296;\n")
        self.write("app/src/lib.rs", "//! agent targets\n")
        self.git("add", "app/src/lib.rs")
        clean = self.run_pre_commit()
        self.assertEqual(clean.returncode, 0, clean.stdout + clean.stderr)
        sibling = str(self.root / "hyperlane")
        self.git("-C", sibling, "add", "constant/src/common/const.rs")
        revision = self.git(
            "-C", sibling, "-c", "user.name=Fixture Bot", "-c", "user.email=fixture@example.invalid",
            "commit-tree", self.git("-C", sibling, "write-tree"), "-p", "HEAD",
            input_text="test: publish unsupported 32-bit constant\n",
        )
        self.git("-C", sibling, "update-ref", "refs/remotes/origin/master", revision)
        self.pins["hyperlane"] = revision
        self.write(self.pin_path, self.pin_text())
        self.git("add", self.pin_path)
        self.git("-C", sibling, "restore", "--source=HEAD", "--staged", "--worktree", "constant/src/common/const.rs")
        blocked = self.run_pre_commit()
        self.assertNotEqual(blocked.returncode, 0)
        self.assertIn("unrecognized http-constant", blocked.stdout + blocked.stderr)

    def test_pre_commit_requires_android_and_wasm_targets(self) -> None:
        self.write("app/src/lib.rs", "//! agent targets\n")
        self.git("add", "app/src/lib.rs")
        for target in REQUIRED_TARGETS:
            with self.subTest(target=target):
                blocked = self.run_pre_commit({"MISSING_TARGET": target})
                self.assertNotEqual(blocked.returncode, 0)
                self.assertIn(target, blocked.stdout + blocked.stderr)

    def test_pre_commit_requires_crate_for_coverage(self) -> None:
        self.write("app/src/lib.rs", "//! agent tool\n")
        self.git("add", "app/src/lib.rs")
        (self.bin_dir / "crate").unlink()
        for tool in ("bash", "dirname", "git", "grep", "cat"):
            resolved = shutil.which(tool)
            if resolved is None:
                self.fail(f"missing fixture dependency: {tool}")
            (self.bin_dir / tool).symlink_to(resolved)
        self.assertIsNone(shutil.which("crate", path=str(self.bin_dir)))
        blocked = self.run_pre_commit({"PATH": str(self.bin_dir), "EUV_HOOK_PYTHON": sys.executable})
        self.assertNotEqual(blocked.returncode, 0)
        self.assertIn("'crate' not found on PATH", blocked.stdout + blocked.stderr)
        self.assertIn("cargo install --force crate-cli", blocked.stdout + blocked.stderr)
        self.assertNotIn("gate-time snapshot", blocked.stdout + blocked.stderr)

    def test_pre_commit_scopes_docs_and_triggers_workflows(self) -> None:
        self.write("README.md", "# docs only\n")
        self.git("add", "README.md")
        docs = self.run_pre_commit()
        self.assertEqual(docs.returncode, 0, docs.stdout + docs.stderr)
        self.assertFalse(any("cargo test" in command for command in self.logged_commands()))

        self.write(".github/workflows/rust.yml", "name: rust\n# updated\n")
        self.git("add", ".github/workflows/rust.yml")
        workflow = self.run_pre_commit()
        self.assertEqual(workflow.returncode, 0, workflow.stdout + workflow.stderr)
        self.assertTrue(any("crate coverage" in command for command in self.logged_commands()))

    def test_pre_commit_uses_origin_master_as_coverage_base(self) -> None:
        base = self.git("rev-parse", "HEAD")
        self.git("update-ref", "refs/remotes/origin/master", base)
        self.write("app/src/lib.rs", "//! agent base\n")
        self.git("add", "app/src/lib.rs")
        res = self.run_pre_commit()
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        coverage = [command for command in self.logged_commands() if command.startswith("crate coverage")]
        self.assertEqual(len(coverage), 1)
        self.assertIn(f"--base-ref {base}", coverage[0])

    def test_commit_msg_enforces_english_conventional_commits(self) -> None:
        self.assertEqual(self.run_commit_msg("test(hooks): verify agent gates\n").returncode, 0)
        self.assertNotEqual(self.run_commit_msg("feat(hooks): 补全校验\n").returncode, 0)
        self.assertNotEqual(self.run_commit_msg("feat(hooks): " + "x" * 70 + "\n").returncode, 0)

    def test_inherited_git_env_does_not_corrupt_parent_repo(self) -> None:
        parent = self.root / "parent"
        parent.mkdir()
        clean = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}
        subprocess.run(["git", "init", "--quiet", "--initial-branch=master"], cwd=parent, env=clean, check=True)
        (parent / "sentinel").write_text("keep\n", encoding="utf-8")
        subprocess.run(["git", "add", "sentinel"], cwd=parent, env=clean, check=True)
        before = subprocess.run(["git", "write-tree"], cwd=parent, env=clean, check=True, text=True, stdout=subprocess.PIPE).stdout.strip()
        poisoned = dict(clean)
        poisoned.update({"GIT_DIR": str(parent / ".git"), "GIT_INDEX_FILE": str(parent / ".git" / "index"), "GIT_WORK_TREE": str(parent)})
        res = subprocess.run(
            [sys.executable, str(REPO_ROOT / "scripts/test/test-githooks.py"), "AgentGitHooksTests.test_commit_msg_enforces_english_conventional_commits"],
            cwd=REPO_ROOT,
            env=poisoned,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            check=False,
        )
        self.assertEqual(res.returncode, 0, res.stdout + res.stderr)
        after = subprocess.run(["git", "write-tree"], cwd=parent, env=clean, check=True, text=True, stdout=subprocess.PIPE).stdout.strip()
        self.assertEqual(after, before)

    def test_apk_matrix_checks_all_abis_through_the_shared_android_driver(self) -> None:
        workflow = (RUST_WORKFLOW.parent / "build-apk.yml").read_text(encoding="utf-8")
        for target in ANDROID_TARGETS:
            self.assertIn(f"target: {target}", workflow)
        checks = [line.strip() for line in workflow.splitlines() if 'RUSTFLAGS=' in line]
        self.assertEqual(checks, ['RUSTFLAGS="-D warnings" python3 -B scripts/android_cargo.py --target "${{ matrix.target }}"'])
        self.assertLess(workflow.index(checks[0]), workflow.index("python3 scripts/build-android-apk.py"))
        self.assertNotIn("cargo check --workspace --lib --target", workflow)

    def test_windows_native_version_uses_the_configured_interpreter(self) -> None:
        workflow = (RUST_WORKFLOW.parent / "build-clients.yml").read_text(encoding="utf-8")
        native = workflow.split("  build-native:", 1)[1].split("  build-web-wasm:", 1)[0]
        self.assertIn("windows-latest", native)
        self.assertIn("actions/setup-python@", native)
        self.assertIn("python -B scripts/package_version.py", native)
        self.assertLess(native.index("actions/setup-python@"), native.index("python -B scripts/package_version.py"))

    def test_workflow_matches_hook_commands_and_uses_lowercase_names(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        hook = self.hook_sources()
        required = (
            "cargo fmt --all -- --check",
            "python3 -B scripts/package_version.py",
            "bash -n .githooks/pre-commit",
            "bash -n .githooks/commit-msg",
            "python3 -B scripts/test/test-githooks.py",
            "python3 -B scripts/test/test-package-version.py",
            "cargo clippy --workspace --all-targets -- -D warnings",
            "python3 -B scripts/test/workspace_tests.py fast",
            "cargo run --profile fast -p euv-agent-app -- --headless --software --workspace .",
            "cargo run --profile fast -p euv-agent-cli -- --version",
            "cargo run --profile fast -p euv-agent-cli -- --help",
            "cargo run --profile fast -p euv-agent-cli -- status --json --workspace .",
            "crate coverage",
            "--line-threshold 78",
            "--branch-threshold 58",
            "--inc-line-threshold 90",
            "--inc-branch-threshold 70",
            "-- --test-threads=1",
            "python3 -B scripts/test/test-android-cargo.py",
            "python3 -B scripts/test/test-mobile-host-scripts.py",
            "python3 -B scripts/test/test-hot-update-e2e.py",
            "python3 -B scripts/test/test-automation-suites.py",
            "python3 -B scripts/test/run_automation_suites.py --mode ci --with-guest-wasm --json-out target/automation/report.json",
            "path: euv-agent/target/automation/report.json",
            "timeout-minutes: 20\n        run: python3 -B ../euv/scripts/test/ui_verify.py agent",
            "python3 -B ../euv/scripts/test/ui_verify.py agent --agent-root . --suite quick --json-out target/ui/quick.json --timeout 900",
            "path: euv-agent/target/ui/quick.json",
            'RUSTFLAGS="-D warnings" python3 -B scripts/android_cargo.py --target "$target"',
            "armv7-linux-androideabi",
            "armv7a-linux-androideabi",
            "setup-android-ndk",
            "cargo check --workspace --lib --target wasm32-unknown-unknown",
            "cargo check -p euv-agent-session --lib --target wasm32-unknown-unknown --features guest-wasm",
        )
        for fragment in required:
            self.assertIn(fragment, workflow, f"workflow missing {fragment}")
        for fragment in (
            "package_version.py",
            "test-package-version.py",
            "test-android-cargo.py",
            "test-mobile-host-scripts.py",
            "test-hot-update-e2e.py",
            "test-automation-suites.py",
            "run_automation_suites.py",
            "android_cargo.py",
            "armv7-linux-androideabi",
            "wasm32-unknown-unknown",
            "euv-agent-session",
            "euv-agent-cli",
        ):
            self.assertIn(fragment, hook)
        self.assertIn("cargo install --force crate-cli", workflow)
        self.assertIn("\n  build:\n", workflow)
        self.assertIn('target:\n          [aarch64-linux-android, armv7-linux-androideabi, x86_64-linux-android]', workflow)
        self.assertTrue(workflow.startswith("name: rust\n"))
        allowed_jobs = {"check", "tests", "automation", "coverage", "clippy", "build", "wasm-check", "android-check"}
        current_job = None
        for lineno, line in enumerate(workflow.splitlines(), 1):
            job_match = re.match(r"^  ([a-z0-9-]+):\s*$", line)
            if job_match:
                current_job = job_match.group(1)
                continue
            if current_job not in allowed_jobs:
                continue
            match = re.match(r"^\s*(?:-\s+)?name:\s*(.+)$", line)
            if match:
                value = match.group(1).strip()
                self.assertEqual(value, value.lower(), f"uppercase job/step name at {lineno}: {value}")

    def test_timings_report_the_first_failure_without_hiding_its_status(self) -> None:
        self.write("app/src/lib.rs", "//! measure checks\n")
        self.git("add", "app/src/lib.rs")
        result = self.run_pre_commit({"FAIL_PATTERN": "package_version.py"})
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertRegex(result.stdout, r"gate-time ci check [0-9]+ms exit=0")
        self.assertRegex(result.stdout, r"gate-time package versions [0-9]+ms exit=1")
        self.assertNotIn("all staged CI gates passed", result.stdout)
        self.assertNotIn("gate-time ci coverage", result.stdout)

    def test_speed_gates_never_reuse_verdicts_or_omit_fixtures(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        self.write("app/src/lib.rs", "//! gate change\n")
        self.git("add", "app/src/lib.rs")
        for fixture in ("test-cache-cargo.py", "test-staged-snapshot.py", "test-workspace-tests.py", "test-hot-update-e2e.py", "test-automation-suites.py"):
            with self.subTest(fixture=fixture):
                self.assertIn(f"python3 -B scripts/test/{fixture}", workflow)
                failed = self.run_pre_commit({"FAIL_PATTERN": fixture})
                self.assertNotEqual(failed.returncode, 0, fixture)
                self.assertIn(fixture, self.logged_commands())

    def test_repeated_commits_reuse_the_source_path_but_not_a_pass(self) -> None:
        self.write("app/src/lib.rs", "//! revision one\n")
        self.git("add", "app/src/lib.rs")
        probe = self.repo / "scripts/package_version.py"
        probe.write_text(
            "from pathlib import Path\nimport os\n"
            "with open(os.environ['STUB_LOG'], 'a', encoding='utf-8') as fh:\n"
            "    fh.write('snapshot=' + str(Path.cwd()) + '\\n')\n"
            "assert 'unwanted' not in Path('app/src/lib.rs').read_text()\n"
            "assert not Path('old-local-output').exists()\n"
            "Path('old-local-output').write_text('remove before reuse')\n",
            encoding="utf-8",
        )
        self.git("add", "scripts/package_version.py")
        first = self.run_pre_commit()
        self.assertEqual(first.returncode, 0, first.stdout + first.stderr)
        snapshots = [row for row in self.logged_commands() if row.startswith("snapshot=")]
        self.write("app/src/lib.rs", "//! revision two\n")
        self.git("add", "app/src/lib.rs")
        self.write("app/src/lib.rs", "//! unwanted local edit\n")
        second = self.run_pre_commit({"FAIL_PATTERN": "crate coverage"})
        self.assertNotEqual(second.returncode, 0)
        snapshots.extend(row for row in self.logged_commands() if row.startswith("snapshot="))
        self.assertTrue(any(cmd.startswith("crate coverage") for cmd in self.logged_commands()), second.stderr)
        self.assertEqual(len(snapshots), 2, first.stdout + second.stdout)
        self.assertEqual(snapshots[0], snapshots[1])
        self.assertEqual(self.git("show", ":app/src/lib.rs"), "//! revision two")
        self.assertIn("unwanted", (self.repo / "app/src/lib.rs").read_text())
        self.assertFalse((self.repo / "old-local-output").exists())

    def test_rust_build_cache_is_scoped_and_not_used_to_skip_checks(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        lanes = {'tests': 'ci-tests', 'automation': 'ci-automation', 'coverage': 'ci-coverage', 'clippy': 'ci-clippy', 'android-check': 'ci-android-${{ matrix.target }}', 'wasm-check': 'ci-wasm'}
        for key, lane in lanes.items():
            section = workflow.split(f"\n  {key}:\n", 1)[1]
            job = re.split(r"^  [a-z0-9-]+:$", section, maxsplit=1, flags=re.MULTILINE)[0]
            marker = "uses: ./euv-agent/.github/actions/cache-cargo"
            self.assertEqual(job.count(marker), 1, key)
            self.assertLess(job.index("rust-toolchain@"), job.index(marker))
            self.assertIn(f"lane: {lane}", job)
            self.assertNotIn("cache-hit", job)
        self.assertIn("crate-cli", workflow)

    def test_android_matrix_runs_each_abi_with_a_required_aggregate(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        self.assertIn("\n  android-check:\n", workflow)
        matrix = workflow.split("\n  android-check:\n", 1)[1].split("\n  build:\n", 1)[0]
        self.assertIn("fail-fast: true", matrix)
        self.assertIn("target:\n          [aarch64-linux-android, armv7-linux-androideabi, x86_64-linux-android]", matrix)
        self.assertIn("targets: ${{ matrix.target }}", matrix)
        self.assertIn("target: ${{ matrix.target }}", matrix)
        self.assertIn('RUSTFLAGS="-D warnings" python3 -B scripts/android_cargo.py --target "$target"', matrix)
        aggregate = workflow.split("\n  build:\n", 1)[1].split("\n  wasm-check:", 1)[0]
        self.assertIn("needs: android-check", aggregate)
        self.assertIn("if: always()", aggregate)
        self.assertIn("needs.android-check.result", aggregate)
        self.assertIn("needs.build.result == 'success'", workflow)

    def test_release_requires_the_build_job(self) -> None:
        release = RUST_WORKFLOW.read_text(encoding="utf-8").split("\n  release:", 1)[1]
        self.assertIn("build,", release.split("permissions:", 1)[0])
        self.assertIn("needs.build.result == 'success'", release)

    def test_automation_job_gates_packaging_and_release(self) -> None:
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        self.assertIn("\n  automation:\n", workflow)
        auto_job = re.split(r"^  [a-z0-9-]+:$", workflow.split("\n  automation:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
        self.assertIn("needs: [check]", auto_job)
        self.assertIn("timeout-minutes: 35", auto_job)
        self.assertIn("targets: wasm32-unknown-unknown", auto_job)
        self.assertIn("lane: ci-automation", auto_job)
        for name in ("package-android", "package-native", "package-web-wasm", "package-apple"):
            job = re.split(r"^  [a-z0-9-]+:$", workflow.split(f"\n  {name}:\n", 1)[1], maxsplit=1, flags=re.MULTILINE)[0]
            self.assertIn("automation", job.split("if:", 1)[0], name)
        release = workflow.split("\n  release:", 1)[1]
        self.assertIn("automation,", release.split("permissions:", 1)[0])
        self.assertIn("needs.automation.result == 'success'", release)

    def test_hook_files_are_executable(self) -> None:
        for hook in (PRE_COMMIT_HOOK, COMMIT_MSG_HOOK, REPO_ROOT / ".githooks" / "pre_commit.py"):
            self.assertTrue(hook.is_file(), f"missing {hook}")
            self.assertTrue(os.access(hook, os.X_OK), f"not executable: {hook}")

    def test_os_backward_compatibility_guards(self) -> None:
        rust_wf = RUST_WORKFLOW.read_text(encoding="utf-8")
        clients_wf = (REPO_ROOT / ".github" / "workflows" / "build-clients.yml").read_text(encoding="utf-8")
        apk_wf = (REPO_ROOT / ".github" / "workflows" / "build-apk.yml").read_text(encoding="utf-8")
        pages_wf = (REPO_ROOT / ".github" / "workflows" / "pages.yml").read_text(encoding="utf-8")
        web_action = (REPO_ROOT / ".github" / "actions" / "build-web-bundle" / "action.yml").read_text(encoding="utf-8")
        ndk_action = (REPO_ROOT / ".github" / "actions" / "setup-android-ndk" / "action.yml").read_text(encoding="utf-8")
        index_html = (REPO_ROOT / "web" / "index.html").read_text(encoding="utf-8")
        apk_script = (REPO_ROOT / "scripts" / "build-android-apk.py").read_text(encoding="utf-8")
        ios_script = (REPO_ROOT / "scripts" / "build-ios-sim-app.py").read_text(encoding="utf-8")

        for label, text in (
            ("rust.yml", rust_wf),
            ("build-clients.yml", clients_wf),
            ("pages.yml", pages_wf),
            ("build-web-bundle", web_action),
        ):
            self.assertNotIn("+simd128", text, label)
            self.assertNotIn("--enable-simd", text, label)

        for label, text in (("rust.yml", rust_wf), ("build-clients.yml", clients_wf)):
            self.assertIn('EUV_LINUX_GLIBC="2.28"', text, label)
            self.assertIn('EUV_LINUX_DEB_EXTRA_DEPENDS="libxkbcommon0"', text, label)
            self.assertIn("cargo zigbuild", text, label)
            self.assertIn("+crt-static", text, label)
            self.assertIn('MACOSX_DEPLOYMENT_TARGET="10.15"', text, label)
            self.assertIn('MACOSX_DEPLOYMENT_TARGET="11.0"', text, label)
            self.assertIn("-Wl,-weak_framework,ScreenCaptureKit", text, label)
            self.assertIn("14.0", text, label)
            self.assertIn("-p euv-agent-cli --bin euv-agent-cli", text, label)
            self.assertIn('objdump -T "${CLI_BIN}"', text, label)
            self.assertIn('objdump -p "${CLI_BIN}"', text, label)
            self.assertIn('otool -l "${CLI_BIN}"', text, label)
            self.assertIn('otool -L "${CLI_BIN}"', text, label)
            self.assertIn('"${CLI_BIN}" --version', text, label)

        for label, text in (("rust.yml", rust_wf), ("build-apk.yml", apk_wf), ("setup-android-ndk", ndk_action)):
            self.assertIn('NDK_API_LEVEL="24"', text, label)
            self.assertIn("head -n 1", text, label)
        for label, text in (("rust.yml", rust_wf), ("build-apk.yml", apk_wf)):
            self.assertIn("^(minSdkVersion|sdkVersion):'24'$", text, label)
            self.assertNotIn('grep -F "sdkVersion:\'24\'"', text, label)

        self.assertIn('MIN_SDK_LEVEL = "24"', apk_script)
        self.assertIn("STYLES_V29_XML", apk_script)
        self.assertIn("private Object activeAudioFocusRequest = null;", apk_script)
        self.assertIn("Build.VERSION.SDK_INT >= 31 && SpeechRecognizer.isOnDeviceRecognitionAvailable", apk_script)
        self.assertIn('IOS_MIN_OS_VERSION = "14.0"', ios_script)
        self.assertIn("<key>MinimumOSVersion</key>", ios_script)
        self.assertIn('"IPHONEOS_DEPLOYMENT_TARGET": IOS_MIN_OS_VERSION', ios_script)

        self.assertNotIn("globalThis", index_html)
        self.assertIn("top: 0;\n        right: 0;\n        bottom: 0;\n        left: 0;", index_html)
        self.assertIn("fallbackResp.arrayBuffer()", index_html)


if __name__ == "__main__":
    unittest.main(verbosity=2)
