"""Focused regressions for portable extraction and installer cleanup reporting."""

import gzip
import io
import subprocess
import tarfile
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import scripts.runtime_verify as runtime_verify


class VerifyTarGzTests(unittest.TestCase):
    def write_archive(self, path: Path, members: list[tuple[tarfile.TarInfo, bytes | None]]) -> None:
        with path.open("wb") as raw:
            with gzip.GzipFile(fileobj=raw, mode="wb", mtime=0) as compressed:
                with tarfile.open(fileobj=compressed, mode="w") as archive:
                    for member, content in members:
                        member.mtime = 0
                        if content is None:
                            archive.addfile(member)
                        else:
                            member.size = len(content)
                            archive.addfile(member, io.BytesIO(content))

    @staticmethod
    def file_member(name: str, content: bytes) -> tuple[tarfile.TarInfo, bytes]:
        member = tarfile.TarInfo(name)
        return member, content

    def run_with_legacy_default(self, archive: Path, root: Path) -> runtime_verify.CheckResult:
        with patch.object(
            tarfile.TarFile,
            "extraction_filter",
            staticmethod(tarfile.fully_trusted_filter),
            create=True,
        ), patch.object(tempfile, "tempdir", str(root)):
            return runtime_verify.verify_tar_gz(archive, "linux", root)

    def assert_rejected_without_escape(self, member: tarfile.TarInfo, content: bytes | None = None) -> None:
        with tempfile.TemporaryDirectory(prefix="liora-tar-test-") as temporary:
            root = Path(temporary)
            archive = root / "unsafe.tar.gz"
            marker = root / "outside-marker"
            marker.write_bytes(b"trusted")
            self.write_archive(
                archive,
                [self.file_member("bin/liora-gallery", b"binary"), self.file_member("README.md", b"docs"), (member, content)],
            )
            smoke = runtime_verify.CheckResult("linux", "liora-gallery", "executable", "run", "pass", "ok", 0.0)

            with patch.object(runtime_verify, "smoke_executable", return_value=smoke):
                result = self.run_with_legacy_default(archive, root)

            self.assertEqual(result.status, "fail")
            self.assertEqual(marker.read_bytes(), b"trusted")

    def test_traversal_member_is_rejected_without_writing_outside_extraction(self):
        member, content = self.file_member("../outside-marker", b"escaped")
        self.assert_rejected_without_escape(member, content)

    def test_unsafe_symlink_is_rejected(self):
        member = tarfile.TarInfo("bin/escape")
        member.type = tarfile.SYMTYPE
        member.linkname = "../../outside-marker"
        self.assert_rejected_without_escape(member)

    def test_special_file_is_rejected(self):
        member = tarfile.TarInfo("bin/device")
        member.type = tarfile.FIFOTYPE
        self.assert_rejected_without_escape(member)

    def test_valid_archive_still_extracts_and_smokes_binary(self):
        with tempfile.TemporaryDirectory(prefix="liora-tar-test-") as temporary:
            root = Path(temporary)
            archive = root / "valid.tar.gz"
            self.write_archive(archive, [self.file_member("bin/liora-gallery", b"binary"), self.file_member("README.md", b"docs")])
            smoke = runtime_verify.CheckResult("linux", "liora-gallery", "executable", "run", "pass", "ok", 0.0)

            with patch.object(runtime_verify, "smoke_executable", return_value=smoke) as smoke_executable:
                result = self.run_with_legacy_default(archive, root)

            self.assertEqual(result.status, "pass")
            smoke_executable.assert_called_once()



