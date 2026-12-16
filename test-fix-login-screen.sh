sudo tee /usr/local/bin/sway-session >/dev/null <<'EOF'
#!/bin/sh
LOG="$HOME/sway-session.log"
EXIT="$HOME/sway-exit.log"
: > "$EXIT"
trap 'echo "wrapper got TERM at $(date +%T)" >> "$EXIT"' TERM
trap 'echo "wrapper got HUP at $(date +%T)" >> "$EXIT"' HUP
( sleep 5; ps -eo pid,ppid,user,etime,stat,cmd --forest > "$HOME/ps-at-5s.log" ) &
echo "start $(date +%T)" >> "$EXIT"
dbus-run-session -- sway -d >"$LOG" 2>&1
echo "sway exit status $? at $(date +%T)" >> "$EXIT"
EOF
sudo chmod 755 /usr/local/bin/sway-session