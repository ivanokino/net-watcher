#!/usr/bin/env bash

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
sudo -v
sudo "$SCRIPT_DIR/clear_bpf.sh"
sudo mkdir -p /sys/fs/bpf/my_prog
sudo bpftool prog loadall "$SCRIPT_DIR/../app/ebpf.o" /sys/fs/bpf/my_prog/prog pinmaps /sys/fs/bpf/my_prog autoattach
sudo "$SCRIPT_DIR/../app/netwatcher_handler" &
"$SCRIPT_DIR/../app/netwatcher_main"
