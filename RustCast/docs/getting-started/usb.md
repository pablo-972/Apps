# USB Cable

On Android, the tablet can connect through a USB cable instead of Wi-Fi. The
image is steadier and the delay lower, and no network is needed.

Rustcast uses `adb reverse`, which makes `localhost:8765` on the tablet
reach `localhost:8765` on the computer through the cable. iPads do not have
it.


## Setting It Up

1. On the tablet, open **Settings → About tablet** and tap **Build number**
   seven times to unlock Developer options. Turn on **USB debugging** there.
2. In the window, turn on **USB Only** and press **Restart**.
3. Plug in the cable and accept the prompt on the tablet.
4. Scan the code or open the `localhost` link on the tablet.

`setup/install.sh` installs `adb`.


## How It Works

In USB only mode the server listens on localhost only, so the computer is not
reachable from the network.

Every two seconds Rustcast checks the devices that `adb` sees and sets the
rule on those that lack it. The rule is lost when the cable is unplugged, so
it comes back by itself when the cable is plugged in again. When the server
stops, the rule is removed from every device, leaving other rules.

The **USB Connection** section of the window shows what is missing, if
anything:

| State | Meaning |
| --- | --- |
| adb is not installed | Install it with `sudo apt install adb` |
| No tablet plugged in | No device, or USB debugging is off |
| Allow USB debugging on the tablet | Accept the prompt on the tablet's screen |
| *Model* connected by USB | Ready: open the localhost link on the tablet |
| USB error | `adb` failed. The message says why |
