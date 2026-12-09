To import files. Files are imported relative to the directory the file importing is:
```
include file-name.conf
```

default_orientation - Set it to auto

xwayland - Set it to enable

swaynag_command - Set it to swaynag

workspace_layout - Set it to default

Inside the window rules, set:
```
for_window [app_id=".*"] floating enable
for_window [class=".*"] floating enable
```

For windows that need it, I can explicitlly disable it or set something else