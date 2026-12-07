"""Exercise the pinned upstream patch on real files, without building an installer.

Usage: python scripts/test_cargo_packager_permissions.py /path/to/pinned/upstream
"""
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PATCH = ROOT / "packaging/cargo-packager-appimage-permissions.patch"
REVISION = "9e88b74ffb5531acf59c8bc371189a5e82b927d2"


def run(*args, **kwargs):
    return subprocess.run(args, check=True, capture_output=True, text=True, **kwargs)


def check(source):
    assert run("git", "-C", str(source), "rev-parse", "HEAD").stdout.strip() == REVISION
    with tempfile.TemporaryDirectory(prefix="liora-apprun-test-") as temporary:
        root = Path(temporary)
        for relative in (
            "crates/packager/src/package/appimage/mod.rs",
            "crates/packager/src/package/appimage/appimage",
            "crates/packager/src/cli/mod.rs",
        ):
            dest = root / relative
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source / relative, dest)
        run("git", "apply", "--check", str(PATCH), cwd=root)
        run("git", "apply", str(PATCH), cwd=root)
        rejected = subprocess.run(
            ["git", "apply", "--check", str(PATCH)], cwd=root,
            capture_output=True, text=True,
        )
        assert rejected.returncode != 0, "patch must fail closed when applied twice"
        appimage = root / "crates/packager/src/package/appimage"
        template = (appimage / "appimage").read_text()
        # Execute upstream staging through AppRun, stopping before icons/tool downloads.
        staging = template.split('cp "{{icon_path}}" .DirIcon', 1)[0]
        staging = re.sub(r"{{#each (?:libs|bins)}}.*?{{/each}}", "", staging, flags=re.S)
        staging = staging.replace("{{arch}}", "x86_64").replace("{{app_name}}", "sample")
        staging = staging.replace("{{packager_tools_path}}", str(root / "tools"))
        assert "{{" not in staging, "unrendered upstream staging input"
        script = root / "stage.sh"
        script.write_text(staging)
        (root / "tools").mkdir()
        (root / "appimage_deb/data/usr").mkdir(parents=True)
        cache = root / "tools/AppRun-x86_64"
        cache.write_text("#!/bin/sh\nprintf 'real-apprun-executed'\n")

        # Compile the actual upstream permission statements, not a duplicated mode value.
        rust = (appimage / "mod.rs").read_text()
        statements = re.findall(
            r"fs::set_permissions\(&(?:path|sh_file), fs::Permissions::from_mode\(0o[0-7]+\)\)\s*"
            r"\.map_err\([^;]+;", rust,
        )
        assert len(statements) == 2
        harness = root / "permissions.rs"
        harness.write_text('''use std::{fs, path::PathBuf};
use std::os::unix::fs::PermissionsExt;
#[derive(Debug)]
enum Error { IoWithPath(PathBuf, std::io::Error) }
fn main() {
    if let Err(Error::IoWithPath(path, error)) = check() {
        eprintln!("{}: {error}", path.display());
        std::process::exit(1);
    }
}
fn check() -> Result<(), Error> {
let path = PathBuf::from("downloaded-tool");
let sh_file = PathBuf::from("generated-script");
fs::write(&path, b"tool").unwrap();
fs::write(&sh_file, b"script").unwrap();
''' + "\n".join(statements) + "\nOk(())\n}\n")
        executable = root / "permissions"
        run("rustc", "--edition=2021", str(harness), "-o", str(executable))
        for mask in ("022", "077"):
            for mode in (0o764, 0o744):
                case = root / f"case-{mask}-{mode:o}"
                case.mkdir()
                cache.chmod(mode)
                run("bash", "-c", 'umask "$1"; exec bash "$2"', "stage", mask, str(script), cwd=case)
                apprun = case / "sample.AppDir/AppRun"
                assert apprun.stat().st_mode & 0o7777 == 0o755
                assert run(str(apprun)).stdout == "real-apprun-executed"
                assert cache.stat().st_mode & 0o7777 == mode, "cached source must not be changed"
                run("bash", "-c", 'umask "$1"; exec "$2"', "permissions", mask, str(executable), cwd=case)
                for name in ("downloaded-tool", "generated-script"):
                    assert (case / name).stat().st_mode & 0o7777 == 0o755
                print(f"PASS umask={mask} old-cache={mode:o}: AppRun/tool/script=755; AppRun executed")
        print("PASS checked patch application and rejection of double application")


if __name__ == "__main__":
    check(Path(sys.argv[1]).resolve())
