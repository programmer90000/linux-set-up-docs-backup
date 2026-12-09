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
  python3-gi \
  gir1.2-gtk-3.0 \
  gir1.2-gdkpixbuf-2.0 \
  gir1.2-gtklayershell-0.1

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
    printf '{"text": " %s", "class": "has-notifications"}\n' "$count"
  else
    printf '{"text": "", "class": ""}\n'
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

cat <<'EOF' > "$SCRIPTS_DIR/copyq_popup.py"
#!/usr/bin/env python3
import os, signal, subprocess, sys, atexit
import gi
gi.require_version("Gtk", "3.0")
gi.require_version("Gdk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gtk, Gdk, GdkPixbuf, GLib, GtkLayerShell

PIDFILE = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "waybar-copyq-popup.pid")
MAX_ITEMS = 50

# Toggle: a second click on the bar button closes the open popup
try:
    old = int(open(PIDFILE).read())
    os.kill(old, 0)
    os.kill(old, signal.SIGTERM)
    sys.exit(0)
except (OSError, ValueError):
    pass
with open(PIDFILE, "w") as f:
    f.write(str(os.getpid()))
atexit.register(lambda: os.path.exists(PIDFILE) and os.remove(PIDFILE))
GLib.unix_signal_add(GLib.PRIORITY_HIGH, signal.SIGTERM, lambda: (Gtk.main_quit(), False)[1])


def cq(*args):
    return subprocess.run(["copyq", *map(str, args)], capture_output=True)


def read_content(idx):
    for mime in ("image/png", "image/jpeg"):
        r = cq("read", mime, idx)
        if r.returncode == 0 and r.stdout:
            return ("image", r.stdout)
    r = cq("read", idx)
    return ("text", r.stdout.decode("utf-8", "replace"))


def pinned_flags(count):
    script = ('var r=[];for(var i=0;i<size();i++)'
              'r.push(plugins.itempinned.isPinned(i));r.join(",")')
    r = cq("eval", script)
    flags = r.stdout.decode().strip().split(",") if r.returncode == 0 else []
    flags = [f.strip() == "true" for f in flags]
    return (flags + [False] * count)[:count]


def fetch_items():
    r = cq("count")
    if r.returncode != 0:
        raise RuntimeError("CopyQ error: " + r.stderr.decode().strip())
    try:
        count = min(int(r.stdout.decode().strip() or 0), MAX_ITEMS)
    except ValueError:
        count = 0
    flags = pinned_flags(count)
    items = []
    for i in range(count):
        kind, data = read_content(i)
        if kind == "text" and not data.strip():
            continue
        items.append((i, kind, data, flags[i]))
    return items