class VerifyInstallerCleanupTests(unittest.TestCase):
    def verify_installer(self, kind, *, cleanup_error=None, remains=None,
                         missing_uninstaller=False, install_fails=False,
                         smoke_fails=False, smoke_error=False, query_fails=False,
                         temp_cleanup_fails=False, install_spawn_error=False):
        with tempfile.TemporaryDirectory(prefix="liora cleanup test-") as temporary:
            root = Path(temporary)
            artifact = root / {"deb": "gallery.deb", "rpm": "gallery.rpm",
                               "nsis": "gallery-setup.exe", "msi": "gallery.msi"}[kind]
            artifact.write_bytes(b"mock installer")
            state = {"attempted": False, "installed": False, "binary": False, "exe": None}
            original_exists = Path.exists

            def exists(path):
                if path == Path("/usr/bin/liora-gallery"):
                    return state["binary"]
                return original_exists(path)

            original_temporary_directory = tempfile.TemporaryDirectory

            class FailingCleanupDirectory(original_temporary_directory):
                def cleanup(self):
                    super().cleanup()
                    raise PermissionError("temporary cleanup denied")

            def subprocess_run(command, **kwargs):
                if isinstance(command, str):
                    prefix, separator, directory = command.partition(" /D=")
                    if separator:
                        self.assertEqual(prefix, subprocess.list2cmdline([str(artifact), "/S"]))
                        command = [str(artifact), "/S", f"/D={directory}"]
                    else:
                        prefix, separator, directory = command.partition(" _?=")
                        self.assertTrue(separator)
                        self.assertEqual(prefix, subprocess.list2cmdline([str(state["exe"].parent / "Uninstall.exe"), "/S"]))
                        command = [str(state["exe"].parent / "Uninstall.exe"), "/S", f"_?={directory}"]
                command = list(command)
                privileged = command[0] == "mock-sudo"
                if privileged:
                    command = command[1:]
                program = Path(command[0]).name.lower()
                if program == "dpkg-query" or program == "rpm" and "--all" in command:
                    if program == "rpm" and not privileged:
                        return subprocess.CompletedProcess(command, 0, "", "")
                    if query_fails:
                        return subprocess.CompletedProcess(command, 2, "", "package query denied")
                    output = ""
                    if state["installed"]:
                        output = "liora-gallery\tinstalled\n" if program == "dpkg-query" else "liora-gallery\n"
                    elif program == "dpkg-query":
                        output = "liora-gallery\tconfig-files\n"
                    return subprocess.CompletedProcess(command, 0, output, "")
                installing = (program == "apt-get" and "install" in command
                              or program == "rpm" and "-Uvh" in command
                              or program == "msiexec" and "/i" in command
                              or command[0] == str(artifact))
                removing = (program == "apt-get" and "remove" in command
                            or program == "rpm" and "-e" in command
                            or program == "msiexec" and "/x" in command
                            or program == "uninstall.exe")
                if installing:
                    if install_spawn_error:
                        raise OSError("primary install spawn error")
                    state["attempted"] = True
                    state["installed"] = True
                    state["binary"] = True
                    if kind in {"nsis", "msi"}:
                        argument = next(arg for arg in command if arg.startswith(("/D=", "TARGETDIR=")))
                        install_dir = Path(argument.split("=", 1)[1])
                        install_dir.mkdir(parents=True)
                        state["exe"] = install_dir / "liora-gallery.exe"
                        state["exe"].write_bytes(b"mock application")
                        if kind == "nsis" and not missing_uninstaller:
                            (install_dir / "Uninstall.exe").write_bytes(b"mock uninstaller")
                    return subprocess.CompletedProcess(command, 1 if install_fails else 0,
                                                       "", "primary install failure" if install_fails else "")
                if removing:
                    if program == "uninstall.exe":
                        self.assertEqual(command[1], "/S")
                        self.assertEqual(command[-1], f"_?={state['exe'].parent}")
                    if not state["attempted"]:
                        return subprocess.CompletedProcess(command, 0, "", "")
                    if cleanup_error == "spawn":
                        raise OSError("cleanup executable missing")
                    if cleanup_error == "timeout":
                        raise subprocess.TimeoutExpired(command, kwargs["timeout"])
                    if cleanup_error == "exit":
                        return subprocess.CompletedProcess(command, 9, "", "cleanup removal denied")
                    state["installed"] = remains == "package"
                    state["binary"] = remains == "binary"
                    if state["exe"] is not None and not state["binary"]:
                        state["exe"].unlink()
                    return subprocess.CompletedProcess(command, 0, "", "")
                raise AssertionError(f"unexpected subprocess: {command!r}")

            def run_owned(command, **kwargs):
                try:
                    result = subprocess_run(command, **kwargs)
                except subprocess.TimeoutExpired:
                    return "timeout", "", 0.0
                status = "success" if result.returncode == 0 else f"exit-{result.returncode}"
                return status, (result.stdout + result.stderr).strip(), 0.0

            smoke = runtime_verify.CheckResult(
                "windows" if kind in {"nsis", "msi"} else "linux", "app", "executable",
                "mock launch", "fail" if smoke_fails else "pass",
                "primary smoke failure" if smoke_fails else "mock launch OK", 0.0)
            with patch.object(runtime_verify, "run_owned", side_effect=run_owned), \
                 patch.object(runtime_verify, "sudo_command", side_effect=lambda command: ["mock-sudo", *command]), \
                 patch.object(runtime_verify, "smoke_executable", return_value=smoke,
                              side_effect=OSError("primary smoke error") if smoke_error else None), \
                 patch.object(Path, "exists", exists), \
                 patch.dict(runtime_verify.os.environ, {"ProgramFiles": str(root / "Program Files")}), \
                 patch.object(tempfile, "TemporaryDirectory",
                              FailingCleanupDirectory if temp_cleanup_fails else original_temporary_directory), \
                 patch.object(tempfile, "tempdir", str(root)):
                verifier = getattr(runtime_verify, f"verify_{kind}")
                return verifier(artifact, smoke.platform, root)

    def test_failed_uninstall_cannot_pass(self):
        for kind in ("deb", "rpm", "nsis", "msi"):
            for failure in ("exit", "timeout", "spawn"):
                with self.subTest(kind=kind, failure=failure):
                    result = self.verify_installer(kind, cleanup_error=failure)
                    self.assertEqual(result.status, "fail")
                    self.assertIn("uninstall", result.notes)
                    self.assertIn({"exit": "cleanup removal denied", "timeout": "timeout",
                                   "spawn": "cleanup executable missing"}[failure], result.notes)

    def test_primary_failure_is_preserved_with_cleanup_failure(self):
        for kind in ("deb", "rpm", "nsis", "msi"):
            for primary in ("install", "smoke"):
                with self.subTest(kind=kind, primary=primary):
                    result = self.verify_installer(kind, cleanup_error="exit",
                                                   install_fails=primary == "install",
                                                   smoke_fails=primary == "smoke")
                    self.assertEqual(result.status, "fail")
                    self.assertIn(f"primary {primary} failure", result.notes)
                    self.assertIn("cleanup removal denied", result.notes)

    def test_missing_nsis_uninstaller_cannot_pass(self):
        result = self.verify_installer("nsis", missing_uninstaller=True)
        self.assertEqual(result.status, "fail")
        self.assertIn("uninstaller not found", result.notes)

    def test_successful_uninstall_must_meet_absence_postcondition(self):
        for kind, remains in (("deb", "package"), ("deb", "binary"),
                              ("rpm", "package"), ("rpm", "binary"),
                              ("nsis", "binary"), ("msi", "binary")):
            with self.subTest(kind=kind, remains=remains):
                result = self.verify_installer(kind, remains=remains)
                self.assertEqual(result.status, "fail")
                self.assertIn("remains", result.notes)

    def test_package_query_failure_cannot_prove_uninstall(self):
        for kind in ("deb", "rpm"):
            with self.subTest(kind=kind):
                result = self.verify_installer(kind, query_fails=True)
                self.assertEqual(result.status, "fail")
                self.assertIn("package query denied", result.notes)

    def test_cleanup_success_does_not_hide_primary_failure(self):
        for kind in ("deb", "rpm", "nsis", "msi"):
            for primary in ("install", "smoke", "smoke error"):
                with self.subTest(kind=kind, primary=primary):
                    result = self.verify_installer(kind, install_fails=primary == "install",
                                                   smoke_fails=primary == "smoke",
                                                   smoke_error=primary == "smoke error")
                    self.assertEqual(result.status, "fail")
                    self.assertIn("primary", result.notes)
                    self.assertIn("uninstall=success", result.notes)


    def test_temporary_cleanup_failure_preserves_all_diagnostics(self):
        for kind in ("nsis", "msi"):
            with self.subTest(kind=kind):
                result = self.verify_installer(kind, smoke_fails=True, cleanup_error="exit",
                                               temp_cleanup_fails=True)
                self.assertEqual(result.status, "fail")
                self.assertIn("primary smoke failure", result.notes)
                self.assertIn("cleanup removal denied", result.notes)
                self.assertIn("temporary cleanup denied", result.notes)

    def test_temporary_cleanup_failure_cannot_pass(self):
        for kind in ("nsis", "msi"):
            with self.subTest(kind=kind):
                result = self.verify_installer(kind, temp_cleanup_fails=True)
                self.assertEqual(result.status, "fail")
                self.assertIn("temporary cleanup denied", result.notes)


    def test_install_spawn_and_temporary_cleanup_errors_are_preserved(self):
        for kind in ("nsis", "msi"):
            with self.subTest(kind=kind):
                result = self.verify_installer(kind, install_spawn_error=True,
                                               temp_cleanup_fails=True)
                self.assertEqual(result.status, "fail")
                self.assertIn("primary install spawn error", result.notes)
                self.assertIn("temporary cleanup denied", result.notes)


    def test_successful_cleanup_retains_passing_smoke(self):
        for kind in ("deb", "rpm", "nsis", "msi"):
            with self.subTest(kind=kind):
                result = self.verify_installer(kind)
                self.assertEqual(result.status, "pass", result.notes)
                self.assertIn("uninstall=success", result.notes)



