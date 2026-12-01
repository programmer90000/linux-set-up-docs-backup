Test if the options in the power menu work

Note: I installed evtest using sudo apt install evtest

Update the order of items and where they appear

Update the wheeltani widget. Currently, it uses polling to check if wheeltani is running. If wheeltani doesn't write anything when the state changes, update the source code to do so

Remove the MPD widget. It should appear on the dash when MPD is running. I will need to install a package. Run: `sudo apt install playerctl mpv-mpris`