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
  jq \
  yad \
  libnotify-bin \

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

cat <<'EOF' > "$SCRIPTS_DIR/copyq_popup.sh"
#!/usr/bin/env bash
set -u

TITLE="copyq-popup"
CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/waybar-copyq"
MAX_ITEMS=50
mkdir -p "$CACHE"

# Toggle: clicking the bar button again closes an open popup
if pkill -f -- "yad.*--title=$TITLE" 2>/dev/null; then
  exit 0
fi

while true; do
  rm -f "$CACHE"/*.png

  count=$(copyq count 2>/dev/null | tr -dc '0-9')
  count=${count:-0}
  [ "$count" -gt "$MAX_ITEMS" ] && count=$MAX_ITEMS

  # Pinned flags, one per line
  mapfile -t flags < <(copyq eval "for (var i=0;i<$count;i++) print(plugins.itempinned.isPinned(i)+'\n')" 2>/dev/null | tr -d '[:blank:]')

  rows=()
  for ((i=0; i<count; i++)); do
    img="$CACHE/$i.png"
    if copyq read image/png "$i" > "$img" 2>/dev/null && [ -s "$img" ]; then
      text="[image]"
      icon="$img"
    else
      rm -f "$img"
      icon="text-x-generic"
      text=$(copyq read "$i" 2>/dev/null | tr '\r\n' '  ' | sed -e 's/[[:space:]]\+/ /g' -e 's/^ //; s/ $//' | cut -c1-120)
      [ -z "$text" ] && continue
    fi
    pin=""
    [ "${flags[i]:-false}" = "true" ] && pin="📌"
    rows+=("$pin" "$icon" "$text" "$i")
  done

  if [ "${#rows[@]}" -eq 0 ]; then
    rows=("" "text-x-generic" "No clipboard items" "-1")
  fi

  out=$(printf '%s\n' "${rows[@]}" | yad --list \
    --title="$TITLE" --class="$TITLE" \
    --width=480 --height=400 --no-headers \
    --column="P" --column="Img:IMG" --column="Text" --column="Idx" \
    --hide-column=4 --print-column=4 --separator= --search-column=3 \
    --button="＋ Add:13" \
    --button="📌 Pin/Unpin:11" \
    --button="✎ Edit:12" \
    --button="🗑 Delete:14" \
    --button="Paste:0")
  rc=$?

  idx=${out//[^0-9]/}

  case "$rc" in
    0)  # Enter / double-click / Paste
        [ -n "$idx" ] && copyq select "$idx"
        exit 0 ;;
    11) [ -n "$idx" ] || continue
        if [ "${flags[idx]:-false}" = "true" ]; then
          copyq eval "plugins.itempinned.unpin($idx)" >/dev/null 2>&1
        else
          copyq eval "plugins.itempinned.pin($idx)" >/dev/null 2>&1
        fi ;;
    12) [ -n "$idx" ] || continue
        [ -f "$CACHE/$idx.png" ] && continue   # images can't be edited
        current=$(copyq read "$idx" 2>/dev/null)
        new=$(yad --entry --title="Edit item" --width=480 --entry-text="$current") || continue
        [ -n "${new// /}" ] && copyq write "$idx" text/plain "$new" >/dev/null 2>&1 ;;
    13) new=$(yad --entry --title="New item" --width=480 --text="New item:") || continue
        [ -n "${new// /}" ] && copyq add "$new" >/dev/null 2>&1 ;;
    14) [ -n "$idx" ] || continue
        if [ "${flags[idx]:-false}" = "true" ]; then
          notify-send "CopyQ" "Unpin before deleting" 2>/dev/null || true
        else
          copyq remove "$idx" >/dev/null 2>&1
        fi ;;
    *)  exit 0 ;;   # Escape / window closed / killed
  esac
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
sleep 0.3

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

# 4. Write Waybar configuration (config.jsonc)
cat <<EOF > "$WAYBAR_DIR/config.jsonc"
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
    "exec": "$SCRIPTS_DIR/workspaces.sh"
  },
  "custom/notifications": {
    "return-type": "json",
    "exec": "$SCRIPTS_DIR/notifications.sh",
    "menu": "on-click",
    "menu-file": "$WAYBAR_DIR/notifications_menu.xml",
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
    "exec": "$SCRIPTS_DIR/pipewire.sh",
    "on-click": "qpwgraph"
  },
  "custom/wheeltani": {
    "return-type": "json",
    "exec": "$SCRIPTS_DIR/wheeltani.sh"
  },

  "custom/copyq": {
    "exec": "echo 📋",
    "tooltip-format": "Clipboard history",
    "on-click": "$SCRIPTS_DIR/copyq_popup.sh"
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
    "menu-file": "$WAYBAR_DIR/power_menu.xml",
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

cat << 'EOF' >> ~/.config/sway/config

for_window [title="copyq-popup"] floating enable, move position cursor
EOF

echo "Waybar installation and configuration complete in $WAYBAR_DIR."
