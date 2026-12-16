# Prompt
I uploaded: `main.rs`, `install-display-manager.sh`, `Cargo.toml`, `config.toml`, `sway-greeter.ini`, `greetd.rs`

After logging in via the login screen, Sway loads for a few seconds. After this, the login screen opens again

# Answer
The login itself is working: greetd accepts the credentials and starts the session. The greeter only reappears because greetd restarts `default_session` whenever the user session ends. So the user's Sway is starting and then exiting or crashing after a few seconds.

I can't see the session command in `main.rs` (only the other files came through), so these are the likely causes.

**1. Get the actual error (do this first)**

Check what greetd and Sway logged:

```bash
sudo journalctl -b -u greetd --no-pager | tail -50
journalctl -b --no-pager | grep -i -E "sway|seatd|logind|libseat|wlroots" | tail -50
```

To capture Sway's own log, temporarily change the session command passed to `authenticate_and_start` to:

```rust
vec!["sh".into(), "-c".into(), "sway -d > /tmp/sway-session.log 2>&1".into()]
```

Log in, let it bounce back, then read `/tmp/sway-session.log` from a TTY (Ctrl+Alt+F2).

**2. Likely causes**

- **Seat and session access.** The user session needs a proper logind session, which comes from `pam_systemd` in greetd's PAM stack. Check `cat /etc/pam.d/greetd` and make sure it includes `common-session` (which loads `pam_systemd`) or `login`. If you see `Failed to open seat` or `libseat` errors in the log, this is the problem. Installing `libpam-systemd` and `seatd` and adding the user to the `video`, `render` and `input` groups is also worth trying.

- **Your `XDG_RUNTIME_DIR` handling in `greetd.rs`.** The greeter runs as `_greetd`, so `create_dir_all("/run/user/UID")` either fails or, worse, creates the directory owned by the wrong user before logind does. Sway then can't use it and dies. Delete the `fs::create_dir_all` line, and ideally drop the `XDG_RUNTIME_DIR` env entry too. `pam_systemd` sets it correctly when the session opens.

- **A hardcoded `/home/{username}` and a minimal env.** This only matters if the home directory differs, but passing a stripped-down `PATH` and no `XDG_SESSION_ID` or `XDG_SESSION_CLASS` can cause trouble. Pass only what you need and let PAM supply the rest.

- **Sway config issues.** If `~/.config/sway/config` is broken, Sway can exit on a config error. Test with `sway --validate` as your user, or log in with the default config by temporarily renaming it.

- **The session command itself.** If it's something like `sway` called with a relative or wrong path, or a wrapper script that exits early, the session ends immediately. Make sure the command stays running (e.g. `["sway"]` or `["dbus-run-session", "sway"]`).

**3. Quick test that isolates the greeter from the session**

Stop greetd, switch to TTY2, log in normally, and run `sway`. If that works, the problem is in how the session is launched (items 1 to 3 above). If it fails there too, it's a Sway or graphics driver problem.

If you paste the contents of `/tmp/sway-session.log` and the session command from `main.rs`, I can point to the exact fix.

# Prompt
I uploaded `main.rs` again

# Answer
Your session command is `dbus-run-session sway` (line 522 of `main.rs`), which is fine in principle. The greeter hands off to greetd correctly, so the problem is that the user's Sway starts, then exits or crashes. I can't tell which from the code alone, so you need Sway's own log. Here's how to get it, plus two fixes I'd make now.

**1. Capture the session log**

Temporarily change line 522 so Sway logs to a file:

```rust
let session_cmd = vec![
    "sh".to_string(),
    "-c".to_string(),
    "dbus-run-session sway -d > \"$HOME/sway-session.log\" 2>&1".to_string(),
];
```

Rebuild and reinstall, log in, let it bounce back to the greeter, then read the log from another TTY (Ctrl+Alt+F2):

```bash
cat ~/sway-session.log | tail -60
journalctl -b --no-pager | grep -i -E "sway|logind|seat|greetd|pam" | tail -40
```

The last lines before the exit usually name the cause, for example a config error, `Failed to open seat`, a DRM or GPU error, or a crash.

**2. Remove the `XDG_RUNTIME_DIR` handling in `greetd.rs`**

The greeter runs as `_greetd`, so this code is wrong in two ways:

```rust
let runtime_dir = format!("/run/user/{}", uid);
let _ = fs::create_dir_all(&runtime_dir);
...
format!("XDG_RUNTIME_DIR=/run/user/{}", uid),
```

If it succeeds, it can create `/run/user/UID` owned by the wrong user before logind does. If it fails, the error is silently ignored. Either way, `pam_systemd` creates and exports the correct directory when the session opens. Delete the `create_dir_all` call and the `XDG_RUNTIME_DIR` entry. I'd also drop `PATH`, `HOME`, `USER` and `UID` from the env, since greetd and PAM set those. Keep `XDG_SESSION_TYPE` and `XDG_CURRENT_DESKTOP` if you want them.

**3. Check the PAM stack**

Run `cat /etc/pam.d/greetd`. It should pull in `pam_systemd`, usually via `@include common-session` or `login`. Without it there's no proper logind session, and Sway can fail to get the seat or `XDG_RUNTIME_DIR`. Your install script doesn't install `libpam-systemd`, `dbus-daemon` or `sway`, so make sure they're present:

```bash
sudo apt install libpam-systemd dbus-daemon dbus-user-session sway
```

**4. Rule out your Sway config**

A broken `~/.config/sway/config` (or an `exec` line that kills Sway) would give exactly this symptom. Test with:

```bash
sway --validate
mv ~/.config/sway ~/.config/sway.bak   # then try logging in again
```

If the log shows a seat or permission error, paste it here along with `/etc/pam.d/greetd` and I'll help narrow it down.

# Prompt
```
$ cat ~/sway-session.log
dbus-run-session: a non-option argument is required
```

