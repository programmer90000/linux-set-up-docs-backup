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

## Limitations

- The script handles **text only**. Images and rich formats won't cross. A few tools can sync more types, such as the Rust `clipboard-sync` crate, if you need that.
- Trailing newlines can get trimmed because of shell command substitution. For code snippets this rarely matters, but it can be annoying.
- Only the `clipboard` selection is bridged, not the middle-click `primary` selection, which SPICE doesn't transfer anyway.
- Don't run CopyQ in the guest while debugging, since it also grabs clipboard ownership and can confuse things. Add it back afterwards, and if it causes trouble, use CopyQ only on the host.
