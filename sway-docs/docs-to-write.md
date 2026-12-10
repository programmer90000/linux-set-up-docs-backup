In Sway (and i3), the directive is spelled **`mouse_warping`** (with a *p*, not *wrapping*). It controls whether and where your mouse pointer automatically jumps when you switch focus between windows or monitors using keyboard shortcuts.

```
mouse_warping output|container|none

```

### The Three Options

* **`output` (Default)**
* **What it does:** When you move focus from a window on one monitor (output) to a window on a *different* monitor, the cursor jumps to the newly focused monitor. If you switch focus between windows on the *same* monitor, the cursor stays where it is.
* **Best for:** Multi-monitor setups where you want your mouse to follow you across screens so you don't have to drag it long distances, without constantly jumping around inside a single screen.


* **`container`**
* **What it does:** Every time you change focus to a different window (container)—whether on the same monitor or a different one—the cursor automatically snaps directly to the exact center of that newly focused window.
* **Best for:** Keyboard-heavy workflows where you still occasionally click inside newly focused windows, or when using apps that behave better when the pointer is resting over them.


* **`none`**
* **What it does:** Disables automatic cursor movement completely. No matter how you switch windows or monitors with the keyboard, the mouse stays put until you physically move it.
* **Best for:** Preventing accidental hover effects, stray tooltips, or unwanted focus changes (especially if `focus_follows_mouse` is also enabled).



### Example Config Usage

Add one of these lines to your `~/.config/sway/config` file:

```sway
# Keep the cursor completely still when switching focus with the keyboard
mouse_warping none

```











































In Sway, the unbind commands remove previously created bindings (often used to override default configuration rules included from `/etc/sway/config`). Because Sway tracks bindings by their exact trigger and flags, an unbind command must match the original binding's parameters to work.

---

### `unbindsym` and `unbindcode`

`unbindsym` removes a binding created with `bindsym` (which uses key/button names like `Mod4+Return` or `button1`). `unbindcode` does the exact same thing for `bindcode` (which uses raw numeric hardware codes like `36` or `272`).

**Syntax:**

```text
unbindsym [--whole-window] [--border] [--exclude-titlebar] [--release] [--locked] [--to-code] [--input-device=<device>] <key combo>
unbindcode [--whole-window] [--border] [--exclude-titlebar] [--release] [--locked] [--input-device=<device>] <code>

```

**Options (Flags):**
You must include the same flags that were used when the binding was originally defined:

* **`--whole-window`**: Targets a mouse button binding that was set to trigger anywhere inside a window (rather than just the title bar).
* **`--border`**: Targets a mouse button binding that was set to trigger when clicking on a window's border.
* **`--exclude-titlebar`**: Targets a mouse binding where the window's title bar was explicitly excluded from triggering the action.
* **`--release`**: Targets a binding configured to execute when the key or mouse button is **released**, rather than when it is pressed down.
* **`--locked`**: Targets a binding that was allowed to run even while the screen is locked (common for media keys like volume or brightness).
* **`--to-code`** *(unbindsym only)*: Targets a `bindsym` rule that was translated into raw keycodes so it would work across different keyboard layouts (e.g., QWERTY vs. Dvorak).
* **`--input-device=<device>`**: Unbinds the key or button **only** for the specified input device identifier (found via `swaymsg -t get_inputs`), leaving the binding intact for other keyboards or mice.

---

### `unbindswitch`

Removes a binding created with `bindswitch`, which reacts to physical hardware switches on a device (most commonly a laptop lid or tablet-mode hinge).

**Syntax:**

```text
unbindswitch <switch>:<state>

```

* **`<switch>`**: The hardware switch name, such as `lid` or `tablet`.
* **`<state>`**: The specific state transition to unbind, such as `on`, `off`, or `toggle` (for example, `unbindswitch lid:off` stops Sway from running the action bound to closing the laptop lid).

---

### `unbindgesture`

Removes a touchpad or touchscreen gesture binding created with `bindgesture`.

**Syntax:**

```text
unbindgesture [--exact] [--input-device=<device>] <gesture>[:<fingers>][:directions]

```

**Arguments:**

* **`<gesture>`**: The gesture type, such as `swipe`, `pinch`, or `hold`.
* **`:<fingers>`** *(optional)*: The number of fingers used in the gesture (e.g., `swipe:3`).
* **`:directions`** *(optional)*: The direction(s) of the gesture, such as `up`, `down`, `left`, `right`, `inward`, `outward`, `clockwise`, or `counterclockwise` (e.g., `swipe:3:left`).