class Popup(Gtk.Window):
    def __init__(self):
        super().__init__(title="copyq-popup")
        GtkLayerShell.init_for_window(self)
        GtkLayerShell.set_layer(self, GtkLayerShell.Layer.TOP)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.TOP, True)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.RIGHT, True)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.TOP, 4)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.RIGHT, 4)
        GtkLayerShell.set_keyboard_mode(self, GtkLayerShell.KeyboardMode.ON_DEMAND)

        css = Gtk.CssProvider()
        css.load_from_data(b"""
            window { background: #1b1d23; color: #e6e6e6; }
            entry { background: #262932; color: #e6e6e6; }
            list, row { background: transparent; }
            row:hover { background: rgba(255,255,255,0.10); }
            button { background: transparent; border: none; box-shadow: none; padding: 2px 6px; }
            button:hover { background: rgba(255,255,255,0.15); }
        """)
        Gtk.StyleContext.add_provider_for_screen(
            Gdk.Screen.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)

        vbox = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6)
        for m in ("top", "bottom", "start", "end"):
            getattr(vbox, f"set_margin_{m}")(6)
        self.add(vbox)

        top = Gtk.Box(spacing=6)
        self.new_entry = Gtk.Entry(placeholder_text="New item…", hexpand=True)
        add_btn = Gtk.Button(label="＋", tooltip_text="Add new item")
        top.pack_start(self.new_entry, True, True, 0)
        top.pack_start(add_btn, False, False, 0)
        vbox.pack_start(top, False, False, 0)
        add_btn.connect("clicked", lambda *_: self.add_item())
        self.new_entry.connect("activate", lambda *_: self.add_item())

        self.list_box = Gtk.ListBox(selection_mode=Gtk.SelectionMode.SINGLE)
        self.list_box.connect("row-activated", self.on_row_activated)
        scrolled = Gtk.ScrolledWindow()
        scrolled.set_min_content_width(420)
        scrolled.set_min_content_height(300)
        scrolled.set_max_content_height(520)
        scrolled.set_propagate_natural_height(True)
        scrolled.add(self.list_box)
        vbox.pack_start(scrolled, True, True, 0)

        self.connect("key-press-event", self.on_key)
        self.populate()

    # --- behaviour ---
    def on_key(self, _w, ev):
        if ev.keyval == Gdk.KEY_Escape:
            Gtk.main_quit()
            return True
        return False

    def add_item(self):
        text = self.new_entry.get_text()
        if not text.strip():
            return
        cq("add", text)
        self.new_entry.set_text("")
        self.populate()

    def on_row_activated(self, _lb, row):
        cq("select", row.get_name())
        Gtk.main_quit()

    # --- list ---
    def populate(self):
        for child in self.list_box.get_children():
            self.list_box.remove(child)
        try:
            items = fetch_items()
        except Exception as e:
            self.list_box.add(Gtk.Label(label=str(e)))
        else:
            if not items:
                self.list_box.add(Gtk.Label(label="No clipboard items found."))
            for idx, kind, data, pinned in items:
                self.list_box.add(self.build_row(idx, kind, data, pinned))
        self.list_box.show_all()

    def build_row(self, idx, kind, data, pinned):
        row = Gtk.ListBoxRow()
        row.set_name(str(idx))
        stack = Gtk.Stack(hexpand=True)
        edit_btn = Gtk.Button(label="✎", tooltip_text="Edit")

        if kind == "text":
            label = Gtk.Label(label=" ".join(data.splitlines()), xalign=0.0)
            label.set_line_wrap(True)
            label.set_lines(3)
            label.set_ellipsize(3)  # Pango.EllipsizeMode.END
            label.set_max_width_chars(48)
            entry = Gtk.Entry(hexpand=True)
            stack.add_named(label, "view")
            stack.add_named(entry, "edit")

            def start_edit(_b):
                k, t = read_content(idx)
                if k == "text":
                    entry.set_text(t.rstrip("\n"))
                stack.set_visible_child_name("edit")
                entry.grab_focus()

            def commit(e):
                new = e.get_text()
                if new.strip():
                    cq("write", idx, "text/plain", new)
                self.populate()

            def entry_key(_e, ev):
                if ev.keyval == Gdk.KEY_Escape:
                    stack.set_visible_child_name("view")
                    return True  # don't close the popup
                return False

            edit_btn.connect("clicked", start_edit)
            entry.connect("activate", commit)
            entry.connect("key-press-event", entry_key)
        else:
            try:
                loader = GdkPixbuf.PixbufLoader()
                loader.write(data)
                loader.close()
                pb = loader.get_pixbuf()
                h = min(80, pb.get_height())
                w = int(pb.get_width() * h / pb.get_height())
                pb = pb.scale_simple(w, h, GdkPixbuf.InterpType.BILINEAR)
                pic = Gtk.Image.new_from_pixbuf(pb)
                pic.set_halign(Gtk.Align.START)
            except Exception:
                pic = Gtk.Label(label="[image]", xalign=0.0)
            stack.add_named(pic, "view")
            edit_btn.set_sensitive(False)
        stack.set_visible_child_name("view")

        pin_btn = Gtk.Button(label="📌" if pinned else "📍",
                             tooltip_text="Unpin" if pinned else "Pin")
        if not pinned:
            pin_btn.set_opacity(0.45)
        del_btn = Gtk.Button(label="🗑",
                             tooltip_text="Unpin before deleting" if pinned else "Delete")
        del_btn.set_sensitive(not pinned)

        def toggle_pin(_b):
            fn = "unpin" if pinned else "pin"
            cq("eval", f"plugins.itempinned.{fn}({idx})")
            self.populate()

        def delete(_b):
            cq("remove", idx)
            self.populate()

        pin_btn.connect("clicked", toggle_pin)
        del_btn.connect("clicked", delete)

        hbox = Gtk.Box(spacing=4)
        for m in ("top", "bottom"):
            getattr(hbox, f"set_margin_{m}")(4)
        for m in ("start", "end"):
            getattr(hbox, f"set_margin_{m}")(6)
        hbox.pack_start(stack, True, True, 0)
        for b in (pin_btn, edit_btn, del_btn):
            hbox.pack_start(b, False, False, 0)
        row.add(hbox)
        return row


win = Popup()
win.connect("destroy", Gtk.main_quit)
win.show_all()
win.new_entry.grab_focus()
Gtk.main()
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
chmod +x "$SCRIPTS_DIR/copyq_popup.py"

# Remove leftovers from the old CopyQ menu implementation
rm -f "$SCRIPTS_DIR/copyq_menu.sh" "$WAYBAR_DIR/copyq_menu.xml"

