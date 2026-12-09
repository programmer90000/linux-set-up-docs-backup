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
set -u

WAYBAR_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/waybar"
MENU_XML="$WAYBAR_DIR/notifications_menu.xml"

xml_escape() {
  printf '%s' "$1" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g' -e 's/"/\&quot;/g' -e "s/'/\&apos;/g"
}

generate_menu_and_status() {
  local raw count items_xml
  raw=$(dunstctl history 2>/dev/null || echo "")

  items_xml=$(printf '%s' "$raw" | jq -r '
    def unwrap($x): if ($x | type) == "object" and ($x | has("data")) then $x.data else $x end;
    (unwrap(.)) as $root |
    (if ($root | type) == "array" and (($root[0] // null) | type) == "array" then $root[0]
     elif ($root | type) == "array" then $root
     else [] end) as $items |
    ($items | length) as $len |
    if $len == 0 then
      ""
    else
      [range(0; (if $len > 15 then 15 else $len end)) | . as $i |
        ($items[$i]) as $it |
        (unwrap($it.appname // "") | tostring) as $app |
        (unwrap($it.summary // "") | tostring) as $sum |
        (unwrap($it.body // unwrap($it.message // "")) | tostring) as $body |
        ([ $app, $sum, $body ] | map(gsub("[\r\n]+"; " ") | gsub("^\\s+|\\s+$"; "")) | map(select(length > 0)) | join(" — ")) as $line |
        if ($line | length) > 0 then
          "notif_\($i)\t\($line)"
        else
          empty
        end
      ] | join("\n")
    end
  ' 2>/dev/null || true)

  count=$(dunstctl count history 2>/dev/null | tr -dc '0-9')
  count=${count:-0}

  {
    echo '<?xml version="1.0" encoding="UTF-8"?>'
    echo '<interface>'
    echo '  <object class="GtkMenu" id="menu">'
    if [ -z "$items_xml" ]; then
      echo '    <child><object class="GtkMenuItem" id="empty"><property name="label">No notifications</property><property name="sensitive">False</property></object></child>'
    else
      while IFS=$'\t' read -r action_id line_text; do
        [ -z "$action_id" ] && continue
        trimmed=$(printf '%s' "$line_text" | cut -c1-75)
        escaped=$(xml_escape "$trimmed")
        printf '    <child><object class="GtkMenuItem" id="%s"><property name="label">%s</property></object></child>\n' "$action_id" "$escaped"
      done <<< "$items_xml"
      echo '    <child><object class="GtkSeparatorMenuItem"/></child>'
      echo '    <child><object class="GtkMenuItem" id="clear_all"><property name="label">Clear All</property></object></child>'
    fi
    echo '  </object>'
    echo '</interface>'
  } > "$MENU_XML.tmp" && mv "$MENU_XML.tmp" "$MENU_XML"

  if [ "$count" -gt 0 ]; then
    printf '{"text": " %s", "class": "has-notifications"}\n' "$count"
  else
    printf '{"text": "", "class": ""}\n'
  fi
}

generate_menu_and_status

dbus-monitor "interface='org.freedesktop.Notifications'" 2>/dev/null | while read -r line; do
  case "$line" in
    *"member=Notify"*|*"member=NotificationClosed"*|*"member=CloseNotification"*)
      sleep 0.2
      generate_menu_and_status
      ;;
  esac
done
EOF

cat <<'EOF' > "$SCRIPTS_DIR/copyq_menu.sh"
#!/usr/bin/env bash
set -u

WAYBAR_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/waybar"
MENU_XML="$WAYBAR_DIR/copyq_menu.xml"

xml_escape() {
  printf '%s' "$1" | sed -e 's/&/\&amp;/g' -e 's/</\&lt;/g' -e 's/>/\&gt;/g' -e 's/"/\&quot;/g' -e "s/'/\&apos;/g"
}

item_is_image() {
  local idx="$1"
  local png_len jpg_len
  png_len=$(copyq read image/png "$idx" 2>/dev/null | wc -c | tr -d '[:space:]')
  [ "${png_len:-0}" -gt 0 ] && return 0
  jpg_len=$(copyq read image/jpeg "$idx" 2>/dev/null | wc -c | tr -d '[:space:]')
  [ "${jpg_len:-0}" -gt 0 ] && return 0
  return 1
}

generate_menu() {
  local out count i pinned prefix label escaped single
  if ! out=$(copyq count 2>/dev/null); then
    {
      echo '<?xml version="1.0" encoding="UTF-8"?>'
      echo '<interface><object class="GtkMenu" id="menu">'
      echo '  <child><object class="GtkMenuItem" id="copyq_down"><property name="label">CopyQ server unavailable</property><property name="sensitive">False</property></object></child>'
      echo '  <child><object class="GtkSeparatorMenuItem"/></child>'
      echo '  <child><object class="GtkMenuItem" id="open_gui"><property name="label">Open Full CopyQ...</property></object></child>'
      echo '</object></interface>'
    } > "$MENU_XML.tmp" && mv "$MENU_XML.tmp" "$MENU_XML"
    return 1
  fi

  count=$(printf '%s' "$out" | tr -dc '0-9')
  count=${count:-0}
  [ "$count" -gt 15 ] && count=15

  {
    echo '<?xml version="1.0" encoding="UTF-8"?>'
    echo '<interface>'
    echo '  <object class="GtkMenu" id="menu">'

    local added=0
    for ((i=0; i<count; i++)); do
      pinned=$(copyq eval "plugins.itempinned.isPinned($i)" 2>/dev/null | tr -d '[:space:]')
      if [ "$pinned" = "true" ]; then
        prefix="📌 "
      else
        prefix=""
      fi

      if item_is_image "$i"; then
        label="${prefix}[Image #$i]"
      else
        single=$(copyq read "$i" 2>/dev/null | tr '\r\n' '  ' | sed -e 's/[[:space:]]\+/ /g' -e 's/^ //; s/ $//')
        [ -z "$single" ] && continue
        label="${prefix}${single}"
      fi

      label=$(printf '%s' "$label" | cut -c1-65)
      escaped=$(xml_escape "$label")
      printf '    <child><object class="GtkMenuItem" id="item_%d"><property name="label">%s</property></object></child>\n' "$i" "$escaped"
      added=$((added + 1))
    done

    if [ "$added" -eq 0 ]; then
      echo '    <child><object class="GtkMenuItem" id="empty"><property name="label">No clipboard items found.</property><property name="sensitive">False</property></object></child>'
    fi

    echo '    <child><object class="GtkSeparatorMenuItem"/></child>'
    echo '    <child><object class="GtkMenuItem" id="open_gui"><property name="label">Open Full CopyQ...</property></object></child>'
    echo '  </object>'
    echo '</interface>'
  } > "$MENU_XML.tmp" && mv "$MENU_XML.tmp" "$MENU_XML"
  return 0
}

echo '{"text": "📋"}'

while true; do
  if ! generate_menu; then
    sleep 2
  fi
  wl-paste --watch echo changed 2>/dev/null || sleep 2
  sleep 0.1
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

# Seed initial XML files so Waybar finds them immediately on first launch
"$SCRIPTS_DIR/copyq_menu.sh" >/dev/null 2>&1 &
COPYQ_SEED_PID=$!
sleep 0.3
kill "$COPYQ_SEED_PID" 2>/dev/null || true

"$SCRIPTS_DIR/notifications.sh" >/dev/null 2>&1 &
NOTIF_SEED_PID=$!
sleep 0.3
kill "$NOTIF_SEED_PID" 2>/dev/null || true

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

# 4. Write Waybar configuration (config.jsonc) using single-quoted heredoc to avoid bash expansion
cat <<'EOF' > "$WAYBAR_DIR/config.jsonc"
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