```
journalctl -b --no-pager | grep -i -E "sway|logind|seat|greetd|pam" | tail -40
Dec 16 11:24:51 are-debian-13-vm systemd-logind[720]: New seat seat0.
Dec 16 11:24:51 are-debian-13-vm systemd[1]: Started systemd-logind.service - User Login Management.
Dec 16 11:24:52 are-debian-13-vm systemd[1]: Started greetd.service - Greeter daemon.
Dec 16 11:24:52 are-debian-13-vm greetd[919]: pam_unix(greetd-greeter:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 11:24:52 are-debian-13-vm systemd-logind[720]: New session 1 of user _greetd.
Dec 16 11:24:52 are-debian-13-vm (systemd)[936]: pam_unix(systemd-user:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 11:24:52 are-debian-13-vm systemd-logind[720]: New session 2 of user _greetd.
Dec 16 11:24:52 are-debian-13-vm systemd[1]: Started session-1.scope - Session 1 of User _greetd.
Dec 16 11:24:54 are-debian-13-vm greetd[913]: error: check_children: greeter exited without creating a session
Dec 16 11:24:54 are-debian-13-vm systemd[1]: greetd.service: Deactivated successfully.
Dec 16 11:24:54 are-debian-13-vm systemd-logind[720]: Session 1 logged out. Waiting for processes to exit.
Dec 16 11:24:54 are-debian-13-vm systemd-logind[720]: Removed session 1.
Dec 16 11:24:55 are-debian-13-vm systemd[1]: greetd.service: Scheduled restart job, restart counter is at 1.
Dec 16 11:24:55 are-debian-13-vm systemd[1]: Started greetd.service - Greeter daemon.
Dec 16 11:24:55 are-debian-13-vm greetd[1182]: pam_unix(greetd-greeter:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 11:24:55 are-debian-13-vm systemd-logind[720]: New session 3 of user _greetd.
Dec 16 11:24:55 are-debian-13-vm systemd[1]: Started session-3.scope - Session 3 of User _greetd.
Dec 16 11:24:59 are-debian-13-vm greetd[1182]: pam_unix(greetd-greeter:session): session closed for user _greetd
Dec 16 11:24:59 are-debian-13-vm systemd-logind[720]: Session 3 logged out. Waiting for processes to exit.
Dec 16 11:24:59 are-debian-13-vm systemd-logind[720]: Removed session 3.
Dec 16 11:24:59 are-debian-13-vm greetd[1249]: pam_unix(greetd:session): session opened for user password-is-admin(uid=1000) by password-is-admin(uid=0)
Dec 16 11:24:59 are-debian-13-vm systemd-logind[720]: New session 4 of user password-is-admin.
Dec 16 11:24:59 are-debian-13-vm (systemd)[1268]: pam_unix(systemd-user:session): session opened for user password-is-admin(uid=1000) by password-is-admin(uid=0)
Dec 16 11:24:59 are-debian-13-vm systemd-logind[720]: New session 5 of user password-is-admin.
Dec 16 11:25:00 are-debian-13-vm greetd[1249]: gkr-pam: unlocked login keyring
Dec 16 11:25:00 are-debian-13-vm greetd[1249]: pam_unix(greetd:session): session closed for user password-is-admin
Dec 16 11:25:00 are-debian-13-vm systemd-logind[720]: Session 4 logged out. Waiting for processes to exit.
Dec 16 11:25:00 are-debian-13-vm systemd-logind[720]: Removed session 4.
Dec 16 11:25:01 are-debian-13-vm greetd[1328]: pam_unix(greetd-greeter:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 11:25:01 are-debian-13-vm systemd-logind[720]: New session 6 of user _greetd.
Dec 16 11:25:01 are-debian-13-vm systemd[1]: Started session-6.scope - Session 6 of User _greetd.
Dec 16 11:25:09 are-debian-13-vm greetd[1181]: error: check_children: greeter exited without creating a session
Dec 16 11:25:09 are-debian-13-vm systemd[1]: greetd.service: Deactivated successfully.
Dec 16 11:25:09 are-debian-13-vm systemd-logind[720]: Session 6 logged out. Waiting for processes to exit.
Dec 16 11:25:09 are-debian-13-vm systemd-logind[720]: Removed session 6.
Dec 16 11:25:10 are-debian-13-vm (sd-pam)[1270]: pam_unix(systemd-user:session): session closed for user password-is-admin
Dec 16 11:25:10 are-debian-13-vm systemd-logind[720]: Removed session 5.
Dec 16 11:25:10 are-debian-13-vm systemd[1]: greetd.service: Scheduled restart job, restart counter is at 2.
Dec 16 11:25:10 are-debian-13-vm systemd[1]: Started greetd.service - Greeter daemon.
Dec 16 11:25:10 are-debian-13-vm greetd[1395]: pam_unix(greetd-greeter:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 11:25:10 are-debian-13-vm systemd-logind[720]: New session 7 of user _greetd.
Dec 16 11:25:10 are-debian-13-vm systemd[1]: Started session-7.scope - Session 7 of User _greetd.
Dec 16 11:25:16 are-debian-13-vm login[1363]: pam_unix(login:session): session opened for user password-is-admin(uid=1000) by password-is-admin(uid=0)
Dec 16 11:25:16 are-debian-13-vm systemd-logind[720]: New session 8 of user password-is-admin.
Dec 16 11:25:16 are-debian-13-vm (systemd)[1438]: pam_unix(systemd-user:session): session opened for user password-is-admin(uid=1000) by password-is-admin(uid=0)
Dec 16 11:25:16 are-debian-13-vm systemd-logind[720]: New session 9 of user password-is-admin.
Dec 16 11:26:12 are-debian-13-vm sudo[1535]: pam_unix(sudo:session): session opened for user root(uid=0) by password-is-admin(uid=1000)
Dec 16 11:26:12 are-debian-13-vm sudo[1535]: pam_unix(sudo:session): session closed for user root
Dec 16 11:27:57 are-debian-13-vm sudo[1555]: pam_unix(sudo:session): session opened for user root(uid=0) by password-is-admin(uid=1000)
Dec 16 11:27:57 are-debian-13-vm sudo[1555]: pam_unix(sudo:session): session closed for user root
Dec 16 11:28:35 are-debian-13-vm sudo[1565]: pam_unix(sudo:session): session opened for user root(uid=0) by password-is-admin(uid=1000)
```

# Answer
That error came from my diagnostic wrapper, not from your original problem. Sorry about that.

greetd joins the session command's arguments into a single string and passes it to a shell, so my `sh -c "..."` lost its quoting. The shell ended up running a bare `dbus-run-session` with no program to run, which is exactly the error in your log. The journal shows the same thing: session 4 for `password-is-admin` opened at 11:24:59 and closed at 11:25:00, which is the wrapper failing instantly rather than Sway running.

The journal also rules out some causes. logind created the session and the per-user manager (sessions 4 and 5), so PAM, `pam_systemd`, the seat and `XDG_RUNTIME_DIR` are all working. The session-closed lines for the greeter are normal, and the two `greeter exited without creating a session` errors are just the greeter being closed or restarted without a login.

**Redo the capture with a wrapper script**

A script avoids greetd's quoting problem. Create it:

```bash
sudo tee /usr/local/bin/sway-session >/dev/null <<'EOF'
#!/bin/sh
exec dbus-run-session -- sway -d >"$HOME/sway-session.log" 2>&1
EOF
sudo chmod 755 /usr/local/bin/sway-session
```

Then change line 522 of `main.rs` to:

```rust
let session_cmd = vec!["/usr/local/bin/sway-session".to_string()];
```

Rebuild and reinstall (rerun your install script, or `cargo build --release && sudo install -Dm755 target/release/login-screen /usr/local/bin/login-screen`). Log in, wait for it to bounce back, switch to a TTY and run:

```bash
tail -60 ~/sway-session.log
```

This time it should contain Sway's own output up to the moment it dies, and that will show whether it's a config error, a GPU or DRM problem, or a crash.

Since this is a Debian 13 VM, my guess is a graphics issue such as a missing renderer. If the log shows something like `Failed to create renderer`, try logging in with `WLR_RENDERER=pixman` and `WLR_NO_HARDWARE_CURSORS=1` added to the wrapper script (`export` them before the `exec` line). But let's see the log before guessing.

Once we've found the problem, you can change the session command back to `["dbus-run-session", "sway"]` (plain, with no shell wrapper), which works fine with greetd's argument joining.

