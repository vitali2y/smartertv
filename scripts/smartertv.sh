#!/bin/sh

export DISPLAY=:0
LOG="smartertv.log"

cd /home/smartertv/smartertv
date &>> $LOG
./target/debug/smartertv --addr $(hostname -I | awk '{ print $1 }') --port 55025 &>> $LOG

