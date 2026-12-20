I deleted the VM completely and installed it from scratch on 15th of Dec

Rewrite the window switcher in Rust before doing anything else to it. Install it and add it to the dash

Setup file sync between the host and VM. It works but I need to set it to start on boot.

Volume on the VM works. I have tested it. I have already added clipboard sync. I need to write the commands to run for clipboard sync in the guides file

The hibernate power option and suspend power options can't be used on a VM. Make a note of this in the main repo. I will need to test the button after installing Debian on my computer. Make a note that if a VM is running, don't run systemctl suspend on the host either as this can mess up the VM

Update the script which copies text between the host and guest:
- A change that happens between one `clipnotify` exiting and the next starting can be missed. This is rare in normal use.
- Text only: images and other binary data get mangled, and `$(...)` also strips trailing newlines.
- Cleanup: stopping the script may leave the background watcher running. Adding `trap 'kill $!' EXIT` right after the `&` line helps.

Setup the window switcher, QEMU/KVM and Brave all at the same time
1. [sway.md](things-to-do/sway.md)
2. [window-switcher.md](things-to-do/window-switcher.md)
3. [apps-to-setup.md](things-to-do/apps-to-setup.md)
4. [apps-to-install.md](things-to-do/apps-to-install.md)
5. [apps-to-look-at.md](things-to-do/apps-to-look-at.md)
6. [apps-to-find.md](things-to-do/apps-to-find.md)
7. [docs.md](things-to-do/docs.md)

After this, go through the Rust book

After this make the System Monitor app. Use the btop source code and other apps code to make my own system monitor app. Don't ask AI how to read the info. Find out which files to read the information from using existing tools source code

After this, make the Fitness Logger app
