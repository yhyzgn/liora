"""Verify Linux accessibility mappings on a private Xvfb display and D-Bus session.
Run from the checkout root after building Gallery. See docs/accesskit-atspi-backport.md.
"""

from contextlib import ExitStack, contextmanager
import os
import subprocess
import sys
import tempfile
import time


@contextmanager
def running(*args, **kwargs):
    # Stop only the processes this fixture owns, including on assertion failure.
    with subprocess.Popen(args, **kwargs) as process:
        try:
            yield process
        finally:
            process.terminate()
            try:
                process.wait(timeout=3)
            except subprocess.TimeoutExpired:
                process.kill()


def command(*args):
    return subprocess.check_output(args, text=True, timeout=15).strip()


def check_controls():
    # Import only after selecting the private accessibility bus.
    import pyatspi as at

    def descendants(node):
        for child in node:
            if child:
                yield child
                yield from descendants(child)

    def find(name, role=None):
        for _ in range(30):
            for node in descendants(at.Registry.getDesktop(0)):
                if node.name == name and (role is None or node.getRole() == role):
                    return node
            time.sleep(0.1)
        raise AssertionError(f"Gallery node missing: {name}")

    def click(node):
        rect = node.queryComponent().getExtents(at.DESKTOP_COORDS)
        command(
            "xdotool",
            "mousemove",
            str(rect.x + rect.width // 2),
            str(rect.y + rect.height // 2),
            "click",
            "1",
        )
        time.sleep(0.4)

    def search(query, title):
        click(find("搜索组件 / Search demos"))
        command("xdotool", "key", "ctrl+a", "type", "--delay", "50", query)
        time.sleep(0.4)
        click(find(title, at.ROLE_PUSH_BUTTON))

    def states(name):
        return set(find(name).getState().getStates())

    search("Button", "Button 按钮")
    enabled = {at.STATE_ENABLED, at.STATE_SENSITIVE}
    assert at.STATE_BUSY in states("Loading")
    assert not enabled & states("Disabled")
    assert enabled <= states("Primary")
    print("Busy and Disabled passed")

    # Collect all missing projections even if expansion is already absent.
    gaps = []
    search("Accordion", "Accordion 手风琴")
    for active in ("账户设置", "账单与发票"):
        if active == "账单与发票":
            click(find(active))
            find("适合 FAQ、设置页和文档目录中的渐进披露信息。")
        for name in ("账户设置", "账单与发票"):
            values = states(name)
            if at.STATE_EXPANDABLE not in values or (at.STATE_EXPANDED in values) != (
                name == active
            ):
                gaps.append(f"{active} open, {name} lacks correct expansion states")
    if "level:3" not in find("Accordion showcase", at.ROLE_HEADING).getAttributes():
        gaps.append("Accordion showcase lacks level:3")

    # The last crumb explicitly sets AriaCurrent::Page on its label.
    search("Breadcrumb", "Breadcrumb 面包屑")
    if "current:page" not in find("活动详情", at.ROLE_LABEL).getAttributes():
        gaps.append("Breadcrumb lacks current:page")
    assert not gaps, gaps


def probe():
    with ExitStack() as stack:
        bus = stack.enter_context(
            running(
                "dbus-daemon",
                "--config-file=/usr/share/defaults/at-spi2/accessibility.conf",
                "--nofork",
                "--print-address=1",
                stdout=subprocess.PIPE,
                text=True,
            )
        )
        address = bus.stdout.readline().strip()
        assert address
        os.environ["AT_SPI_BUS_ADDRESS"] = address
        command(
            "gdbus",
            "call",
            "--session",
            "--dest",
            "org.a11y.Bus",
            "--object-path",
            "/org/a11y/bus",
            "--method",
            "org.freedesktop.DBus.Properties.Set",
            "org.a11y.Status",
            "IsEnabled",
            "<true>",
        )
        stack.enter_context(running("/usr/libexec/at-spi2-registryd"))
        for _ in range(50):
            if "true" in command(
                "gdbus",
                "call",
                "--address",
                address,
                "--dest",
                "org.freedesktop.DBus",
                "--object-path",
                "/org/freedesktop/DBus",
                "--method",
                "org.freedesktop.DBus.NameHasOwner",
                "org.a11y.atspi.Registry",
            ):
                break
            time.sleep(0.1)
        else:
            raise RuntimeError("AT-SPI registry unavailable")
        gallery = stack.enter_context(running("target/debug/liora-gallery"))
        window = command(
            "xdotool", "search", "--sync", "--onlyvisible", "--pid", str(gallery.pid)
        )
        command("xdotool", "windowfocus", window)
        check_controls()


if __name__ == "__main__":
    # The public entry never changes accessibility settings on the desktop bus.
    with tempfile.TemporaryDirectory() as home:
        env = dict(
            os.environ, HOME=home, XDG_RUNTIME_DIR=home, GSETTINGS_BACKEND="memory"
        )
        for name in (
            "AT_SPI_BUS_ADDRESS",
            "WAYLAND_DISPLAY",
            "WAYLAND_SOCKET",
            "SESSION_MANAGER",
            "XDG_CONFIG_HOME",
            "XDG_DATA_HOME",
            "XDG_CACHE_HOME",
            "DBUS_SESSION_BUS_ADDRESS",
        ):
            env.pop(name, None)
        sys.exit(
            subprocess.call(
                [
                    "xvfb-run",
                    "-a",
                    "-s",
                    "-screen 0 1600x1000x24",
                    "dbus-run-session",
                    "--",
                    sys.executable,
                    "-B",
                    "-c",
                    "from scripts.atspi_native import probe; probe()",
                ],
                env=env,
            )
        )
