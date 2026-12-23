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

**bindsym** \[--whole-window\] \[--border\] \[--exclude-titlebar\] \[--release\] \[--locked\] \[--to-code\] \[--input-device=\<device\>\] \[--no-warn\] \[--no-repeat\] \[--inhibited\] \[Group\<1-4\>+\]\<key combo\> \<command\>

> Binds *key combo* to execute the sway command *command* when pressed. You may use XKB key names here (**wev**(1) is a good tool for discovering these). With the flag *--release*, the command is executed when the key combo is released. If *input-device* is given, the binding will only be executed for that input device and will be executed instead of any binding that is generic to all devices. If a group number is given, then the binding will only be available for that group. By default, if you overwrite a binding, swaynag will give you a warning. To silence this, use the *--no-warn* flag.
>
> For specifying modifier keys, you can use the XKB modifier names *Shift*, *Lock* (for Caps Lock), *Control*, *Mod1* (for Alt), *Mod2* (for Num Lock), *Mod3* (for XKB modifier Mod3), *Mod4* (for the Logo key), and *Mod5* (for AltGr). In addition, you can use the aliases *Ctrl* (for Control), *Alt* (for Alt), and *Super* (for the Logo key).
>
> Unless the flag *--locked* is set, the command will not be run when a screen locking program is active. If there is a matching binding with and without *--locked*, the one with will be preferred when locked and the one without will be preferred when unlocked. If there are matching bindings and one has both *--input-device* and *--locked* and the other has neither, the former will be preferred even when unlocked.
>
> Unless the flag *--inhibited* is set, the command will not be run when a keyboard shortcuts inhibitor is active for the currently focused window. Such inhibitors are usually requested by remote desktop and virtualization software to enable the user to send keyboard shortcuts to the remote or virtual session. The *--inhibited* flag allows one to define bindings which will be exempt from pass-through to such software. The same preference logic as for *--locked* applies.
>
> Unless the flag *--no-repeat* is set, the command will be run repeatedly when the key is held, according to the repeat settings specified in the input configuration.
>
> Bindings to keysyms are layout-dependent. This can be changed with the *--to-code* flag. In this case, the keysyms will be translated into the corresponding keycodes in the first configured layout.
>
> Mouse bindings operate on the container under the cursor instead of the container that has focus. Mouse buttons can either be specified in the form *button\[1-9\]* or by using the name of the event code (ex *BTN_LEFT* or *BTN_RIGHT*). For the former option, the buttons will be mapped to their values in X11 (1=left, 2=middle, 3=right, 4=scroll up, 5=scroll down, 6=scroll left, 7=scroll right, 8=back, 9=forward). For the latter option, you can find the event names using *libinput debug-events*.
>
> The priority for matching bindings is as follows: input device, group, and locked state.
>
> *--whole-window*, *--border*, and *--exclude-titlebar* are mouse-only options which affect the region in which the mouse bindings can be triggered. By default, mouse bindings are only triggered when over the title bar. With the *--border* option, the border of the window will be included in this region. With the *--whole-window* option, the cursor can be anywhere over a window including the title, border, and content. *--exclude-titlebar* can be used in conjunction with any other option to specify that the titlebar should be excluded from the region of consideration.
>
> If *--whole-window* is given, the command can be triggered when the cursor is over an empty workspace. Using a mouse binding over a layer surface's exclusive region is not currently possible.
>
> Example:

    		# Execute firefox when alt, shift, and f are pressed together
    		bindsym Mod1+Shift+f exec firefox

> **bindcode** \[--whole-window\] \[--border\] \[--exclude-titlebar\] \[--release\] \[--locked\] \[--input-device=\<device\>\] \[--no-warn\] \[--no-repeat\] \[--inhibited\] \[Group\<1-4\>+\]\<code\> \<command\> is also available for binding with key/button codes instead of key/button names.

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

**set** \$\<name\> \<value\>

> Sets variable \$*name* to *value*. You can use the new variable in the arguments of future commands. When the variable is used, it can be escaped with an additional \$ (ie \$\$*name*) to have the replacement happen at run time instead of when reading the config. However, it does not always make sense for the variable to be replaced at run time since some arguments do need to be known at config time.

**unbindswitch** \<switch\>:\<state\>

> Removes a binding for when \<switch\> changes to \<state\>.

**unbindgesture** \[--exact\] \[--input-device=\<device\>\] \<gesture\>\[:\<fingers\>\]\[:directions\]

> Removes a binding for the specified *gesture*, *fingers* and *directions* combination.

**unbindsym** \[--whole-window\] \[--border\] \[--exclude-titlebar\] \[--release\] \[--locked\] \[--to-code\] \[--input-device=\<device\>\] \<key combo\>

> Removes the binding for *key combo* that was previously bound with the given flags. If *input-device* is given, only the binding for that input device will be unbound.
>
> **unbindcode** \[--whole-window\] \[--border\] \[--exclude-titlebar\] \[--release\] \[--locked\] \[--input-device=\<device\>\] \<code\> is also available for unbinding with key/button codes instead of key/button names.

**unmark** \[\<identifier\>\]

> **unmark** will remove *identifier* from the list of current marks on a window. If *identifier* is omitted, all marks are removed.

**urgent** enable\|disable\|allow\|deny

> Using *enable* or *disable* manually sets or unsets the window's urgent state. Using *allow* or *deny* controls the window's ability to set itself as urgent. By default, windows are allowed to set their own urgency.

**workspace** \[--no-auto-back-and-forth\] \[number\] \<\[num:\]name\>

> Switches to the specified workspace. The *num:* portion of the name is optional and will be used for ordering. If *num:* is not given and *name* is a number, then it will be also be used for ordering.
>
> If the *no-auto-back-and-forth* option is given, then this command will not perform a back-and-forth operation when the workspace is already focused and *workspace_auto_back_and_forth* is enabled.
>
> If the *number* keyword is specified and a workspace with the number already exists, then the workspace with the number will be used. If a workspace with the number does not exist, a new workspace will be created with the name *name*.

**workspace** prev\|next

> Switches to the next workspace on the current output or on the next output if currently on the last workspace.

**workspace** prev_on_output\|next_on_output

> Switches to the next workspace on the current output.

**workspace** back_and_forth

> Switches to the previously focused workspace.

**workspace** \<name\> gaps inner\|outer\|horizontal\|vertical\|top\|right\|bottom\|left \<amount\>

> Specifies that workspace *name* should have the given gaps settings when it is created.
>
> This command does not affect existing workspaces. To alter the gaps of an existing workspace, use the *gaps* command.

**workspace** \<name\> output \<outputs...\>

> Specifies that workspace *name* should be shown on the specified *outputs*. Multiple outputs can be listed and the first available will be used. If the workspace gets placed on an output further down the list and an output that is higher on the list becomes available, the workspace will be moved to the higher priority output.
>
> This command does not affect existing workspaces. To move an existing workspace, use the *move* command in combination with the *workspace* criteria (non-empty workspaces only) or *workspace* command (to switch to the workspace before moving).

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