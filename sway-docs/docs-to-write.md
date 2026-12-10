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

Layout - `swaymsg layout default|splith|splitv|stacking|tabbed`

Move a window - `swaymsg move left|right|up|down [<px> px]` The pixel argument only applies to floating windows
`swaymsg move absolute position <pos_x> [px|ppt] <pos_y> [px|ppt]` This applies only to floating windows
	Moves the focused container to the specified position in the workspace.
	The position can be specified in pixels or percentage points, omitting
	the unit defaults to pixels. If _absolute_ is used, the position is
	relative to all outputs. _absolute_ can not be used with percentage points.

*move* [absolute] position center This applies only to floating windows
	Moves the focused container to be centered on the workspace. If _absolute_
	is used, it is moved to the center of all outputs.

*move* position cursor|mouse|pointer This applies only to floating windows
	Moves the focused container to be centered on the cursor.

Move a window to the specified mark - *move* [container|window] [to] mark <mark>

Move a window to a workspace - *move* [--no-auto-back-and-forth] [container|window] [to] workspace [number] <name>

Move a window to a workspace - *move* [container|window] [to] workspace prev|next|current
	Moves the focused container to the previous, next or current workspace on
	this output, or if no workspaces remain, the previous or next output.

Move a window to a workspace - *move* [container|window] [to] workspace prev_on_output|next_on_output
	Moves the focused container to the previous or next workspace on this
	output, wrapping around if already at the first or last workspace.

Move a window to a workspace - *move* [container|window] [to] workspace back_and_forth
	Moves the focused container to previously focused workspace.

Move a window to a monitor - *move* [container|window] [to] output <name-or-id>|current
	Moves the focused container to the specified output.

Move a window to a monitor - *move* [container|window] [to] output up|right|down|left
	Moves the focused container to next output in the specified
	direction.

Move a window to the scratchpad - *move* [container|window] [to] scratchpad
	Moves the focused container to the scratchpad.

Move the active workspace to the specified monitor - *move* workspace to [output] <name-or-id>|current

Move the active workspace to the specified monitor - *move* workspace to [output] up|right|down|left
