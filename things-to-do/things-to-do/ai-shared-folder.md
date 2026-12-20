THIS WORKS. I CAN COMMIT IT TO THE MAIN REPO

# HOST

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


# GUEST

```bash
sudo mkdir -p /mnt/share
sudo mount -t virtiofs shared-data /mnt/share
```

`hostshare` is the tag from `target.dir`. To make it permanent, add this to the guest's `/etc/fstab`:

```
hostshare  /mnt/share  virtiofs  defaults  0  0
```
Internal snapshots need a qcow2 disk, which is what `virt-install` creates by default with `--disk size=20`. Note that `--disk-only` snapshots are external, which means they create overlay files that you need to manage and eventually merge (`virsh blockcommit`). Snapshots of a shut-off VM can stay internal and are simpler to manage.
