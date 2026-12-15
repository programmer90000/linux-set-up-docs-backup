sudo apt install wl-clipboard
sudo mkdir -p /mnt/shared
echo '9pnet_virtio' | sudo tee /etc/modules-load.d/9p.conf
echo 'shared-data /mnt/shared 9p trans=virtio,version=9p2000.L,nofail 0 0' | sudo tee -a /etc/fstab
sudo mount -a