class VerifyDmgCleanupTests(unittest.TestCase):
    def verify(self, attach, *, detach=("success", "", 0.0), copy_error=None):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            responses = [attach]
            if not isinstance(attach, BaseException) and attach[0] == "success" and copy_error is None:
                responses.append(("success", "", 0.0))
            responses.append(detach)
            with (
                patch.object(runtime_verify, "run_command", side_effect=responses) as run,
                patch.object(Path, "rglob", return_value=[root / "Gallery.app"]),
                patch.object(runtime_verify.shutil, "copytree", side_effect=copy_error),
            ):
                result = runtime_verify.verify_dmg(root / "fixture.dmg", "macos", root)
            self.assertEqual(sum(call.args[0][1] == "detach" for call in run.call_args_list), 1)
            self.assertEqual(run.call_count, len(responses))
            return result

    def test_attach_failures_always_detach_and_preserve_diagnostics(self):
        for attach, detail in (
            (("exit-4", "attach denied", 0.0), "attach denied"),
            (("timeout", "", 0.0), "timeout"),
            (OSError("attach unavailable"), "attach unavailable"),
        ):
            with self.subTest(attach=detail):
                result = self.verify(attach, detach=("exit-3", "detach denied", 0.0))
                self.assertEqual(result.status, "fail")
                self.assertIn(detail, result.notes)
                self.assertIn("detach=exit-3: detach denied", result.notes)

    def test_detach_spawn_and_timeout_failures_override_successful_handoff(self):
        for detach, detail in (
            (("timeout", "detach timed out", 0.0), "detach timed out"),
            (OSError("detach unavailable"), "detach unavailable"),
        ):
            with self.subTest(detach=detail):
                result = self.verify(("success", "", 0.0), detach=detach)
                self.assertEqual(result.status, "fail")
                self.assertIn("open accepted", result.notes)
                self.assertIn(detail, result.notes)

    def test_copy_and_directory_teardown_failures_preserve_detach_diagnostics(self):
        original_exit = tempfile.TemporaryDirectory.__exit__
        def fail_mount_exit(directory, *exc):
            original_exit(directory, *exc)
            if Path(directory.name).name.startswith("liora-dmg-mount-"):
                raise OSError("mount directory busy")
        with patch.object(tempfile.TemporaryDirectory, "__exit__", fail_mount_exit):
            result = self.verify(("success", "", 0.0), detach=("exit-3", "detach denied", 0.0),
                                 copy_error=OSError("copy denied"))
        self.assertEqual(result.status, "fail")
        for detail in ("copy denied", "detach denied", "mount directory busy"):
            self.assertIn(detail, result.notes)

    def test_successful_handoff_and_detach_preserve_pass(self):
        result = self.verify(("success", "", 0.0))
        self.assertEqual(result.status, "pass")
        self.assertIn("LaunchServices app lifecycle not observed", result.notes)


if __name__ == "__main__":
    unittest.main()
