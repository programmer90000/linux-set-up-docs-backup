#!/usr/bin/env bash
set -euo pipefail

WAYBAR_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/waybar"
SCRIPTS_DIR="$WAYBAR_DIR/scripts"

mkdir -p "$SCRIPTS_DIR"

# 1. Install Waybar and runtime dependencies via apt
sudo apt update
sudo apt install -y \
  waybar \
  playerctl \
  dunst \
  copyq \
  wl-clipboard \
  pavucontrol \
  network-manager-gnome \
  blueman \
  jq

# Ensure user is in the input group for keyboard LED / input device access
if id -nG "$USER" | grep -qvE '\binput\b'; then
  sudo usermod -aG input "$USER"
  echo "Added $USER to the 'input' group (re-login required for group changes to take effect)."
fi

# 2. Write custom widget scripts
cat <<'EOF' > "$SCRIPTS_DIR/workspaces.sh"
#!/usr/bin/env bash
print_ws() {
  swaymsg -t get_workspaces | jq -c '
    (length) as $total |
    (to_entries | map(select(.value.focused)) | .[0].key + 1 // 1) as $cur |
    {text: "▦ \($cur)/\($total)"}
  '
}
print_ws
swaymsg -t subscribe -m '["workspace"]' | while read -r _; do
  print_ws
done
EOF

cat <<'EOF' > "$SCRIPTS_DIR/notifications.sh"
#!/usr/bin/env bash
print_count() {
  c=$(dunstctl count history 2>/dev/null || echo 0)
  if [ "$c" -gt 0 ]; then
    printf '{"text": " %s", "class": "has-notifications"}\n' "$c"
  else
    printf '{"text": "", "class": ""}\n'
  fi
}
print_count
dbus-monitor "interface='org.freedesktop.Notifications'" | while read -r line; do
  if [[ "$line" == *"member=Notify"* || "$line" == *"member=NotificationClosed"* ]]; then
    sleep 0.2
    print_count
  fi
done
EOF

cat <<'EOF' > "$SCRIPTS_DIR/pipewire.sh"
#!/usr/bin/env bash
print_rate() {
  rate=$(pw-metadata -n settings 0 clock.rate 2>/dev/null | sed -n "s/.*value:'\([0-9]*\)'.*/\1 Hz/p")
  printf '{"text": "PW %s"}\n' "${rate:-off}"
}
print_rate
pw-metadata -m -n settings | while read -r _; do
  print_rate
done
EOF

cat <<'EOF' > "$SCRIPTS_DIR/wheeltani.sh"
#!/usr/bin/env bash
fifo="/tmp/wheeltani_status_fifo"
[ -p "$fifo" ] || mkfifo "$fifo"
echo '{"text": ""}'
while true; do
  if read -r status < "$fifo"; then
    if [ "${status// /}" = "active" ]; then
      echo '{"text": "🖱", "class": "active"}'
    else
      echo '{"text": ""}'
    fi
  fi
done
EOF

chmod +x "$SCRIPTS_DIR"/*.sh

# 3. Write power popup menu XML
cat <<'EOF' > "$WAYBAR_DIR/power_menu.xml"
<?xml version="1.0" encoding="UTF-8"?>
<interface>
  <object class="GtkMenu" id="menu">
    <child><object class="GtkMenuItem" id="lock"><property name="label">Lock</property></object></child>
    <child><object class="GtkMenuItem" id="suspend"><property name="label">Suspend</property></object></child>
    <child><object class="GtkMenuItem" id="logout"><property name="label">Log Out</property></object></child>
    <child><object class="GtkMenuItem" id="hibernate"><property name="label">Hibernate</property></object></child>
    <child><object class="GtkMenuItem" id="reboot"><property name="label">Reboot</property></object></child>
    <child><object class="GtkMenuItem" id="shutdown"><property name="label">Power off</property></object></child>
  </object>
</interface>
EOF

# 4. Write Waybar configuration (config.jsonc)
cat <<'EOF' > "${XDG_CONFIG_HOME:-$HOME/.config}/waybar/config.jsonc"
{
  "layer": "top",
  "position": "top",
  "height": 36,
  "spacing": 4,

  "modules-left": [
    "custom/app-term",
    "custom/app-browser",
    "custom/workspaces",
    "custom/notifications"
  ],

  "modules-right": [
    "custom/wheeltani",
    "mpris",
    "custom/copyq",
    "pulseaudio",
    "network",
    "bluetooth",
    "sway/language",
    "keyboard-state",
    "clock#date",
    "clock#time",
    "group/more",
    "custom/power"
  ],

  "custom/app-term": {
    "format": "",
    "tooltip-format": "Terminal",
    "on-click": "foot"
  },
  "custom/app-browser": {
    "format": "",
    "tooltip-format": "Browser",
    "on-click": "firefox"
  },

  "custom/workspaces": {
    "return-type": "json",
    "exec": "~/.config/waybar/scripts/workspaces.sh"
  },
  "custom/notifications": {
    "return-type": "json",
    "exec": "~/.config/waybar/scripts/notifications.sh",
    "menu": "on-click",
    "menu-file": "~/.config/waybar/notifications_menu.xml",
    "menu-actions": {
      "notif_0": "dunstctl history-pop",
      "notif_1": "dunstctl history-pop",
      "notif_2": "dunstctl history-pop",
      "notif_3": "dunstctl history-pop",
      "notif_4": "dunstctl history-pop",
      "notif_5": "dunstctl history-pop",
      "notif_6": "dunstctl history-pop",
      "notif_7": "dunstctl history-pop",
      "notif_8": "dunstctl history-pop",
      "notif_9": "dunstctl history-pop",
      "notif_10": "dunstctl history-pop",
      "notif_11": "dunstctl history-pop",
      "notif_12": "dunstctl history-pop",
      "notif_13": "dunstctl history-pop",
      "notif_14": "dunstctl history-pop",
      "clear_all": "sh -c 'dunstctl close-all && dunstctl history-clear'"
    }
  },
  "custom/pipewire": {
    "return-type": "json",
    "exec": "~/.config/waybar/scripts/pipewire.sh",
    "on-click": "qpwgraph"
  },
  "custom/wheeltani": {
    "return-type": "json",
    "exec": "~/.config/waybar/scripts/wheeltani.sh"
  },

  "custom/copyq": {
    "return-type": "json",
    "exec": "~/.config/waybar/scripts/copyq_menu.sh",
    "menu": "on-click",
    "menu-file": "~/.config/waybar/copyq_menu.xml",
    "menu-actions": {
      "item_0": "copyq select 0",
      "item_1": "copyq select 1",
      "item_2": "copyq select 2",
      "item_3": "copyq select 3",
      "item_4": "copyq select 4",
      "item_5": "copyq select 5",
      "item_6": "copyq select 6",
      "item_7": "copyq select 7",
      "item_8": "copyq select 8",
      "item_9": "copyq select 9",
      "item_10": "copyq select 10",
      "item_11": "copyq select 11",
      "item_12": "copyq select 12",
      "item_13": "copyq select 13",
      "item_14": "copyq select 14",
      "open_gui": "copyq toggle"
    }
  },

  "pulseaudio": {
    "format": "{icon} {volume}%",
    "format-muted": "🔇 {volume}%",
    "format-icons": { "default": ["🔊"] },
    "on-click": "pavucontrol",
    "on-click-right": "pactl set-sink-mute @DEFAULT_SINK@ toggle"
  },
  "mpris": {
    "format": "♫ {player_icon} {title}",
    "format-paused": "♫ {status_icon} {title}",
    "max-length": 30,
    "player-icons": { "default": "▶" },
    "status-icons": { "paused": "⏸" }
  },
  "network": {
    "format-wifi": "📶",
    "format-ethernet": "📶",
    "format-disconnected": "📶❌",
    "tooltip-format": "Connected: {essid}{ifname}\nIP: {ipaddr} | Speed: {bandwidthDownBits}",
    "tooltip-format-disconnected": "Status: Disconnected",
    "on-click-right": "nm-connection-editor"
  },
  "bluetooth": {
    "format": "ᛒ {num_connections}",
    "format-disabled": "",
    "format-off": "",
    "on-click": "blueman-manager"
  },
  "sway/language": {
    "format": "{short}",
    "on-click": "swaymsg input type:keyboard xkb_switch_layout next"
  },
  "keyboard-state": {
    "capslock": true,
    "format": "{icon}",
    "format-icons": {
      "locked": "⇪ CAPS",
      "unlocked": ""
    }
  },
  "clock#date": {
    "format": "{:%a %e %b}",
    "tooltip-format": "<tt>{calendar}</tt>"
  },
  "clock#time": {
    "format": "{:%H:%M}",
    "tooltip": false
  },

  "group/more": {
    "orientation": "horizontal",
    "drawer": {
      "transition-duration": 250,
      "click-to-reveal": true,
      "transition-left-to-right": false
    },
    "modules": [
      "custom/more-btn",
      "custom/pipewire",
      "tray"
    ]
  },
  "custom/more-btn": {
    "format": "⋯",
    "tooltip": false
  },
  "tray": {
    "spacing": 8
  },

  "custom/power": {
    "format": "⏻",
    "tooltip": false,
    "menu": "on-click",
    "menu-file": "~/.config/waybar/power_menu.xml",
    "menu-actions": {
      "lock": "lock-screen",
      "suspend": "systemctl suspend",
      "logout": "swaymsg exit",
      "hibernate": "systemctl hibernate",
      "reboot": "systemctl reboot",
      "shutdown": "systemctl poweroff"
    }
  }
}
EOF

# 5. Write Waybar stylesheet (style.css)
cat <<'EOF' > "$WAYBAR_DIR/style.css"
window#waybar {
  background: #1b1d23;
  color: #e6e6e6;
  font-size: 13px;
}

#workspaces,
#custom-workspaces,
#custom-notifications,
#custom-copyq,
#pulseaudio,
#network,
#bluetooth,
#language,
#keyboard-state,
#clock,
#custom-more-btn,
#custom-power,
#mpris,
#custom-pipewire,
#custom-wheeltani,
#custom-app-term,
#custom-app-browser,
#tray {
  padding: 2px 8px;
}

#keyboard-state label.locked {
  color: #ffb454;
  font-weight: bold;
}

#pulseaudio.muted,
#network.disconnected {
  color: #ff6b6b;
}

#language.gb {
  opacity: 0;
  min-width: 0;
  padding: 0;
}

menu {
  background: #1b1d23;
  color: #e6e6e6;
}

menuitem:hover {
  background: rgba(255, 255, 255, 0.10);
}
EOF

echo "Waybar installation and configuration complete in $WAYBAR_DIR."