# Prompt
00:00:00.007 [DEBUG] [sway/server.c:218] Initializing Wayland server
00:00:00.007 [INFO] [wlr] [libseat] [libseat/backend/seatd.c:64] Could not connect to socket /run/seatd.sock: No such file or directory
00:00:00.008 [INFO] [wlr] [libseat] [libseat/libseat.c:76] Backend 'seatd' failed to open seat, skipping
00:00:00.013 [INFO] [wlr] [libseat] [libseat/libseat.c:73] Seat opened with backend 'logind'
00:00:00.015 [DEBUG] [wlr] [backend/drm/drm.c:131] ADDFB2 modifiers unsupported
00:00:00.060 [DEBUG] [wlr] [render/egl.c:486] Using EGL device /dev/dri/card0
libEGL warning: egl: failed to create dri2 screen
00:00:00.067 [ERROR] [wlr] [EGL] command: eglInitialize, error: EGL_NOT_INITIALIZED (0x3001), message: "DRI2: failed to create screen"
libEGL warning: egl: failed to create dri2 screen
00:00:00.071 [ERROR] [wlr] [EGL] command: eglInitialize, error: EGL_NOT_INITIALIZED (0x3001), message: "DRI2: failed to create screen"
libEGL warning: NEEDS EXTENSION: falling back to kms_swrast
00:00:00.083 [INFO] [wlr] [render/egl.c:354] Using EGL 1.5
00:00:00.103 [DEBUG] [wlr] [render/egl.c:535] Using EGL_PLATFORM_DEVICE_EXT
00:00:00.103 [INFO] [wlr] [render/gles2/renderer.c:538] Creating GLES2 renderer
00:00:00.103 [INFO] [wlr] [render/gles2/renderer.c:539] Using OpenGL ES 3.2 Mesa 25.0.7-2+deb13u1
00:00:00.157 [DEBUG] [sway/input/input-manager.c:190] no fallback seat config - creating default
00:00:00.157 [DEBUG] [sway/config/seat.c:65] Adding non-wildcard seat config
00:00:00.157 [DEBUG] [sway/config/seat.c:82] Config stored for seat seat0
00:00:00.157 [DEBUG] [sway/input/input-manager.c:629] applying seat config for seat seat0
00:00:00.159 [DEBUG] [sway/config.c:1027] Translated keysyms using config for device '*'
00:00:00.159 [DEBUG] [sway/input/input-manager.c:629] applying seat config for seat seat0
00:00:00.159 [DEBUG] [sway/config/output.c:1155] spawn_swaybg cmd[0] = swaybg
00:00:00.176 [INFO] [sway/realtime.c:35] Failed to set scheduling priority to 1
00:00:00.176 [DEBUG] [sway/server.c:460] Initializing Xwayland (lazy=1)
00:00:00.176 [ERROR] [wlr] [xwayland/server.c:455] Cannot find Xwayland binary "/usr/bin/Xwayland"
00:00:00.176 [ERROR] [sway/server.c:466] Failed to start Xwayland
00:00:00.176 [INFO] [sway/server.c:487] Starting backend on wayland display 'wayland-1'
00:00:00.176 [DEBUG] [wlr] [backend/libinput/backend.c:88] Starting libinput backend
00:00:00.256 [DEBUG] [wlr] [backend/libinput/events.c:69] Adding Power Button [0:1]
00:00:00.257 [DEBUG] [sway/input/input-manager.c:240] adding device: '0:1:Power_Button'
00:00:00.257 [DEBUG] [sway/input/libinput.c:260] sway_input_configure_libinput_device('*' on '0:1:Power_Button')
00:00:00.257 [DEBUG] [sway/input/seat.c:949] adding device 0:1:Power_Button to seat seat0
00:00:00.261 [DEBUG] [sway/input/keyboard.c:910] Created keyboard group 0x5625289ae330
00:00:00.261 [DEBUG] [sway/input/keyboard.c:933] Adding keyboard 0:1:Power_Button to group 0x5625289ae330
00:00:00.262 [DEBUG] [wlr] [backend/libinput/events.c:69] Adding QEMU QEMU USB Tablet [1575:1]
00:00:00.262 [DEBUG] [sway/input/input-manager.c:240] adding device: '1575:1:QEMU_QEMU_USB_Tablet'
00:00:00.262 [DEBUG] [sway/input/libinput.c:260] sway_input_configure_libinput_device('*' on '1575:1:QEMU_QEMU_USB_Tablet')
00:00:00.262 [DEBUG] [sway/input/seat.c:949] adding device 1575:1:QEMU_QEMU_USB_Tablet to seat seat0
00:00:00.262 [DEBUG] [sway/input/seat.c:698] Applying input mapping to 1575:1:QEMU_QEMU_USB_Tablet
00:00:00.262 [DEBUG] [wlr] [backend/libinput/events.c:69] Adding AT Translated Set 2 keyboard [1:1]
00:00:00.262 [DEBUG] [sway/input/input-manager.c:240] adding device: '1:1:AT_Translated_Set_2_keyboard'
00:00:00.262 [DEBUG] [sway/input/libinput.c:260] sway_input_configure_libinput_device('*' on '1:1:AT_Translated_Set_2_keyboard')
00:00:00.262 [DEBUG] [sway/input/seat.c:949] adding device 1:1:AT_Translated_Set_2_keyboard to seat seat0
00:00:00.266 [DEBUG] [sway/input/keyboard.c:885] Adding keyboard 1:1:AT_Translated_Set_2_keyboard to group 0x5625289ae330
00:00:00.267 [DEBUG] [wlr] [backend/libinput/events.c:69] Adding ImExPS/2 Generic Explorer Mouse [2:6]
00:00:00.267 [DEBUG] [sway/input/input-manager.c:240] adding device: '2:6:ImExPS/2_Generic_Explorer_Mouse'
00:00:00.267 [DEBUG] [sway/input/libinput.c:260] sway_input_configure_libinput_device('*' on '2:6:ImExPS/2_Generic_Explorer_Mouse')
00:00:00.267 [DEBUG] [sway/input/seat.c:949] adding device 2:6:ImExPS/2_Generic_Explorer_Mouse to seat seat0
00:00:00.267 [DEBUG] [sway/input/seat.c:698] Applying input mapping to 2:6:ImExPS/2_Generic_Explorer_Mouse
00:00:00.267 [DEBUG] [wlr] [backend/libinput/events.c:69] Adding Wayland-Wheeltani virtual mouse [4617:30577]
00:00:00.267 [DEBUG] [sway/input/input-manager.c:240] adding device: '4617:30577:Wayland-Wheeltani_virtual_mouse'
00:00:00.267 [DEBUG] [sway/input/libinput.c:260] sway_input_configure_libinput_device('*' on '4617:30577:Wayland-Wheeltani_virtual_mouse')
00:00:00.267 [DEBUG] [sway/input/seat.c:949] adding device 4617:30577:Wayland-Wheeltani_virtual_mouse to seat seat0
00:00:00.267 [DEBUG] [sway/input/seat.c:698] Applying input mapping to 4617:30577:Wayland-Wheeltani_virtual_mouse
00:00:00.267 [DEBUG] [wlr] [backend/libinput/backend.c:125] libinput successfully initialized
00:00:00.267 [INFO] [wlr] [backend/drm/drm.c:1703] Scanning DRM connectors on /dev/dri/card0
00:00:00.267 [INFO] [wlr] [backend/drm/drm.c:1754] Found connector 'Virtual-1'
00:00:00.267 [INFO] [wlr] [backend/drm/drm.c:1779] 'Virtual-1' connected
00:00:00.267 [DEBUG] [wlr] [backend/drm/drm.c:1569] Current CRTC: 36
00:00:00.268 [INFO] [wlr] [backend/headless/backend.c:17] Starting headless backend
00:00:00.268 [DEBUG] [sway/config/output.c:870] Committing 1 outputs
00:00:00.268 [DEBUG] [wlr] [render/swapchain.c:106] Allocating new swapchain buffer
00:00:00.271 [DEBUG] [wlr] [render/allocator/gbm.c:144] Allocated 1280x800 GBM buffer with format XR24 (0x34325258), modifier INVALID (0x00FFFFFFFFFFFFFF)
00:00:00.271 [DEBUG] [wlr] [types/wlr_output_swapchain_manager.c:181] Test commit for 1 outputs succeeded
00:00:00.271 [DEBUG] [wlr] [render/gles2/renderer.c:158] Created GL FBO for buffer 1280x800
00:00:00.279 [DEBUG] [sway/config/output.c:930] Commit of 1 outputs succeeded
00:00:00.279 [DEBUG] [sway/config/output.c:936] Finalizing config for Virtual-1
00:00:00.287 [DEBUG] [wlr] [xcursor/wlr_xcursor.c:224] Loaded cursor theme 'default' at size 24 (62 available cursors)
00:00:00.287 [DEBUG] [wlr] [render/swapchain.c:106] Allocating new swapchain buffer
00:00:00.287 [DEBUG] [wlr] [render/allocator/gbm.c:144] Allocated 64x64 GBM buffer with format AR24 (0x34325241), modifier INVALID (0x00FFFFFFFFFFFFFF)
00:00:00.287 [DEBUG] [wlr] [render/gles2/renderer.c:158] Created GL FBO for buffer 64x64
00:00:00.291 [DEBUG] [wlr] [backend/drm/fb.c:172] Buffer format 0x34325241 with modifier 0xFFFFFFFFFFFFFF cannot be scanned out
00:00:00.291 [DEBUG] [wlr] [types/output/cursor.c:410] Falling back to software cursor on output 'Virtual-1'
00:00:00.291 [DEBUG] [sway/tree/workspace.c:294] Workspace: Generating new workspace name for output Virtual-1
00:00:00.291 [DEBUG] [sway/tree/output.c:163] Creating default workspace 1
00:00:00.291 [DEBUG] [sway/tree/workspace.c:65] Adding workspace 1 for output Virtual-1
00:00:00.291 [DEBUG] [sway/desktop/layer_shell.c:96] Usable area changed, rearranging output
00:00:00.291 [DEBUG] [sway/tree/arrange.c:262] Usable area for ws: 1280x800@0,0
00:00:00.321 [DEBUG] [sway/commands/exec_always.c:110] Child process created with pid 1328
00:00:00.321 [DEBUG] [sway/commands/exec_always.c:112] Recording workspace for process 1328
00:00:00.321 [INFO] [sway/server.c:499] Running compositor on wayland display 'wayland-1'
00:00:00.321 [DEBUG] [wlr] [render/swapchain.c:106] Allocating new swapchain buffer
00:00:00.323 [DEBUG] [wlr] [render/allocator/gbm.c:144] Allocated 1280x800 GBM buffer with format XR24 (0x34325258), modifier INVALID (0x00FFFFFFFFFFFFFF)
00:00:00.323 [DEBUG] [wlr] [render/gles2/renderer.c:158] Created GL FBO for buffer 1280x800
2026-12-16 11:42:35 - [main.c:278] Could not find config for output Virtual-1 (Red Hat, Inc. QEMU Monitor)
2026-12-16 11:42:35 - [main.c:282] Found config * for output Virtual-1 (Red Hat, Inc. QEMU Monitor)
00:00:00.356 [DEBUG] [wlr] [types/wlr_compositor.c:771] New wlr_surface 0x562528a60290 (res 0x562528abd6a0)
00:00:00.356 [DEBUG] [wlr] [types/wlr_layer_shell_v1.c:477] new layer_surface 0x56252899d420 (res 0x562528abb2a0)
00:00:00.356 [DEBUG] [sway/desktop/layer_shell.c:416] new layer surface: namespace wallpaper layer 0 anchor 0 size 0x0 margin 0,0,0,0,
WARNING: Could not find theme AdwaitaLegacy
00:00:00.403 [DEBUG] [wlr] [types/wlr_compositor.c:771] New wlr_surface 0x562528a1e7e0 (res 0x562528abaf40)
00:00:00.403 [DEBUG] [wlr] [types/wlr_compositor.c:771] New wlr_surface 0x562528981630 (res 0x562528b110e0)
00:00:00.408 [DEBUG] [wlr] [types/wlr_compositor.c:771] New wlr_surface 0x562528981a90 (res 0x562528a99ea0)
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Activating service name='org.a11y.Bus' requested by ':1.3' (uid=1000 pid=1329 comm="icons")
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Successfully activated service 'org.a11y.Bus'
00:00:00.425 [DEBUG] [wlr] [types/wlr_compositor.c:771] New wlr_surface 0x562528985ab0 (res 0x562528abdd60)
00:00:00.486 [DEBUG] [sway/ipc-server.c:196] New client: fd 65
00:00:00.486 [INFO] [sway/ipc-server.c:570] IPC Client 65 disconnected
00:00:00.486 [DEBUG] [sway/ipc-server.c:196] New client: fd 65
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Activating service name='org.freedesktop.portal.Desktop' requested by ':1.1' (uid=1000 pid=1329 comm="icons")
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Activating service name='org.freedesktop.impl.portal.PermissionStore' requested by ':1.5' (uid=1000 pid=1365 comm="/usr/libexec/xdg-desktop-portal")
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Successfully activated service 'org.freedesktop.impl.portal.PermissionStore'
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Activating service name='org.freedesktop.portal.Documents' requested by ':1.5' (uid=1000 pid=1365 comm="/usr/libexec/xdg-desktop-portal")
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Successfully activated service 'org.freedesktop.portal.Documents'
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Activating service name='org.freedesktop.impl.portal.desktop.wlr' requested by ':1.5' (uid=1000 pid=1365 comm="/usr/libexec/xdg-desktop-portal")
2026/12/16 11:42:36 [ERROR] - wayland: failed to connect to display
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Activated service 'org.freedesktop.impl.portal.desktop.wlr' failed: Process org.freedesktop.impl.portal.desktop.wlr exited with status 1

