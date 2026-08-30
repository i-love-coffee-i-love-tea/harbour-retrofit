#!/bin/sh
# Mount Garmin watch via UDisks2 D-Bus
# Called by harbour-retrofit when watch is detected but not mounted

DEVICE_LINK="/dev/disk/by-label/GARMIN"
if [ ! -e "$DEVICE_LINK" ]; then
    echo "no garmin device found"
    exit 1
fi

DEVICE=$(readlink -f "$DEVICE_LINK")
DEV_NAME=$(basename "$DEVICE")
UDISKS_PATH="/org/freedesktop/UDisks2/block_devices/$DEV_NAME"

dbus-send --system --print-reply \
    --dest=org.freedesktop.UDisks2 \
    "$UDISKS_PATH" \
    org.freedesktop.UDisks2.Filesystem.Mount \
    'dict:string:variant:' 2>&1
