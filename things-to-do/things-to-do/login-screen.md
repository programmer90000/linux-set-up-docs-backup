Test the login screen once in the main repo. Inside the backup repo, the login screen correctly opens Wayfire with the config file loaded. It then opens the TTY

# Answer Claude Gave

Nothing in these files obviously causes it, so the next step is a log. The greeter-to-session handoff clearly works, since your Wayfire starts. Most likely that session then crashes or exits a few seconds in, and greetd drops you back to the TTY.

**Suspects, most likely first:**

1. **Your `~/.config/wayfire/wayfire.ini`.** It's passed with `-c`, and an autostart entry or plugin that fails can take the session down. I haven't seen it, so please share it.
2. **No D-Bus user session.** `main.rs` passes a minimal env with no `DBUS_SESSION_BUS_ADDRESS`. Check that `dbus-user-session` is installed (`apt install dbus-user-session`), because it isn't in your install script.
3. **`wayfire-exit` may not exist.** Run `which wayfire-exit`. The greetd wiki uses `wayland-logout` for this. If the command is missing, the greeter's Wayfire may linger and get killed instead of exiting cleanly.
4. **Redundant config.** The session already gets `-c /home/<user>/.config/wayfire/wayfire.ini` and `WAYFIRE_CONFIG_FILE` for the same file. That's harmless, but make sure the file exists.

**To find the real cause**, run these right after it fails, from the TTY:

```
journalctl -b -u greetd --no-pager | tail -50
journalctl -b --no-pager | grep -iE "wayfire|segfault|abort" | tail -50
```

You can also test the session on its own. Log in at TTY2 (Ctrl+Alt+F2) and run `wayfire -c ~/.config/wayfire/wayfire.ini` to see whether it crashes there and what it prints.

If you send me the journal output and your `wayfire.ini`, I can tell you exactly what's killing it.