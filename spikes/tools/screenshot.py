#!/usr/bin/env python3
"""THROWAWAY M2 spike helper: full-screen screenshot on GNOME Wayland via the
xdg-desktop-portal Screenshot API (grim does not work on GNOME/Mutter).

Usage: spikes/tools/screenshot.py <out.png>
Needs only python3-gi (preinstalled on Ubuntu desktop). No sudo.
"""
import shutil
import sys
from urllib.parse import unquote, urlparse

from gi.repository import Gio, GLib


def main(out: str) -> int:
    bus = Gio.bus_get_sync(Gio.BusType.SESSION)
    loop = GLib.MainLoop()
    result = {}

    def on_response(_c, _s, _p, _i, _sig, params):
        code, results = params.unpack()
        result["code"] = code
        result["uri"] = results.get("uri")
        loop.quit()

    sender = bus.get_unique_name()[1:].replace(".", "_")
    token = "biga_spike"
    handle = f"/org/freedesktop/portal/desktop/request/{sender}/{token}"
    bus.signal_subscribe(
        "org.freedesktop.portal.Desktop",
        "org.freedesktop.portal.Request",
        "Response",
        handle,
        None,
        Gio.DBusSignalFlags.NO_MATCH_RULE,
        on_response,
    )
    bus.call_sync(
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Screenshot",
        "Screenshot",
        GLib.Variant(
            "(sa{sv})",
            ("", {"handle_token": GLib.Variant("s", token),
                  "interactive": GLib.Variant("b", False)}),
        ),
        None,
        Gio.DBusCallFlags.NONE,
        -1,
        None,
    )
    GLib.timeout_add_seconds(20, loop.quit)
    loop.run()
    if result.get("code") != 0 or not result.get("uri"):
        print(f"screenshot failed: {result}", file=sys.stderr)
        return 1
    shutil.move(unquote(urlparse(result["uri"]).path), out)
    print(out)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
