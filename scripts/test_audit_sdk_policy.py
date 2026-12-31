"""Exercise the real SDK audit CLI against disposable Cargo/TOML fixtures."""

from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest

ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / "scripts/audit_sdk_policy.py"
BASE = (ROOT / "Cargo.toml").read_text()
PIN = "17109f07a5a7f75b484de73404341b40497c957a"
SOURCE = "https://github.com/zed-industries/gpui"
PATCH = '\n[patch.crates-io]\naccesskit_atspi_common = { path = "third_party/accesskit_atspi_common", version = "=0.19.1" }\n'


class SdkPolicyTests(unittest.TestCase):
    def check_case(self, name, expected, manifest=BASE, *, files=None, default_root=False):
        with tempfile.TemporaryDirectory(prefix="liora-policy-test-") as temporary:
            root = Path(temporary)
            (root / "Cargo.toml").write_text(manifest)
            shutil.copyfile(ROOT / "Cargo.lock", root / "Cargo.lock")
            shutil.copyfile(ROOT / "LICENSE.md", root / "LICENSE.md")
            for member in tomllib.loads(BASE)["workspace"]["members"]:
                directory = root / member
                directory.mkdir(parents=True)
                shutil.copyfile(ROOT / member / "Cargo.toml", directory / "Cargo.toml")
                if member.startswith("crates/"):
                    shutil.copyfile(ROOT / member / "LICENSE.md", directory / "LICENSE.md")
                readme = ROOT / member / "README.md"
                if readme.exists():
                    shutil.copyfile(readme, directory / "README.md")
            for relative, content in (files or {}).items():
                path = root / relative
                path.parent.mkdir(parents=True, exist_ok=True)
                if content is None:
                    path.unlink()
                else:
                    path.write_text(content)
            command = [sys.executable, str(AUDIT), str(root)]
            if default_root:
                script = root / "scripts/audit_sdk_policy.py"
                script.parent.mkdir()
                shutil.copyfile(AUDIT, script)
                command = [sys.executable, str(script)]
            result = subprocess.run(
                command, cwd=root.parent, capture_output=True, text=True, check=False,
            )
            print(f"{name}: exit={result.returncode}")
            self.assertEqual(result.returncode, expected, result.stdout + result.stderr)
            return result

    def test_clean_controls(self):
        self.check_case("baseline", 0)

    def test_sdk_cannot_require_git_only_image_feature(self):
        # Cargo validates feature names against registry manifests during packaging.
        path = "crates/liora-components/Cargo.toml"
        base = (ROOT / path).read_text()
        for index, bad in enumerate((
            base.replace("gpui.workspace = true", 'gpui = { workspace = true, features = ["image"] }'),
            base.replace("[features]", '[features]\nraster = ["gpui/image"]'),
        )):
            with self.subTest(case=index):
                result = self.check_case("git-only-image", 1, files={path: bad})
                self.assertIn("gpui/image", result.stderr)

    def test_cargo_config_allows_only_the_approved_root_mirror(self):
        path = ".cargo/config.toml"
        mirror = (ROOT / path).read_text(encoding="utf-8")
        self.check_case("approved-root-mirror", 0, files={path: mirror})
        cases = {
            "other-mirror": {path: mirror.replace("https://rsproxy.cn", "https://example.invalid")},
            "mirror-with-patch": {path: mirror + PATCH},
            "extra-local-source": {path: mirror + '\n[source.vendor]\ndirectory = "vendor"\n'},
            "legacy-root-config": {".cargo/config": mirror},
            "member-mirror": {"crates/liora-core/" + path: mirror},
        }
        for name, files in cases.items():
            with self.subTest(name=name):
                self.check_case(name, 1, files=files)

    def test_effective_publishability(self):
        base = BASE.replace('members = [\n', 'members = [\n    "crates/policy-library",\n', 1)
        for name, field, inherited, publishable in [
            ("omitted", "", None, True),
            ("true", "publish = true", None, True),
            ("false", "publish = false", None, False),
            ("registry", 'publish = ["private-registry"]', None, True),
            ("registries", 'publish = ["crates-io", "private-registry"]', None, True),
            ("empty-registries", "publish = []", None, False),
            ("uninherited-default", "", "false", True),
            ("local-false", "publish = false", "true", False),
            ("inherited-true", "publish.workspace = true", "true", True),
            ("inherited-false", "publish.workspace = true", "false", False),
            ("inherited-registry", "publish.workspace = true", '["private-registry"]', True),
            ("inherited-empty", "publish = { workspace = true }", "[]", False),
            ("inherited-extra-key", "publish = { workspace = true, unused = false }", "true", True),
        ]:
            manifest = base + ("\n[workspace.package]\npublish = " + inherited + "\n"
                               if inherited is not None else "")
            for kind in ("dependencies", "build-dependencies", "dev-dependencies",
                         "target.'cfg(unix)'.dependencies", "target.'cfg(unix)'.build-dependencies",
                         "target.'cfg(unix)'.dev-dependencies"):
                with self.subTest(publish=name, kind=kind):
                    library = ('[package]\nname = "policy-library"\nversion = "0.1.0"\nedition = "2024"\n'
                               + field + "\n[" + kind + "]\ngpui_platform.workspace = true\n")
                    expected = int(publishable and not kind.endswith("dev-dependencies"))
                    result = self.check_case(name + ":" + kind, expected, manifest, files={
                        "crates/policy-library/Cargo.toml": library,
                        "crates/policy-library/src/lib.rs": "",
                    })
                    if expected:
                        self.assertIn("gpui_platform must stay app/example-only", result.stderr)

    def test_invalid_publish_values_fail(self):
        base = BASE.replace('members = [\n', 'members = [\n    "crates/policy-library",\n', 1)
        for field, workspace in [
            ('"false"', ""), ("0", ""), ("1", ""), ("[false]", ""), ('["private", 1]', ""),
            ("{}", ""), ("{ workspace = false }", ""), ("{ workspace = 1 }", ""),
            ("{ workspace = true }", ""),
            ("{ workspace = true }", "\n[workspace.package]\n"),
            ("{ workspace = true }", '\n[workspace.package]\npublish = "false"\n'),
            ("{ workspace = true }", "\n[workspace.package]\npublish = 0\n"),
            ("{ workspace = true }", "\n[workspace.package]\npublish = [false]\n"),
            ("{ workspace = true }", "\n[workspace.package]\npublish = { workspace = true }\n"),
        ]:
            with self.subTest(publish=field, workspace=workspace):
                result = self.check_case("invalid-publish:" + field, 1, base + workspace, files={
                    "crates/policy-library/Cargo.toml":
                        '[package]\nname = "policy-library"\nversion = "0.1.0"\npublish = ' + field + "\n",
                    "crates/policy-library/src/lib.rs": "",
                })
                self.assertIn("SDK policy FAILED:", result.stderr)

    def test_protected_sdk_requires_explicit_true(self):
        core_path = "crates/liora-core/Cargo.toml"
        core = (ROOT / core_path).read_text()
        for publish in ("", "false", "[]", '["crates-io"]', '["private-registry"]', "{ workspace = true }"):
            with self.subTest(publish=publish):
                field = "publish = " + publish if publish else ""
                result = self.check_case("protected-sdk:" + (publish or "omitted"), 1,
                                         BASE + "\n[workspace.package]\npublish = true\n",
                                         files={core_path: core.replace("publish = true", field)})
                if publish:
                    self.assertIn("liora-core should be publishable to crates.io", result.stderr)

    def test_default_root_cli(self):
        self.check_case("default-root-baseline", 0, default_root=True)
        base = BASE.replace('members = [\n', 'members = [\n    "crates/policy-library",\n', 1)
        for name, field, workspace, expected in [
            ("omitted", "", "", 1),
            ("false", "publish = false", "", 0),
            ("inherited-registry", "publish.workspace = true",
             '\n[workspace.package]\npublish = ["private-registry"]\n', 1),
            ("invalid", 'publish = "false"', "", 1),
        ]:
            with self.subTest(publish=name):
                result = self.check_case("default-root:" + name, expected, base + workspace,
                                         default_root=True, files={
                    "crates/policy-library/Cargo.toml":
                        '[package]\nname = "policy-library"\nversion = "0.1.0"\n' + field
                        + "\n[dependencies]\ngpui_platform.workspace = true\n",
                    "crates/policy-library/src/lib.rs": "",
                })
                if expected:
                    self.assertIn("SDK policy FAILED:", result.stderr)

    def test_override_negative_controls(self):
        cases = {
            "former-accesskit-exception": PATCH,
            "gpui-registry": '\n[patch.crates-io]\ngpui = { path = "third_party/zed/crates/gpui" }\n',
            "gpui-official-source": '\n[patch."https://github.com/zed-industries/gpui"]\ngpui = { path = "third_party/zed/crates/gpui" }\n',
            "quoted-forbidden": "\n[patch.'crates-io']\ngpui = { path = 'bad' }\n",
            "dotted-forbidden": "\n[patch]\n'crates-io'.gpui.path = 'bad'\n",
            "alternate-source": '\n[patch."https://example.invalid/index"]\naccesskit_atspi_common = { path = "third_party/accesskit_atspi_common" }\n',
            "replace": '\n[replace]\n"accesskit_atspi_common:0.19.1" = { path = "third_party/accesskit_atspi_common" }\n',
            "source-table": '\n[source.crates-io]\nreplace-with = "other"\n',
        }
        for name, patch in cases.items():
            with self.subTest(name=name):
                self.check_case(name, 1, BASE + patch)

    def test_official_source_negative_controls(self):
        cases = {
            "wrong-revision": BASE.replace(PIN, "a" * 40),
            "gpui-fork": BASE.replace(SOURCE, "https://example.invalid/fork"),
            "mixed-gpui-source": BASE.replace(SOURCE, "https://github.com/yhyzgn/liora", 1),
            "wrong-platform-version": BASE.replace('gpui_platform = { version = "=0.3.0"',
                                                   'gpui_platform = { version = "0.2.2"'),
            "gpui-no-fallback": BASE.replace('version = "=0.3.0", git =', 'git ='),
            "gpui-loose-fallback": BASE.replace('version = "=0.3.0"', 'version = "0.3.0"'),
            "malformed-root": "[workspace",
        }
        for name, manifest in cases.items():
            with self.subTest(name=name):
                self.assertNotEqual(manifest, BASE)
                self.check_case(name, 1, manifest)

    def test_implicit_sdk_member_cannot_escape_source_policy(self):
        core_path = "crates/liora-core/Cargo.toml"
        core = (ROOT / core_path).read_text()
        manifest = BASE.replace('    "crates/liora-core",\n', "")
        override = core.replace("gpui.workspace = true", 'gpui = { path = "../../third_party/zed/crates/gpui" }')
        self.check_case("implicit-sdk-member-gpui-path", 1, manifest, files={core_path: override})
        self.check_case("implicit-sdk-member-patch", 1, manifest, files={core_path: core + PATCH})

    def test_official_lock_controls(self):
        lock = (ROOT / "Cargo.lock").read_text()
        # Simulate lockfile drift independently of the workspace manifest.
        for package in ("gpui", "gpui_platform"):
            entry = f'name = "{package}"\nversion = "0.3.0"\nsource = "git+{SOURCE}?rev={PIN}#{PIN}"'
            self.assertIn(entry, lock)
            registry = f'name = "{package}"\nversion = "0.3.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"'
            cases = {
                "registry": lock.replace(entry, registry),
                "wrong-version": lock.replace(entry, entry.replace("0.3.0", "0.2.2")),
                "wrong-revision": lock.replace(entry, entry.replace("#" + PIN, "#" + "b" * 40)),
                "duplicate": lock + '\n[[package]]\n' + registry,
                "missing": lock.replace(entry, 'name = "other"\nversion = "0.3.0"'),
            }
            for name, content in cases.items():
                with self.subTest(package=package, name=name):
                    self.check_case(package + ":" + name, 1, files={"Cargo.lock": content})
        self.check_case("malformed-lock", 1, files={"Cargo.lock": "[[package]"})
        self.check_case("missing-lock", 1, files={"Cargo.lock": None})

    def test_accesskit_adapter_lock_controls(self):
        # An adapter can keep its package name while changing its provenance.
        lock = (ROOT / "Cargo.lock").read_text()
        name = 'name = "accesskit_atspi_common"'
        prefix, entry = lock.split(name)
        source = 'source = "registry+https://github.com/rust-lang/crates.io-index"'
        self.assertIn(source, entry.split("[[package]]", 1)[0])
        cases = {
            "path": prefix + name + entry.replace(source, "", 1),
            "git": prefix + name + entry.replace(source, 'source = "git+https://example.invalid/adapter"', 1),
            "missing": prefix + 'name = "other"' + entry,
            "duplicate": lock + '\n[[package]]\n' + name + '\n' + source,
        }
        for case, content in cases.items():
            with self.subTest(case=case):
                result = self.check_case("adapter:" + case, 1, files={"Cargo.lock": content})
                self.assertIn("accesskit_atspi_common", result.stderr)

    def test_sdk_and_config_negative_controls(self):
        core_path = "crates/liora-core/Cargo.toml"
        core = (ROOT / core_path).read_text()
        cases = {
            "sdk-patch": {core_path: core + PATCH},
            "sdk-path-gpui": {core_path: core.replace("gpui.workspace = true", 'gpui = { path = "../../third_party/zed/crates/gpui" }')},
            "sdk-renamed-gpui": {core_path: core + '\n[dependencies.renamed]\npackage = "gpui"\npath = "../../third_party/zed/crates/gpui"\n'},
            "sdk-not-publishable": {core_path: core.replace("publish = true", "publish = false")},
            "sdk-wrong-license": {core_path: core.replace("Apache-2.0", "MIT")},
            "sdk-truncated-license": {"crates/liora-core/LICENSE.md": "Apache License"},
            "sdk-empty-readme": {"crates/liora-core/README.md": ""},
            "config-source": {".cargo/config.toml": '[source.crates-io]\nreplace-with = "other"\n'},
            "config-patch": {".cargo/config": PATCH},
            "config-paths": {".cargo/config.toml": 'paths = ["other"]\n'},
            "member-config-source": {"crates/.cargo/config.toml": '[source.crates-io]\nreplace-with = "other"\n'},
            "malformed-config": {".cargo/config.toml": "[source"},
        }
        for name, files in cases.items():
            with self.subTest(name=name):
                self.check_case(name, 1, files=files)


if __name__ == "__main__":
    unittest.main()
