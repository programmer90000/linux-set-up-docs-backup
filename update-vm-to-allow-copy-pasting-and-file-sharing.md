Run:
```
virt-install --name debian-13 --memory 2048 --vcpus 1 --disk size=20,format=qcow2 --os-variant=debian13 --location /home/abdul/Downloads/debian-13.7.0-amd64-netinst.iso --extra-args "vga=788 debian-installer/gtk=true" --network bridge=br0 --graphics spice,listen=127.0.0.1 --memorybacking access.mode=shared --filesystem /home/abdul/debian-vm-share,shared-data,driver.name=virtiofs --noautoconsole
```