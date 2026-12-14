[[panel]]
position = "top"
size = 36
spacing = 4
monitors = ["*"]
left = ["app_list"]
right = ["volume", "date", "clock", "power",     "workspaces", "network", "bluetooth", "caps_lock", "mpd", "pipewire", "keyboard_layout", "wheeltani", "copyq", "notifications"]
more = [
]

[widget.app_list]
items = [
    { label = "App Launcher", icon = "view-grid-symbolic", command = "nwggrid" },
    { label = "Window Switcher", icon = "window-switcher.png", command = "window-switcher" },
    { label = "Brave Browser", icon = "brave-browser", command = "brave-browser --password-store=libsecret" },
    { label = "Terminal", icon = "alacritty", command = "alacritty" },
]

[widget.clock]
format = "%H:%M"

[widget.date]
format = "%a %e %b"

[widget.workspaces]
show_on_dash = "nonempty"

[widget.network]
show_on_dash = "nonempty"

[widget.bluetooth]
show_on_dash = "nonempty"

[widget.caps_lock]
show_on_dash = "nonempty"

[widget.mpd]
show_on_dash = "nonempty"

[widget.pipewire]
show_on_dash = "nonempty"

[widget.keyboard_layout]
show_on_dash = "nonempty"

[widget.wheeltani]
type = "wheeltani"
icon = "🖱"
show_on_dash = "nonempty"

[widget.copyq]
show_on_dash = "nonempty"

[widget.notifications]
stream = "swaync-client -swb"
on_click = "swaync-client -t -sw"
show_on_dash = "nonempty"