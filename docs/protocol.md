# GMK87 protocol (stock firmware)

What the app sends to a Zuoya GMK87 and why we believe it is right. Terms follow `GLOSSARY.md`; safety rules follow ADR 0003.

**Evidence labels**
- **[exe]**: seen in the vendor Image Custom Tool (static analysis, `research/phase1-findings.md`).
- **[live]**: seen on our own Keyboard, read-only (`ioreg`/`system_profiler`).
- **[cap]**: in USB captures of the vendor app (gmk87-node `gmk87-sniffed-reports/`).
- **[GC]**: tested on a real Keyboard by GMK87Control (V0104 and V0112), per its source and README.
- **[mods]**: gmk87-mods firmware reverse engineering (V0109).
- **[untested]**: no one has confirmed it; the first write needs the owner's approval.

---

## 1. Finding the Keyboard

| Rule | Evidence |
|---|---|
| VID `0x320F`, PID `0x5055` (cable). PID `0x5088` is the Receiver. Both IDs are shared by other brands' boards. | [live] [exe] |
| **Match on product string `ZUOYA GMK87`** as well as VID/PID. | research report; [live] shows the string |
| Firmware version = USB `bcdDevice` (ours: `0x0112` → V0112). | [live] |
| Open interfaces **by usage page**, never by interface number. | gmk87-node (avoids a sudo prompt on macOS) |

| Interface | Usage page / usage | Reports | Use |
|---|---|---|---|
| Vendor Channel | `0xFF1C` / `0x92` | out 64 B (report ID 4), in 8+ B | Settings Block, Slots |
| VIA Channel | `0xFF60` / `0x61` | 32 B in/out (report ID 0) | Keymap, V0112 lighting |
| Firmware updater | `0xFFEF` / `0x00` | n/a | **Never open** (ADR 0003) |
| Keyboard, mouse, media | `0x01`, `0x0C` | n/a | Not ours to touch |

Only one program at a time should talk to these interfaces. VIA, the vendor app and gmk87-node steal replies [GC].

## 2. Supported firmware

