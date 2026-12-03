"""Verify a freshly built Gallery .app from xtask's local package manifest."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import stat
import subprocess
import sys
import tempfile

if __package__:
    from ._owned_process import run_owned
else:
    from _owned_process import run_owned


ALGORITHM = 'sha256-app-bundle-v1'


def tree_digest(bundle: Path) -> str:
    if os.name != 'posix':
        raise ValueError('app bundle integrity requires Unix filesystem metadata')
    if not stat.S_ISDIR(bundle.lstat().st_mode):
        raise ValueError(f'not a real bundle directory: {bundle}')
    root = bundle.resolve(strict=True)
    digest = hashlib.sha256(b'liora-app-bundle-v1\0')

    def field(value: bytes) -> None:
        digest.update(len(value).to_bytes(8, 'big'))
        digest.update(value)

    def entry(path: Path) -> None:
        mode = path.lstat().st_mode
        if stat.S_ISDIR(mode):
            tag = b'd'
        elif stat.S_ISREG(mode):
            tag = b'f'
        elif stat.S_ISLNK(mode):
            tag = b'l'
        else:
            raise ValueError(f'unsupported bundle entry: {path}')
        digest.update(tag)
        relative = b'' if path == root else os.fsencode(path.relative_to(root))
        field(relative)
        if tag == b'l':
            target = os.readlink(path)
            if os.path.isabs(target) or not path.resolve(strict=True).is_relative_to(root):
                raise ValueError(f'app bundle symlink escapes bundle: {path}')
            field(os.fsencode(target))
        else:
            digest.update((mode & 0o7777).to_bytes(4, 'big'))
            if tag == b'f':
                with path.open('rb') as stream:
                    digest.update(hashlib.file_digest(stream, 'sha256').hexdigest().encode('ascii'))
            else:
                for child in sorted(path.iterdir(), key=lambda child: os.fsencode(child.name)):
                    entry(child)

    entry(root)
    return digest.hexdigest()


def checked_binary(bundle: Path, checksum: dict) -> Path:
    if bundle.suffix.lower() != '.app' or bundle.name.startswith('.'):
        raise ValueError(f'not a visible .app: {bundle}')
    contents = bundle / 'Contents'
    macos = contents / 'MacOS'
    for directory in (bundle, contents, macos):
        if not stat.S_ISDIR(directory.lstat().st_mode):
            raise ValueError(f'not a real bundle directory: {directory}')
    if checksum['algorithm'] != ALGORITHM or tree_digest(bundle) != checksum['hex']:
        raise ValueError(f'bundle digest mismatch: {bundle}')
    plist = contents / 'Info.plist'
    if not stat.S_ISREG(plist.lstat().st_mode):
        raise ValueError(f'not a regular Info.plist: {plist}')
    with plist.open('rb') as stream:
        metadata = plistlib.load(stream)
    if (metadata.get('CFBundleIdentifier'), metadata.get('CFBundleExecutable')) != (
        'dev.liora.Gallery', 'liora-gallery',
    ):
        raise ValueError(f'unexpected bundle identity or executable: {plist}')
    binary = macos / 'liora-gallery'
    info = binary.lstat()
    if not (stat.S_ISREG(info.st_mode) and info.st_size and os.access(binary, os.X_OK)):
        raise ValueError(f'not a nonempty regular executable: {binary}')
    return binary


def launch(binary: Path, seconds: float = 5) -> None:
    status, output, _ = run_owned([str(binary)], cwd=binary.parent, timeout=seconds)
    if status != 'timeout':
        raise ValueError(f'bundle executable exited early or cleanup failed ({status}): {binary}; {output}')


def verify(artifacts: list[dict], output: Path) -> tuple[Path, str]:
    selected = output.resolve()
    candidates = [entry for entry in artifacts if (
        entry['app'], entry['platform'], entry['format'],
    ) == ('liora-gallery', 'macos', 'app')
        and Path(entry['path']).parent.resolve() == selected]
    if len(candidates) != 1:
        raise ValueError(f'expected exactly one Gallery app in manifest, got {len(candidates)}')
    entry = candidates[0]
    bundle = Path(entry['path'])
    if bundle.parent.resolve() != output.resolve():
        raise ValueError(f'bundle is not directly in the selected package output: {bundle}')
    checksum = entry['checksum']
    checked_binary(bundle, checksum)
    with tempfile.TemporaryDirectory(prefix='liora-installed-app-') as temp:
        installed = Path(temp) / bundle.name
        status, detail, _ = run_owned(['/usr/bin/ditto', str(bundle), str(installed)], timeout=120)
        if status != 'success':
            raise ValueError(f'bundle copy failed ({status}): {detail}')
        launch(checked_binary(installed, checksum))
    return bundle, checksum['hex']


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('manifest', type=Path)
    parser.add_argument('output', type=Path, help='selected Gallery macOS variant output directory')
    args = parser.parse_args()
    if sys.platform != 'darwin':
        parser.exit(1, 'macOS required for install and launch verification\n')
    try:
        artifacts = json.loads(args.manifest.read_text(encoding='utf-8'))['artifacts']
        bundle, digest = verify(artifacts, args.output)
    except (OSError, ValueError, RuntimeError, KeyError, TypeError, AttributeError, subprocess.SubprocessError) as error:
        parser.exit(1, f'macOS app verification failed: {error}\n')
    print(f'PASS: {bundle} ({ALGORITHM}: {digest}); '
          'installed copy matched, executable survived 5s, process and temporary copy cleaned up')


if __name__ == '__main__':
    main()
