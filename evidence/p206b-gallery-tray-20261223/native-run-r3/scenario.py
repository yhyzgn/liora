"""Gallery-only real exported Tray commands; reuse the unmodified owned native driver."""
import json
import os
import time
import xml.etree.ElementTree as ET

import native_at as at
import focus_guard

APPS = ['gallery', 'docs']
DBUS = 'org.freedesktop.DBus'
DBUS_PATH = '/org/freedesktop/DBus'
MENU = 'com.canonical.dbusmenu'


def save(ui, name, value):
    (ui.directory / name).write_text(json.dumps(value, indent=2))


def own_windows(ui):
    title, pid = ui.binding['title'], ui.identity['pid']
    return [xid for xid in focus_guard.window_ids(ui.env)
            if focus_guard.matches(focus_guard.xprop(ui.env, '-id', xid,
                                                    '_NET_WM_PID', '_NET_WM_NAME'), title, pid)]


def wait_windows(ui, count):
    deadline = time.monotonic() + 8
    observed = None
    while time.monotonic() < deadline:
        assert focus_guard.proc_starttime_ticks(ui.identity['pid']) == ui.identity['proc_starttime_ticks']
        observed = own_windows(ui)
        if len(observed) == count:
            return observed
        time.sleep(.1)
    raise AssertionError(('owned Gallery window count', count, observed))


def exported_menu(ui, bus):
    """Probe every PID-verified owner; an unresponsive object is not absent."""
    names = at.call(bus, DBUS, DBUS_PATH, DBUS, 'ListNames')[0]
    connections = []
    for name in names:
        if name.startswith(':'):
            pid = at.call(bus, DBUS, DBUS_PATH, DBUS, 'GetConnectionUnixProcessID', '(s)', (name,))[0]
            connections.append(dict(owner=name, pid=pid, owned=pid == ui.identity['pid']))
    save(ui, 'gallery-session-owner-pids-v2.json', connections)
    owners = [entry['owner'] for entry in connections if entry['owned']]
    assert owners, ('no owned Gallery private-session connection', ui.identity)
    deadline = time.monotonic() + 8
    objects, menus = [], []

    def probe(owner, path, interface, method, signature=None, args=()):
        record = dict(owner=owner, pid=ui.identity['pid'], path=path,
                      interface=interface, method=method)
        try:
            result = at.call(bus, owner, path, interface, method, signature, args,
                             deadline=deadline)
        except at.GLib.Error as error:
            remote = at.Gio.DBusError.get_remote_error(error)
            timeout = error.matches(at.Gio.io_error_quark(), at.Gio.IOErrorEnum.TIMED_OUT)
            timeout = timeout or remote in (
                'org.freedesktop.DBus.Error.Timeout',
                'org.freedesktop.DBus.Error.TimedOut',
                'org.freedesktop.DBus.Error.NoReply',
            )
            if timeout:
                status = 'unresponsive-not-absence'
            elif remote in ('org.freedesktop.DBus.Error.UnknownObject',
                            'org.freedesktop.DBus.Error.UnknownMethod'):
                status = 'negative-object-or-method'
            else:
                record.update(status='unexpected-error', error=str(error), remote_error=remote)
                objects.append(record)
                save(ui, 'gallery-owned-menu-probes-v2.json', objects)
                raise
            record.update(status=status, error=str(error), remote_error=remote)
            objects.append(record)
            save(ui, 'gallery-owned-menu-probes-v2.json', objects)
            return None
        record.update(status='response', response=result)
        objects.append(record)
        save(ui, 'gallery-owned-menu-probes-v2.json', objects)
        return result

    for owner in owners:
        if time.monotonic() >= deadline:
            objects.append(dict(owner=owner, status='not-probed-budget-exhausted-not-absence'))
            save(ui, 'gallery-owned-menu-probes-v2.json', objects)
            continue
        # This is libappindicator's source-known SNI object, never a guessed Menu path.
        sni = '/StatusNotifierItem'
        result = probe(owner, sni, 'org.freedesktop.DBus.Introspectable', 'Introspect')
        if result is not None:
            node = ET.fromstring(result[0])
            interfaces = [element.attrib['name'] for element in node.findall('interface')]
            if 'org.kde.StatusNotifierItem' in interfaces:
                properties = probe(owner, sni, 'org.freedesktop.DBus.Properties',
                                   'GetAll', '(s)', ('org.kde.StatusNotifierItem',))
                if properties is not None:
                    menu_path = properties[0].get('Menu')
                    if menu_path and menu_path != '/':
                        menu = probe(owner, menu_path, MENU, 'GetLayout', '(iias)', (0, -1, []))
                        if menu is not None:
                            menus.append((owner, menu_path))
                            continue
        pending, visited = ['/'], {sni}
        while pending and time.monotonic() < deadline:
            assert len(visited) < 128, 'bounded owned-menu object count exceeded'
            path = pending.pop()
            if path in visited:
                continue
            visited.add(path)
            result = probe(owner, path, 'org.freedesktop.DBus.Introspectable', 'Introspect')
            if result is None:
                continue
            node = ET.fromstring(result[0])
            interfaces = [element.attrib['name'] for element in node.findall('interface')]
            if MENU in interfaces:
                menus.append((owner, path))
            for child in node.findall('node'):
                pending.append(path.rstrip('/') + '/' + child.attrib['name'])
    assert len(menus) == 1, ('actual responsive Gallery DBusMenu unavailable or ambiguous', menus, objects)
    return menus[0]


