#!/bin/bash
swaymsg -t get_tree | jq -r '
  .. |
  objects |
  select(.type? == "con" or .type? == "floating_con") |
  select(.pid? != null) |
  "\(.id)\t\(.app_id // .window_properties.class // "unknown")\t\(.name // "")"
'
