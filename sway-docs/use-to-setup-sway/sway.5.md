## Runtime only commands

The following commands cannot be used directly in the configuration file. They are expected to be used with **bindsym** or at runtime through **swaymsg**(1).

**border** none\|normal\|csd\|pixel \[\<n\>\]

> Set border style for focused window. *normal* includes a border of thickness *n* and a title bar. *pixel* is a border without title bar *n* pixels thick. The title bar always shows in stacking or tabbed layouts. *csd* is short for client-side-decorations, which allows the client to draw its own decorations. Default is *normal* with border thickness 2.

**floating** enable\|disable\|toggle

> Make focused view floating, non-floating, or the opposite of what it is now.

**focus** up\|right\|down\|left

> Moves focus to the next container in the specified direction.

**fullscreen** \[enable\|disable\|toggle\] \[global\]

> Makes focused view fullscreen, non-fullscreen, or the opposite of what it is now. If no argument is given, it does the same as *toggle*. If *global* is specified, the view will be fullscreen across all outputs.


**inhibit_idle** focus\|fullscreen\|open\|none\|visible

> Set/unset an idle inhibitor for the view. *focus* will inhibit idle when the view is focused by any seat. *fullscreen* will inhibit idle when the view is fullscreen (or a descendant of a fullscreen container) and is visible. *open* will inhibit idle until the view is closed (or the inhibitor is unset/changed). *visible* will inhibit idle when the view is visible on any output. *none* will remove any existing idle inhibitor for the view.
>
> This can also be used with criteria to set an idle inhibitor for any existing view or with *for_window* to set idle inhibitors for future views.

**layout** default\|splith\|splitv\|stacking\|tabbed

> Sets the layout mode of the focused container.
>
> When using the *stacking* layout, only the focused window in the container is displayed, with the opened windows' list on the top of the container.
>
> The *tabbed* layout is similar to *stacking*, but the windows’ list is vertically split.


**move** left\|right\|up\|down \[\<px\> px\]

> Moves the focused container in the direction specified. The optional *px* argument specifies how many pixels to move the container. If unspecified, the default is 10 pixels. Pixels are ignored when moving tiled containers.

**nop** \<comment\>

> A no operation command that can be used to override default behaviour. The optional comment argument is ignored, but logged for debugging purposes.


**resize** shrink\|grow width\|height \[\<amount\> \[px\|ppt\]\]

> Resizes the currently focused container by *amount*, specified in pixels or percentage points. If the units are omitted, floating containers are resized in px and tiled containers by ppt. *amount* will default to 10 if omitted.

**shortcuts_inhibitor** enable\|disable

> Enables or disables the ability of clients to inhibit keyboard shortcuts for a view. This is primarily useful for virtualization and remote desktop software. It affects either the currently focused view or a set of views selected by criteria. Subcommand *disable* additionally deactivates any active inhibitors for the given view(s). Criteria are particularly useful with the **for_window** command to configure a class of views differently from the per-seat defaults established by the **seat** subcommand of the same name. See **sway-input**(5) for more ways to affect inhibitors.

**splith**

> Equivalent to **split horizontal**

**splitv**

> Equivalent to **split vertical**

**sticky** enable\|disable\|toggle

> "Sticks" a floating window to the current output so that it shows up on all workspaces.


## Config or runtime commands

**exec** \<shell command\>

> Executes *shell command* with sh.

**exec_always** \<shell command\>

> Like **exec**, but the shell command will be executed *again* after **reload**.


**for_window** \<criteria\> \<command\>

> Whenever a window that matches *criteria* appears, run list of commands. See **CRITERIA** for more details.

**mode** \<mode\>

> Switches to the specified mode. The default mode is *default*.

**mode** \[--pango_markup\] \<mode\> \<mode-subcommands...\>

> The only valid *mode-subcommands...* are **bindsym**, **bindcode**, **bindswitch**, and **set**. If *--pango_markup* is given, then *mode* will be interpreted as pango markup.

**no_focus** \<criteria\>

> Prevents windows matching \<criteria\> from being focused automatically when they're created. This has no effect on the first window in a workspace.

# CRITERIA

A criteria is a string in the form of, for example:

    [class="[Rr]egex.*" title="some title"]

The string contains one or more (space separated) attribute/value pairs. They are used by some commands to choose which views to execute actions on. All attributes must match for the criteria to match. Criteria is retained across commands separated by a **,**, but will be reset (and allow for new criteria, if desired) for commands separated by a **;**.

Criteria may be used with either the **for_window** or **assign** commands to specify operations to perform on new views. A criteria may also be used to perform specific commands (ones that normally act upon one window) on all views that match that criteria. For example:

Focus on a window with the mark "IRC":

    [con_mark="IRC"] focus

Kill all windows with the title "Emacs":

    [class="Emacs"] kill

You may like to use swaymsg -t get_tree for finding the values of these properties in practice for your applications.

The following attributes may be matched with:

**all**

> Matches all windows.

**app_id**

> Compare value against the app id. Can be a regular expression. If value is \_\_focused\_\_, then the app id must be the same as that of the currently focused window. *app_id* are specific to Wayland applications.

**class**

> Compare value against the window class. Can be a regular expression. If value is \_\_focused\_\_, then the window class must be the same as that of the currently focused window. *class* are specific to X11 applications and require XWayland.

**con_id**

> Compare against the internal container ID, which you can find via IPC. If value is \_\_focused\_\_, then the id must be the same as that of the currently focused window.

**con_mark**

> Compare against the window marks. Can be a regular expression.

**floating**

> Matches floating windows.

**id**

> Compare value against the X11 window ID. Must be numeric. id is specific to X11 applications and requires XWayland.

**instance**

> Compare value against the window instance. Can be a regular expression. If value is \_\_focused\_\_, then the window instance must be the same as that of the currently focused window. instance is specific to X11 applications and requires XWayland.

**pid**

> Compare value against the window's process ID. Must be numeric.

**shell**

> Compare value against the window shell, such as "xdg_shell" or "xwayland". Can be a regular expression. If value is \_\_focused\_\_, then the shell must be the same as that of the currently focused window.

**tiling**

> Matches tiling windows.

**title**

> Compare against the window title. Can be a regular expression. If value is \_\_focused\_\_, then the window title must be the same as that of the currently focused window.

**urgent**

> Compares the urgent state of the window. Can be *first*, *last*, *latest*, *newest*, *oldest* or *recent*.

**window_role**

> Compare against the window role (WM_WINDOW_ROLE). Can be a regular expression. If value is \_\_focused\_\_, then the window role must be the same as that of the currently focused window. window_role is specific to X11 applications and requires XWayland.

**window_type**

> Compare against the window type (\_NET_WM_WINDOW_TYPE). Possible values are normal, dialog, utility, toolbar, splash, menu, dropdown_menu, popup_menu, tooltip and notification. window_type is specific to X11 applications and requires XWayland.

**workspace**

> Compare against the workspace name for this view. Can be a regular expression. If the value is \_\_focused\_\_, then all the views on the currently focused workspace matches.

# SEE ALSO

**sway**(1) **sway-input**(5) **sway-output**(5) **sway-bar**(5) **sway-ipc**(7)