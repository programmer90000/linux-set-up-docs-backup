Run:
```
sudo apt install spice-vdagent xwayland xclip wl-clipboard
sudo systemctl enable --now spice-vdagentd
```

I'm unsure if I need to reboot

Run the polling script in this dir

Run:
```
sudo systemctl start spice-vdagent
```

Ensure it is running:
```
systemctl status spice-vdagent
```