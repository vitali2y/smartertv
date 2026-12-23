#!/bin/sh

LOG="/tmp/smartertv.log"

RUST_LOG=debug smartertv --addr $(/sbin/ip addr | grep 'state UP' -A2 | tail -n1 | awk '{print $2}' | cut -f1  -d'/') --local ~/Videos/ &>> $LOG
