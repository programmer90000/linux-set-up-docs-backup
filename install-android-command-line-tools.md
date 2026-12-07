Download the ZIP file

Run:
```
sudo apt update
sudo apt install -y default-jdk unzip
mkdir -p ~/.config/Android/Sdk/cmdline-tools/latest
mkdir -p ~/Downloads/android-command-line-tools/
unzip ~/Downloads/commandlinetools-linux-*_latest.zip -d ~/Downloads/android-command-line-tools/
cp -r ~/Downloads/android-command-line-tools/cmdline-tools/* ~/.config/Android/Sdk/cmdline-tools/latest/
rm -rf ~/Downloads/android-command-line-tools/
```

Lines in `.zshrc`:
```
echo 'export ANDROID_HOME=$HOME/.config/Android/Sdk' >> ~/.bashrc
echo 'export PATH=$PATH:$ANDROID_HOME/cmdline-tools/latest/bin' >> ~/.bashrc
echo 'export PATH=$PATH:$ANDROID_HOME/platform-tools' >> ~/.bashrc
```