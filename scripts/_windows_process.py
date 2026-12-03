"""Windows process ownership: assign the suspended root before any user code runs."""

import ctypes
from ctypes import wintypes
import msvcrt
import os
import subprocess
import time
import _winapi


class _BasicLimits(ctypes.Structure):
    _fields_ = [
        ('process_time', ctypes.c_int64), ('job_time', ctypes.c_int64),
        ('flags', wintypes.DWORD), ('minimum_working_set', ctypes.c_size_t),
        ('maximum_working_set', ctypes.c_size_t), ('active_limit', wintypes.DWORD),
        ('affinity', ctypes.c_size_t), ('priority', wintypes.DWORD),
        ('scheduling', wintypes.DWORD),
    ]


class _IoCounters(ctypes.Structure):
    _fields_ = [(name, ctypes.c_uint64) for name in (
        'read_operations', 'write_operations', 'other_operations',
        'read_bytes', 'write_bytes', 'other_bytes',
    )]


class _ExtendedLimits(ctypes.Structure):
    _fields_ = [
        ('basic', _BasicLimits), ('io', _IoCounters),
        ('process_memory', ctypes.c_size_t), ('job_memory', ctypes.c_size_t),
        ('peak_process_memory', ctypes.c_size_t), ('peak_job_memory', ctypes.c_size_t),
    ]


class _Accounting(ctypes.Structure):
    _fields_ = [
        ('user_time', ctypes.c_int64), ('kernel_time', ctypes.c_int64),
        ('period_user_time', ctypes.c_int64), ('period_kernel_time', ctypes.c_int64),
        ('page_faults', wintypes.DWORD), ('total_processes', wintypes.DWORD),
        ('active_processes', wintypes.DWORD), ('terminated_processes', wintypes.DWORD),
    ]


kernel = ctypes.WinDLL('kernel32', use_last_error=True)
for name, arguments, result in (
    ('CreateJobObjectW', [ctypes.c_void_p, wintypes.LPCWSTR], wintypes.HANDLE),
    ('SetInformationJobObject', [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD], wintypes.BOOL),
    ('QueryInformationJobObject', [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD, ctypes.c_void_p], wintypes.BOOL),
    ('AssignProcessToJobObject', [wintypes.HANDLE, wintypes.HANDLE], wintypes.BOOL),
    ('TerminateJobObject', [wintypes.HANDLE, wintypes.UINT], wintypes.BOOL),
    ('ResumeThread', [wintypes.HANDLE], wintypes.DWORD),
    ('CloseHandle', [wintypes.HANDLE], wintypes.BOOL),
    ('PeekNamedPipe', [wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p], wintypes.BOOL),
):
    function = getattr(kernel, name)
    function.argtypes = arguments
    function.restype = result


def _require(success):
    if not success:
        raise ctypes.WinError(ctypes.get_last_error())


def read_available(fd):
    available = wintypes.DWORD()
    if not kernel.PeekNamedPipe(msvcrt.get_osfhandle(fd), None, 0, None, ctypes.byref(available), None):
        error = ctypes.get_last_error()
        if error == 109:  # ERROR_BROKEN_PIPE: every writer is closed.
            return b''
        raise ctypes.WinError(error)
    if not available.value:
        return None
    return os.read(fd, min(65536, available.value))


class WindowsProcess:
    def __init__(self, command, stdin, stdout, stderr, cwd, env):
        self.handle = None
        self.job = kernel.CreateJobObjectW(None, None)
        _require(self.job)
        thread = None
        try:
            limits = _ExtendedLimits()
            limits.basic.flags = 0x2000  # JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE; no breakaway.
            _require(kernel.SetInformationJobObject(self.job, 9, ctypes.byref(limits), ctypes.sizeof(limits)))
            handles = [msvcrt.get_osfhandle(fd) for fd in (stdin, stdout, stderr)]
            startup = subprocess.STARTUPINFO()
            startup.dwFlags = subprocess.STARTF_USESTDHANDLES
            startup.hStdInput, startup.hStdOutput, startup.hStdError = handles
            startup.lpAttributeList = {'handle_list': handles}
            for handle in handles:
                os.set_handle_inheritable(handle, True)
            try:
                self.handle, thread, self.pid, _ = _winapi.CreateProcess(
                    None, command if isinstance(command, str) else subprocess.list2cmdline(command), None, None, True,
                    0x4 | 0x400 | 0x80000 | 0x8000000,  # suspended, Unicode env, extended startup, no console
                    env, str(cwd) if cwd else None, startup,
                )
            finally:
                for handle in handles:
                    os.set_handle_inheritable(handle, False)
            # Suspended root cannot spawn a child before assignment. Failure is fail-closed.
            _require(kernel.AssignProcessToJobObject(self.job, self.handle))
            if kernel.ResumeThread(thread) == 0xffffffff:
                raise ctypes.WinError(ctypes.get_last_error())
            _winapi.CloseHandle(thread)
            thread = None
        except BaseException:
            try:
                if self.handle is not None:
                    _winapi.TerminateProcess(self.handle, 1)
                    if _winapi.WaitForSingleObject(self.handle, 2000) != 0:
                        raise OSError('suspended process cleanup did not complete')
            finally:
                self.close()
            raise
        finally:
            if thread is not None:
                _winapi.CloseHandle(thread)

    def poll(self):
        if _winapi.WaitForSingleObject(self.handle, 0) == 258:
            return None
        return _winapi.GetExitCodeProcess(self.handle)

    def cleanup(self, seconds):
        _require(kernel.TerminateJobObject(self.job, 1))
        deadline = time.monotonic() + seconds
        while True:
            accounting = _Accounting()
            _require(kernel.QueryInformationJobObject(self.job, 1, ctypes.byref(accounting), ctypes.sizeof(accounting), None))
            if not accounting.active_processes:
                return
            if time.monotonic() >= deadline:
                raise OSError('owned Windows Job processes survived cleanup deadline')
            time.sleep(0.01)

    def close(self):
        errors = []
        if self.job is not None:
            if kernel.CloseHandle(self.job):
                self.job = None
            else:
                errors.append(ctypes.WinError(ctypes.get_last_error()))
        if self.handle is not None:
            try:
                _winapi.CloseHandle(self.handle)
                self.handle = None
            except OSError as error:
                errors.append(error)
        if errors:
            raise OSError('; '.join(map(str, errors)))
