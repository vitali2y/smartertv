#!/bin/bash

# Usage:  ./scripts/configure_host.sh

TARGET="rpi4b.lan"  # Rpi4 @ 192.168.1.183

echo "Configuring smartertv project @ host..."

echo "scanning local network..."
# nmap -sn 192.168.1.1-254/24 | egrep "scan report" | awk '{print $5}'
ip -r n

ssh-copy-id smartertv@$TARGET

# echo "copying smartertv sources to build on device..."
# TODO:

echo "copying script file..."
scp ./scripts/install_target.sh smartertv@$TARGET:~
echo "run ./install_target.sh script on device!"

echo "sshing to device..."
ssh smartertv@$TARGET

echo "done"
