# Replace your existing warp() in ~/.bashrc with this.
# Same toggle as before, plus one line that tells warp-tray to re-check right away.
# If warp-tray isn't running, pkill just does nothing.
warp() {
    if warp-cli status | grep -qi 'Disconnected'; then
        echo "Connected"
        warp-cli connect
    else
        echo "Disconnected"
        warp-cli disconnect
    fi
    pkill -USR1 -x warp-tray 2>/dev/null
    return 0
}
