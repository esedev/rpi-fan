#!/bin/bash

DST_PATH=/usr/local/bin
DST_SYSD=/etc/systemd/system

sudo systemctl stop rpi-fan.service
sudo systemctl disable rpi-fan.service
sudo rm -f $DST_PATH/rpi-fan
sudo rm -f $DST_SYSD/rpi-fan.service
