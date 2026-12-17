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