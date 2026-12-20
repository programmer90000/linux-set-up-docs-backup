Add to the guest's `~/.config/sway/config`:

```
exec spice-vdagent
exec ~/.local/bin/clip-bridge
```

Run:
```
sudo systemctl enable --now spice-vdagent
```

I need to reboot for this to work
