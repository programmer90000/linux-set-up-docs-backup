#!/bin/bash

cargo build --release
sudo cp target/release/window-switcher /usr/local/bin/
sudo chmod +x /usr/local/bin/window-switcher
cat <<'EOF' >> ~/.config/sway/config
for_window [app_id="window-switcher"] floating enable, sticky enable
EOF
