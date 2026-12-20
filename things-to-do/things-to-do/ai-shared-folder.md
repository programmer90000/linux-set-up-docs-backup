Note: I installed `virtiofsd` only on host to test this and ran the mkdir command

PROMPT
I have installed Debian 13, QEMU/KVM and virt-install. How can I make a VM which creates a shared folder for bidirectional file sharing using virtiofs

ANSWER
**1. Host prep**

```bash
sudo apt install virtiofsd
sudo mkdir -p /srv/share
```

**2. Create the VM**

```bash
virt-install \
  --name debian-13 \
  --memory 2048 \
  --vcpus 1 \
  --disk size=20,format=qcow2 \
  --os-variant=debian13 \
  --location /home/abdul/Downloads/debian-13.7.0-amd64-netinst.iso \
  --extra-args "vga=788 debian-installer/gtk=true" \
  --network default \
  --graphics spice,listen=127.0.0.1 \
  --memorybacking source.type=memfd,access.mode=shared \
  --filesystem source.dir=/home/abdul/.local/vm-shared-dir/debian-13/,target.dir=shared-data,driver.type=virtiofs \
  --noautoconsole
```

The `--memorybacking` line is required. virtiofs needs shared guest memory, and without it the VM won't start.

**3. Mount inside the guest**

```bash
sudo mkdir -p /mnt/share
sudo mount -t virtiofs shared-data /mnt/share
```

`hostshare` is the tag from `target.dir`. To make it permanent, add this to the guest's `/etc/fstab`:

```
hostshare  /mnt/share  virtiofs  defaults  0  0
```

**Notes**

- **Existing VM:** run `virsh edit vm1`. Add `<memoryBacking><source type='memfd'/><access mode='shared'/></memoryBacking>` and a `<filesystem type='mount'><driver type='virtiofs'/><source dir='/srv/share'/><target dir='hostshare'/></filesystem>` block under `<devices>`.
- **Guest support:** Linux guests need kernel 5.4 or newer. Windows guests need the virtio-win drivers plus WinFsp.
- **Permissions:** in a system-level libvirt session (`qemu:///system`), virtiofsd runs as root. Files created by the guest are owned by the matching UID on the host, so you can read and write both ways.
- **Live migration and snapshots:** virtiofs doesn't support these well, so keep that in mind if you rely on them.

PROMPT
```
sudo virt-install \
  --name vm1 \
  --memory 4096 --vcpus 2 \
  --memorybacking source.type=memfd,access.mode=shared \
  --filesystem source.dir=/srv/share,target.dir=hostshare,driver.type=virtiofs \
  --disk size=20 \
  --cdrom /path/to/installer.iso \
  --osinfo detect=on,require=off
```

Which parts are needed for virtiofs file sharing?

What do you mean by virtiofs not supporting live migration and snapshots

ANSWER
**Needed for virtiofs**

Only two parts:

- `--memorybacking source.type=memfd,access.mode=shared`: lets the host's virtiofsd process access guest memory.
- `--filesystem source.dir=/srv/share,target.dir=hostshare,driver.type=virtiofs`: defines the shared folder. `source.dir` is the host path, and `target.dir` is the tag you mount from inside the guest.

Everything else (name, memory, vcpus, disk, cdrom, osinfo) is just normal VM creation.

**What I meant about migration and snapshots**

The shared folder isn't a virtual disk. It's served live by a separate host process (virtiofsd), which holds state such as open files and handles. That causes two limits:

- **Live migration:** moving a running VM to another host requires transferring that state, and libvirt/QEMU have historically refused to migrate VMs with virtiofs devices. Support is being added in newer QEMU and virtiofsd versions, but it's not something to count on. Check your versions if you need it.
- **Snapshots that include RAM state** (`virsh snapshot-create` with memory, `virsh save`, managed save) have the same problem, since the virtiofsd state can't be saved or restored with the VM.

Disk-only snapshots of the VM's own disk still work fine. Snapshots also never include the shared folder's contents, because those are ordinary files on the host. If you need those backed up or rolled back, handle that on the host (for example with rsync, or a snapshot of the filesystem under `/srv/share`).

If you never migrate VMs or save memory state, you can ignore all this.

PROMPT
I want to make snapshots. I don't need the files inside the shared folder. Are snapshots still normal

ANSWER
Yes, snapshots are normal as long as they don't include RAM state.

**Works normally**

- Snapshots of a **shut-off VM**: `virsh snapshot-create-as vm1 snap1`
- **Disk-only snapshots** of a running VM: `virsh snapshot-create-as vm1 snap1 --disk-only --atomic`

The snapshot covers only the VM's own disk. The shared folder is not included and is not rolled back when you revert.

**Likely to fail with virtiofs attached**

- Snapshots of a running VM that include memory (the default for a running VM with qcow2 internal snapshots)
- `virsh save` and managed save

If you want to snapshot while the VM is running, use `--disk-only`. For a clean, consistent state, shutting the VM down first is the safest option.

Internal snapshots need a qcow2 disk, which is what `virt-install` creates by default with `--disk size=20`. Note that `--disk-only` snapshots are external, which means they create overlay files that you need to manage and eventually merge (`virsh blockcommit`). Snapshots of a shut-off VM can stay internal and are simpler to manage.
