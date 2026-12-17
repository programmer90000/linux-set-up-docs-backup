## Option 1: Build clipnotify from source (event-driven)

It's a tiny C program that blocks until the X clipboard changes:

```bash
sudo apt install build-essential git libx11-dev libxfixes-dev
git clone https://github.com/cdown/clipnotify
cd clipnotify
make
sudo install -m755 clipnotify /usr/local/bin/
```

Then the `clip-bridge` script from my last message works unchanged.
