Answer from Cluade for sharing clipboard and files between host and guest without network:

Prompt:
```
I have installed Debian 13 without a DE. I have installed Sway WM. I have installed CopyQ.

I have installed QEMU/KVM and Virt Viewer. I have made a Debian 13 VM without a DE. I have installed Sway WM on the VM. I have installed CopyQ on the VM.

How can I share clipbord history between the host and VM. I do NOT want to use the network to share clipboard history. If it isn't possible to share the entire clipboard history, I want to share the copied item

I want syncing both ways

Current installation comand:
virt-install --name debian-13 --memory 2048 --vcpus 1 --disk size=20,format=qcow2 --os-variant=debian13 --location /home/abdul/Downloads/debian-13.7.0-amd64-netinst.iso --extra-args "vga=788 debian-installer/gtk=true" --network bridge=br0 --graphics spice,listen=127.0.0.1 --memorybacking access.mode=shared --filesystem /home/abdul/.local/vm-shared-dir/debian-13/,shared-data,driver.name=virtiofs --noautoconsole
```

Answer:
```
**Use the virtiofs folder you already have, plus a small script.** It syncs copied text both ways with no network. Each CopyQ then records items from both machines, so your histories build up together. SPICE's built-in clipboard sharing (`spice-vdagent`) is designed for X11 and is unreliable with Sway.

**1. On both host and VM**

```bash
sudo apt install wl-clipboard
```

**2. In the VM, mount the shared folder**

```bash
sudo mkdir -p /mnt/shared
echo 'shared-data /mnt/shared virtiofs defaults,nofail 0 0' | sudo tee -a /etc/fstab
sudo mount /mnt/shared
```

**3. On both, save this as `~/.local/bin/clipsync`**

```bash
#!/bin/bash
# usage: clipsync DIR MY_FILE PEER_FILE
dir=$1 me=$2 peer=$3
last=$XDG_RUNTIME_DIR/clipsync-last

if [[ $4 == send ]]; then
    tmp=$(mktemp "$dir/.tmp.XXXXXX")
    cat > "$tmp"
    # skip empty items and ones just received (prevents loops)
    if [[ ! -s $tmp ]] || cmp -s "$tmp" "$last"; then
        rm "$tmp"
    else
        rm -f "$last"
        chmod 644 "$tmp"
        mv "$tmp" "$dir/$me"
    fi
    exit
fi

wl-paste --type text --watch "$0" "$dir" "$me" "$peer" send &
trap "kill $!" EXIT

seen=$(stat -c %y "$dir/$peer" 2>/dev/null)
while sleep 0.5; do
    now=$(stat -c %y "$dir/$peer" 2>/dev/null)
    [[ -n $now && $now != "$seen" ]] || continue
    seen=$now
    cp "$dir/$peer" "$last" && wl-copy --type text/plain < "$last"
done
```

Then run `chmod +x ~/.local/bin/clipsync`.

**4. Autostart it in `~/.config/sway/config`**

Host:

```
exec ~/.local/bin/clipsync ~/.local/vm-shared-dir/debian-13 from-host from-guest
```

VM:

```
exec ~/.local/bin/clipsync /mnt/shared from-guest from-host
```

Log out of Sway and back in on both.

**Existing history:** to copy it over once, use CopyQ's **File → Export**, save into the shared folder, then **File → Import** on the other side. Later deletions and edits won't sync.

**Notes**

- This syncs text only, not images or files.
- The latest item from each side is saved in the shared folder, including any password you copy.
- If CopyQ doesn't record new items under Sway, start it with `QT_QPA_PLATFORM=xcb copyq` and test again.
- If you get "permission denied", check that `id -u` matches on the host and VM.
```

Prompt:
```
Is this done using a shared file? Can I also share media and files by copying them to this dir?
```

Answer:
```
**Yes to both.** The folder is shared directly between host and VM through virtiofs, so no network is involved. The clipboard script just uses two files in it, `from-host` and `from-guest`, one for each direction.

You can copy any media or files there and they appear on the other side immediately:

- Host: `~/.local/vm-shared-dir/debian-13/`
- VM: `/mnt/shared/`

**Keep in mind**

- It's one folder, not two synced copies. Deleting or editing a file on one side does it for both.
- Files are stored on the host's disk, so they don't use the VM's 20 GB unless you copy them elsewhere inside the VM.
- File ownership follows numeric user IDs. If you can't edit a file from the other side, check that `id -u` matches on both.
- Don't name your own files `from-host` or `from-guest`.
```