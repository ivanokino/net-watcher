#!/usr/bin/env bash

sudo -v
sudo rm -fr /sys/fs/bpf/my_prog
sudo pkill -f "app/netwatcher_handler"

echo "ebpf handler removed"