(/usr/libexec/xdg-desktop-portal:1365): xdg-desktop-portal-WARNING **: 11:42:36.454: Failed to create screen cast proxy: Error calling StartServiceByName for org.freedesktop.impl.portal.desktop.wlr: Process org.freedesktop.impl.portal.desktop.wlr exited with status 1

(/usr/libexec/xdg-desktop-portal:1365): xdg-desktop-portal-WARNING **: 11:42:36.454: No skeleton to export
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Successfully activated service 'org.freedesktop.portal.Desktop'
00:00:00.862 [DEBUG] [wlr] [types/wlr_compositor.c:771] New wlr_surface 0x562526227fb0 (res 0x562528b0b380)
libEGL warning: egl: failed to create dri2 screen
libEGL warning: egl: failed to create dri2 screen
00:00:00.936 [DEBUG] [wlr] [types/wlr_compositor.c:771] New wlr_surface 0x562528b5d370 (res 0x562528afcc40)
00:00:00.936 [DEBUG] [wlr] [types/wlr_layer_shell_v1.c:477] new layer_surface 0x562528aada50 (res 0x562528afd420)
00:00:00.936 [DEBUG] [sway/desktop/layer_shell.c:416] new layer surface: namespace desktop-icons layer 0 anchor 0 size 0x0 margin 0,0,0,0,
00:00:00.941 [DEBUG] [wlr] [types/output/output.c:899] Direct scan-out disabled by software cursor
dbus-daemon[1353]: Activating service name='org.a11y.atspi.Registry' requested by ':1.0' (uid=1000 pid=1329 comm="icons")
dbus-daemon[1353]: Successfully activated service 'org.a11y.atspi.Registry'
SpiRegistry daemon is running with well-known name - org.a11y.atspi.Registry
00:00:01.041 [DEBUG] [wlr] [types/wlr_layer_shell_v1.c:477] new layer_surface 0x5625289e8340 (res 0x562528ab8a20)
00:00:01.041 [DEBUG] [sway/desktop/layer_shell.c:416] new layer surface: namespace dash layer 2 anchor 0 size 0x0 margin 0,0,0,0,
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Connection :1.16 (uid=1000 pid=1508 comm="dbus-monitor interface='org.freedesktop.Notificati") became a monitor.
00:00:01.247 [DEBUG] [sway/desktop/layer_shell.c:96] Usable area changed, rearranging output
00:00:01.247 [DEBUG] [sway/tree/arrange.c:262] Usable area for ws: 1280x764@0,36
00:00:01.248 [DEBUG] [sway/tree/arrange.c:296] Arranging workspace '1' at 0.000000, 36.000000
00:00:01.248 [DEBUG] [sway/desktop/transaction.c:799] Transaction 0x562528ab98c0 committing with 2 instructions
00:00:01.248 [DEBUG] [sway/desktop/transaction.c:695] Applying transaction 0x562528ab98c0
dbus-daemon[1353]: Reloaded configuration
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Reloaded configuration
Gdk-Message: 11:42:45.420: Error reading events from display: Broken pipe
Gdk-Message: 11:42:45.428: Lost connection to Wayland compositor.
dbus-daemon[1291]: [session uid=1000 pid=1291 pidfd=5] Monitoring connection :1.16 closed.

# Answer
Sway is starting correctly here, so the greeter handoff, PAM, seat access and your session command all work. Sway then dies about 10 seconds later (`Lost connection to Wayland compositor` at 11:42:45, after starting at 11:42:35) without printing any error. Sway normally logs a reason when it exits on its own, so a silent death points to something killing it from outside or crashing it: the OOM killer, a segfault, or a signal sent by something in your setup.

**What the log rules out**

- Seat access works. `libseat` fell back from `seatd` to `logind` and opened the seat.
- The renderer works, using software GLES2 on Mesa. The `failed to create dri2 screen` lines are normal on a QEMU VM and not fatal.
- Your session command and environment are fine. Your custom components start up: the desktop icons, the dash, a top bar and a notification monitor.

**Non-fatal problems in the log**

- Xwayland isn't installed (`Cannot find Xwayland binary`). Fix it with `sudo apt install xwayland`.
- `xdg-desktop-portal-wlr` can't connect to the display, because D-Bus-activated services don't get `WAYLAND_DISPLAY`. Add this to your Sway config: `exec dbus-update-activation-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP=sway SWAYSOCK`.

**Next checks**

1. Look for a kill or crash around the time of death:
   ```bash
   free -h
   sudo journalctl -k -b --no-pager | grep -i -E "oom|out of memory|killed process|segfault"
   coredumpctl list --no-pager | tail
   ```
   A VM with software rendering and several GTK clients starting at once can easily run out of RAM, and an OOM kill would look exactly like this.

2. Check whether the greeter is involved at all. Stop greetd, log in on a TTY (Ctrl+Alt+F2), and run:
   ```bash
   sudo systemctl stop greetd    # run this from the TTY
   dbus-run-session -- sway -d 2> ~/tty-sway.log
   ```
   - If Sway also dies after about 10 seconds, the cause is your Sway config or its autostart programs, not the login screen.
   - If it stays up, something in the greetd launch path differs, and we should look there.

