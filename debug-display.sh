#!/bin/bash
# Display diagnostic + recovery script for Sailfish OS
# Run with: devel-su bash debug-display.sh

run() {
    echo ""
    echo "$ $*"
    "$@"
}

echo "=========================================="
echo "  DISPLAY DIAGNOSTIC & RECOVERY"
echo "=========================================="

echo ""
echo "--- MCE service status ---"
run systemctl status mce --no-pager

echo ""
echo "--- MCE D-Bus: display state ---"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.get_display_state

echo ""
echo "--- MCE D-Bus: tklock mode ---"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.get_tklock_mode

echo ""
echo "--- LCD backlight sysfs ---"
echo "SKIPPED: reads block in kernel (uninterruptible sleep) — this is the core bug"

echo ""
echo "--- Framebuffer ---"
echo "SKIPPED: likely also blocks"

echo ""
echo "--- DRM connectors ---"
echo "SKIPPED: likely also blocks"

echo ""
echo "--- Power state ---"
run cat /sys/power/wake_lock

echo ""
echo "--- Lipstick status ---"
run systemctl --user status lipstick --no-pager

echo ""
echo "--- Login sessions ---"
run loginctl list-sessions

echo ""
echo "--- MCE journal (last 50) ---"
run journalctl -u mce --no-pager -n 50

echo ""
echo "--- Display-related journal ---"
echo "$ journalctl --no-pager -n 300 | grep -iE 'display|blank|panel|backlight|drm|suspend|resume|power|screen|mce|lipstick'"
journalctl --no-pager -n 300 2>&1 | grep -iE 'display|blank|panel|backlight|drm|suspend|resume|power|screen|mce|lipstick' | tail -50

echo ""
echo "=========================================="
echo "  RECOVERY ATTEMPTS"
echo "=========================================="

echo ""
echo "--- R1: MCE D-Bus req_display_state_on ---"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.req_display_state_on
sleep 2
echo "  -> check:"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.get_display_state

echo ""
echo "--- R2: Simulate power button press ---"
run python3 -c "
import struct, time, os
fd = os.open('/dev/input/event0', os.O_WRONLY)
now = time.time()
sec = int(now)
usec = int((now - sec) * 1000000)
os.write(fd, struct.pack('llHHi', sec, usec, 1, 116, 1))
os.write(fd, struct.pack('llHHi', sec, usec+1000, 0, 0, 0))
time.sleep(0.15)
os.write(fd, struct.pack('llHHi', sec, usec+200000, 1, 116, 0))
os.write(fd, struct.pack('llHHi', sec, usec+201000, 0, 0, 0))
os.close(fd)
print('Power button event sent')
"
sleep 3
echo "  -> check:"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.get_display_state

echo ""
echo "--- R3: Double power button press ---"
run python3 -c "
import struct, time, os
fd = os.open('/dev/input/event0', os.O_WRONLY)
for i in range(2):
    now = time.time()
    sec = int(now)
    usec = int((now - sec) * 1000000)
    os.write(fd, struct.pack('llHHi', sec, usec, 1, 116, 1))
    os.write(fd, struct.pack('llHHi', sec, usec+1000, 0, 0, 0))
    time.sleep(0.1)
    os.write(fd, struct.pack('llHHi', sec, usec+150000, 1, 116, 0))
    os.write(fd, struct.pack('llHHi', sec, usec+151000, 0, 0, 0))
    time.sleep(0.6)
os.close(fd)
print('Two power button presses sent')
"
sleep 3
echo "  -> check:"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.get_display_state

echo ""
echo "--- R4: Restart mce ---"
run systemctl restart mce
sleep 3
echo "  -> check:"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.get_display_state

echo ""
echo "--- R5: Restart lipstick ---"
run systemctl --user restart lipstick
sleep 3
echo "  -> check:"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.get_display_state

echo ""
echo "--- R6: MCE D-Bus req_display_state_on (final) ---"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.req_display_state_on
sleep 2
echo "  -> final check:"
run dbus-send --system --print-reply --dest=com.nokia.mce /com/nokia/mce/request com.nokia.mce.request.get_display_state

echo ""
echo "=========================================="
echo "  DONE"
echo "=========================================="
