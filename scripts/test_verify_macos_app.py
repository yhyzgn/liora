import os
import plistlib
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

from scripts import verify_macos_app


@unittest.skipUnless(os.name == 'posix', 'Unix bundle metadata and POSIX shell fixtures required')
class VerifyMacosAppTests(unittest.TestCase):
    def test_digest_matches_published_rust_golden_with_explicit_modes(self):
        with tempfile.TemporaryDirectory() as temporary:
            bundle = Path(temporary)
            bundle.chmod(0o755)
            (bundle / 'empty').mkdir(mode=0o755)
            (bundle / 'empty').chmod(0o755)
            (bundle / 'file').write_bytes(b'abc')
            (bundle / 'file').chmod(0o644)
            (bundle / 'link').symlink_to('file')
            self.assertEqual(verify_macos_app.tree_digest(bundle),
                             '356ab24840b6d7ea6bd246351180273098eddd3c0735065d344c61de1dc03d74')

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.out = Path(temp.name)
        self.bundle = self.out / 'Liora Gallery.app'
        self.binary = self.bundle / 'Contents/MacOS/liora-gallery'
        self.binary.parent.mkdir(parents=True)
        self.binary.write_bytes(b'macho fixture')
        self.binary.chmod(0o755)
        (self.bundle / 'Contents/Info.plist').write_bytes(plistlib.dumps({
            'CFBundleIdentifier': 'dev.liora.Gallery',
            'CFBundleExecutable': 'liora-gallery',
        }))
        self.entry = dict(app='liora-gallery', platform='macos', format='app',
                          path=str(self.bundle), checksum={
                              'algorithm': 'sha256-app-bundle-v1',
                              'hex': verify_macos_app.tree_digest(self.bundle),
                          })

    def test_mode_and_literal_link_changes_invalidate_integrity(self):
        original = self.entry['checksum']['hex']
        self.binary.chmod(0o700)
        with self.assertRaisesRegex(ValueError, 'digest mismatch'):
            verify_macos_app.checked_binary(self.bundle, self.entry['checksum'])
        self.binary.chmod(0o755)
        self.assertEqual(verify_macos_app.tree_digest(self.bundle), original)
        link = self.bundle / 'current'
        link.symlink_to('Contents')
        checksum = dict(algorithm=verify_macos_app.ALGORITHM,
                        hex=verify_macos_app.tree_digest(self.bundle))
        link.unlink()
        link.symlink_to('./Contents')
        with self.assertRaisesRegex(ValueError, 'digest mismatch'):
            verify_macos_app.checked_binary(self.bundle, checksum)

    def test_rejects_missing_duplicate_and_tampered_manifest(self):
        for entries in ([], [self.entry, self.entry]):
            with self.assertRaisesRegex(ValueError, 'exactly one'):
                verify_macos_app.verify(entries, self.out)
        self.binary.write_bytes(b'tampered')
        with self.assertRaisesRegex(ValueError, 'digest mismatch'):
            verify_macos_app.verify([self.entry], self.out)

    def test_selects_each_font_variant_before_rejecting_missing_or_duplicate_output(self):
        entries = []
        for variant in ('without-fonts', 'with-fonts'):
            output = self.out / variant
            bundle = output / self.bundle.name
            shutil.copytree(self.bundle, bundle)
            entries.append(dict(self.entry, path=str(bundle)))

        def copy_bundle(args, **kwargs):
            shutil.copytree(args[1], args[2], symlinks=True)
            return 'success', '', 0.0

        with patch.object(verify_macos_app, 'run_owned', side_effect=copy_bundle), \
             patch.object(verify_macos_app, 'launch'):
            for entry in entries:
                bundle = Path(entry['path'])
                self.assertEqual(verify_macos_app.verify(entries, bundle.parent)[0], bundle)
            with self.assertRaisesRegex(ValueError, 'exactly one'):
                verify_macos_app.verify(entries, self.out / 'missing')
            with self.assertRaisesRegex(ValueError, 'exactly one'):
                verify_macos_app.verify(entries + [entries[0]], Path(entries[0]['path']).parent)

    def test_rejects_nonexecutable_or_symlinked_binary(self):
        self.binary.chmod(0o644)
        self.entry['checksum']['hex'] = verify_macos_app.tree_digest(self.bundle)
        with self.assertRaisesRegex(ValueError, 'executable'):
            verify_macos_app.verify([self.entry], self.out)
        self.binary.rename(self.out / 'other-binary')
        self.binary.symlink_to(self.out / 'other-binary')
        with self.assertRaisesRegex(ValueError, 'symlink escapes'):
            verify_macos_app.verify([self.entry], self.out)

    def test_copy_and_cleanup_even_if_copy_is_corrupt_or_launch_fails(self):
        for mode in ('success', 'corrupt', 'launch-failure'):
            with self.subTest(mode=mode):
                installed = []

                def copy_bundle(args, **kwargs):
                    self.assertEqual(args[:2], ['/usr/bin/ditto', str(self.bundle)])
                    installed.append(Path(args[2]))
                    shutil.copytree(self.bundle, installed[0], symlinks=True)
                    if mode == 'corrupt':
                        (installed[0] / self.binary.relative_to(self.bundle)).write_bytes(b'changed')
                    return 'success', '', 0.0

                def launch(path):
                    self.assertEqual(path, installed[0] / self.binary.relative_to(self.bundle))
                    if mode == 'launch-failure':
                        raise ValueError('launch failed')

                with patch.object(verify_macos_app, 'run_owned', side_effect=copy_bundle), \
                     patch.object(verify_macos_app, 'launch', side_effect=launch) as probe:
                    if mode == 'success':
                        verify_macos_app.verify([self.entry], self.out)
                    else:
                        with self.assertRaisesRegex(ValueError, 'digest mismatch|launch failed'):
                            verify_macos_app.verify([self.entry], self.out)
                self.assertEqual(probe.call_count, int(mode != 'corrupt'))
                self.assertFalse(installed[0].parent.exists())

    def test_launch_rejects_early_clean_exit_and_reaps_live_process(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'probe'
            path.write_text('#!/bin/sh\nexit 0\n')
            path.chmod(0o755)
            with self.assertRaises(ValueError):
                verify_macos_app.launch(path, seconds=1)
            path.write_text('#!/bin/sh\nexec sleep 30\n')
            verify_macos_app.launch(path, seconds=0.1)