| Firmware | VIA protocol (`0x01` reply) | Keycodes | Lighting path | App mode |
|---|---|---|---|---|
| V0112 | 11 | modern (`MO`=`0x5220`, custom `0x7F00`) | VIA channel 3 (effect, brightness, speed) + Settings Block (colour, rainbow, direction, Logo Bar) | **read/write** |
| V0104 / V0105 | 9 | legacy (`MO`=`0x5100`, custom `0x5F80`) | Settings Block only | **read/write** (per [GC]; we can't test it) |
| anything else | n/a | n/a | n/a | **read-only** |

The VIA protocol is detected from the VIA `0x01` reply, and the firmware line is cross-checked against `bcdDevice`.

## 3. Vendor Channel packet

```
byte  0     0x04                      report ID
byte  1-2   checksum, LE              sum(bytes 3..63) & 0xFFFF
byte  3     command
byte  4     payload length (0..56)
byte  5-7   position, 24-bit LE       byte offset within the target buffer
byte  8-63  payload (zero-padded)
```

- Layout and checksum: [exe] `fcn.00480930` (`0x480975`–`0x480af1`), [cap], [GC].
- **Reply:** the Keyboard echoes the command in byte 3, and the data starts at byte 4. Match on byte 3 only, because macOS may change bytes 0-2 [gmk87-node]. Keep reading and discard replies for other commands until a timeout (5 s) [GC].
- **Error:** reply byte 7 = `0xFF` or `0xFE` [exe] `0x480ba1`/`0x480bc0`.
- **Timing:** wait about 100 ms before every `0x02` commit [reference.py, GC].

### Command allow-list

| Cmd | Name | Payload | Evidence |
|---|---|---|---|
| `0x01` | Begin | none | [exe][cap][GC] |
| `0x02` | Commit | none | [exe][cap][GC] |
| `0x03` | Prepare read | 4 zero bytes at pos 0,4,…,32, then 1 zero byte at pos 36 | [cap][GC] |
| `0x05` | Read settings | 4 zero bytes at pos 0,4,…,60 → 4 data bytes per reply | [cap][GC] |
| `0x06` | Write settings | ≤56 bytes at pos | [exe][cap][GC] |
| `0x23` | Start Upload | none | [exe][cap][GC] |
| `0x21` | Frame data | ≤56 bytes at byte pos | [exe][cap][GC] |

**Blocked** (the code refuses to build them): `0x22` (Boot Animation), `0x24` (Clock Face Assets), `0xAA` (unknown), `0x10`–`0x14` (gmk87-mods-only), and every other code.

## 4. Settings Block

64 bytes on V0112 (48 on V0104). Offsets below are **block offsets**; packet byte = 8 + offset when written at pos 0. Unknown bytes are always carried through unchanged.

| Offset | Field | Range / notes | Evidence |
|---|---|---|---|
| 1 | Key Lighting effect | 0–18 (see §4.1) | [GC][mods] |
| 2 | Brightness | 0–9 | [GC] |
| 3 | Speed (raw) | **0 = fastest**, 0–9; 5–9 confirmed slower on the owner's Keyboard | [GC], owner's Keyboard |
| 4 | Direction | 0 / 1 | [GC] |
| 5 | Rainbow | write `0xFF` for on, `0` for off | [GC] |
| 6, 7, 8 | Colour R, G, B | 0–255 | [GC] |
| 21 | Win-lock | 0 / 1 | [GC][mods] |
| 28 | Logo Bar mode | 0–3 written. 3 = fixed colour (brightness ignored). 4 makes the whole Keyboard blink one colour: never written | [GC], owner's Keyboard |
| 29 | Logo Bar brightness | 0–9, 0 = off; no effect in mode 3 (gmk87-node called it "saturation") | [GC], owner's Keyboard |
| 31 | Logo Bar rainbow | 0 / 1 | [GC] |
| 32 | Logo Bar colour preset | 0–8 | [GC] |
| 33 | Screen Source | 0 Built-in Clock, 1 Slot 1, 2 Slot 2 | [GC][mods] |
| 34 | Slot 1 frame count | | [GC] |
| 35–41 | Clock, BCD | sec, min, hour, **weekday (0 = Sunday, plain number)**, day, month, year−2000 | [GC] observed |
| 43–44 | Frame delay ms, LE | 60–65535 | [GC] |
| 46 | Slot 2 frame count | | [GC] |
| 0x31 (49) | VIA protocol selector | must be 9 or 11; if anything else, repair to 11 before writing | [GC] |

### 4.1 Key Lighting effects (vendor VIA definition names)

0 Off · 1 Wave · 2 Colour Cloud · 3 Vortex · 4 Mix Colour · 5 Breathe · 6 Light (solid) · 7 Slowly Off · 8 Stone · 9 Laser · 10 Starry · 11 Flowers Open · 12 Traverse · 13 Wave Bar · 14 Meteor · 15 Rain · 16 Scan · 17 Trigger Colour · 18 Centre Spread

### 4.2 Read

Matches the captures exactly (`tests/golden.rs`):

```
01
03 ×9 (4 zero bytes at 0,4,…,32), 03 (1 zero byte at 36)
02
05 (1 zero byte at 0)       → reply ignored
05 ×12 (pos 0..44)          → 48 bytes
05 ×4  (pos 48..60, 1 s timeout each) → bytes 48-63; a timeout means a 48-byte block (V0104)
```

### 4.3 Write (always the whole block)

```
01
06 pos 0,  56 bytes
06 pos 56, 8 bytes          (only when the block is 64 bytes)
02
```

The firmware starts a fresh, erased flash slot at each write, so any byte not written becomes `0xFF` [GC]. Writing 48 of 64 bytes breaks the knob in VIA.

## 5. Screen Upload

| Fact | Evidence |
|---|---|
| 240×135, RGB565, **high byte first** | [cap][GC]; a C spec saying little-endian is contradicted by every working uploader |
| Each Frame padded to 65 536 bytes (64 800 used) | reference.py, [GC] |
| Stream = Slot 1 frames, then Slot 2 frames; byte position = offset into that stream | reference.py, [GC] |
| **App cap: 86 Frames in total** (seen working on the owner's Keyboard; gmk87-mods saw 90 on V0109) | ADR 0003 |
| Upload replaces **both** Slots; images can't be read back | [cap][GC] |
| About 5.2 s for 2 Frames (2 341 packets) | [cap] |
| Cable only ("Only the wired mode upload is supported!") | [exe] `lan_en.xml` |
| **Confirmed on V0112** (Gate D, 2026-12-06): layout, byte order and Slot switching; 86 Frames across both Slots | owner's Keyboard |
| `0x23` Start Upload replies only after the flash erase: **~30 s for 84–86 Frames** (the app waits up to 120 s; the reference uploader 50 s) | owner's Keyboard |

Sequence, exactly as the vendor app sends it in the captures [cap] (`tests/golden.rs`). The extra leading `01` is the vendor app's own; there is **no** `01` after `23`. GMK87Control and reference.py send one there, and our earlier reading of the exe's call order suggested it, but the capture is the stronger evidence:

```
01
01, 06…, 02        write Settings Block (new frame counts, frame delay, Screen Source)   §4.3
23
21 × N             56 bytes each, pos += 56 (last packet shorter)
02
```

The vendor app leaves stale bytes after the payload in short packets, and its checksum covers them. The firmware evidently ignores bytes past the stated length, so we zero-pad.

Clock sync = read the block, set bytes 35–41 from local time, write the block.

## 6. VIA Channel

32-byte reports; write `[0x00 report ID][command…]`, and the reply echoes the command in byte 0. Unknown commands get the reply `01 ?? 09`, which is treated as "not supported" [GC].

| Cmd | Use | Notes |
|---|---|---|
| `0x01` | Get protocol version | 9 or 11 |
| `0x11` | Get layer count | 4 |
| `0x12` | Read keymap buffer (offset hi, lo, size ≤28) | matrix **8 rows × 15 cols**, 2 bytes per key, big-endian |
| `0x05` | Set one keycode (layer, row, col, hi, lo) | persists immediately; **confirmed on V0112 at Gate E** (survives unplugging) |
| `0x08` / `0x07` / `0x09` | Custom value get / set / save | V0112 lighting: channel 3; ids 1 brightness, 2 effect, 3 speed, 4 hue+sat |

**Never sent:** `0x0B` bootloader jump, `0x0A` EEPROM reset, `0x13` set keymap buffer (on V0112 it acts as a single-key write [GC]), `0x06` clear-all.

**Keycode quirks [GC]:**
- **The Fn key is `0x5F10` on both lines.** On V0112, `MO(1)` (`0x5221`) does **not** work as Fn.
- **Keymap backups record the VIA protocol** and are refused across numberings.

## 7. Observed on the owner's Keyboard (Gate A, 2026-12-06)

- VIA `0x01` reported **255** while Settings Block byte `0x31` was `0xFF` (bytes 48–63 all `0xFF`): the firmware reports the selector as its VIA protocol. The app treats V0112 + 255 as "damaged selector": writes are allowed because a full 64-byte write repairs it.
- Slot frame counts 30 + 56 = **86 Frames** were stored and working, so the 36-Frame cap is conservative.
- The clock bytes read back are the time of the last write, not live time.
- VIA channel 3 reads back the same effect (18), brightness (9) and speed (2) as the Settings Block: **one lighting store, two views**. VIA's hue byte (39) equals block offset 9, so offset 9 is the VIA hue; VIA saturation read 255.

- **Keymap (read 2026-12-06, `research/keymap-original-2026-12-06.json`):** 4 Layers. The Fn key (5,10) holds **`MO(1)` (`0x5221`)** and works, unlike GMK87Control's V0112, so both `0x5221` and `0x5F10` count as Fn. **Fn+Space (Layer 1, 5,8) holds the bootloader key `0x7C00`**: the app locks that position and never writes `0x7C00`. The knob turns are (7,0) Volume Down and (7,1) Volume Up; the press is (0,14) Mute. Layer 1 uses the QMK RGB keys (`0x7820`–`0x782A`) and vendor keys `0x7F00`–`0x7F0A` for lighting, connection mode and Screen. Layers 2 and 3 are copies of Layer 0 that no key switches to.
- Reactive Effects (respond to typing), confirmed by the owner: 7 Slowly Off, 8 Stone, 9 Laser, 17 Trigger Colour, 18 Centre Spread.

- **Vendor keys (V0112, `0x7F00`+index)**, from the vendor wired V2 VIA JSON `customKeycodes` (research/bluetooth-and-firmware-findings.md §9): 2.4G MODE, Bluetooth 1–3, LOCK WIN KEY, LED LOGO MODE, LED LOGO COLOUR, OLED SET DOWN, KEY SCAN DELAY, OLED POWER SET, **VIA V2 V3 (`0x7F0A`)**. The last switches the VIA protocol the firmware reports (and with it all keycode numbering); the owner's Fn layer has it at (4,13). The app never writes `0x7F0A` and locks that position (2026-12-19).

## 7b. Wireless (owner's Keyboard, 2026-12-06, enumeration only)

- The **Receiver** (`0x5088`, "Telink" / "Wireless Gaming Keyboard", bcd `0x0101`) exposes the same set as the cable: keyboard/mouse/consumer, **VIA `0xFF60`/`0x61` on interface 1**, vendor `0xFF1C`/`0x92` and the updater `0xFFEF` on interface 2. Its product string is not "ZUOYA GMK87", so it is matched by PID.
- **Bluetooth:** paired as "ZUOYA GMK87-1"; not connected while the Keyboard is in 2.4 GHz mode, so not yet enumerated.
- **Gate F (2026-12-06):** one VIA `0x01` through the Receiver → protocol 11 in 27 ms. No phantom keystrokes (owner watched an empty TextEdit window).
- **Gate F2:** VIA layer count + full keymap read through the Receiver (748 ms) **matches the Original read over the cable, key for key**. VIA reads relay to the Keyboard over 2.4 GHz.
- **Gate G:** VIA `0x05` key write through the Receiver (Layer 3 F4 → F13), read back, restored. VIA writes relay too.
- **Gate H read:** VIA channel 3 through the Receiver: brightness 8, effect 6 (Light), speed **255**, hue/sat 39/255. Speed 255 is unexplained (over the cable at Gate A it read 2, matching the block).
- **The lighting values read over the Receiver were wrong:** the Keyboard was showing a rainbow effect while the Receiver reported effect 6, orange. VIA lighting **reads over 2.4 GHz are not trusted**.
- **Gate G2:** Layer 0 Menu → A through the Receiver; the owner pressed Menu and typed "a". Restored. **Wireless key writes reach the Keyboard** (this also confirms Gates F2/G were not the Receiver answering itself, at least for the keymap).
- **Gate H:** VIA channel 3 effect = 1 + save through the Receiver; the owner saw the Keyboard switch to Wave. **Wireless lighting writes reach the Keyboard.**
- No phantom keystrokes at any VIA gate.
- **Gate I1 (2026-12-07):** opening the Receiver's vendor `0xFF1C` on macOS failed with `(0xE00002E2) not permitted`. On the Receiver it sits on interface 2 with the keyboard, mouse and consumer collections, so macOS requires Input Monitoring. Nothing was sent. Decision: the app uses VIA only over 2.4 GHz (ADR 0003). Windows untested.
- **Gate J (2026-12-07):** VIA channel 3 writes + save through the Receiver, checked by eye:
  - **Brightness** 0/9 toggles: the keys went dark and bright. Works.
  - **Speed** 9 → 0 on Wave: slow to fast. Works.
  - **Colour** (hue/sat) red, green, blue: no visible change, because the Keyboard's rainbow flag (block offset 5) was on. **Saturation 0 (white) turned the rainbow Wave solid white**, so the colour write reaches the Keyboard and saturation applies even under rainbow; hue is hidden while rainbow is on. Rainbow itself can only be turned off over the cable.
- **Gate L (2026-12-19, cable):** effect Light, rainbow off, white (set in the app over the cable), then VIA colour hue 0 / sat 255 and hue 171 / sat 255 through the cable's VIA interface: the owner saw red, then blue. **VIA hue works on the GMK87 V0112**, so it does not share the Crush 80's stock hue bug, and the wireless colour picker is kept. At Gate J, rainbow was what hid the hue.

## 7c. Bluetooth (owner's Keyboard, 2026-12-19, enumeration only)

- On Bluetooth 1 the Keyboard is a **Bluetooth LE** HID device with **other IDs**: VID `0x245A`, PID `0x8276`, bcd `0x0001`, product "ZUOYA GMK87-1", empty manufacturer.
- Collections: keyboard (`0x01`/`0x06`), consumer (`0x0C`/`0x01`), system control (`0x01`/`0x80`), mouse (`0x01`/`0x02`), pointer (`0x01`/`0x01`) and an unknown vendor page **`0xFF01`/`0x01`**.
- **No VIA (`0xFF60`) and no vendor channel (`0xFF1C`).** `0xFF01` belongs to the same device as the keyboard, so macOS would require Input Monitoring to open it, and its protocol is unknown. Nothing published (gmk87-mods, gmk87-node, GMK87Control) documents control over Bluetooth; gmk87-node states Bluetooth does not work for configuration.
- macOS lists two pairings named "ZUOYA GMK87-1" with addresses `D1:01:…` and `D1:02:…`; whether the name number always equals the Bluetooth slot is unconfirmed.
- The app recognises it, shows the number from the name, and opens nothing.
- **Gate K (2026-12-19, GATT discovery only; nothing read, written or subscribed):** CoreBluetooth sees three services: Device Information `0x180A` (PnP ID), Battery `0x180F` (Battery Level: read, notify) and the **Telink OTA service** `00010203-0405-0607-0809-0A0B0C0D1912` (characteristic `…0D2B12` read/write-without-response, and `6971656B-676E-6179-6971-656B676E6179` read, ASCII "iqekgnay…"). The HID service `0x1812` is hidden from apps by macOS. **No custom configuration service.** The OTA service is firmware update: never touched (ADR 0003). macOS's `ioreg` does not report this keyboard's battery.

- **Sibling firmware (Crush 80, static analysis, research/crush80-firmware-bluetooth.md):** `0xFF01` is one 4-byte Feature report (ID 5) whose value no code reads and whose GATT entry has no write callback. **Bluetooth is not a configuration channel on this firmware family.** The app treats Bluetooth as detect-only.

## 8. Open points (resolved during the build, with approval)

1. ~~First Upload on V0112.~~ Confirmed at Gate D.
2. ~~Speed range.~~ Resolved: 0–9.
5. ~~Byte 30.~~ Tested by the owner at 0–9 in every Logo Bar mode: no visible effect. Left at its stored value (default 2) and not exposed.
3. ~~Which lighting path takes priority on V0112.~~ Resolved: one store; Settings Block writes apply live (Gate C).
4. **Logo Bar mode names** for modes 0–2.
