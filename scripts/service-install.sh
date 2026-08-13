#!/bin/bash

DST_PATH=/usr/local/bin
DST_SYSD=/etc/systemd/system

# sudo cp ./rpi-fan $DST_PATH/rpi-fan
sudo cp ./systemd/rpi-fan.system.service $DST_SYSD/rpi-fan.service
sudo systemctl enable rpi-fan.service
sudo systemctl start rpi-fan.service
