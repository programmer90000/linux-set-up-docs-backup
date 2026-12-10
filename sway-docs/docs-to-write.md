*no_focus* <criteria>
Prevents windows matching <criteria> from being focused automatically when they're created. This has no effect on the first window in a workspace.

*popup_during_fullscreen* smart|ignore|leave_fullscreen
Determines what to do when a fullscreen view opens a dialog. If smart, the dialog will be displayed on top of the full screen window. If ignore, the dialog will not be rendered. If leave_fullscreen, the window will exit fullscreen mode and the dialog will be rendered.

*primary_selection* enabled|disabled
Enable or disable the primary selection clipboard. May only be configured at launch. Default is _enabled_. Disable it in the config file

*tiling_drag_threshold* <threshold>
Sets the threshold that must be exceeded for a container to be dragged by its titlebar. Try different values before setting it in the config file

workspace [--no-auto-back-and-forth] [number] <[num:]name>
Switches to a workspace matching name or number (creating it if it does not exist).
* [num:]name: The workspace identifier. If you include a leading num: prefix (such as 1:web), Sway uses num to order workspaces numerically on the bar/output while displaying 1:web as the label. If you omit num: and name itself is a number (such as 2), that number is also used for ordering.
* number: Matches an existing workspace by its number even if its name differs. If no workspace with that number exists yet, Sway creates one using name.
* --no-auto-back-and-forth: Prevents toggling back to the previous workspace if you run the command for the workspace you are already on while workspace_auto_back_and_forth is enabled.
Examples:
* workspace 2 — switches to workspace 2 (or creates it).
* workspace number 2 — jumps to whichever existing workspace has number 2 (for instance 2:code), or creates 2 if none exists.
* workspace --no-auto-back-and-forth 3 — switches to workspace 3, but does nothing extra if you are already on 3.

2. Relative & History Navigation
* workspace prev|next: Moves to the previous or next workspace. Once you reach the end of workspaces on your current monitor (output), it wraps onto the next monitor.
* workspace prev_on_output|next_on_output: Moves to the previous or next workspace strictly on the current monitor, without jumping to another monitor.
* workspace back_and_forth: Switches back to whichever workspace you were focused on immediately before the current one.

3. Per-Workspace Gaps at Creation Time
workspace <name> gaps inner|outer|horizontal|vertical|top|right|bottom|left <amount>

Sets custom window gaps (<amount> in pixels) for <name> only when that workspace is created.
 * Scope: Applies only to future creations of <name>, not workspaces that already exist.
 * Changing existing workspaces: Use Sway's gaps command instead if the workspace is already open.
Example:
 * workspace 1:browser gaps inner 12 — gives workspace 1:browser 12px inner gaps when created.
4. Assigning Workspaces to Outputs (Monitors)
workspace <name> output <outputs...>

Binds <name> to one or more monitor outputs (in priority order) when the workspace is created, and automatically migrates it if a higher-priority monitor becomes available.
 * Fallback & promotion: If you list multiple outputs (e.g., DP-1 HDMI-A-1), Sway places the workspace on the first available one. If it lands on HDMI-A-1 and DP-1 later comes online or wakes up, Sway moves the workspace up to DP-1.
 * Existing workspaces: Like gaps, this does not move workspaces that already exist. To move an already-open workspace, use move workspace to output <output> (either while focused on that workspace or targeting a non-empty workspace with criteria).
Example:
 * workspace 1:chat output DP-2 HDMI-A-1 — prefers DP-2, falls back to HDMI-A-1, and promotes back to DP-2 if it becomes available.
5. Automatic Back-and-Forth Toggling
workspace_auto_back_and_forth yes|no

Controls whether repeating the command for the already-focused workspace switches you back to the previous workspace.
 * When set to yes: being on workspace 1 → running workspace 2 → running workspace 2 again returns you to workspace 1.
 * Default is no.
