PROMPT
```bash
sudo apt install build-essential git libx11-dev spice-vdagent libxfixes-dev xwayland wl-clipboard
git clone https://github.com/cdown/clipnotify
cd clipnotify
make
sudo install -m755 clipnotify /usr/local/bin/
```

Create `~/.local/bin/clip-bridge`:

```bash
#!/bin/bash
# Wayland -> X11: runs whenever the Wayland clipboard changes
wl-paste --watch bash -c '
  new=$(wl-paste -n 2>/dev/null) || exit 0
  cur=$(xclip -selection clipboard -o 2>/dev/null)
  [ "$new" != "$cur" ] && printf %s "$new" | xclip -selection clipboard -i
' &

# X11 -> Wayland: block until the X11 clipboard changes
while clipnotify -s clipboard; do
  new=$(xclip -selection clipboard -o 2>/dev/null) || continue
  cur=$(wl-paste -n 2>/dev/null)
  [ "$new" != "$cur" ] && printf %s "$new" | wl-copy
done
```

```bash
chmod +x ~/.local/bin/clip-bridge
```

Add to the guest's `~/.config/sway/config`:

```
exec spice-vdagent
exec ~/.local/bin/clip-bridge
```

Run:
```
sudo systemctl enable --now spice-vdagent
```

Reboot the VM


This works. However, I have to run it constantly, even when I don't need it. I don't want to use the network

ANSWER
Both halves of the bridge are event-driven. `wl-paste --watch` and `clipnotify` just sleep until the clipboard changes, so idle cost is basically zero (no polling, no network). If you still want it on demand, make it a toggle.

**`~/.local/bin/clip-bridge-toggle`:**

```bash
#!/bin/bash
pidfile="$XDG_RUNTIME_DIR/clip-bridge.pid"

if [ -f "$pidfile" ] && kill -0 "$(cat "$pidfile")" 2>/dev/null; then
  kill -- -"$(cat "$pidfile")"   # kills the whole process group, incl. wl-paste --watch
  rm -f "$pidfile"
else
  setsid ~/.local/bin/clip-bridge &
  echo $! > "$pidfile"
fi
```

```bash
chmod +x ~/.local/bin/clip-bridge-toggle
```

**Sway config.** Remove `exec ~/.local/bin/clip-bridge`, keep `exec spice-vdagent`, and add a keybinding:

```
bindsym $mod+Shift+c exec ~/.local/bin/clip-bridge-toggle
```

Reload with `$mod+Shift+c`... or rather `swaymsg reload`, then press your new key to turn the bridge on or off.

Notes:

- Because `setsid` makes the script a session leader, its PID equals the process group ID, which is why `kill -- -PID` stops both the watcher and the loop. Your original script would leave the background `wl-paste --watch` orphaned if you just killed the loop.
- Running it from a sway keybinding means it inherits `WAYLAND_DISPLAY` and `DISPLAY`. A systemd user service would need those imported first, which is why I avoided it.
- If you'd rather not have a persistent toggle, you could bind two one-shot keys instead (host→guest and guest→host), but with a toggle you don't have to think about direction.