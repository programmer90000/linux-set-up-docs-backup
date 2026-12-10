Exit Sway - `swaymsg exit`

Make window floating - `swaymsg floating enable|disable|toggle`

Focus a window <criteria> *focus* e.g.:
```
swaymsg '[app_id="brave-browser"] focus'
# Focus a specific container by its Sway container ID from `swaymsg -t get_tree`
swaymsg '[con_id=42] focus'
# Focus a window tagged with a mark (see `mark`)
swaymsg '[con_mark="notes"] focus'
```

Focus a window - `swaymsg focus up|right|down|left`




Make window fullscreen - `swaymsg fullscreen [enable|disable|toggle] [global]` global means the window will take up all monitors

Gaps - `swaymsg gaps inner|outer|horizontal|vertical|top|right|bottom|left all|current set|plus|minus|toggle <amount>`