# Seed initial XML file so Waybar finds it immediately on first launch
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
    "custom/app-01",
    "custom/app-02",
    "custom/app-03",
    "custom/app-04",
    "custom/app-05",
    "custom/app-06",
    "custom/app-07",
    "custom/app-08",
    "custom/app-09",
    "custom/app-10",
    "custom/app-11",
    "custom/app-12",
    "custom/app-13",
    "custom/app-14",
    "custom/app-15",
    "custom/app-16",
    "custom/app-17",
    "custom/app-18",
    "custom/app-19",
    "custom/app-20",
    "custom/app-21",
    "custom/app-22",
    "custom/app-23",
    "custom/app-24",
    "custom/app-25",
    "custom/app-26",
    "custom/app-27",
    "custom/app-28",
    "custom/app-29",
    "custom/app-30",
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

  "custom/app-01": { "format": "💻", "tooltip-format": "Terminal", "on-click": "foot" },
  "custom/app-02": { "format": "🌐", "tooltip-format": "Browser", "on-click": "firefox" },
  "custom/app-03": { "format": "📁", "tooltip-format": "Files", "on-click": "thunar" },
  "custom/app-04": { "format": "📝", "tooltip-format": "Editor", "on-click": "code" },
  "custom/app-05": { "format": "🚀", "tooltip-format": "App Launcher", "on-click": "wofi --show drun" },
  "custom/app-06": { "format": "✉️", "tooltip-format": "Mail", "on-click": "thunderbird" },
  "custom/app-07": { "format": "💬", "tooltip-format": "Chat", "on-click": "discord" },
  "custom/app-08": { "format": "📞", "tooltip-format": "Calls", "on-click": "element-desktop" },
  "custom/app-09": { "format": "📅", "tooltip-format": "Calendar", "on-click": "gnome-calendar" },
  "custom/app-10": { "format": "🗒️", "tooltip-format": "Notes", "on-click": "obsidian" },
  "custom/app-11": { "format": "🎵", "tooltip-format": "Music", "on-click": "spotify" },
  "custom/app-12": { "format": "🎬", "tooltip-format": "Video Player", "on-click": "vlc" },
  "custom/app-13": { "format": "🎥", "tooltip-format": "Screen Recorder", "on-click": "obs" },
  "custom/app-14": { "format": "📷", "tooltip-format": "Camera", "on-click": "cheese" },
  "custom/app-15": { "format": "🎨", "tooltip-format": "Image Editor", "on-click": "gimp" },
  "custom/app-16": { "format": "📐", "tooltip-format": "Vector Graphics", "on-click": "inkscape" },
  "custom/app-17": { "format": "📊", "tooltip-format": "Spreadsheets", "on-click": "libreoffice --calc" },
  "custom/app-18": { "format": "📄", "tooltip-format": "Documents", "on-click": "libreoffice --writer" },
  "custom/app-19": { "format": "📑", "tooltip-format": "PDF Reader", "on-click": "zathura" },
  "custom/app-20": { "format": "🧮", "tooltip-format": "Calculator", "on-click": "gnome-calculator" },
  "custom/app-21": { "format": "⚙️", "tooltip-format": "Settings", "on-click": "gnome-control-center" },
  "custom/app-22": { "format": "🖥️", "tooltip-format": "System Monitor", "on-click": "foot -e btop" },
  "custom/app-23": { "format": "🔐", "tooltip-format": "Password Manager", "on-click": "keepassxc" },
  "custom/app-24": { "format": "☁️", "tooltip-format": "Cloud Drive", "on-click": "nextcloud" },
  "custom/app-25": { "format": "📦", "tooltip-format": "Software Center", "on-click": "gnome-software" },
  "custom/app-26": { "format": "🗄️", "tooltip-format": "Archive Manager", "on-click": "file-roller" },
  "custom/app-27": { "format": "🕹️", "tooltip-format": "Game Launcher", "on-click": "steam" },
  "custom/app-28": { "format": "🗺️", "tooltip-format": "Maps", "on-click": "gnome-maps" },
  "custom/app-29": { "format": "📰", "tooltip-format": "RSS Reader", "on-click": "newsboat" },
  "custom/app-30": { "format": "🧪", "tooltip-format": "API Client", "on-click": "postman" },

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
    "on-click": "$SCRIPTS_DIR/copyq_popup.py"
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
#custom-app-01,
#custom-app-02,
#custom-app-03,
#custom-app-04,
#custom-app-05,
#custom-app-06,
#custom-app-07,
#custom-app-08,
#custom-app-09,
#custom-app-10,
#custom-app-11,
#custom-app-12,
#custom-app-13,
#custom-app-14,
#custom-app-15,
#custom-app-16,
#custom-app-17,
#custom-app-18,
#custom-app-19,
#custom-app-20,
#custom-app-21,
#custom-app-22,
#custom-app-23,
#custom-app-24,
#custom-app-25,
#custom-app-26,
#custom-app-27,
#custom-app-28,
#custom-app-29,
#custom-app-30,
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
echo "Reload with: pkill -SIGUSR2 waybar"