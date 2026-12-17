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

## Guest setup

Install the pieces:

```bash
sudo apt install spice-vdagent xwayland xclip wl-clipboard clipnotify
sudo systemctl enable --now spice-vdagentd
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

Make sure Sway's XWayland isn't disabled (`xwayland disable` would break this). Reboot the guest, or log out and back in.

## Host side

Run the viewer as a native Wayland client:

```bash
GDK_BACKEND=wayland remote-viewer -c qemu:///system <vmname>
```

## Verify each stage

In the guest, test the links one at a time:

```bash
ls /dev/virtio-ports/          # com.redhat.spice.0 must exist
pgrep -a spice-vdagent         # both spice-vdagentd and spice-vdagent
echo $DISPLAY                  # should be something like :0, set by Sway
```

- **Host → guest:** copy on the host, focus the viewer, then in a guest terminal run `xclip -selection clipboard -o`. If that prints it but `wl-paste` doesn't, the bridge is the problem. If neither prints it, `spice-vdagent` or the channel is the problem.
- **Guest → host:** run `echo test | wl-copy` in the guest, check `xclip -selection clipboard -o` shows it, then paste on the host.

For agent problems, stop it and run `spice-vdagent -x -d` in a terminal under Sway for debug output.

## Limitations

- The script handles **text only**. Images and rich formats won't cross. A few tools can sync more types, such as the Rust `clipboard-sync` crate, if you need that.
- Trailing newlines can get trimmed because of shell command substitution. For code snippets this rarely matters, but it can be annoying.
- Only the `clipboard` selection is bridged, not the middle-click `primary` selection, which SPICE doesn't transfer anyway.
- Don't run CopyQ in the guest while debugging, since it also grabs clipboard ownership and can confuse things. Add it back afterwards, and if it causes trouble, use CopyQ only on the host.

If the guest to host direction is flaky, send me the output of the verification commands and I'll help narrow down which stage is failing.