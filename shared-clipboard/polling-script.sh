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