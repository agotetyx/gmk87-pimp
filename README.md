# Keyboard Pimp

A macOS and Windows app for the **Zuoya GMK87** keyboard: lighting, the little screen, the clock and the keymap. It replaces the vendor's Windows-only tools, works on the keyboard's **stock firmware**, and never flashes it.

> Not affiliated with or endorsed by Zuoya. Use at your own risk (MIT licence, no warranty).

## Install

Download the latest build from [**Releases**](https://github.com/agotetyx/keyboard-pimp/releases).

**Mac** (Apple Silicon and Intel): open the `.dmg` and drag **Keyboard Pimp** to Applications. The app isn't signed by Apple, so the first time:
1. Open it once; macOS says it can't verify the developer. Click **Done**.
2. Go to **System Settings → Privacy & Security**, scroll down and click **Open Anyway**, then confirm.

After that it opens normally.

**Windows:** run the `.msi`. If SmartScreen says "Windows protected your PC", click **More info → Run anyway**.

Before you start, **quit VIA, the vendor's Image Custom Tool and anything else that talks to the keyboard**. Only one app can use it at a time.

Closing the window keeps Keyboard Pimp in the menu bar / system tray (its menu has **Sync clock**). Use **Quit** there to exit. It doesn't start at login.

## What works on each connection

| | Cable | 2.4 GHz receiver | Bluetooth |
|---|:-:|:-:|:-:|
| Keymap (all 4 layers, the knob), Key Tester, backups | ✅ | ✅ | Key Tester only |
| Effect, brightness, speed, colour | ✅ | ✅ | – |
| Rainbow, direction, Logo Bar, Win-lock | ✅ | – | – |
| Screen images and GIFs, what the screen shows | ✅ | – | – |
| Clock sync | ✅ (automatic when plugged in) | – | – |

- Over 2.4 GHz the keyboard can't report its lighting, so the app shows what it last read over the cable.
- Bluetooth has no settings channel on this keyboard. Use the receiver or the cable to change things.

## Supported firmware

The firmware version shows in the header (e.g. **GMK87 V0112**).

| Firmware | Status |
|---|---|
| V0112 (VIA protocol 11) | Tested: everything above |
| V0104 / V0105 (VIA protocol 9) | Should work; not tested on a real keyboard |
| Anything else | Read-only: the app shows settings but changes nothing |

## Safety

The app talks only to a keyboard named "ZUOYA GMK87" and only through its settings channels. It never opens the firmware-update channel, never sends bootloader commands, and won't write keys that could brick or confuse the keyboard (the bootloader key and the VIA protocol switch are locked). Every key change is read back and checked. The first time it reads your keymap, it saves a copy as your **Original**, so **Reset to Original** can always undo your changes. Details: [`docs/adr/0003-device-safety-rules.md`](docs/adr/0003-device-safety-rules.md).

## Troubleshooting

- **"Didn't answer" or timeouts:** quit VIA and the vendor tools, then unplug and replug.
- **"Keeps reconnecting, changes paused":** plug the cable straight into the computer, not a hub.
- **2.4 GHz not answering:** press a key to wake the keyboard and check it's in 2.4 GHz mode (**Fn + R**; Bluetooth 1–3 are Fn + Q / W / E).
- **Mac says the app "is damaged":** run `xattr -dr com.apple.quarantine "/Applications/Keyboard Pimp.app"` in Terminal, then open it again.
- **Lost your Fn key:** open the Keymap tab and use **Reset to Original**.

## For developers

Rust workspace (`crates/gmk87-protocol`, `crates/gmk87-hid`) plus a Tauri 2 + React app in `app/`.

```sh
cd app && npm ci && npm run tauri dev    # run
cargo test --workspace                   # tests
```

Releases: push a tag like `v0.1.0` and `.github/workflows/release.yml` builds the `.dmg` and `.msi` into a draft GitHub release.

- Protocol: [`docs/protocol.md`](docs/protocol.md)
- Plan: [`docs/implementation-plan.md`](docs/implementation-plan.md)
- Vocabulary: [`GLOSSARY.md`](GLOSSARY.md) · Decisions: [`docs/adr/`](docs/adr/)

## Credits

The protocol knowledge builds on [codedgar/gmk87-node](https://github.com/codedgar/gmk87-node), [ikkentim/gmk87-usb-reverse](https://github.com/ikkentim/gmk87-usb-reverse), the Python reference by Jochen Eisinger, [SrilalS/GMK87Control](https://github.com/SrilalS/GMK87Control) (MIT; keycode tables ported from it) and [velislavr/gmk87-mods](https://github.com/velislavr/gmk87-mods). Bluetooth findings were checked against the stock firmware published by [Desz01ate/Wobkey_Crush_80_Patched_Firmware](https://github.com/Desz01ate/Wobkey_Crush_80_Patched_Firmware).

## License

MIT
