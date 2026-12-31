#!/usr/bin/env python3
"""Collect Gallery pilot measurements in a dedicated KWin virtual session.
The caller provides instrumented binaries in a temporary working directory.
"""

import json
import os
from pathlib import Path
import re
import subprocess as sp
import time


def snapshot(pid):
    # Linux exposes CPU ticks and cumulative graphics engine time per client.
    proc = Path("/proc") / str(pid)
    fields = (proc / "stat").read_text().rsplit(")", 1)[1].split()
    cpu = (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")
    peak = int(re.search(r"VmHWM:\s+(\d+)", (proc / "status").read_text())[1])
    graphics = {}
    for entry in (proc / "fdinfo").iterdir():
        try:
            info = entry.read_text()
        except FileNotFoundError:
            continue
        if match := re.search(r"drm-engine-gfx:\s+(\d+) ns", info):
            client = re.search(r"drm-client-id:\s+(\d+)", info)[1]
            graphics[client] = int(match[1])
    if not graphics:
        raise RuntimeError("Missing DRM graphics engine counters")
    return time.monotonic(), cpu, sum(graphics.values()), peak


def usage(start, end):
    elapsed = end[0] - start[0]
    return [
        round(elapsed, 4),
        round((end[1] - start[1]) * 100 / elapsed, 3),
        round((end[2] - start[2]) * 1e-7 / elapsed, 4),
        end[3],
    ]


def x11(*args):
    return sp.check_output(["xdotool", *args], text=True, timeout=8).strip()


def sample(binary, scene, index, probe):
    step = 53 if scene == "VirtualizedTable" else 97
    count = 13 if probe else (30000 + step - 1) // step
    row = dict(version=binary, scene=scene, round=index, count=count, step=step)
    env = dict(os.environ, SCENE=scene, COUNT=str(count), STEP=str(step))
    app = sp.Popen(["./" + binary], env=env, stdin=sp.PIPE, stdout=sp.PIPE, text=True)
    cover = None
    try:
        window = x11("search", "--sync", "--onlyvisible", "--name", "Gallery")
        time.sleep(0.4)
        x11("windowfocus", window)
        for line in app.stdout:
            if not line.strip():
                continue
            key, *args = line.split()
            if key == "READY" and "1440px × 932px" not in line:
                raise RuntimeError(line)
            if probe and key in ("WARM", "IDLE"):
                sp.run(["import", "-window", window, f"{binary}-{scene}-{key}.png"], check=True)
            if key == "START":
                start = snapshot(app.pid)
            elif key == "END":
                row["usage"] = usage(start, snapshot(app.pid))
            elif key == "IDLE":
                idle = snapshot(app.pid)
            elif key == "REST":
                row["idleusage"] = usage(idle, snapshot(app.pid))
                print("sampled", file=app.stdin, flush=True)
            if key in ("END", "REST", "DRAW", "INPUT", "DISPATCH", "FEEDBACK",
                       "LAYOUT", "PREPAINT", "PAINT", "RELEASED"):
                row[key] = list(map(int, args))
            # Keep occlusion, screenshot and popup checks out of the timed series.
            if key == "PREPARE" and args == ["BACKGROUND"]:
                cover = sp.Popen(["xmessage", "-title", "PilotCover", "Focus"])
                overlay = x11("search", "--sync", "--onlyvisible", "--name", "PilotCover")
                x11("windowactivate", overlay)
            elif key == "PREPARE" and args == ["COVERED"]:
                x11("windowstate", "--add", "FULLSCREEN", overlay)
            elif key in ("BACKGROUND", "COVERED"):
                geometry = x11("getwindowgeometry", "--shell", overlay)
                bounds = dict(field.split("=") for field in geometry.splitlines())
                rect = [int(bounds[k]) for k in ("X", "Y", "WIDTH", "HEIGHT")]
                row[key] = [args[0] == "true", int(args[1]), rect]
                if args[0] != "false" or x11("getactivewindow") != overlay:
                    raise RuntimeError(row)
                if (key == "COVERED") != (rect == [0, 0, 1440, 960]):
                    raise RuntimeError(row)
            elif key == "CLOSED":
                row["closed"] = True
        if app.wait() or row["FEEDBACK"][0] != count or row["DRAW"][0] != row["LAYOUT"][0]:
            raise RuntimeError(row)
        if row["REST"] != [0] or (probe and (row["BACKGROUND"][1] or row["COVERED"][1])):
            raise RuntimeError(row)
        if probe and (not row.get("closed") or (scene == "Segmented" and row["RELEASED"] != [100])):
            raise RuntimeError(row)
        print(json.dumps(row), flush=True)
    finally:
        for child in (app, cover):
            if child and child.poll() is None:
                child.terminate()
                child.wait(timeout=5)


if __name__ == "__main__":
    # Run from the virtual compositor's exit-with-session script only.
    if not os.environ.get("WAYLAND_DISPLAY") or not os.environ.get("DISPLAY"):
        raise SystemExit("Expected a dedicated KWin session with Xwayland")
    os.environ.pop("WAYLAND_DISPLAY")
    os.environ.pop("WAYLAND_SOCKET", None)
    screen = sp.check_output(["xrandr", "--current"], text=True)
    if "Virtual-0 connected primary 1440x960+0+0" not in screen or screen.count(" connected ") != 1:
        raise SystemExit("Expected one isolated 1440 x 960 virtual output")
    probe_mode = "PROBE" in os.environ
    for i in range(1 if probe_mode else 5):
        versions = ("fixed",) if probe_mode else ("old", "new")
        for page in ("Settings", "Segmented", "VirtualizedTable"):
            for version in (reversed(versions) if i % 2 else versions):
                sample(version, page, i + 1, probe_mode)
