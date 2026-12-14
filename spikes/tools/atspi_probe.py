#!/usr/bin/env python3
"""THROWAWAY M2 spike helper: dump what an app exposes over AT-SPI (Linux
accessibility bus) - the same tree Orca would read.

Usage: spikes/tools/atspi_probe.py <app-name-substring> [max-lines]

Run while the app is open. Prints role / name for every node (depth-limited)
and a summary: total nodes and how many carry a day label such as
"Thursday 10 June 2027, 2 events: Trip, Dentist".

Toolkits only build their AT-SPI tree when assistive technology is enabled.
Run with `--enable` first to set org.a11y.Status IsEnabled=true (what Orca does
when it starts) and `--restore <old>` to put the old value back.
"""
import re
import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, Gio, GLib  # noqa: E402

DAY = re.compile(r"^(Monday|Tuesday|Wednesday|Thursday|Friday|Saturday|Sunday) \d+ ")


def a11y_status(value=None):
    bus = Gio.bus_get_sync(Gio.BusType.SESSION)
    proxy = Gio.DBusProxy.new_sync(
        bus, 0, None, "org.a11y.Bus", "/org/a11y/bus", "org.freedesktop.DBus.Properties", None
    )
    if value is None:
        return proxy.call_sync("Get", GLib.Variant("(ss)", ("org.a11y.Status", "IsEnabled")),
                               0, -1, None).unpack()[0]
    proxy.call_sync("Set", GLib.Variant("(ssv)", ("org.a11y.Status", "IsEnabled",
                                                  GLib.Variant("b", value))), 0, -1, None)
    return value


def walk(node, depth, out, stats):
    if node is None or depth > 40:
        return
    stats["nodes"] += 1
    name = node.get_name() or ""
    role = node.get_role_name()
    if DAY.match(name):
        stats["days"] += 1
        stats.setdefault("samples", []).append(name)
    out.append(f"{'  ' * depth}{role}: {name!r}")
    for i in range(node.get_child_count()):
        walk(node.get_child_at_index(i), depth + 1, out, stats)


def main(argv):
    if argv[1] == "--enable":
        print(f"previous IsEnabled={a11y_status()}")
        a11y_status(True)
        return 0
    if argv[1] == "--restore":
        a11y_status(argv[2] == "True")
        print(f"IsEnabled={a11y_status()}")
        return 0
    want = argv[1].lower()
    limit = int(argv[2]) if len(argv) > 2 else 60
    desktop = Atspi.get_desktop(0)
    apps = [desktop.get_child_at_index(i) for i in range(desktop.get_child_count())]
    names = [a.get_name() for a in apps if a]
    match = [a for a in apps if a and want in (a.get_name() or "").lower()]
    if not match:
        print(f"no AT-SPI application matching {want!r}; registered: {names}")
        return 1
    for app in match:
        out, stats = [], {"nodes": 0, "days": 0}
        walk(app, 0, out, stats)
        print("\n".join(out[:limit]))
        if len(out) > limit:
            print(f"... ({len(out) - limit} more lines)")
        print(f"SUMMARY app={app.get_name()!r} nodes={stats['nodes']} day_nodes={stats['days']}")
        for s in stats.get("samples", [])[:3]:
            print(f"  sample: {s}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
