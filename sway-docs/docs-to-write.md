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

Focus a window `swaymsg focus prev|next [sibling]`

Focus the last-focused child of the focused container `swaymsg focus child`

Focus the parent container - `swaymsg focus parent`

Focus a window `swaymsg focus output up|right|down|left`

Focus a monitor - `swaymsg focus output <name>`

Focus the last focused tiling container `swaymsg focus tiling`

Focust the last focused floating container `swaymsg focus floating`

Move focus between floating and tiling windows - `swaymsg focus mode_toggle`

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

Move a floating window to an absolute position - `swaymsg move absolute position <pos_x> [px|ppt] <pos_y> [px|ppt]`

Move a floating window to the center `swaymsg move [absolute] position center` If `absolute` is used, it is moved to the center of all outputs

Move a floating window to be centered on the cursor `swaymsg move position cursor|mouse|pointer`

Move a window to the specified mark - `swaymsg move [container|window] [to] mark <mark>`

Move a window to a workspace - `swaymsg move [--no-auto-back-and-forth] [container|window] [to] workspace [number] <name>`

Move a window to a workspace - `swaymsg move [container|window] [to] workspace prev|next|current` - If no workspaces exist, move to the next monitor

Move a window to a workspace - `swaymsg move [container|window] [to] workspace prev_on_output|next_on_output`

Move a window to previously focused workspace - `swaymsg move [container|window] [to] workspace back_and_forth`

Move a window to a monitor - `swaymsg move [container|window] [to] output <name-or-id>|current`

Move a window to a monitor - `swaymsg move [container|window] [to] output up|right|down|left`

Move a window to the scratchpad - `swaymsg move [container|window] [to] scratchpad`

Move the active workspace to the specified monitor - `swaymsg move workspace to [output] <name-or-id>|current`

Move the active workspace to the specified monitor - `swaymsg move workspace to [output] up|right|down|left`

Reload Sway config files - `swaymsg reload`

Rename the current or specified workspace `swaymsg rename workspace [<old_name>] to <new_name>`

Resize window - `swaymsg resize shrink|grow width|height [<amount> [px|ppt]]`

Set height of window - `swaymsg resize set height <height> [px|ppt]`

Set width of window - `swaymsg resize set [width] <width> [px|ppt]`

Set height and width of window - `swaymsg resize set [width] <width> [px|ppt] [height] <height> [px|ppt]`

Stick a floating window to the current output so that it shows up on all workspaces - `sticky enable|disable|toggle`

Set the title format of a window - `swaymsg title_format <format>` - The following placeholders may be used:
- %title - The title supplied by the window
- %app_id - The wayland app ID (applicable to wayland windows only)
- %class - The X11 classname (applicable to xwayland windows only)
- %instance - The X11 instance (applicable to xwayland windows only)
- %shell - The protocol the window is using (typically xwayland or xdg_shell)

Swap the location of the current window with a different window - `swaymsg swap container with id|con_id|mark <arg>`

Specify how to split windows before opening a window - `swaymsg split vertical|horizontal|none|toggle`

Enable/ Disable windows capturing keyboard shortcuts instead of Sway - `swaymsg shortcuts_inhibitor enable|disable` - This is commonly used for VMs and Remote Desktop

Show windows from the scratchpad - `scratchpad` show

Disable a shortcut - `nop`

Create a shortcut - `bindsym [--whole-window] [--border] [--exclude-titlebar] [--release] [--locked] [--to-code] [--input-device=<device>] [--no-warn] [--no-repeat] [--inhibited] [Group<1-4>+]<key combo> <command>`

`--release` runs the command when you let go of the key or mouse button instead of when you first press it down

`--no-repeat` stops the command from firing over and over while you hold a key down (overriding your keyboard repeat settings)

`--locked` lets the shortcut run even while your screen is locked. If you define two bindings for the same key, one with `--locked` and one without it, Sway prefers the `--locked` one while locked and the non-`--locked` one while unlocked

`--inhibited` lets the shortcut run on host even if an app requests a keyboard shortcuts inhibitor to capture keys directly. It takes priority when inhibition is active, while a matching non-`--inhibited` binding applies when not inhibited

`--to-code` converts the key name into the physical keycode from your first configured keyboard layout. This keeps a shortcut tied to the same physical key even if you switch to another keyboard layout.

`--input-device=<device>` Restricts the binding to one specific input device. Device-specific bindings take priority over general bindings that apply to all devices.

`--no-warn` hides `swaynag` warnings if your `bindsym` line overwrites an existing binding.

By default, mouse button bindings only trigger when your cursor is over a window's **titlebar**. These flags change which areas count:

`--border` also allows the shortcut to trigger on the window's border

`--whole-window` allows the shortcut to trigger anywhere on the window (titlebar, border, and main content area), as well as over empty workspace space. (It still does not trigger over a layer surface's exclusive area.)
`--exclude-titlebar` excludes the titlebar from the clickable area

Before the key combo, you can put `Group1+`, `Group2+`, `Group3+`, or `Group4+` to make the shortcut active only on a specific XKB layout group

Create a shortcut by the Raw numeric key codes or button codes - `bindcode [--whole-window] [--border] [--exclude-titlebar] [--release] [--locked] [--input-device=<device>] [--no-warn] [--no-repeat] [--inhibited] [Group<1-4>+]<code> <command>`

`--release` runs the command when you let go of the key or mouse button instead of when you first press it down

`--no-repeat` stops the command from firing over and over while you hold a key down (overriding your keyboard repeat settings)

`--locked` lets the shortcut run even while your screen is locked. If you define two bindings for the same code, one with `--locked` and one without it, Sway prefers the `--locked` one while locked and the non-`--locked` one while unlocked

`--inhibited` lets the shortcut run on host even if an app requests a keyboard shortcuts inhibitor to capture keys directly. It takes priority when inhibition is active, while a matching non-`--inhibited` binding applies when not inhibited

`--input-device=<device>` restricts the binding to one specific input device. Device-specific bindings take priority over general bindings that apply to all devices

`--no-warn` hides `swaynag` warnings if your `bindcode` line overwrites an existing binding

By default, mouse button bindings only trigger when your cursor is over a window's **titlebar**. These flags change which areas count:

`--border` also allows the shortcut to trigger on the window's border

`--whole-window` allows the shortcut to trigger anywhere on the window (titlebar, border, and main content area), as well as over empty workspace space. (It still does not trigger over a layer surface's exclusive area.)

`--exclude-titlebar` excludes the titlebar from the clickable area

Before the code (or modifier+code combo), you can put `Group1+`, `Group2+`, `Group3+`, or `Group4+` to make the shortcut active only on a specific XKB layout group

Autostart command `exec <command>`

Autostart command which is run again after reload `exec_always <command>`