def layout(bus, destination, path):
    revision, root = at.call(bus, destination, path, MENU, 'GetLayout', '(iias)', (0, -1, []))
    nodes = []

    def visit(node):
        if hasattr(node, 'unpack'):
            node = node.unpack()
        item_id, properties, children = node
        nodes.append(dict(id=item_id, properties=properties))
        for child in children:
            visit(child)

    visit(root)
    return dict(revision=revision, nodes=nodes)


def menu_item(observation, label):
    matches = [node for node in observation['nodes']
               if node['properties'].get('label', '').replace('_', '') == label]
    assert len(matches) == 1, ('unique real exported menu item', label, matches, observation)
    item = matches[0]
    assert item['properties'].get('enabled', True), ('disabled exported menu item', item)
    return item


def click(bus, destination, path, item):
    at.call(bus, destination, path, MENU, 'Event', '(isvu)',
            (item['id'], 'clicked', at.GLib.Variant('s', ''), 0))


def docs(ui):
    ui.check_focus()
    save(ui, 'docs-startup-control.json', dict(status='PASS', scope='startup and normal-exit control only; no Docs Tray acceptance', binding=ui.binding))


def gallery(ui):
    ui.check_focus()
    bus = at.connection(os.environ['DBUS_SESSION_BUS_ADDRESS'])
    try:
        destination, path = exported_menu(ui, bus)
        before = layout(bus, destination, path)
        save(ui, 'gallery-tray-layout-before.json', before)
        resident = menu_item(before, '状态栏驻留')
        if resident['properties'].get('toggle-state') != 1:
            click(bus, destination, path, resident)
            deadline = time.monotonic() + 4
            while True:
                before = layout(bus, destination, path)
                if menu_item(before, '状态栏驻留')['properties'].get('toggle-state') == 1:
                    break
                assert time.monotonic() < deadline, 'real resident menu action did not enable residency'
                time.sleep(.1)
        assert menu_item(before, '状态栏驻留')['properties']['toggle-state'] == 1
        old_xid = ui.xid
        assert wait_windows(ui, 1) == [hex(old_xid)]
        ui.shot('tray-before-hide')
        click(bus, destination, path, menu_item(before, '隐藏窗口'))
        assert wait_windows(ui, 0) == []
        save(ui, 'gallery-tray-hidden.json', dict(pid=ui.identity['pid'], old_xid=hex(old_xid), windows=[], menu_owner=destination, menu_path=path, resident=True))
        click(bus, destination, path, menu_item(before, '显示窗口'))
        new_xid = int(wait_windows(ui, 1)[0], 16)
        assert new_xid != old_xid, ('Show must recreate the removed window', old_xid, new_xid)
        # Rebind through the existing full ownership guard, not old-window captures or weaker checks.
        old_bus = ui.bus
        rebound = type(ui)(ui.x, ui.env, new_xid, ui.app, ui.directory)
        for name in ('fcitx_proc', 'owned_processes'):
            setattr(rebound, name, getattr(ui, name))
        ui.__dict__.update(rebound.__dict__)
        old_bus.close_sync(None)
        ui.check_focus()
        ui.shot('tray-after-first-show')
        click(bus, destination, path, menu_item(layout(bus, destination, path), '显示窗口'))
        # Observe beyond two real Gallery100ms command-pump intervals, not just the Event reply.
        deadline = time.monotonic() + .6
        observations = []
        while time.monotonic() < deadline:
            observed = own_windows(ui)
            assert observed == [hex(new_xid)], ('second Show duplicated or replaced window', observed, new_xid)
            observations.append(observed)
            time.sleep(.1)
        ui.check_focus()
        ui.shot('tray-after-second-show')
        save(ui, 'gallery-tray-native-result.json', dict(status='PASS', scope='Gallery exported Tray Hide -> Show -> Show; no private-state or physical-panel claim', pid=ui.identity['pid'], proc_starttime_ticks=ui.identity['proc_starttime_ticks'], old_xid=hex(old_xid), new_xid=hex(new_xid), second_show_xid=hex(ui.xid), window_counts=[1, 0, 1, 1], second_show_observations=observations, menu_owner=destination, menu_path=path, residency=menu_item(before, '状态栏驻留'), binding=ui.binding))
    finally:
        bus.close_sync(None)
