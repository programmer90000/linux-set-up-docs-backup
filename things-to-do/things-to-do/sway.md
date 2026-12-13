Reword commit aea68351ef12a49d8b0b066870d88955172fb4ac

Commit the rofi directory in this repo to the main repo. It works. I will need to run:
```
sudo apt install -y ninja-build pkg-config flex bison libwayland-dev wayland-protocols libpango1.0-dev libcairo2-dev libglib2.0-dev libgdk-pixbuf-2.0-dev libstartup-notification0-dev libxkbcommon-dev
```

To install it, run:
```
meson setup build -Dwayland=enabled -Dxcb=disabled
ninja -C build
sudo ninja -C build install
```

For workspaces, use Rofi to manage and switch between them

Setup keyboard shortcuts for scratchpad and marks. Use Rofi to manage and switch between them.

After this, setup the IPC

After this, finish the settings for Sway

Don't add Close, maximise, minimise buttons to each window