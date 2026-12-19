# Implementation plan: keyboard-pimp v1

Builds the v1 scope agreed in the grilling sessions, using the protocol in `docs/protocol.md`, the vocabulary in `GLOSSARY.md` and ADRs 0001–0003. Work goes milestone by milestone. Each milestone ends with something you can run, and every **🔒 gate** stops for your approval before anything new is sent to the Keyboard.

## 0. Setup (no Keyboard contact)

- **Toolchain:** install Rust via `rustup`; it's missing on this Mac. Node 26 and npm 11 are already here. Xcode is installed (Tauri needs its command-line tools). For Windows builds, use GitHub Actions; no Windows machine is needed.
- **Repo:** turn this folder into the working copy of `agotetyx/keyboard-pimp` (it currently holds only `LICENSE`). `.gitignore` excludes the vendor `.exe`, `via-releases/` and build output. Vendor binaries are never committed; research notes, the glossary and the docs are.
- **Layout:**

```
keyboard-pimp/
├── crates/
│   ├── gmk87-protocol/   pure Rust: packets, checksum, Settings Block, command allow-list,
│   │                     Upload/Keymap sequences, keycode tables. No USB, no I/O.
│   ├── gmk87-hid/        transport: hidapi, find by product string + usage page,
│   │                     one serialised device worker, fake device for tests
│   └── gmk87-render/     Designs → 240×135 RGB565 Frames: crop, text, layers, GIF decode
├── app/                  Tauri 2 shell (Rust commands, tray/menu bar) + React/TypeScript UI (Vite)
├── tests/fixtures/       captures from gmk87-node (MIT, credited), expected packets
├── docs/  GLOSSARY.md  research/
└── .github/workflows/    ci.yml (test on macOS + Windows), release.yml (unsigned .dmg / .msi)
```

- **Safety in the type system:** only `gmk87-protocol` can build a vendor packet, and only from the allow-list in protocol §3. `0x22`, `0x24`, `0xFFEF` and VIA `0x0B`/`0x0A`/`0x13` have no constructor at all. A unit test checks the blocklist.
- **CI:** `cargo test`, `cargo clippy` and the UI typecheck/tests run on macOS and Windows for every push.

## 1. Protocol core (no Keyboard contact)

