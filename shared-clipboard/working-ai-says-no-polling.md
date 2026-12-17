# Notes
I need to test it again. I have only tested it host to guest so far. I still need to test guest to host

## Guest
It's a tiny C program that blocks until the X clipboard changes:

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

Make sure Sway's XWayland isn't disabled (`xwayland disable` would break this). Reboot the guest, or log out and back in.

I need to reboot for this to work

## Limitations

- The script handles **text only**. Images and rich formats won't cross. A few tools can sync more types, such as the Rust `clipboard-sync` crate, if you need that.
- Trailing newlines can get trimmed because of shell command substitution. For code snippets this rarely matters, but it can be annoying.
- Only the `clipboard` selection is bridged, not the middle-click `primary` selection, which SPICE doesn't transfer anyway.
- Don't run CopyQ in the guest while debugging, since it also grabs clipboard ownership and can confuse things. Add it back afterwards, and if it causes trouble, use CopyQ only on the host.
