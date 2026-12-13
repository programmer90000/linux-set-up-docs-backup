# Prompt
How can I install Debian 13 without a DE? How can I install Sway WM? How can I install QEMU/KVM and virt-viewer? How can I install CopyQ? How can I make CopyQ the default clipboard manager?How can I create a Debian 13 VM without a DE? How can I install Sway WM on the VM? How can I install CopyQ on the VM? How can I make CopyQ the default clipboard manager on the VM? How can I copy and paste between the host and VM? How can I share files between the host and VM?

# Answer
You can set up a minimal Debian 13 (Trixie) host with Sway, QEMU/KVM, virt-viewer, and CopyQ, then mirror that setup inside a Debian 13 VM and configure file and clipboard sharing.
Part 1: Debian 13 Host Setup
1. Install Debian 13 Without a Desktop Environment
 * Boot from the Debian 13 installer ISO and choose Graphical install or Install.
 * Complete language, location, network, user, and disk partitioning steps.
 * On the Software selection screen (tasksel), uncheck Debian desktop environment and any specific DE (GNOME, KDE, XFCE), keep SSH server (optional) and standard system utilities checked, then finish installation.
 * Reboot into the text TTY login prompt.
   * Verification: You see a text login prompt (<hostname> login:) with no graphical display manager running.
2. Install Sway WM on the Host
Log in to your user account and install Sway along with essential Wayland utilities:
sudo apt update
sudo apt install -y sway foot wl-clipboard xdg-desktop-portal-wlr
mkdir -p ~/.config/sway
cp /etc/sway/config ~/.config/sway/config

Start Sway by running sway from the TTY.
 * Verification: The Sway desktop loads with a status bar at the bottom, and pressing Mod+Return opens foot.
3. Install QEMU/KVM and virt-viewer on the Host
Install virtualization packages, enable libvirtd.socket, and add your user to the libvirt group:
sudo apt install -y qemu-system-x86 libvirt-daemon-system libvirt-clients virtinst virt-viewer ovmf
sudo systemctl enable --now libvirtd.socket
sudo usermod -aG libvirt "$USER"

Log out of Sway and log back in so group membership takes effect.
 * Verification: Run virsh -c qemu:///system list --all and confirm it returns an empty VM table without permission errors.
4. Install CopyQ and Make It Your Default Clipboard Manager
Install copyq and configure it to launch automatically in Sway:
sudo apt install -y copyq

In Wayland/Sway, CopyQ acts as your clipboard history manager alongside wl-clipboard. Add CopyQ to ~/.config/sway/config:
exec_always copyq

Reload Sway (Mod+Shift+c) or start copyq once to initialize its background service. To make CopyQ your primary clipboard interface, bind a shortcut in ~/.config/sway/config to toggle its window (for example, bindsym $mod+v exec copyq toggle) and use copyq / wl-copy / wl-paste in scripts or launcher workflows.
 * Verification: Run copyq show in a terminal inside Sway and confirm the CopyQ window opens and records copied text.
Part 2: Debian 13 VM Setup
5. Create a Debian 13 VM Without a DE
Place your Debian 13 netinst/DVD ISO in /var/lib/libvirt/images/ (or another directory accessible by libvirt-qemu) and create the VM with virt-install:
sudo virt-install \
  --name debian13-sway \
  --memory 4096 \
  --vcpus 2 \
  --disk size=25,format=qcow2 \
  --cdrom /var/lib/libvirt/images/debian-13-amd64-netinst.iso \
  --os-variant debian12 \
  --network network=default \
  --graphics spice,listen=none \
  --video qxl \
  --channel spicevmc,target_type=virtio,name=com.redhat.spice.0 \
  --boot uefi

(If debian13 is already listed by osinfo-query os, you can pass --os-variant debian13.)
Inside the VM installer, uncheck desktop environments under Software selection just like on the host. When installation finishes and the VM reboots into TTY, open the viewer from the host:
virt-viewer -c qemu:///system debian13-sway

 * Verification: virt-viewer opens a window showing the Debian 13 guest TTY login prompt.
6. Install Sway WM and CopyQ Inside the VM
Once logged in to the Debian 13 VM over SSH or via virt-viewer, install Sway, Wayland clipboard tools, and CopyQ:
sudo apt update
sudo apt install -y sway foot wl-clipboard xdg-desktop-portal-wlr copyq
mkdir -p ~/.config/sway
cp /etc/sway/config ~/.config/sway/config
echo "exec_always copyq" >> ~/.config/sway/config

Start Sway inside the VM with sway.
 * Verification: Sway launches inside the virt-viewer window, and copyq show opens CopyQ inside the guest.
Part 3: Clipboard & File Sharing Between Host and VM
7. Copy and Paste Between Host and VM
 * X11 / SPICE agent baseline: Install spice-vdagent inside the VM (sudo apt install -y spice-vdagent) and ensure the spicevmc channel is present on the VM.
 * Wayland (Sway) caveat: Standard spice-vdagent targets X11 clipboards and can behave inconsistently or one-way under wlroots/Sway compositors. If direct SPICE clipboard paste between host and Sway guest does not work bidirectionally:
   * Use SSH with wl-copy / wl-paste over the VM network (e.g., wl-paste | ssh user@vm-ip wl-copy or ssh user@vm-ip wl-paste | wl-copy), or use a Wayland-aware SPICE bridge such as wayland-vdagent.
 * Verification: Copy a test string on one side, paste it on the other via your chosen method, and confirm it appears in the target CopyQ history.
8. Share Files Between Host and VM
Using virtiofs is fast and well-suited to Linux guests:
 * On the host, shut down the VM (virsh -c qemu:///system shutdown debian13-sway), ensure shared memory is enabled, and attach a virtiofs filesystem share (for example, sharing ~/vm-share under mount tag hostshare):
mkdir -p ~/vm-share
virt-xml debian13-sway --connect qemu:///system --edit --memorybacking access.mode=shared
virt-xml debian13-sway --connect qemu:///system --add-device \
  --filesystem type=mount,accessmode=passthrough,driver.type=virtiofs,source.dir="$HOME/vm-share",target.dir=hostshare

 * Inside the VM, start the VM, create a mount point, and mount hostshare:
sudo mkdir -p /mnt/hostshare
sudo mount -t virtiofs hostshare /mnt/hostshare

To mount automatically at boot inside the VM, add this line to /etc/fstab:
hostshare  /mnt/hostshare  virtiofs  defaults  0  0

 * Verification: Create a file in ~/vm-share on the host and run ls /mnt/hostshare inside the VM to confirm the file is visible.
