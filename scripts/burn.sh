#!/bin/bash

# Usage:  ./scripts/burn.sh

sudo umount /dev/sda1

echo "writing image to SD card..."
sudo dd if=./arena/distro/Armbian_24.11.1_Rpi4b_bookworm_current_6.6.60_minimal.img of=/dev/sda bs=4M status=progress

echo "syncing and ejecting..."
sudo sync
sudo eject /dev/sda

# sudo lsblk /dev/sda

echo "done"
