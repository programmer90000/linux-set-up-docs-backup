#!/bin/sh
exec >"$HOME/wayfire-session.log" 2>&1
set -x
exec wayfire -c "$HOME/.config/wayfire/wayfire.ini"