3. Run Sway with the stock config. Temporarily move `~/.config/sway` aside and start the session again. If it stays up, bisect your config's `exec` lines.

Send me the output of check 1 and the result of checks 2 and 3, and also `~/.config/sway/config` if it turns out to be the config. Your setup has a lot of autostarted pieces (icons, dash, notification monitor), and one of them or a script is my main suspect.

# Prompt
```
free -h
280 Mi of Mem free
```


```
sudo systemctl stop greetd
dbus-run-session -- sway -d 2> ~/tty-sway.log
```

This works without crashing


```
sudo journalctl -k -b --no-pager | grep -i -E "oom|out of memory|killed process|segfault"
NOTHING
```

# Answer
That narrows it down. Sway runs fine from a TTY and with enough memory, so the problem is in how greetd launches it. Your earlier log also gives a clue: Sway disappeared silently, with no "shutting down" message or error. That's what you'd see if something sent it a signal such as SIGTERM or SIGHUP, or if it was killed outright. So the next step is to find out how and when it exits, and what else is running when it dies.

**Replace the wrapper script**

The new version doesn't `exec` Sway, so it can record the exit status and catch signals aimed at the wrapper. It also takes a process snapshot 5 seconds in, so we can see what's running alongside it:

```bash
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
```

Log in through greetd, wait for it to bounce back, then from a TTY run:

```bash
cat ~/sway-exit.log
cat ~/ps-at-5s.log | grep -v -E "ps -eo|sleep"
sudo journalctl -b --no-pager --since "-5min" | grep -i -E "greetd|logind|sway|login-screen|systemd\[1\]"
```

**How to read the results**

- **Exit status 143** means SIGTERM, and **129** means SIGHUP. Something is asking Sway to quit. The `ps` snapshot shows who might: a leftover greeter process (`login-screen`, or a `sway` owned by `_greetd`) would be a prime suspect.
- **Exit status 139 or 134** means a crash (segfault or abort). `coredumpctl list` should then show an entry.
- **Exit status 0 or 1 with the "wrapper got" lines absent** means Sway exited on its own, and the end of the debug log should say why. Send me the last 20 lines.
- If the log shows `wrapper got TERM/HUP`, the signal was sent to the whole session. That points at greetd or logind tearing down the session, and the journal lines will show why.

**Two quick tests meanwhile**

1. Compare your TTY run with a greetd run to see which environment variables differ, since greetd passes a much smaller set. Add this line to the wrapper before the `dbus-run-session` line: `env | sort > "$HOME/env-greetd.env"`. Then on a TTY run `env | sort > ~/env-tty.env` and `diff ~/env-tty.env ~/env-greetd.env`. Differences in `XDG_*` variables or `DBUS_SESSION_BUS_ADDRESS` are worth sending me.
2. Check whether `getty@tty1` is competing with greetd for VT1 (`vt = 1` in your config): `systemctl status getty@tty1`. On Debian it should be inactive while greetd runs.

Send me `sway-exit.log`, the `ps` snapshot, and the journal lines, and that should show what's killing it.

# Prompt
```
Dec 16 12:02:25 are-debian-13-vm greetd[889]: pam_unix(greetd-greeter:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 12:02:25 are-debian-13-vm systemd-logind[715]: New session 1 of user _greetd.
Dec 16 12:02:25 are-debian-13-vm (systemd)[909]: pam_unix(systemd-user:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 12:02:25 are-debian-13-vm systemd-logind[715]: New session 2 of user _greetd.
Dec 16 12:02:26 are-debian-13-vm systemd[1]: Started session-1.scope - Session 1 of User _greetd.
Dec 16 12:02:27 are-debian-13-vm systemd-logind[715]: Session 1 logged out. Waiting for processes to exit.
Dec 16 12:02:27 are-debian-13-vm greetd[881]: error: check_children: greeter exited without creating a session
Dec 16 12:02:27 are-debian-13-vm systemd[1]: greetd.service: Deactivated successfully.
Dec 16 12:02:27 are-debian-13-vm systemd[1]: session-1.scope: Deactivated successfully.
Dec 16 12:02:27 are-debian-13-vm systemd-logind[715]: Removed session 1.
Dec 16 12:02:28 are-debian-13-vm systemd[1]: greetd.service: Scheduled restart job, restart counter is at 1.
Dec 16 12:02:28 are-debian-13-vm systemd[1]: Started greetd.service - Greeter daemon.
Dec 16 12:02:28 are-debian-13-vm greetd[1152]: pam_unix(greetd-greeter:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 12:02:28 are-debian-13-vm systemd-logind[715]: New session 3 of user _greetd.
Dec 16 12:02:28 are-debian-13-vm systemd[1]: Started session-3.scope - Session 3 of User _greetd.
Dec 16 12:02:32 are-debian-13-vm greetd[1152]: pam_unix(greetd-greeter:session): session closed for user _greetd
Dec 16 12:02:32 are-debian-13-vm systemd[1]: session-3.scope: Deactivated successfully.
Dec 16 12:02:32 are-debian-13-vm systemd[1]: session-3.scope: Consumed 2.012s CPU time, 212.5M memory peak.
Dec 16 12:02:32 are-debian-13-vm systemd-logind[715]: Session 3 logged out. Waiting for processes to exit.
Dec 16 12:02:32 are-debian-13-vm systemd-logind[715]: Removed session 3.
Dec 16 12:02:32 are-debian-13-vm greetd[1219]: pam_unix(greetd:session): session opened for user password-is-admin(uid=1000) by password-is-admin(uid=0)
Dec 16 12:02:32 are-debian-13-vm systemd[1]: Created slice user-1000.slice - User Slice of UID 1000.
Dec 16 12:02:32 are-debian-13-vm systemd[1]: Starting user-runtime-dir@1000.service - User Runtime Directory /run/user/1000...
Dec 16 12:02:32 are-debian-13-vm systemd-logind[715]: New session 4 of user password-is-admin.
Dec 16 12:02:32 are-debian-13-vm systemd[1]: Finished user-runtime-dir@1000.service - User Runtime Directory /run/user/1000.
Dec 16 12:02:32 are-debian-13-vm systemd[1]: Starting user@1000.service - User Manager for UID 1000...
Dec 16 12:02:32 are-debian-13-vm systemd-logind[715]: New session 5 of user password-is-admin.
Dec 16 12:02:32 are-debian-13-vm systemd[1]: Started user@1000.service - User Manager for UID 1000.
Dec 16 12:02:32 are-debian-13-vm systemd[1]: Started session-4.scope - Session 4 of User password-is-admin.
Dec 16 12:02:32 are-debian-13-vm greetd[1219]: gkr-pam: unlocked login keyring
Dec 16 12:02:33 are-debian-13-vm systemd[1]: Starting systemd-localed.service - Locale Service...
Dec 16 12:02:33 are-debian-13-vm systemd[1]: Started systemd-localed.service - Locale Service.
Dec 16 12:02:34 are-debian-13-vm systemd[1]: NetworkManager-dispatcher.service: Deactivated successfully.
Dec 16 12:02:42 are-debian-13-vm systemd[1]: getty@tty1.service: Deactivated successfully.
Dec 16 12:02:42 are-debian-13-vm systemd[1]: getty@tty1.service: Scheduled restart job, restart counter is at 1.
Dec 16 12:02:42 are-debian-13-vm systemd[1]: Started getty@tty1.service - Getty on tty1.
Dec 16 12:02:42 are-debian-13-vm systemd[1]: Stopping user@104.service - User Manager for UID 104...
Dec 16 12:02:42 are-debian-13-vm systemd[1]: run-user-1000-doc.mount: Deactivated successfully.
Dec 16 12:02:42 are-debian-13-vm systemd-logind[715]: Session 4 logged out. Waiting for processes to exit.
Dec 16 12:02:42 are-debian-13-vm greetd[1531]: pam_unix(greetd-greeter:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 12:02:42 are-debian-13-vm systemd-logind[715]: New session 6 of user _greetd.
Dec 16 12:02:42 are-debian-13-vm systemd-logind[715]: Removed session 2.
Dec 16 12:02:42 are-debian-13-vm systemd[1]: user@104.service: Deactivated successfully.
Dec 16 12:02:42 are-debian-13-vm systemd[1]: Starting user@104.service - User Manager for UID 104...
Dec 16 12:02:42 are-debian-13-vm (systemd)[1566]: pam_unix(systemd-user:session): session opened for user _greetd(uid=104) by _greetd(uid=0)
Dec 16 12:02:42 are-debian-13-vm systemd-logind[715]: New session 7 of user _greetd.
Dec 16 12:02:42 are-debian-13-vm systemd[1]: Started user@104.service - User Manager for UID 104.
Dec 16 12:02:42 are-debian-13-vm systemd[1]: Started session-6.scope - Session 6 of User _greetd.
Dec 16 12:02:42 are-debian-13-vm systemd[1]: session-6.scope: Deactivated successfully.
Dec 16 12:02:42 are-debian-13-vm systemd-logind[715]: Session 6 logged out. Waiting for processes to exit.
Dec 16 12:02:42 are-debian-13-vm systemd-logind[715]: Removed session 6.
Dec 16 12:02:48 are-debian-13-vm systemd-logind[715]: New session 8 of user password-is-admin.
Dec 16 12:02:48 are-debian-13-vm systemd[1]: Started session-8.scope - Session 8 of User password-is-admin.
Dec 16 12:02:53 are-debian-13-vm systemd[1]: Stopping user@104.service - User Manager for UID 104...
Dec 16 12:02:53 are-debian-13-vm systemd-logind[715]: Removed session 7.
Dec 16 12:02:53 are-debian-13-vm systemd[1]: user@104.service: Deactivated successfully.
Dec 16 12:02:53 are-debian-13-vm systemd[1]: Stopped user@104.service - User Manager for UID 104.
Dec 16 12:02:53 are-debian-13-vm systemd[1]: Stopping user-runtime-dir@104.service - User Runtime Directory /run/user/104...
Dec 16 12:02:53 are-debian-13-vm systemd[1]: run-user-104.mount: Deactivated successfully.
Dec 16 12:02:53 are-debian-13-vm systemd[1]: user-runtime-dir@104.service: Deactivated successfully.
Dec 16 12:02:53 are-debian-13-vm systemd[1]: Stopped user-runtime-dir@104.service - User Runtime Directory /run/user/104.
Dec 16 12:02:53 are-debian-13-vm systemd[1]: Removed slice user-104.slice - User Slice of UID 104.
Dec 16 12:02:53 are-debian-13-vm systemd[1]: user-104.slice: Consumed 3.098s CPU time, 339.5M memory peak.
Dec 16 12:02:54 are-debian-13-vm systemd[1]: systemd-hostnamed.service: Deactivated successfully.
Dec 16 12:02:55 are-debian-13-vm systemd[1]: blueman-mechanism.service: Deactivated successfully.
Dec 16 12:03:03 are-debian-13-vm systemd[1]: systemd-localed.service: Deactivated successfully.
Dec 16 12:04:25 are-debian-13-vm systemd[1]: libvirtd.service: Deactivated successfully.
```

