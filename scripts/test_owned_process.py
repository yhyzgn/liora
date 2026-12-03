"""Harmless real process-tree regressions; never launch a product or installer."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest

from scripts import runtime_verify, verify_macos_app
from scripts._owned_process import OUTPUT_LIMIT


TREE = '''import json, pathlib, subprocess, sys, time, os
root = pathlib.Path(sys.argv[1])
mode = sys.argv[2]
if mode == 'grandchild':
    time.sleep(30)
elif mode == 'child':
    grandchild = subprocess.Popen([sys.executable, __file__, str(root), 'grandchild'])
    (root / 'descendants.json').write_text(json.dumps([os.getpid(), grandchild.pid]))
    time.sleep(30)
else:
    subprocess.Popen([sys.executable, __file__, str(root), 'child'])
    deadline = time.monotonic() + 5
    while not (root / 'descendants.json').exists():
        if time.monotonic() >= deadline:
            raise RuntimeError('fixture child did not become ready')
        time.sleep(.01)
    print('tree ready', flush=True)
    if mode == 'exit':
        sys.exit(7)
    time.sleep(30)
'''


def alive(pid):
    if os.name == 'nt':
        import ctypes
        from ctypes import wintypes
        kernel = ctypes.WinDLL('kernel32', use_last_error=True)
        kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
        kernel.OpenProcess.restype = wintypes.HANDLE
        kernel.GetExitCodeProcess.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
        kernel.CloseHandle.argtypes = [wintypes.HANDLE]
        handle = kernel.OpenProcess(0x1000, False, pid)
        if not handle:
            if ctypes.get_last_error() == 87:
                return False
            raise ctypes.WinError(ctypes.get_last_error())
        try:
            code = wintypes.DWORD()
            if not kernel.GetExitCodeProcess(handle, ctypes.byref(code)):
                raise ctypes.WinError(ctypes.get_last_error())
            return code.value == 259
        finally:
            kernel.CloseHandle(handle)
    result = subprocess.run(['ps', '-o', 'stat=', '-p', str(pid)], capture_output=True, text=True, timeout=2)
    if result.returncode not in (0, 1):
        raise OSError(result.stderr)
    return bool(result.stdout.strip()) and not result.stdout.lstrip().startswith('Z')


class OwnedProcessTests(unittest.TestCase):
    def exercise_tree(self, mode, *, macos_helper=False):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            fixture = root / 'tree.py'
            fixture.write_text(TREE)
            with subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(30)'],
                                  stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) as sentinel:
                try:
                    started = time.monotonic()
                    if macos_helper:
                        launcher = root / 'launcher'
                        launcher.write_text(f'#!{sys.executable}\n' +
                                            'import runpy, sys\n' +
                                            f'sys.argv = [{str(fixture)!r}, {str(root)!r}, {mode!r}]\n' +
                                            f'runpy.run_path({str(fixture)!r}, run_name="__main__")\n')
                        launcher.chmod(0o755)
                        if mode == 'exit':
                            with self.assertRaises(ValueError):
                                verify_macos_app.launch(launcher, seconds=1)
                        else:
                            verify_macos_app.launch(launcher, seconds=1)
                    else:
                        status, output, _ = runtime_verify.run_command(
                            [sys.executable, str(fixture), str(root), mode], timeout=1)
                        self.assertEqual(status, 'exit-7' if mode == 'exit' else 'timeout', output)
                        self.assertIn('tree ready', output)
                    self.assertLess(time.monotonic() - started, 4)
                    descendants = json.loads((root / 'descendants.json').read_text())
                    deadline = time.monotonic() + 1
                    while any(alive(pid) for pid in descendants) and time.monotonic() < deadline:
                        time.sleep(.01)
                    self.assertFalse(any(alive(pid) for pid in descendants), descendants)
                    self.assertIsNone(sentinel.poll(), 'unrelated sentinel was killed')
                finally:
                    sentinel.kill()
                    sentinel.wait(timeout=2)

    @unittest.skipIf(os.name == 'nt', 'POSIX group runtime; Windows Job tested separately')
    def test_posix_timeout_cleans_child_and_grandchild(self):
        self.exercise_tree('timeout')

    @unittest.skipIf(os.name == 'nt', 'POSIX group runtime; Windows Job tested separately')
    def test_posix_root_exit_cleans_retained_pipes(self):
        self.exercise_tree('exit')

    @unittest.skipUnless(os.name == 'nt', 'actual Windows suspended-create Job ownership requires Windows')
    def test_windows_job_timeout_and_root_exit_cleans_descendants(self):
        for mode in ('timeout', 'exit'):
            with self.subTest(mode=mode):
                self.exercise_tree(mode)

    @unittest.skipIf(os.name == 'nt', 'macOS helper harmless POSIX executable fixture')
    def test_macos_helper_cleans_descendants_on_timeout_and_early_exit(self):
        for mode in ('timeout', 'exit'):
            with self.subTest(mode=mode):
                self.exercise_tree(mode, macos_helper=True)

    def test_output_is_bounded_and_exit_output_preserved(self):
        status, output, _ = runtime_verify.run_command([
            sys.executable, '-c', 'import sys; sys.stdout.write("x" * 200000); sys.stderr.write("error")',
        ], timeout=2)
        self.assertEqual(status, 'success')
        self.assertLessEqual(len(output), OUTPUT_LIMIT + 50)
        self.assertIn('output truncated', output)
        status, output, _ = runtime_verify.run_command([
            sys.executable, '-c', 'import sys; print("out"); print("err", file=sys.stderr); sys.exit(3)',
        ], timeout=2)
        self.assertEqual(status, 'exit-3')
        self.assertIn('out', output)
        self.assertIn('err', output)


if __name__ == '__main__':
    unittest.main()
