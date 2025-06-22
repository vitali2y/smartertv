#!/bin/bash

echo "Continuing configuring on the target device..."

date && uname -n && df -h /

sudo apt-get update
sudo apt-get install network-manager libmpv-dev libtool clang gcc make autoconf autogen automake build-essential pkg-config libasound2 alsa-tools alsa-utils alsaplayer-text alsaplayer-common git bzip2 mpv mc vim -y

curl https://sh.rustup.rs -sSf | sh -s -- -y
mkdir smartertv

echo "now manually configure WiFi connection (by \"sudo nmtui-edit\" -> Add -> New -> ...)"
echo "then set metric (\"set ipv4.route-metric 50\") for wlan0 (by \"sudo nmcli connection edit 'Wi-Fi connection'\") with NetworkManager"

# sudo systemctl restart network-online.target
# sudo systemctl enable network-online.target
# sudo systemctl enable wpa_supplicant
# sudo systemctl status network-online.target

# sudo reboot

echo "done"
