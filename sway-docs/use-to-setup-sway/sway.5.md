## Runtime only commands

The following commands cannot be used directly in the configuration file. They are expected to be used with **bindsym** or at runtime through **swaymsg**(1).

**layout** default\|splith\|splitv\|stacking\|tabbed

> Sets the layout mode of the focused container.
>
> When using the *stacking* layout, only the focused window in the container is displayed, with the opened windows' list on the top of the container.
>
> The *tabbed* layout is similar to *stacking*, but the windows’ list is vertically split.

**splith**

> Equivalent to **split horizontal**

**splitv**

> Equivalent to **split vertical**
