I have installed everything else using the main repo. The login screen in this backup repo works at commit 2169c3ae92563aad1710c475efbfc506ad8d55f1. In the main repo, wayfire doesn't autostart anything when I login via the login screen. I think the problem is the config/config.toml file in the lock-screen dir overwriting the login screen file. Remove it and then test if the login screen and lock screen both work. I don't think the lock screen uses greetd so it shouldn't be needed. Ensure no other files are overwritten

Create a new file in the backup repo containing the commit ID of the last working commit

Setup Wayfire

Setup all of the apps. To setup Brave, run the [/compare-brave-config-files.sh](../compare-brave-config-files.sh) file in the root of this repo. First update the file to also copy the Preferences file

1. [dash.md](things-to-do/dash.md)
2. [window-switcher.md](things-to-do/window-switcher.md)
3. [features-to-add.md](things-to-do/features-to-add.md)
4. [terminal-apps-to-install.md](things-to-do/terminal-apps-to-install.md)
5. [apps-to-setup.md](things-to-do/apps-to-setup.md)
6. [apps-to-install.md](things-to-do/apps-to-install.md)
7. [apps-to-look-at.md](things-to-do/apps-to-look-at.md)
8. [apps-to-find.md](things-to-do/apps-to-find.md)
9. [refactor.md](things-to-do/refactor.md)
10. [docs.md](things-to-do/docs.md)

After this, go through the Rust book

After this make the System Monitor app. Use the btop source code and other apps code to make my own system monitor app. Don't ask AI how to read the info. Find out which files to read the information from using existing tools source code

After this, make the Fitness Logger app
