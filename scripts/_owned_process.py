"""Bounded subprocess capture with explicitly owned POSIX groups/Windows Jobs."""

import os
import signal
import subprocess
import time

if os.name == 'nt':
    if __package__:
        from ._windows_process import WindowsProcess, read_available
    else:
        from _windows_process import WindowsProcess, read_available
else:
    def read_available(fd):
        try:
            return os.read(fd, 65536)
        except BlockingIOError:
            return None


OUTPUT_LIMIT = 65536
CLEANUP_SECONDS = 2


def run_owned(command, *, timeout, cwd=None, env=None):
    """Always retire the owned tree, including after a normal/early root exit.

    POSIX ownership covers descendants that remain in the new session's group;
    this is not a sandbox for hostile programs that deliberately escape it.
    """
    started = time.monotonic()
    stdout_r, stdout_w = os.pipe()
    try:
        stderr_r, stderr_w = os.pipe()
    except BaseException:
        os.close(stdout_r)
        os.close(stdout_w)
        raise
    readers = [stdout_r, stderr_r]
    writers = [stdout_w, stderr_w]
    capture = bytearray()
    truncated = False
    process = None

    def drain():
        nonlocal truncated
        # Bound each pass even if a child writes continuously.
        for fd in readers[:]:
            for _ in range(4):
                data = read_available(fd)
                if data is None:
                    break
                if not data:
                    readers.remove(fd)
                    os.close(fd)
                    break
                remaining = max(0, OUTPUT_LIMIT - len(capture))
                capture.extend(data[:remaining])
                truncated |= len(data) > remaining

    def cleanup():
        if os.name == 'nt':
            process.cleanup(CLEANUP_SECONDS)
        else:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            process.wait(timeout=CLEANUP_SECONDS)

    try:
        with open(os.devnull, 'rb') as stdin:
            try:
                if os.name == 'nt':
                    process = WindowsProcess(command, stdin.fileno(), stdout_w, stderr_w, cwd, env)
                else:
                    for fd in readers:
                        os.set_blocking(fd, False)
                    process = subprocess.Popen(
                        command if isinstance(command, str) else list(command),
                        stdin=stdin, stdout=stdout_w, stderr=stderr_w,
                        cwd=cwd, env=env, start_new_session=True,
                    )
            finally:
                while writers:
                    os.close(writers.pop())
        primary_error = None
        cleanup_errors = []
        status = 'timeout'
        try:
            deadline = started + timeout
            while True:
                drain()
                code = process.poll()
                if code is not None:
                    status = 'success' if code == 0 else f'exit-{code}'
                    break
                if time.monotonic() >= deadline:
                    break
                time.sleep(0.01)
        except BaseException as error:
            primary_error = error
        finally:
            try:
                cleanup()
            except OSError as error:
                cleanup_errors.append(str(error))
            except subprocess.TimeoutExpired as error:
                cleanup_errors.append(str(error))
            if os.name == 'nt':
                try:
                    process.close()  # KILL_ON_JOB_CLOSE remains enabled as a backstop.
                except OSError as error:
                    cleanup_errors.append(str(error))
            try:
                deadline = time.monotonic() + 1
                while readers and time.monotonic() < deadline:
                    drain()
                    if readers:
                        time.sleep(0.01)
                if readers:
                    cleanup_errors.append('owned output pipes did not close before cleanup deadline')
            except OSError as error:
                cleanup_errors.append(str(error))
        output = capture.decode('utf-8', errors='replace').strip()
        if truncated:
            output += '\n[output truncated at 65536 bytes]'
        if cleanup_errors:
            diagnostic = '; '.join(cleanup_errors)
            if primary_error is not None:
                raise OSError(f'{primary_error}; tree cleanup: {diagnostic}') from primary_error
            return 'cleanup-error', f'{output}\nprimary={status}; tree cleanup: {diagnostic}'.strip(), time.monotonic() - started
        if primary_error is not None:
            raise primary_error
        return status, output, time.monotonic() - started
    finally:
        for fd in readers + writers:
            os.close(fd)
