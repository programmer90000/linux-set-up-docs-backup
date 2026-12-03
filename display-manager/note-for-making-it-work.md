This worked. I need to test it again but I think it should work
sudo systemctl stop greetd
sudo pkill -9 -f login-screen
sudo pkill -9 -f wayfire
sudo systemctl start greetd