```
PID    PPID USER         ELAPSED STAT CMD
      2       0 root           00:18 S    [kthreadd]
      3       2 root           00:18 S     \_ [pool_workqueue_release]
      4       2 root           00:18 I<    \_ [kworker/R-kvfree_rcu_reclaim]
      5       2 root           00:18 I<    \_ [kworker/R-rcu_gp]
      6       2 root           00:18 I<    \_ [kworker/R-sync_wq]
      7       2 root           00:18 I<    \_ [kworker/R-slub_flushwq]
      8       2 root           00:18 I<    \_ [kworker/R-netns]
      9       2 root           00:18 I<    \_ [kworker/R-quota_events_unbound]
     10       2 root           00:18 I     \_ [kworker/0:0-events]
     11       2 root           00:18 I<    \_ [kworker/0:0H-kblockd]
     12       2 root           00:18 I     \_ [kworker/0:1-cgroup_free]
     13       2 root           00:18 I     \_ [kworker/u4:0-flush-254:0]
     14       2 root           00:18 I<    \_ [kworker/R-mm_percpu_wq]
     15       2 root           00:18 I     \_ [rcu_tasks_kthread]
     16       2 root           00:18 I     \_ [rcu_tasks_rude_kthread]
     17       2 root           00:18 I     \_ [rcu_tasks_trace_kthread]
     18       2 root           00:18 S     \_ [ksoftirqd/0]
     19       2 root           00:18 R     \_ [rcu_preempt]
     20       2 root           00:18 S     \_ [rcu_exp_par_gp_kthread_worker/0]
     21       2 root           00:18 S     \_ [rcu_exp_gp_kthread_worker]
     22       2 root           00:18 S     \_ [migration/0]
     23       2 root           00:18 S     \_ [idle_inject/0]
     24       2 root           00:18 S     \_ [cpuhp/0]
     26       2 root           00:18 S     \_ [kdevtmpfs]
     27       2 root           00:18 I<    \_ [kworker/R-inet_frag_wq]
     28       2 root           00:18 S     \_ [kauditd]
     29       2 root           00:18 S     \_ [khungtaskd]
     30       2 root           00:18 S     \_ [oom_reaper]
     31       2 root           00:18 I     \_ [kworker/u4:1-kvfree_rcu_reclaim]
     32       2 root           00:18 I     \_ [kworker/u4:2-kvfree_rcu_reclaim]
     33       2 root           00:18 I<    \_ [kworker/R-writeback]
     34       2 root           00:18 S     \_ [kcompactd0]
     35       2 root           00:18 SN    \_ [ksmd]
     36       2 root           00:18 SN    \_ [khugepaged]
     37       2 root           00:18 I<    \_ [kworker/R-kintegrityd]
     38       2 root           00:18 I<    \_ [kworker/R-kblockd]
     39       2 root           00:18 I<    \_ [kworker/R-blkcg_punt_bio]
     40       2 root           00:18 S     \_ [irq/9-acpi]
     41       2 root           00:18 I<    \_ [kworker/R-tpm_dev_wq]
     42       2 root           00:18 I<    \_ [kworker/R-edac-poller]
     43       2 root           00:18 I<    \_ [kworker/R-devfreq_wq]
     44       2 root           00:18 I<    \_ [kworker/0:1H-kblockd]
     45       2 root           00:18 S     \_ [kswapd0]
     52       2 root           00:18 I<    \_ [kworker/R-kthrotld]
     56       2 root           00:18 S     \_ [irq/24-aerdrv]
     57       2 root           00:18 S     \_ [irq/25-aerdrv]
     58       2 root           00:18 S     \_ [irq/26-aerdrv]
     59       2 root           00:18 S     \_ [irq/27-aerdrv]
     60       2 root           00:18 S     \_ [irq/28-aerdrv]
     61       2 root           00:18 S     \_ [irq/29-aerdrv]
     62       2 root           00:18 S     \_ [irq/30-aerdrv]
     63       2 root           00:18 S     \_ [irq/31-aerdrv]
     64       2 root           00:18 S     \_ [irq/32-aerdrv]
     65       2 root           00:18 S     \_ [irq/33-aerdrv]
     66       2 root           00:18 S     \_ [irq/34-aerdrv]
     67       2 root           00:18 S     \_ [irq/35-aerdrv]
     68       2 root           00:18 S     \_ [irq/36-aerdrv]
     69       2 root           00:18 S     \_ [irq/37-aerdrv]
     70       2 root           00:18 I<    \_ [kworker/R-acpi_thermal_pm]
     71       2 root           00:18 I<    \_ [kworker/R-mld]
     72       2 root           00:18 I     \_ [kworker/0:2-cgroup_free]
     73       2 root           00:18 I<    \_ [kworker/R-ipv6_addrconf]
     78       2 root           00:18 I<    \_ [kworker/R-kstrp]
     80       2 root           00:18 I<    \_ [kworker/u5:0]
     87       2 root           00:18 I     \_ [kworker/u4:3-flush-254:0]
    135       2 root           00:18 I     \_ [kworker/u4:4-async]
    185       2 root           00:17 S     \_ [watchdogd]
    186       2 root           00:17 I     \_ [kworker/0:3-cgroup_release]
    187       2 root           00:17 I<    \_ [kworker/R-ata_sff]
    188       2 root           00:17 S     \_ [scsi_eh_0]
    189       2 root           00:17 I<    \_ [kworker/R-scsi_tmf_0]
    190       2 root           00:17 S     \_ [scsi_eh_1]
    191       2 root           00:17 I<    \_ [kworker/R-scsi_tmf_1]
    192       2 root           00:17 S     \_ [scsi_eh_2]
    193       2 root           00:17 I<    \_ [kworker/R-scsi_tmf_2]
    194       2 root           00:17 S     \_ [scsi_eh_3]
    195       2 root           00:17 I<    \_ [kworker/R-scsi_tmf_3]
    196       2 root           00:17 S     \_ [scsi_eh_4]
    197       2 root           00:17 I<    \_ [kworker/R-scsi_tmf_4]
    198       2 root           00:17 S     \_ [scsi_eh_5]
    199       2 root           00:17 I<    \_ [kworker/R-scsi_tmf_5]
    200       2 root           00:17 I     \_ [kworker/u4:5-flush-254:0]
    201       2 root           00:17 I     \_ [kworker/u4:6-scsi_tmf_0]
    202       2 root           00:17 I     \_ [kworker/u4:7-scsi_tmf_1]
    203       2 root           00:17 I     \_ [kworker/u4:8-scsi_tmf_2]
    204       2 root           00:17 I     \_ [kworker/u4:9-scsi_tmf_3]
    205       2 root           00:17 I     \_ [kworker/u4:10-scsi_tmf_4]
    206       2 root           00:17 I     \_ [kworker/u4:11-scsi_tmf_5]
    207       2 root           00:17 I     \_ [kworker/u4:12-events_unbound]
    208       2 root           00:17 I     \_ [kworker/u4:13]
    209       2 root           00:17 I     \_ [kworker/0:4-events]
    250       2 root           00:16 S     \_ [jbd2/vda1-8]
    251       2 root           00:16 I<    \_ [kworker/R-ext4-rsv-conversion]
    267       2 root           00:16 S     \_ [hwrng]
    285       2 root           00:16 S     \_ [psimon]
    354       2 root           00:15 S     \_ [psimon]
    381       2 root           00:15 I     \_ [kworker/0:5]
    556       2 root           00:14 I<    \_ [kworker/R-cryptd]
    736       2 root           00:13 I<    \_ [kworker/R-cfg80211]
      1       0 root           00:18 Ss   /sbin/init splash
    300       1 root           00:16 Ss   /usr/lib/systemd/systemd-journald
    323       1 systemd+       00:15 Ssl  /usr/lib/systemd/systemd-timesyncd
    329       1 root           00:15 Ss   /usr/lib/systemd/systemd-udevd
    669       1 root           00:14 Ssl  /usr/bin/python3 /usr/libexec/blueman-mechanism
    670       1 message+       00:14 Ss   /usr/bin/dbus-daemon --system --address=systemd: --nofork --nopidfile --systemd-activation --syslog-only
    704       1 dhcpcd         00:14 S    dhcpcd: enp2s0 [ip4] [ip6]
    705     704 root           00:14 S     \_ dhcpcd: [privileged proxy] enp2s0 [ip4] [ip6]
    852     705 dhcpcd         00:12 S     |   \_ dhcpcd: [BPF ARP] enp2s0 10.0.2.15
    862     705 dhcpcd         00:12 S     |   \_ dhcpcd: [DHCP6 proxy] fe80::3f11:1299:b336:a6aa
   1150     705 dhcpcd         00:10 S     |   \_ dhcpcd: [DHCP6 proxy] fec0::da08:9464:9559:be74
   1209     705 dhcpcd         00:08 S     |   \_ dhcpcd: [BOOTP proxy] 10.0.2.15
    706     704 dhcpcd         00:14 S     \_ dhcpcd: [network proxy] enp2s0 [ip4] [ip6]
    707     704 dhcpcd         00:14 S     \_ dhcpcd: [control proxy] enp2s0 [ip4] [ip6]
    713       1 polkitd        00:14 Ssl  /usr/lib/polkit-1/polkitd --no-debug --log-level=notice
    714       1 root           00:14 Ssl  /usr/sbin/qemu-ga
    715       1 root           00:14 Ss   /usr/lib/systemd/systemd-logind
    717       1 root           00:13 Ss   /usr/lib/systemd/systemd-machined
    718       1 root           00:13 Ssl  /usr/libexec/udisks2/udisksd
    719       1 root           00:13 Ss   /usr/sbin/virtlockd
    721       1 root           00:13 Ss   /usr/sbin/virtlogd
    757       1 root           00:13 Ssl  /usr/sbin/NetworkManager --no-daemon
    758       1 root           00:13 Ss   /usr/sbin/wpa_supplicant -u -s -O DIR=/run/wpa_supplicant GROUP=netdev -x/etc/wpa_supplicant/
    791       1 root           00:13 Ss   /usr/lib/systemd/systemd-hostnamed
    798       1 root           00:13 Ssl  /usr/sbin/ModemManager
    838       1 root           00:13 Ssl  /usr/bin/containerd
    844       1 clamav         00:12 Ss   /usr/bin/freshclam -d --foreground=true
    846       1 root           00:12 Ss   /usr/sbin/cron -f
    847       1 root           00:12 Ssl  /usr/sbin/libvirtd --timeout 120
    849       1 root           00:12 Ss   sshd: /usr/sbin/sshd -D [listener] 0 of 10-100 startups
    880       1 root           00:12 Ss   /sbin/agetty -o -- \u --noreset --noclear - linux
    907       1 root           00:12 Ssl  /usr/sbin/dockerd -H fd:// --containerd=/run/containerd/containerd.sock
    909       1 _greetd        00:12 Ss   /usr/lib/systemd/systemd --user
    911     909 _greetd        00:11 S     \_ (sd-pam)
    936     909 _greetd        00:11 Ss    \_ /usr/bin/dbus-daemon --session --address=systemd: --nofork --nopidfile --systemd-activation --syslog-only
    937     909 _greetd        00:11 S<sl  \_ /usr/bin/pipewire
    942     909 _greetd        00:11 Ssl   \_ /usr/bin/pipewire -c filter-chain.conf
    943     909 _greetd        00:11 S<sl  \_ /usr/bin/wireplumber
    949     909 _greetd        00:11 S<sl  \_ /usr/bin/pipewire-pulse
   1179     909 _greetd        00:08 Ssl   \_ /usr/libexec/at-spi-bus-launcher
   1186    1179 _greetd        00:08 S     |   \_ /usr/bin/dbus-daemon --config-file=/usr/share/defaults/at-spi2/accessibility.conf --nofork --print-address 11 --address=unix:path=/run/user/104/at-spi/bus
   1189     909 _greetd        00:08 Sl    \_ /usr/libexec/at-spi2-registryd --use-gnome-session
    966       1 rtkit          00:11 SNsl /usr/libexec/rtkit-daemon
   1151       1 root           00:09 SLs  greetd
   1219    1151 root           00:05 SLs+  \_ /usr/sbin/greetd --session-worker 12
   1273    1219 passwor+       00:05 S+        \_ /bin/sh /usr/local/bin/sway-session
   1277    1273 passwor+       00:05 R+            \_ ps -eo pid,ppid,user,etime,stat,cmd --forest
   1281    1273 passwor+       00:05 S+            \_ dbus-run-session -- sway -d
   1282    1281 passwor+       00:05 S+                \_ dbus-daemon --nofork --print-address 4 --session
   1283    1281 passwor+       00:05 Sl+               \_ sway -d
   1238       1 passwor+       00:05 Ss   /usr/lib/systemd/systemd --user
   1240    1238 passwor+       00:05 S     \_ (sd-pam)
   1260    1238 passwor+       00:05 Ss    \_ /usr/bin/dbus-daemon --session --address=systemd: --nofork --nopidfile --systemd-activation --syslog-only
   1261    1238 passwor+       00:05 S<sl  \_ /usr/bin/pipewire
   1263    1238 passwor+       00:05 Ssl   \_ /usr/bin/pipewire -c filter-chain.conf
   1264    1238 passwor+       00:05 Ssl   \_ /usr/local/bin/wayland-wheeltani
   1265    1238 passwor+       00:05 S<sl  \_ /usr/bin/wireplumber
   1266    1238 passwor+       00:05 S<sl  \_ /usr/bin/pipewire-pulse
   1267    1238 passwor+       00:05 SLsl  \_ /usr/bin/gnome-keyring-daemon --foreground --components=pkcs11,secrets --control-directory=/run/user/1000/keyring
   1268    1238 passwor+       00:05 Ss    \_ /usr/bin/mpris-proxy
   1307       1 passwor+       00:04 S+   swaybg
   1310       1 passwor+       00:04 S    sh -c swaybg -i /usr/share/pixmaps/desktop-wallpaper.png -m fill
   1311    1310 passwor+       00:04 S     \_ swaybg -i /usr/share/pixmaps/desktop-wallpaper.png -m fill
   1313       1 passwor+       00:04 S    sh -c dash
   1314    1313 passwor+       00:04 Sl    \_ dash
   1347    1314 passwor+       00:04 S         \_ sh -c dbus-monitor --system "type='signal',sender='org.bluez'"
   1349    1347 passwor+       00:04 S         |   \_ dbus-monitor --system type='signal',sender='org.bluez'
   1350    1314 passwor+       00:04 S         \_ sh -c p=$(bluetoothctl show 2>/dev/null | awk '/Powered:/{print $2}'); if [ "$p" = yes ]; then bluetoothctl devices Connected 2>/dev/null | wc -l; else echo ""; fi
   1351    1350 passwor+       00:04 S         |   \_ sh -c p=$(bluetoothctl show 2>/dev/null | awk '/Powered:/{print $2}'); if [ "$p" = yes ]; then bluetoothctl devices Connected 2>/dev/null | wc -l; else echo ""; fi
   1352    1351 passwor+       00:04 S         |       \_ bluetoothctl show
   1353    1351 passwor+       00:04 S         |       \_ awk /Powered:/{print $2}
   1385    1314 passwor+       00:04 Sl        \_ playerctl --all-players metadata --format {{playerName}}:{{status}}:{{title}} --follow
   1388    1314 passwor+       00:04 S         \_ sh -c pw-metadata -m -n settings
   1391    1388 passwor+       00:04 Sl        |   \_ pw-metadata -m -n settings
   1462    1314 passwor+       00:03 S         \_ sh -c nmcli monitor
   1464    1462 passwor+       00:03 Sl        |   \_ nmcli monitor
   1500    1314 passwor+       00:03 S         \_ sh -c dbus-monitor "interface='org.freedesktop.Notifications'"
   1503    1500 passwor+       00:03 S             \_ dbus-monitor interface='org.freedesktop.Notifications'
   1316       1 passwor+       00:04 S    sh -c icons
   1317    1316 passwor+       00:04 Sl    \_ icons
   1319       1 passwor+       00:04 S    sh -c dunst
   1320    1319 passwor+       00:04 Sl    \_ dunst
   1337       1 passwor+       00:04 Sl+  /usr/libexec/at-spi-bus-launcher
   1344    1337 passwor+       00:04 S+    \_ /usr/bin/dbus-daemon --config-file=/usr/share/defaults/at-spi2/accessibility.conf --nofork --print-address 11 --address=unix:path=/run/user/1000/at-spi/bus
   1363       1 passwor+       00:04 Sl+  /usr/libexec/xdg-desktop-portal
   1374       1 passwor+       00:04 Sl+  /usr/libexec/xdg-permission-store
   1414       1 passwor+       00:04 Sl+  /usr/libexec/xdg-document-portal
   1432    1414 root           00:04 Ss    \_ fusermount3 -o rw,nosuid,nodev,fsname=portal,auto_unmount,subtype=portal -- /run/user/1000/doc
   1415       1 root           00:04 Ss   /usr/lib/systemd/systemd-localed
   1456       1 passwor+       00:04 Sl+  /usr/libexec/at-spi2-registryd --use-gnome-session
```


