"""Audit SDK metadata and the single official GPUI source used by all applications."""

from pathlib import Path
import sys
import tomllib

GPUI_SOURCE = "https://github.com/zed-industries/gpui"
REV = "17109f07a5a7f75b484de73404341b40497c957a"
GPUI_VERSION = "0.3.0"
SDK_CRATES = "liora-theme liora-icons-optimizer liora-tray liora-packager liora-updater liora-core liora-icons liora-icons-lucide liora-icons-antd liora-icons-ionic liora-icons-tabler liora-icons-carbon liora-icons-material liora-components liora liora-webview".split()
APPROVED_CARGO_CONFIG = {
    "source": {
        "crates-io": {"replace-with": "rsproxy-sparse"},
        "rsproxy": {"registry": "https://rsproxy.cn/crates.io-index"},
        "rsproxy-sparse": {"registry": "sparse+https://rsproxy.cn/index/"},
    },
    "registries": {"rsproxy": {"index": "https://rsproxy.cn/crates.io-index"}},
    "net": {"git-fetch-with-cli": True},
}


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def load(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def check_dependencies(manifest: dict, *, workspace: bool, publish: bool) -> None:
    # Cargo normalizes Git dependencies to the registry when packaging SDK crates.
    # The published 0.3.0 manifests predate the optional raster decoder feature.
    image_error = "gpui/image is unavailable in registry 0.3.0. Enable decoding in the host."
    if publish:
        for features in manifest.get("features", {}).values():
            require(not any(feature in ("gpui/image", "gpui?/image", "gpui_platform/image",
                                        "gpui_platform?/image") for feature in features), image_error)
    scopes = [manifest, *manifest.get("target", {}).values()]
    for scope in scopes:
        for kind in ("dependencies", "dev-dependencies", "build-dependencies"):
            for name, dependency in scope.get(kind, {}).items():
                package = dependency.get("package", name) if isinstance(dependency, dict) else name
                require(package != "open-gpui" and name != "open-gpui", "GPUI forks are forbidden")
                if name not in ("gpui", "gpui_platform") and package not in ("gpui", "gpui_platform"):
                    continue
                require(name == package, "renamed GPUI dependencies are forbidden")
                if not workspace:
                    require(isinstance(dependency, dict) and dependency.get("workspace") is True,
                            f"{name} must inherit the pinned workspace dependency")
                    require(set(dependency) <= {"workspace", "features", "default-features", "optional"},
                            f"{name} must not override its workspace source")
                if publish:
                    require("image" not in dependency.get("features", []), image_error)
                require(not (publish and kind != "dev-dependencies" and name == "gpui_platform"),
                        "gpui_platform must stay app/example-only")


def audit(root: Path) -> None:
    root = root.resolve()
    manifest = load(root / "Cargo.toml")
    require(not any(key in manifest for key in ("patch", "replace", "source", "paths")),
            "workspace replacement/source overrides are forbidden")
    dependencies = manifest["workspace"]["dependencies"]
    pinned = {"git": GPUI_SOURCE, "rev": REV, "version": f"={GPUI_VERSION}", "default-features": False}
    # Cargo can resolve the same version from two sources, producing incompatible GPUI types.
    packages = load(root / "Cargo.lock")["package"]
    for name in ("gpui", "gpui_platform"):
        require(dependencies[name] == pinned,
                f"{name} must use the pinned official GPUI revision and exact registry version")
        selected = [entry for entry in packages if entry["name"] == name]
        require(len(selected) == 1 and selected[0]["version"] == GPUI_VERSION
                and selected[0].get("source") == f"git+{GPUI_SOURCE}?rev={REV}#{REV}",
                f"Cargo.lock must resolve exactly one {name} at the pinned official revision")
    # Apply the same upstream adapter policy in CI and in release preflight.
    adapters = [entry for entry in packages if entry["name"] == "accesskit_atspi_common"]
    require(len(adapters) == 1
            and adapters[0].get("source") == "registry+https://github.com/rust-lang/crates.io-index",
            "Cargo.lock must resolve exactly one accesskit_atspi_common from crates.io")
    check_dependencies(manifest["workspace"], workspace=True, publish=False)

    members = manifest["workspace"]["members"]
    protected = [f"crates/{crate}" for crate in SDK_CRATES]
    manifests = [root / member / "Cargo.toml" for member in dict.fromkeys([*members, *protected])]
    require(all(path.resolve().is_relative_to(root) for path in manifests), "workspace members must stay in the repository")

    config_directories = {root}
    for path in manifests:
        member = load(path)
        require(not any(key in member for key in ("patch", "replace", "source", "paths")),
                f"{path}: member source overrides are forbidden")
        publish = member.get("package", {}).get("publish", True)
        if isinstance(publish, dict):
            require(publish.get("workspace") is True, f"{path}: publish.workspace must be true")
            publish = manifest["workspace"]["package"]["publish"]
        require(isinstance(publish, bool)
                or isinstance(publish, list) and all(isinstance(registry, str) for registry in publish),
                f"{path}: publish must be a boolean or list of registry names")
        check_dependencies(member, workspace=False, publish=bool(publish))
        for directory in (path.parent, *path.parent.parents):
            if directory.is_relative_to(root):
                config_directories.add(directory)
    for directory in config_directories:
        for name in ("config", "config.toml"):
            path = directory / ".cargo" / name
            if path.exists():
                config = load(path)
                require(
                    not any(key in config for key in ("patch", "replace", "source", "paths"))
                    or (config == APPROVED_CARGO_CONFIG
                        and path == root / ".cargo/config.toml"
                        and path.resolve() == path),
                    f"{path}: only the approved root crates.io mirror is allowed in Cargo configuration",
                )

    license_text = (root / "LICENSE.md").read_bytes()
    for crate in SDK_CRATES:
        path = root / "crates" / crate / "Cargo.toml"
        package = load(path)["package"]
        require(package["publish"] is True, f"{crate} should be publishable to crates.io")
        require(package["license"] == "Apache-2.0" and "license-file" not in package,
                f"{crate}: expected Apache-2.0")
        require((path.parent / "LICENSE.md").read_bytes() == license_text,
                f"{crate}: license differs from the repository license")
        require(package["repository"] == "https://github.com/yhyzgn/liora", f"{crate}: incorrect repository")
        require(package.get("readme") == "README.md", f"{crate} should publish its crate-local README.md")
        require(bool(package.get("description")), f"{crate}: description is required")
        require(bool((path.parent / "README.md").read_text(encoding="utf-8").strip()),
                f"{crate} README.md should not be empty")


if __name__ == "__main__":
    try:
        audit(Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parents[1])
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"SDK policy FAILED: {error}", file=sys.stderr)
        sys.exit(1)
    print("crates.io SDK metadata and source policy OK")
