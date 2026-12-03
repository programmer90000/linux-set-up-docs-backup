Try using Claude to fix it. On the Claude account in main Outlook account, I have asked Claude

I have installed everything else using the main repo. The login screen in this backup repo works at commit 2169c3ae92563aad1710c475efbfc506ad8d55f1.

In the main repo, wayfire doesn't autostart anything when I login via the login screen. I think the problem is the config/config.toml file in the lock-screen dir overwriting the login screen file. Remove it and then test if the login screen and lock screen both work.

I don't think the lock screen uses greetd so it shouldn't be needed. Ensure no other files are overwritten

Create a new file in the backup repo containing the commit ID of the last working commit