```
start 12:02:32
wrapper got HUP at 12:02:42
sway exit status 129 at 12:02:42
wrapper got TERM at 12:02:42
```



````
00:00:00.006 [INFO] [wlr] [libseat] [libseat/backend/seatd.c:64] Could not connect to socket /run/seatd.sock: No such file or directory
00:00:00.006 [INFO] [wlr] [libseat] [libseat/libseat.c:76] Backend 'seatd' failed to open seat, skipping
00:00:00.014 [INFO] [wlr] [libseat] [libseat/libseat.c:73] Seat opened with backend 'logind'
00:00:00.014 [INFO] [wlr] [backend/session/session.c:108] Successfully loaded libseat session
libEGL warning: egl: failed to create dri2 screen
00:00:00.067 [ERROR] [wlr] [EGL] command: eglInitialize, error: EGL_NOT_INITIALIZED (0x3001), message: "DRI2: failed to create screen"
libEGL warning: egl: failed to create dri2 screen
00:00:00.069 [ERROR] [wlr] [EGL] command: eglInitialize, error: EGL_NOT_INITIALIZED (0x3001), message: "DRI2: failed to create screen"
libEGL warning: NEEDS EXTENSION: falling back to kms_swrast
00:00:00.185 [INFO] [sway/realtime.c:35] Failed to set scheduling priority to 1
00:00:00.185 [DEBUG] [sway/server.c:460] Initializing Xwayland (lazy=1)
00:00:00.185 [ERROR] [wlr] [xwayland/server.c:455] Cannot find Xwayland binary "/usr/bin/Xwayland"
00:00:00.185 [ERROR] [sway/server.c:466] Failed to start Xwayland
00:00:00.296 [DEBUG] [sway/desktop/output.c:564] New output 0x560ea126cb80: Virtual-1 (non-desktop: 0)
Hangup
Io error: Broken pipe (os error 32)
Error: ExitFailure(1)
Gdk-Message: 12:02:42.454: Error reading events from display: Broken pipe
Gdk-Message: 12:02:42.456: Lost connection to Wayland compositor.
dbus-daemon[1282]: [session uid=1000 pid=1282 pidfd=5] Monitoring connection :1.16 closed.
```
````

# Answer
We've found it: **greetd and `getty@tty1` are both using VT 1**, and when getty restarts it hangs up the terminal your Sway session is attached to.

- Your exit log shows `wrapper got HUP at 12:02:42` and then `sway exit status 129` (129 is SIGHUP). Sway's own log ends with `Hangup`, so it was killed by a terminal hangup, not a crash.
- The journal has `getty@tty1.service: Deactivated successfully`, `Scheduled restart job`, and `Started getty@tty1.service` in that same second, 12:02:42.
- Your process list shows `/sbin/agetty ... - linux` (PID 880) running alongside greetd the whole time.
- Your `config.toml` has `vt = 1`. A freshly started agetty hangs up its terminal, and that sends SIGHUP to the session on VT 1, which is your Sway. greetd then sees the session end and restarts the greeter.
- The boot journal shows the same fight earlier: `greeter exited without creating a session` and `greetd.service: Deactivated successfully` about 2 seconds after start.
- It worked on your TTY test because greetd was stopped and you were on tty2.

I can't tell from these logs why agetty exits about 10 seconds in, but the timing matches the hangup exactly, and keeping getty off VT 1 removes the cause whatever its trigger is.

**Fix**

```bash
sudo systemctl mask getty@tty1.service
sudo reboot
```

Masking also stops logind from spawning a getty on tty1 when something switches to it. You can still log in on tty2 to tty6 for recovery. After the reboot, check:

```bash
systemctl status getty@tty1.service   # should say "masked"
ps aux | grep [a]getty                # no agetty on tty1
```

If you'd rather keep tty1 as a normal getty, move greetd to a free VT instead by setting `vt = 7` in `/etc/greetd/config.toml`. I believe Debian's stock config does this. But if it still misbehaves, send me `systemctl cat greetd.service`, because a `Conflicts=getty@tty1.service` line there would mean a deeper fight, and masking is the more robust fix.

**Cleanup once it works**

1. Set the session command back to plain `vec!["dbus-run-session".to_string(), "sway".to_string()]`, and delete `/usr/local/bin/sway-session` and the log files in your home directory.
2. Remove the `create_dir_all` and `XDG_RUNTIME_DIR` lines in `greetd.rs`, as I suggested earlier.
3. Install the missing Xwayland (`sudo apt install xwayland`), and add `exec dbus-update-activation-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP=sway SWAYSOCK` to your Sway config so `xdg-desktop-portal-wlr` can find the display.
4. Add `sudo systemctl mask getty@tty1.service` (or the `vt` change) to your install script, since it will hit anyone else who installs this.