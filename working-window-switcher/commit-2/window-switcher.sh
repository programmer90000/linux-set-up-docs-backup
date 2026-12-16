#!/bin/bash
swaymsg -t get_tree | jq -r '
  .. |
  objects |
  select(.type? == "workspace") |
  .name as $ws |
  .. |
  objects |
  select(.type? == "con" or .type? == "floating_con") |
  select(.pid? != null) |
  "\($ws)\t\(.id)\t\(.app_id // .window_properties.class // "unknown")\t\(.name // "")"
'
