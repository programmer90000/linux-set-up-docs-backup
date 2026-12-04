#!/bin/sh
echo "wrapper started $(date)" >> /tmp/wayfire-session-start.log
exec >>/tmp/wayfire-session.log 2>&1
set -x
exec wayfire -c "$HOME/.config/wayfire/wayfire.ini"