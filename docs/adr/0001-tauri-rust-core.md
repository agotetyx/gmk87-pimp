# Tauri app with a shared Rust core

The app must run on macOS and Windows and be shared with friends, so we use Tauri 2: a Rust core (protocol encoding, HID transport via `hidapi`, frame rendering) shared by both platforms, and a TypeScript + React UI. We rejected a native Swift app (Mac only), two native apps (double the UI work), and Electron (about 15× larger installers and a native HID add-on anyway). The protocol layer never touches USB, so it is tested against packets recorded from the vendor app.
