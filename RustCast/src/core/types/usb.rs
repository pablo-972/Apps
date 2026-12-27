// State of the USB connection with Android tablets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsbStatus {
    // The adb command is not installed.
    NotInstalled,

    // No Android device is plugged in, or USB debugging is off.
    NoDevice,

    // A device is plugged in, but it has not allowed this computer yet.
    Unauthorized,

    // The port is forwarded: the tablet can open the localhost link.
    Ready {model: String},

    Failed(String),
}