**Options (Flags):**

* **`--exact`**: Requires the gesture specification to match the original binding strictly (for instance, if a binding was created with `--exact`, you must also use `--exact` when unbinding it).
* **`--input-device=<device>`**: Removes the gesture binding only for that specific touchpad or touchscreen device.











































In Sway (`sway(5)`), the **`urgent`** command controls a window's **urgency hint**—the flag that tells Sway (and your status bar, such as `swaybar` or `waybar`) that a background window needs your attention (for example, when a chat app receives a message or a terminal command finishes).

Usually, Sway highlights the workspace indicator in red or another accent color until you switch to that window.

### Syntax

```sway
urgent enable|disable|allow|deny

```

*(Typically used with criteria like `for_window [app_id="..."] urgent deny` or run dynamically via `swaymsg`.)*

---

### The Four Options

| Option | What it does | Typical use case |
| --- | --- | --- |
| **`enable`** | Manually turns the urgent state **on** for the matched window. | Triggering a visual alert via a script or `swaymsg` when a long-running task completes. |
| **`disable`** | Manually turns the urgent state **off** for the matched window. | Clearing an annoying highlight on a background window without having to focus it first. |
| **`allow`** | Permits the application to mark itself as urgent on its own. *(This is the default.)* | Re-enabling urgency notifications for an app you previously blocked with `deny`. |
| **`deny`** | Blocks the application from setting its own urgent flag (though `urgent enable` still works manually). | Silencing noisy apps (like Electron apps, browsers, or chat clients) that constantly flash your workspace bar. |

---

### Practical Examples

* **Stop a noisy app from flashing your bar:**
```sway
for_window [app_id="discord"] urgent deny

```


* **Clear urgency on all windows with a shortcut:**
```sway
bindsym $mod+u [urgent=latest] urgent disable

```


* **Focus the most recent urgent window (related criteria):**
```sway
bindsym $mod+x [urgent=latest] focus

```













































In **Sway**, `tiling_drag` is a configuration directive (not a keybinding itself) that controls whether you can rearrange tiled windows by dragging them with the mouse. It works alongside `floating_modifier` and `tiling_drag_threshold` to define the exact keys and mouse actions used to initiate a drag.

### `tiling_drag` Options

**Syntax:** `tiling_drag enable|disable|toggle`

* **`enable` (Default):** Allows tiled windows to be dragged and dropped into new positions within the tiling layout.
* **`disable`:** Turns off mouse-dragging for tiled windows completely (floating windows can still be dragged).
* **`toggle`:** Flips the current state between enabled and disabled. This is meant for runtime commands (e.g., `swaymsg tiling_drag toggle` or bound to a shortcut) rather than inside your static config file, where an explicit `enable` or `disable` keeps startup behavior predictable.

*(Note: Unlike upstream i3, which accepts two arguments like `tiling_drag modifier titlebar`, Sway only takes the single boolean/toggle argument above.)*

---

### The Keys & Mouse Actions That Trigger It

When `tiling_drag` is set to `enable`, Sway gives you two ways to drag a tiled window—and **neither** turns the window into a floating window:

1. **Modifier + Mouse Button (`floating_modifier`):**
* Hold down the key defined by `floating_modifier` (commonly `$mod`, such as `Mod4`/Super or `Mod1`/Alt).
* Click and drag anywhere inside the tiled window using the **left mouse button** (or the **right mouse button** if you configured `floating_modifier $mod inverse`).
* *Note:* If `floating_modifier` is set to `none`, modifier-based dragging is disabled for both tiled and floating windows.


2. **Title Bar Left-Click (No Modifier Key):**
* Left-click directly on a window's title bar and drag it without holding any modifier key.
* To prevent accidental drags when you only meant to click a tab or focus a window, Sway waits until your cursor moves past **`tiling_drag_threshold <pixels>`** before starting the drag. (Modifier + drag starts immediately without waiting for this threshold.)



### Example Configuration

```sway
# Set the modifier key used for dragging (Super/Windows key)
set $mod Mod4
floating_modifier $mod normal

# Allow dragging tiled windows (default)
tiling_drag enable

# Require moving the mouse 9 pixels before a titlebar click becomes a drag
tiling_drag_threshold 9

```