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

Stop screen locking, dimming or going to sleep while a speific window meets a condition - `swaymsg inhibit_idle focus|fullscreen|open|none|visible` focus blocks idle while the app is focused. fullscreen blocks idle when the view is fullscreen (or a descendant of a fullscreen container) and is visible. open blocks idle until the view is closed (or the inhibitor is unset/changed). visible blocks idle when the view is visible on any output. none will remove any existing idle blocker for the view. e.g.:
```
for_window [app_id="brave-browser"] inhibit_idle fullscreen
swaymsg '[app_id="mpv"] inhibit_idle open'
bindsym $mod+i inhibit_idle visible
bindsym $mod+Shift+i inhibit_idle none
```