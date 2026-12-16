#!/bin/bash

# 1. Fetch windows and format for Rofi
windows=$(swaymsg -t get_tree | jq -r '
  .. |
  objects |
  select(.type? == "workspace") |
  .name as $ws |
  .. |
  objects |
  select(.type? == "con" or .type? == "floating_con") |
  select(.pid? != null) |
  "\(.id)\t[\($ws)] \(.app_id // .window_properties.class // "unknown") — \(.name // "")"
')

# 2. Show menu in Rofi (displaying everything after the first tab)
selected=$(echo "$windows" | rofi -dmenu -i -p "Window" -with-nth 2 -delimiter $'\t')

# 3. Extract the container ID (first column) and focus it
if [ -n "$selected" ]; then
  con_id=$(echo "$selected" | cut -f1)
  swaymsg "[con_id=$con_id] focus" > /dev/null
fi
