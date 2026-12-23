## SEAT CONFIGURATION

Configure options for multiseat mode.

A **seat** is a collection of input devices that act independently of each other. Seats are identified by name and the default seat is *seat0* if no seats are configured. While sway is running, *-* (hyphen) can be used as an alias for the current seat. Each seat has an independent keyboard focus and a separate cursor that is controlled by the pointer devices of the seat. This is useful for multiple people using the desktop at the same time with their own devices (each sitting in their own "seat"). The wildcard character, *\**, can also be used in place of *\<identifier\>* to change settings for all seats.

Tip: If the configuration settings do not appear to be taking effect, you could try using *\** instead of *\<identifier\>*. If it works with the wildcard, try using a different identifier from **swaymsg -t get_seats** until you find the correct seat.

**seat** \<name\> attach \<input_identifier\>

> Attach an input device to this seat by its input identifier. A special value of "\*" will attach all devices to the seat.

**seat** \<seat\> cursor move\|set \<x\> \<y\>

> Move specified seat's cursor relative to current position or wrap to absolute coordinates (with respect to the global coordinate space). Specifying either value as 0 will not update that coordinate.
>
> Deprecated: use the virtual-pointer Wayland protocol instead.

**seat** \<seat\> cursor press\|release button\[1-9\]\|\<event-name-or-code\>

> Simulate pressing (or releasing) the specified mouse button on the specified seat. The button can either be provided as a button event name or event code, which can be obtained from **libinput debug-events**, or as an x11 mouse button (button\[1-9\]). If using button\[4-7\], which map to axes, an axis event will be simulated, however *press* and *release* will be ignored and both will occur.
>
> Deprecated: use the virtual-pointer Wayland protocol instead.

**seat** \<name\> fallback true\|false

> Set this seat as the fallback seat. A fallback seat will attach any device not explicitly attached to another seat (similar to a "default" seat).

**seat** \<name\> hide_cursor \<timeout\>\|when-typing \[enable\|disable\]

> Hides the cursor image after the specified event occurred.
>
> If *timeout* is specified, then the cursor will be hidden after *timeout* (in milliseconds) has elapsed with no activity on the cursor. A timeout of 0 (default) disables hiding the cursor. The minimal timeout is 100 and any value less than that (aside from 0), will be increased to 100.
>
> If *when-typing* is enabled, then the cursor will be hidden whenever a key is pressed.
>
> Be aware that this setting can interfere with input handling in games and certain types of software (Gimp, Blender etc) that rely on simultaneous input from mouse and keyboard.

**seat** \<name\> idle_inhibit \<sources...\>

> Sets the set of input event sources which can prevent the seat from becoming idle, as a space separated list of source names. Valid names are "keyboard", "pointer", "touchpad", "touch", "tablet_pad", "tablet_tool", and "switch". The default behavior is to prevent idle on any event.

**seat** \<name\> keyboard_grouping none\|smart

> Set how the keyboards in the seat are grouped together. Currently, there are two options. *none* will disable all keyboard grouping. This will make it so each keyboard device has its own isolated state. *smart* will group the keyboards in the seat by their keymap and repeat info. This is useful for when the keyboard appears as multiple separate input devices. In this mode, the effective layout is synced between the keyboards in the group. The default is *smart*. To restore the behavior of older versions of sway, use *none*.

**seat** \<name\> pointer_constraint enable\|disable\|escape

> Enables or disables the ability for clients to capture the cursor (enabled by default) for the seat. This is primarily useful for video games. The "escape" command can be used at runtime to escape from a captured client.

**seat** \<name\> shortcuts_inhibitor enable\|disable\|activate\|deactivate\|toggle

> Enables or disables the ability of clients to inhibit keyboard shortcuts for the seat. This is primarily useful for virtualization and remote desktop software. Subcommands *enable* and *disable* affect whether future inhibitors are honoured by default, i.e. activated automatically, the default being *enable*. When used at runtime, *disable* also disables any currently active inhibitors. *activate*, *deactivate* and *toggle* are only usable at runtime and change the state of a potentially existing inhibitor on the currently focused window. This can be used with the current seat alias (*-*) to affect only the currently focused window of the current seat. Subcommand *deactivate* is particularly useful in an *--inhibited* **bindsym** to escape a state where shortcuts are inhibited and the client becomes uncooperative. It is worth noting that whether disabled or deactivated inhibitors are removed is entirely up to the client. Depending on the client it may therefore be possible to (re-)activate them later. Any visual indication that an inhibitor is present is currently left to the client as well.

**seat** \<name\> xcursor_theme \<theme\> \[\<size\>\]

> Override the system default XCursor theme. The default seat's (*seat0*) theme is also used as the default cursor theme in XWayland, and exported through the *XCURSOR_THEME* and *XCURSOR_SIZE* environment variables.

# SEE ALSO

**sway**(5) **sway-output**(5) **xkeyboard-config**(7)