Test-first, against recorded traffic:
1. Packet builder and checksum, golden-tested against every vendor packet in the 6 gmk87-node capture files.
2. Settings Block model: all fields in protocol §4, unknown bytes carried through, the protocol-selector repair, and the 48- vs 64-byte variants.
3. Sequences as plain lists of packets: read, write, clock sync and Upload. The tests assert they match the capture order exactly, so no extra commands slip in (gmk87-node's hang bug).
4. VIA: version, layer count, keymap read and single-key write packets, plus both keycode tables (V9 legacy, V11 modern) and the Fn quirk.
5. Frame encoding: RGB565 high byte first, 64 KiB padding, the Frame cap (86).

**Done when:** all golden tests pass in CI on both systems.

## 2. Detection, read-only (first Keyboard contact)

- Enumerate HID devices and pick out the Keyboard by product string. Report the firmware version from `bcdDevice`, the interfaces present, and whether it's connected by cable or only through the Receiver. This step sends nothing.
- 🔒 **Gate A: first packets sent.** The VIA `0x01` version query, then a Settings Block read. The read sends `01 / 03… / 02 / 05…`, exactly as the vendor app does on connect; it changes no settings. I'll ask before running it.
- UI: the Device tab (connection, firmware line, VIA protocol, read/write or read-only mode, a decoded Settings Block view), a hot-plug indicator, and the menu-bar/tray icon with status.

**Done when:** plugging and unplugging the Keyboard updates the app live, and its read values match what the Keyboard shows (Screen Source, effect).

## 3. Lighting and clock

- Key Lighting (effect, brightness, speed, direction, colour, rainbow), Logo Bar, Win-lock and Screen Source. Changes are sent about 300 ms after you stop adjusting. Sync clock runs on launch, on plug-in and from a button.
- V0112: effect, brightness and speed go through VIA channel 3, while colour, rainbow, direction and the Logo Bar go through the Settings Block. Before building it, check which wins when the two disagree (protocol §7.3).
- 🔒 **Gate B: first Settings Block write.** A clock sync. It's the smallest change, it's in the captures, and it's undone by the next sync.
- 🔒 **Gate C: first lighting writes.** Brightness change, then effect, then colour. Each step is shown to you, and we note your original settings so we can restore them.
- Popover: effect, brightness, Logo Bar on/off, Screen Source, Sync clock, Open window.

**Done when:** every lighting control changes the Keyboard as expected, nothing else changes (we diff the re-read block), and the knob still works in VIA.

## 4. Screen: quick path and Library

- Import a PNG, JPG, BMP or GIF, crop to 240×135, preview at real size and speed, and set the frame delay.
- Library: saved Designs, plus a local record of what's in each Slot, so Uploading one Slot re-sends the other.
- A first-Upload warning: "existing Slot images on the Keyboard will be replaced".
- 🔒 **Gate D: first Upload on V0112** (nobody has tested this yet). One Frame per Slot first, a solid colour plus a test pattern, then a GIF.

**Done when:** a 2-Slot Upload of up to 86 Frames total works, Screen Source switching works, and the Keyboard behaves normally afterwards.

## 5. Design editor (dropped 2026-12-06: the owner found it not worth it; importing images and GIFs covers the Screen)

- A 240×135 canvas with layers: text (system and imported fonts), images, shapes and imported GIFs. Move, resize and reorder layers.
- A frame timeline: add, duplicate, delete and reorder frames, with the 86-Frame limit shown.
- Real-size preview at the real frame delay.
- Design files (`.gmkdesign`: JSON plus embedded assets) for export and import.
- Rendering is done in `gmk87-render`, so Live Mode can reuse it in v2. Snapshot tests check the rendered Frames.

**Done when:** you can build a multi-frame Design from scratch, save it, reopen it, share the file, and Upload it.

## 6. Keymap

Decided with the owner on 2026-12-06:

- All 4 Layers editable on the physical arrangement. The knob's two turn directions are remappable like keys.
- Picker: normal keys, modifiers, media, Layer keys (Fn, `MO`/`TG` 2–3, `TO(0)`), the factory lighting keys and the vendor keys for connection mode, Logo Bar and Screen. No macros or mouse keys. Never the bootloader key; positions holding it are Locked Keys.
- Changes are Pending until **Apply**; **Discard** drops them; leaving the tab asks first; **Undo last Apply** writes the previous Keycodes back. Every Apply re-reads the whole Keymap and checks it.
- Removing the last Fn Key on Layer 0 needs an "I know what I'm doing" confirmation.
- The Original Keymap is saved on the first read; **Reset to Original** and **Load backup** stage their differences as Pending Changes. Backups use GMK87Control's file format and refuse the other firmware line's numbering.
- **Key Tester** (Edit | Test switch): lights the physical key that sent each press, using the Keymap to undo remaps. Sends nothing, so it also works over 2.4 GHz and Bluetooth with the last-read Keymap.
- ✅ **Gate E passed** (2026-12-06): Layer 3 F4 → F13, persisted across unplugging, restored.

**Done when:** a remap survives unplugging, backup then restore round-trips, and Fn still works.

## 6b. Wireless (2.4 GHz)

Goal (owner): use the app with the Keyboard on the 2.4 GHz Receiver. No one has published wireless control of the GMK87; gmk87-mods reports vendor commands through the Receiver turn into phantom keystrokes.

Done: look-only listing, Gates F, F2, G, G2, H (protocol.md §7b). VIA reads and writes relay to the Keyboard; VIA lighting *reads* over the Receiver are wrong and not used.

**Gate I1 (2026-12-07):** macOS refused to open the Receiver's vendor interface ("not permitted"): on the Receiver it shares a USB interface with the keyboard and mouse, so it needs Input Monitoring. Nothing was sent.

Decisions (owner, 2026-12-07):
- **macOS: VIA only over 2.4 GHz.** The app never asks for Input Monitoring. Wireless: Keymap (fully editable), Key Lighting effect, brightness, speed and colour (hue/saturation via VIA). Cable only: rainbow, direction, Logo Bar, Win-lock, Screen, clock.
- The Lighting tab shows the values last read over the cable, with a note, because VIA lighting reads over the Receiver are untrusted.
- **Windows (later):** Windows may open the vendor collection of a shared interface without a permission prompt. Test it on a Windows PC with the same gates (I1 read-only Settings Block read, I2 one Logo Bar write) before enabling anything. Not enabled untested.
- Bluetooth after 2.4 GHz, staged the same way: look-only, read, a key you can feel, lighting.
- ✅ **Gate J (2026-12-07):** VIA brightness, speed and colour writes through the Receiver reach the Keyboard (protocol.md §7b). Hue shows only with rainbow off, which needs the cable.

## Later

- A visual upgrade of the whole app's UI (owner, 2026-12-06: "definitely needs an upgrade, a task for later").

## 7. Release

- A tray/menu-bar app that only runs when you open it: no login item.
- `release.yml` builds an unsigned universal `.dmg` and a Windows `.msi`/`.exe` on each tag. The README covers install steps (right-click → Open on Mac, SmartScreen "Run anyway" on Windows), a supported-firmware table, a "close VIA and the vendor app first" note, and credits.

## Approval gates, summarised

| Gate | What gets sent | Risk | Undo |
|---|---|---|---|
| A | VIA version query; Settings Block read (`01 03 02 05`) | None known; the vendor app does this on connect | n/a |
| B | Clock sync (one block write) | Low; in the captures | Next sync |
| C | Lighting writes | Low; tested by GMK87Control on V0112 | Restore the noted settings |
| D | First Upload on V0112 | Medium; untested on this firmware | Re-upload; worst case, Slots are empty |
| E | One keycode write | Low; tested by GMK87Control | Write the original keycode back |
| F–H | VIA reads, a key write, an effect write through the Receiver | Low; phantom keystrokes watched for | Restore the key / effect |
| J | VIA brightness, speed, colour writes through the Receiver | Low | Set them back |
| K | Bluetooth GATT service discovery (look only) | None | n/a |
| L | VIA colour writes through the cable, rainbow off | Low | Set the colour back |

## Not in v1

Live Mode, Bluetooth, the vendor channel over the Receiver, battery level, drawing tools, macros, Boot Animation, Clock Face Assets, custom firmware.
