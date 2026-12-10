*no_focus* <criteria>
Prevents windows matching <criteria> from being focused automatically when they're created. This has no effect on the first window in a workspace.

*popup_during_fullscreen* smart|ignore|leave_fullscreen
Determines what to do when a fullscreen view opens a dialog. If smart, the dialog will be displayed on top of the full screen window. If ignore, the dialog will not be rendered. If leave_fullscreen, the window will exit fullscreen mode and the dialog will be rendered.

*primary_selection* enabled|disabled
Enable or disable the primary selection clipboard. May only be configured at launch. Default is _enabled_. Disable it in the config file

*tiling_drag_threshold* <threshold>
Sets the threshold that must be exceeded for a container to be dragged by its titlebar. Try different values before setting it in the config file