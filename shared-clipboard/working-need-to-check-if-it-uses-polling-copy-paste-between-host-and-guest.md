```bash
sudo apt install spice-vdagent xwayland xclip wl-clipboard
sudo systemctl enable --now spice-vdagentd
```

## Option 1: Build clipnotify from source (event-driven)

It's a tiny C program that blocks until the X clipboard changes:

```bash
sudo apt install build-essential git libx11-dev libxfixes-dev
git clone https://github.com/cdown/clipnotify
cd clipnotify
make
sudo install -m755 clipnotify /usr/local/bin/
```

Then the `clip-bridge` script from my last message works unchanged.

## Option 2: Polling (no extra software)

Replace `~/.local/bin/clip-bridge` with this version. It checks the X clipboard twice a second, which costs almost nothing:

```bash
#!/bin/bash
# Wayland -> X11: runs whenever the Wayland clipboard changes
wl-paste --watch bash -c '
  new=$(wl-paste -n 2>/dev/null) || exit 0
  cur=$(xclip -selection clipboard -o 2>/dev/null)
  [ "$new" != "$cur" ] && printf %s "$new" | xclip -selection clipboard -i
' &

# X11 -> Wayland: poll for changes
last=$(xclip -selection clipboard -o 2>/dev/null)
while sleep 0.5; do
  x=$(xclip -selection clipboard -o 2>/dev/null) || continue
  [ "$x" = "$last" ] && continue
  last=$x
  cur=$(wl-paste -n 2>/dev/null)
  [ "$x" != "$cur" ] && printf %s "$x" | wl-copy
done
```

`last` records what was already seen on the X side, so a change that came from the Wayland side doesn't get echoed back.

## Sway config in the guest

```
exec spice-vdagent
exec ~/.local/bin/clip-bridge
```

Restart Sway, or run both by hand in a terminal first to see any errors.

## If it doesn't work

Check the stages in order, in a guest terminal:

1. `ls /dev/virtio-ports/` should show `com.redhat.spice.0`. If it doesn't, the SPICE channel is missing from the VM XML.
2. `echo $DISPLAY` should print something like `:0`. If it's empty, XWayland isn't running or Sway doesn't have it enabled.
3. After copying on the host (focus the viewer window first), run `xclip -selection clipboard -o`. If that prints the text, SPICE is fine and only the bridge is at fault. If it doesn't, run `spice-vdagent -x -d` to see what the agent says.

Tell me which step fails and I'll help narrow it down.