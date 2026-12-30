#!/usr/bin/env python3
"""Verify the mobile builders use the project's Cargo version, not the UI library's."""
from __future__ import annotations

import os
import plistlib
import re
import runpy
import subprocess
import sys
import tempfile
import textwrap
import tomllib
import unittest
from pathlib import Path
from unittest import mock
from xml.etree import ElementTree

SCRIPTS = Path(__file__).resolve().parents[1]
RUST_WORKFLOW = SCRIPTS.parent / ".github/workflows/rust.yml"
sys.path.insert(0, str(SCRIPTS))
ANDROID = runpy.run_path(str(SCRIPTS / "build-android-apk.py"))
APPLE = runpy.run_path(str(SCRIPTS / "build-ios-sim-app.py"))


class PackageVersionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.manifest = Path(temporary.name) / "Cargo.toml"
        self.manifest.write_text(
            "[workspace]\nmembers = ['app']\n[workspace.package]\nversion = '2.7.9'\n"
            "[workspace.dependencies]\neuv = '0.72.0'\n", encoding="utf-8"
        )
        app = self.manifest.parent / "app"
        (app / "src").mkdir(parents=True)
        (app / "src/lib.rs").touch()
        (app / "Cargo.toml").write_text(
            "[package]\nname = 'euv-agent-app'\nversion.workspace = true\nedition = '2024'\n",
            encoding="utf-8",
        )

    def test_version_cli_rejects_stale_ambiguous_or_empty_overrides_without_writes(self) -> None:
        root = self.manifest.parent
        script = root / "scripts" / "package_version.py"
        script.parent.mkdir()
        script.write_bytes((SCRIPTS / "package_version.py").read_bytes())
        lock = root / "Cargo.lock"
        version = "2.7.9"

        def resolve(*options):
            return subprocess.run(
                [sys.executable, "-B", str(script), *options], cwd=root, timeout=20,
                capture_output=True, text=True, env=dict(os.environ, CARGO_NET_OFFLINE="true"),
            )

        for options in ((), ("--version", version), (f"--version={version}",)):
            result = resolve(*options)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stdout.strip(), version)
            self.assertFalse(lock.exists())
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, timeout=20, check=True)
        before = lock.read_bytes()
        for options in (
            ("--version", "9.9.9"), ("--version=",), ("--version", "  "), ("--version",),
            ("--ver", version), ("--version", "9.9.9", "--version", version),
        ):
            with self.subTest(options=options):
                result = resolve(*options)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(result.stdout, "")
                self.assertTrue(result.stderr.strip())
                self.assertEqual(lock.read_bytes(), before)
        self.assertFalse((root / "dist").exists())

    def setup_job(self):
        workflow = RUST_WORKFLOW.read_text(encoding="utf-8")
        setup = workflow.split("\n  setup:\n", 1)[1]
        return re.split(r"^  [a-z0-9-]+:$", setup, maxsplit=1, flags=re.MULTILINE)[0]

    def setup_read_script(self):
        step = self.setup_job().split("      - name: Read workspace metadata\n", 1)[1]
        step = re.split(r"^      - name: ", step, maxsplit=1, flags=re.MULTILINE)[0]
        return textwrap.dedent(step.split("        run: |\n", 1)[1])

    def test_client_version_steps_have_a_tomllib_capable_python(self):
        workflow = (RUST_WORKFLOW.parent / "build-clients.yml").read_text(encoding="utf-8")
        jobs = re.split(r"^  (build-[a-z0-9-]+):$", workflow, flags=re.MULTILINE)
        observed = set()
        for name, body in zip(jobs[1::2], jobs[2::2], strict=True):
            with self.subTest(job=name):
                before, separator, _ = body.partition("scripts/package_version.py")
                if not separator:
                    before, separator, _ = body.partition(".github/actions/build-web-bundle")
                self.assertTrue(separator, f"{name} has no project version check")
                self.assertIn("actions/setup-python@", before)
                interpreter = re.search(r"python-version: ['\"]3\.(\d+)['\"]", before)
                if interpreter is None:
                    self.fail(f"{name} must pin a Python minor version")
                self.assertGreaterEqual(int(interpreter.group(1)), 11)
                observed.add(name)
        self.assertEqual(observed, {"build-native", "build-web-wasm", "build-apple"})

    def test_setup_uses_the_version_script_and_token_only_sibling_checkout(self):
        setup = self.setup_job()
        checkout = "uses: ./euv-agent/.github/actions/checkout-siblings"
        self.assertIn(checkout, setup)
        self.assertIn("token: ${{ secrets.SIBLING_REPO_TOKEN }}", setup)
        self.assertNotIn("euv-ref:", setup)
        self.assertNotIn("hyperlane-ref:", setup)
        self.assertIn("python3 -B scripts/package_version.py", setup)
        self.assertNotIn("tomllib", setup)
        self.assertLess(setup.index(checkout), setup.index("- name: Read workspace metadata"))

    def _env_with_current_python3(self, directory: Path, **extra: str) -> dict[str, str]:
        env = dict(os.environ, **extra)
        if os.name == "posix" and sys.executable:
            shim_dir = directory / "py3-shim"
            shim_dir.mkdir(parents=True, exist_ok=True)
            py3_shim = shim_dir / "python3"
            if not py3_shim.exists():
                py3_shim.symlink_to(sys.executable)
            existing_path = env.get("PATH", "")
            env["PATH"] = f"{shim_dir}{os.pathsep}{existing_path}" if existing_path else str(shim_dir)
        return env

    def test_setup_shell_reads_real_cargo_metadata_offline(self):
        script = self.setup_read_script()
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / "github-output"
            env = self._env_with_current_python3(
                Path(directory),
                BRANCH_NAME="master",
                GITHUB_OUTPUT=str(output),
                CARGO_NET_OFFLINE="true",
            )
            result = subprocess.run(
                ["bash", "-c", script], cwd=SCRIPTS.parent, env=env,
                capture_output=True, encoding="utf-8", check=False,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            values = dict(line.split("=", 1) for line in output.read_text(encoding="utf-8").splitlines())
            self.assertRegex(values["version"], r"^[0-9]+\.[0-9]+\.[0-9]+$")
            self.assertEqual(values["tag"], f"v{values['version']}")
            self.assertEqual(values["package_name"], "euv-agent")
            self.assertEqual(values["branch_name"], "master")

    def test_mobile_manifests_match_the_workspace(self):
        version = ANDROID["read_workspace_version"](self.manifest)
        manifest = ElementTree.fromstring(ANDROID["render_manifest_xml"](
            version, ANDROID["compute_version_code"](version), "35"
        ))
        android = "{http://schemas.android.com/apk/res/android}"
        self.assertEqual(manifest.get(android + "versionName"), "2.7.9")
        self.assertEqual(manifest.get(android + "versionCode"), "20709")
        version = APPLE["read_workspace_version"](self.manifest)
        plist = plistlib.loads(APPLE["render_info_plist"](
            version, str(APPLE["compute_build_number"](version)), "dev.euv.agent"
        ).encode())
        self.assertEqual(plist["CFBundleShortVersionString"], "2.7.9")
        self.assertEqual(plist["CFBundleVersion"], "20709")

    def test_generated_mobile_profiles_disable_incremental_compilation(self):
        euv_root = SCRIPTS.parent.parent / "euv"
        build_root = self.manifest.parent / "mobile-hosts"
        android_manifest = build_root / "android" / "rust" / "Cargo.toml"
        ios_manifest = build_root / "ios" / "Cargo.toml"
        with mock.patch.dict(
            ANDROID["generate_host_project"].__globals__,
            {"run_checked": lambda *args, **kwargs: None},
        ):
            ANDROID["generate_host_project"](
                self.manifest.parent, euv_root, build_root / "android", "2.7.9", 20709, "35", "auto"
            )
        with mock.patch.dict(
            APPLE["generate_ios_host_project"].__globals__,
            {"write_ios_icons": lambda *args: None},
        ):
            APPLE["generate_ios_host_project"](
                repo_root=self.manifest.parent,
                euv_root=euv_root,
                build_dir=build_root / "ios",
                app_bundle=build_root / "ios" / "EuvAgent.app",
                version="2.7.9",
                build_number="20709",
                bundle_id="dev.euv.agent",
                render_mode="hardware",
            )

        for manifest_path in (android_manifest, ios_manifest):
            with self.subTest(manifest=str(manifest_path.relative_to(build_root))):
                manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
                self.assertIs(manifest["profile"].get("dev", {}).get("incremental"), False)
                self.assertIs(manifest["profile"].get("release", {}).get("incremental"), False)

    def test_web_action_uses_the_locked_dependency_and_rejects_drift(self):
        root = self.manifest.parent
        action = (SCRIPTS.parent / ".github/actions/build-web-bundle/action.yml").read_text(encoding="utf-8")
        shell = action.split("      run: |\n", 1)[1].split("\n    - name:", 1)[0]
        shell = "\n".join(line.removeprefix("        ") for line in shell.splitlines())
        scripts = root / "scripts"
        scripts.mkdir()
        (scripts / "package_version.py").write_bytes((SCRIPTS / "package_version.py").read_bytes())
        (root / "binding/src").mkdir(parents=True)
        (root / "binding/src/lib.rs").touch()
        binding = root / "binding/Cargo.toml"
        binding.write_text('[package]\nname = "wasm-bindgen"\nversion = "0.2.130"\n', encoding="utf-8")
        self.manifest.write_text(self.manifest.read_text(encoding="utf-8").replace(
            "members = ['app']", "members = ['app']\nexclude = ['binding']"), encoding="utf-8")
        with (root / "app/Cargo.toml").open("a", encoding="utf-8") as manifest:
            manifest.write('[dependencies]\nwasm-bindgen = { path = "../binding" }\n')
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=root, capture_output=True, check=True)
        lock = (root / "Cargo.lock").read_bytes()
        outputs = root / "out"

        def resolve(override):
            outputs.unlink(missing_ok=True)
            env = self._env_with_current_python3(
                root,
                GITHUB_OUTPUT=str(outputs),
                VERSION_OVERRIDE=override,
                CARGO_NET_OFFLINE="true",
            )
            return subprocess.run(["bash", "-c", shell], cwd=root, capture_output=True, text=True, env=env)

        for override in ("", "2.7.9"):
            result = resolve(override)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(outputs.read_text().splitlines(), ["workspace=2.7.9", "wasm_bindgen=0.2.130"])
        self.assertNotEqual(resolve("2.7.8").returncode, 0)
        self.assertFalse(outputs.read_bytes())
        binding.write_text(binding.read_text().replace("0.2.130", "0.2.131"), encoding="utf-8")
        self.assertNotEqual(resolve("").returncode, 0)
        self.assertFalse(outputs.read_bytes())
        self.assertEqual((root / "Cargo.lock").read_bytes(), lock)

    def test_host_cargo_builds_force_incremental_off_and_preserve_environment(self):
        class CargoBuildStarted(Exception):
            pass

        def capture_cargo_env(builder, arguments, replacements):
            captured = {}

            def fake_run(cmd, **kwargs):
                if cmd[:2] != ["cargo", "build"]:
                    raise AssertionError(f"Unexpected command before Cargo build: {cmd}")
                captured.update(kwargs["env"])
                raise CargoBuildStarted

            with (
                mock.patch.dict(os.environ, {"CARGO_INCREMENTAL": "1", "EUV_PACKAGE_TEST_KEEP": "kept"}),
                mock.patch.dict(builder["main"].__globals__, replacements),
                mock.patch.object(subprocess, "run", side_effect=fake_run),
                mock.patch.object(sys, "argv", [builder["__file__"], *arguments]),
            ):
                with self.assertRaises(CargoBuildStarted):
                    builder["main"]()
            return captured

        sdk_root = self.manifest.parent / "sdk"
        for relative in (
            "platforms/android-35/android.jar",
            "build-tools/35.0.0/aapt2",
            "build-tools/35.0.0/d8",
            "build-tools/35.0.0/zipalign",
            "build-tools/35.0.0/apksigner",
        ):
            path = sdk_root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.touch()
        android_env = capture_cargo_env(
            ANDROID,
            ["--abi", "arm64-v8a"],
            {
                "detect_android_sdk": lambda: sdk_root,
                "detect_android_ndk": lambda sdk: self.manifest.parent / "ndk",
                "detect_host_tag": lambda: "test-host",
                "resolve_ndk_linker": lambda *args: Path("/test/linker"),
                "generate_host_project": lambda *args, **kwargs: None,
                "read_workspace_version": lambda *args: "2.7.9",
            },
        )
        ios_env = capture_cargo_env(
            APPLE,
            [],
            {
                "platform": mock.Mock(system=mock.Mock(return_value="Darwin")),
                "generate_ios_host_project": lambda *args, **kwargs: None,
                "read_workspace_version": lambda *args: "2.7.9",
            },
        )

        for name, cargo_env in (("android", android_env), ("ios", ios_env)):
            with self.subTest(builder=name):
                self.assertEqual(cargo_env["CARGO_INCREMENTAL"], "0")
                self.assertEqual(cargo_env["EUV_PACKAGE_TEST_KEEP"], "kept")
        self.assertEqual(android_env["CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER"], "/test/linker")
        self.assertEqual(android_env["CC_aarch64_linux_android"], "/test/linker")
        self.assertEqual(android_env["AR_aarch64_linux_android"], str(self.manifest.parent / "ndk/toolchains/llvm/prebuilt/test-host/bin/llvm-ar"))

    def test_missing_version_fails_instead_of_publishing_a_fallback(self):
        self.manifest.write_text("[workspace]\nmembers = ['app']\n", encoding="utf-8")
        for builder in (ANDROID, APPLE):
            with self.subTest(builder=builder["__file__"]), self.assertRaises(ValueError):
                builder["read_workspace_version"](self.manifest)

    def test_reject_a_stale_packaging_version(self):
        for builder in (ANDROID, APPLE):
            with self.subTest(builder=builder["__file__"]), self.assertRaises(ValueError):
                builder["read_workspace_version"](self.manifest, "2.7.8")
            self.assertEqual(builder["read_workspace_version"](self.manifest, "2.7.9"), "2.7.9")

    def test_missing_manifest_version_rejects_cargo_synthesized_default(self):
        self.manifest.write_text("[workspace]\nmembers = ['app']\n", encoding="utf-8")
        (self.manifest.parent / "app/Cargo.toml").write_text(
            "[package]\nname = 'euv-agent-app'\nedition = '2024'\n", encoding="utf-8"
        )
        for builder in (ANDROID, APPLE):
            with self.subTest(builder=builder["__file__"]), self.assertRaisesRegex(
                ValueError, "one numeric project version"
            ):
                builder["read_workspace_version"](self.manifest)

    def test_reject_an_explicit_empty_packaging_version(self):
        for builder in (ANDROID, APPLE):
            for expected in ("", "   "):
                with self.subTest(builder=builder["__file__"], expected=expected), self.assertRaisesRegex(
                    ValueError, "does not match"
                ):
                    builder["read_workspace_version"](self.manifest, expected)

    def test_android_signing_spec_supports_base64_release_env_and_fail_fast(self):
        import base64

        staging = self.manifest.parent / "signing-stage"
        fake_home = self.manifest.parent / "fake-home"
        fake_android = fake_home / ".android"
        fake_android.mkdir(parents=True)

        payload = b"dummy-pkcs12-keystore-bytes"
        b64 = base64.b64encode(payload).decode("ascii")
        clean_env = {
            "EUV_AGENT_ANDROID_KEYSTORE": "",
            "EUV_ANDROID_KEYSTORE": "",
            "EUV_AGENT_ANDROID_KEYSTORE_BASE64": "",
            "EUV_ANDROID_KEYSTORE_BASE64": b64,
            "EUV_AGENT_ANDROID_KEYSTORE_PASS": "",
            "EUV_ANDROID_KEYSTORE_PASS": "ci-pass",
            "EUV_AGENT_ANDROID_KEY_PASS": "",
            "EUV_ANDROID_KEY_PASS": "ci-key-pass",
            "EUV_AGENT_ANDROID_KEY_ALIAS": "",
            "EUV_ANDROID_KEY_ALIAS": "euv-agent",
            "EUV_ANDROID_REQUIRE_RELEASE_KEYSTORE": "1",
        }
        with mock.patch.dict(os.environ, clean_env, clear=False):
            ks_path, ks_pass, key_pass, alias, temp_ks = ANDROID["resolve_signing_spec"](staging)
            self.assertEqual(ks_path, temp_ks)
            self.assertEqual(ks_path.read_bytes(), payload)
            self.assertEqual(ks_pass, "ci-pass")
            self.assertEqual(key_pass, "ci-key-pass")
            self.assertEqual(alias, "euv-agent")

        missing_env = dict(clean_env, EUV_ANDROID_KEYSTORE_BASE64="")
        with (
            mock.patch.dict(os.environ, missing_env, clear=False),
            mock.patch.object(Path, "home", return_value=fake_home),
            self.assertRaisesRegex(RuntimeError, "Release Android signing keystore is required"),
        ):
            ANDROID["resolve_signing_spec"](staging)

        release_ks = fake_android / "euv-agent-release.keystore"
        release_ks.write_bytes(payload)
        (fake_android / "euv-agent-release.env").write_text(
            "EUV_ANDROID_KEYSTORE_PASS=local-pass\nEUV_ANDROID_KEY_ALIAS=euv-agent\n",
            encoding="utf-8",
        )
        auto_env = dict(
            missing_env,
            EUV_ANDROID_KEYSTORE_PASS="",
            EUV_ANDROID_KEY_PASS="",
            EUV_ANDROID_KEY_ALIAS="",
        )
        with (
            mock.patch.dict(os.environ, auto_env, clear=False),
            mock.patch.object(Path, "home", return_value=fake_home),
        ):
            ks_path, ks_pass, key_pass, alias, temp_ks = ANDROID["resolve_signing_spec"](staging)
            self.assertEqual(ks_path, release_ks)
            self.assertIsNone(temp_ks)
            self.assertEqual(ks_pass, "local-pass")
            self.assertEqual(key_pass, "local-pass")
            self.assertEqual(alias, "euv-agent")


if __name__ == "__main__":
    unittest.main()
