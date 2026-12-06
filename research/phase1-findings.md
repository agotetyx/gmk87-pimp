# GMK87 — Phase 1 research findings

Date: 2026-12-05. Target: Zuoya GMK87 (wired VID `0x320F` / PID `0x5055`; 2.4 GHz receiver PID `0x5088`).

Labels: **CONFIRMED** = seen directly in the vendor binary or on the live device (evidence given).
**PRIOR ART** = documented by others' USB captures, not yet seen by us. **INFERRED** = our reasoning, unverified.

## Sources

| Source | What it is |
|---|---|
| `Image Custom Tool 0703.exe` (sha256 `0bd80015…d82fc2`) | NSIS installer, not the app. Unpacked with 7-Zip (no execution) → `app.7z` → `Image Custom Tool.exe` (PE32, MFC + DuiLib, 3.9 MB), OpenCV DLLs, `DefaultData/*.json`, `Skin/*.xml`. |
| `via-releases/` (local clone) | WestBerryVIA/via-releases: **only a README and a CI workflow** that builds VIA from a secret repo. No protocol source. Upstream VIA (`the-via/app`) was cloned to scratch for the protocol review instead. |
| github.com/codedgar/gmk87-node | Open-source Node/Electron GMK87 configurator for macOS/Linux/Windows; includes pcapng captures of the official app. |
| github.com/ikkentim/gmk87-usb-reverse | Original capture-based reverse engineering (C#) + `sniffed-reports.txt`. |
| `reference.py` (in gmk87-node, © Jochen Eisinger) | Python pyusb tool: image upload, time sync, reset. |
| Live device, read-only (`ioreg`, `system_profiler`) | HID interface enumeration. Nothing was sent to the keyboard. |

## 1. USB identity and interfaces

| Finding | Status | Evidence |
|---|---|---|
| Wired: VID `0x320F`, PID `0x5055`, product "ZUOYA GMK87", mfr "RDR" | CONFIRMED | `system_profiler` on this Mac; exe static init `0x4023ac`/`0x4023b6` |
| Receiver: PID `0x5088`, product "Wireless Gaming Keyboard", mfr "Telink" | CONFIRMED | `system_profiler` (earlier); exe device table `0x714720` |
| Vendor control interface: usage page `0xFF1C`, usage `0x92`, 64-byte output, 8-byte input | CONFIRMED | live `ioreg` (MaxOut 64, MaxIn 8); exe device table entries `0x7144be`=`0xFF1C`, `0x7144c0`=`0x92` |
| The receiver also exposes `0xFF1C`/`0x92` | CONFIRMED (in exe table) | exe entry for PID `0x5088` has `0xFF1C`/`0x92` |
| Screen upload is **wired only** | CONFIRMED (app's own rule) | `Skin/lan_en.xml`: "Only the wired mode upload is supported!" |
| Lighting/clock config may work over the receiver | INFERRED | the receiver is listed with the same vendor interface; not tested |
| **VIA raw-HID interface present**: usage page `0xFF60`, usage `0x61`, 32-byte in/out | CONFIRMED | live `ioreg` |
| Boot keyboard + NKRO keyboard interfaces (usage page 1 / usage 6) | CONFIRMED | live `ioreg` |
| The config interface is USB interface #3 | PRIOR ART | `reference.py` claims interface 3; gmk87-node opens `interface === 3`. The exe table stores the value `3` next to VID/PID (INFERRED to be the interface number) |
| Two other VIDs/PIDs in the table (`0x320F:0x221C`, `0x221D`, `0x1004`, `0x0C76:0x1630`) | CONFIRMED present | other Eevision devices (mouse, mousepad, headset), not relevant |

## 2. Packet format (vendor interface)

64-byte output report, little-endian:

```
byte 0     report ID = 0x04
byte 1-2   checksum  = sum(bytes[3..63]) & 0xFFFF, LSB first
byte 3     command
byte 4     payload length (≤ 0x38 = 56)
byte 5-7   offset/position (24-bit LE; the exe writes bytes 5-6 and zeroes 7 in the 0x12 path)
byte 8-63  payload
```

| Finding | Status | Evidence |
|---|---|---|
| Report ID 0x04, cmd at [3], len at [4], offset at [5..6], data at [8] | CONFIRMED | `fcn.00480930` @ `0x480975` (`buf[0]=4`), `0x480982` (`buf[3]=0x12`), `0x480a2e` (`buf[4]=len`), `0x480a49`/`0x480a5e` (offset LSB/MSB), copy to `buf+8` @ `0x480a80` |
| Checksum = 16-bit sum of bytes 3..63, LSB in [1], MSB in [2] | CONFIRMED | loop `0x480a88`–`0x480acd` (i=3..0x3F), stores @ `0x480add`, `0x480af1` |
| Chunk size per packet comes from a device field (`this+0x658`) | CONFIRMED (field) / PRIOR ART (value 56) | `0x4809c2`; gmk87-node `BYTES_PER_FRAME = 0x38` |
| Each packet is written, then one reply read, 1000 ms timeouts | CONFIRMED | `fcn.0047e7c0` → `WriteFile` wrapper `fcn.004cc600` (overlapped, `0x3E8`), then read `fcn.004cc540` |
| Reply byte 7 = `0xFF` → error (-102), `0xFE` → error (-103) | CONFIRMED | `0x480ba1`, `0x480bc0` |
| Reply echoes bytes 0-3; reply data starts at byte 4 | PRIOR ART | `reference.py` `send_command`; gmk87-node notes macOS may alter bytes 0-2, so match on byte 3 only |

## 3. Command set

Each command has its own wrapper in the exe (`0x47e910`–`0x481760`). Meanings come from call order + prior art.

| Cmd | Wrapper | Meaning | Status |
|---|---|---|---|
| `0x01` | `fcn.0047e910` | Begin transaction / INIT | CONFIRMED used first in every sequence; meaning PRIOR ART |
| `0x02` | `fcn.0047eb20` | Commit / end transaction | CONFIRMED used last; meaning PRIOR ART |
| `0x03` | `fcn.0047ef50`, `fcn.0047f210` | Staging step before config read (prior art sends zeros at offsets 0..36) | PRIOR ART; purpose unknown |
| `0x05` | `fcn.00480e70`, `fcn.00481090` | Read config chunk (4 bytes at offset) | PRIOR ART; two read variants CONFIRMED to exist |
| `0x06` | `fcn.00480bf0` | Write 48-byte config block (lighting + display + clock) | CONFIRMED sequence `0x01 → 0x06 → 0x02` in `CEevisionKeyboardDevice` vfunc 660 (`0x49e332/57/6a`) |
| `0x21` | `fcn.004801d0` | Image frame data chunk | CONFIRMED in upload path `fcn.004ac310` |
| `0x23` | `fcn.00480480` | Start image upload session (**wipes stored images**) | Call sites of `0x23`, `0x01`, `0x21`, `0x02` exist in `fcn.004ac310`. **Correction:** the captured wire order is `01, 01 06 02, 23, 21…, 02` (no `01` after `23`); see protocol.md §5. Wipe behaviour PRIOR ART |
| `0xAA` | `fcn.00481510` | No payload; returns OK unless reply byte 7 is `0xFF`/`0xFE`, so a status/ready ping | INFERRED; never seen in prior-art captures |
| `0x07 0x09 0x0B 0x12 0x15 0x17 0x1A 0x1B 0x1C` | various | Keyboard key/macro/mode functions and mouse paths of the shared Eevision code base | UNKNOWN; not needed if key layout goes through VIA |

**Firmware/bootloader:** no firmware, IAP, bootloader, DFU or flash strings in the exe (ASCII + UTF-16 search). Status: INFERRED that this tool has no keyboard firmware updater. We still never send any opcode outside the allow-list `{0x01, 0x02, 0x03, 0x05, 0x06, 0x21, 0x23}` without your approval.

## 4. Config block (cmd 0x06, 48 bytes, offsets into the 64-byte packet)

All PRIOR ART (gmk87-node `buildLightingFrame`, ikkentim notes), consistent with `reference.py`'s payload-relative offsets (+8).

| Packet byte | Field |
|---|---|
| 9 | Underglow effect 0-18 (0 off, 1 dimming wave … 0x12 slow rainbow from centre) |
| 10 | Brightness 0-9 |
| 11 | Speed 0-9 (0 fast) |
| 12 | Direction (0 L→R, 1 R→L) |
| 13 | Rainbow on/off |
| 14-16 | R, G, B |
| 29 | Windows-key lock |
| 36 | "Big LED" mode 0-4 |
| 37 | Big LED saturation 0-9 |
| 39 | Big LED rainbow |
| 40 | Big LED colour preset 0-8 |
| 41 | Screen shows: 0 clock, 1 image slot 1, 2 image slot 2 |
| 42 | Slot 1 frame count |
| 43-49 | Clock: sec, min, hour, weekday, day, month, year-2000, as BCD |
| 51-52 | Frame delay ms LE (min 60) |
| 54 | Slot 2 frame count |

Open questions: the weekday convention (gmk87-node uses Sunday=0, `reference.py` uses Monday=1..Sunday=7), and whether bytes 17-28 / 30-35 hold per-key or other state. We will read-modify-write the whole block (read via `0x03`/`0x05`) rather than build it from zeros.

## 5. Screen

| Finding | Status | Evidence |
|---|---|---|
| 240×135 px | CONFIRMED pixel count / PRIOR ART dimensions | `DefaultData/e_ScreenCustom1_0.json` has 32 400 pixels; `reference.py` 240×135 |
| RGB565 big-endian, each frame padded to 0x8000-byte boundary (64 800 → 65 536 B) | PRIOR ART | `reference.py encode_frame` |
| Two image slots, frames of slot 1 then slot 2 in one stream | PRIOR ART | `reference.py upload_frames` |
| GIFs up to 36 frames | PRIOR ART (docs) | gmk87-node docs |
| Upload = `0x01`, settings write, `0x23`, `0x21` × N (56-byte chunks, offset = byte position), `0x02` | CONFIRMED by capture golden test (corrected) | see protocol.md §5 |
| Clock sync = read config, patch bytes 43-49, write `0x01 0x06 0x02` | PRIOR ART | `reference.py set_datetime`; `timeSync.pcapng` |

## 6. VIA

- The keyboard exposes the standard VIA raw-HID interface (`0xFF60`/`0x61`, 32-byte reports) — CONFIRMED live. So keymaps, layers, macros and encoders should work through the standard VIA protocol (commands `0x01` get protocol version … `0x13` set keymap buffer, `0x0B` = bootloader jump, which we must never send).
- No GMK87 definition is in `the-via/keyboards` (GitHub code search, INFERRED from no hits). VIA needs a JSON definition matching `0x320F:0x5055`; Zuoya hands it out on request / via a MediaFire link in its manual.
- VIA has no protocol for the screen, clock or this lighting; those are vendor-only (`0xFF1C`).

## 7. WestBerryVIA/via-releases

| Release | Date | Useful? |
|---|---|---|
| v3.0.0 | 2023-03-10 | Usable for keymap on macOS: mac `.dmg` is an Electron wrapper around usevia.app; the tag and notes mirror upstream `the-via/releases` v3.0.0 |
| v2.2.0 | 2023-03-03 | Same wrapper; no reason to prefer it over v3.0.0 |
| v2.1.0, v2.0.5 | 2022-2023 | Older wrappers; superseded |
| 1.3.1 | 2022-08 | Windows-only, old standalone VIA, no Mac build |

The repo has no protocol code (only a workflow building a private repo). WestBerry makes the WB32 MCU family, so "WestBerryVIA" is likely the MCU vendor's VIA build (INFERRED). For the goal, **none is required**: usevia.app in Chrome/Edge uses WebHID on macOS. Use v3.0.0 only if you want an offline desktop wrapper. None of these touch the screen or lighting.

## 8. Corrections after the deep-research report (2026-12-05)

See `GMK87 hardware and firmware.md`. Changes to the sections above:

- **MCU:** Telink TLSR9/B91 RISC-V SoC (USB + BLE + 2.4 GHz on one chip), not WestBerry WB32. The §7 WestBerry inference is withdrawn. Source: third-party RE of stock V0109 (velislavr/gmk87-mods) and sister board Rainy 75 Pro (TLSR9511). Not yet seen on our unit.
- **IDs are platform-wide:** `0x320F:0x5055/0x5088` are shared by several Evision-platform boards from other brands. Match the Keyboard by product string `ZUOYA GMK87`, not VID/PID alone.
- **Third vendor interface CONFIRMED on our unit:** usage page `0xFFEF` (on the media/mouse interface) is the firmware-update (OTA) channel. Our app must never open it. Live `ioreg` (read-only) shows usages `0xFFEF/0x00`, `0xFF1C/0x92`, `0xFF60/0x61`.
- **Firmware version CONFIRMED** bcdDevice `0x0112` → most likely firmware line V0112 (INFERRED). gmk87-mods offsets are V0109-only.
- **Config block:** report claims V0112 needs the full 64-byte block written; a 48-byte write leaves byte `0x31` at `0xFF` and disables the knob in VIA (source: SrilalS/GMK87Control README). PRIOR ART, to verify before any write.
- **Do-not-send list grows:** command `0x24` (overwrites clock assets in screen flash, no undo; not used by the official Image Custom Tool per our scan), anything on `0xFFEF`, and any vendor command through the 2.4 GHz Receiver (reported to cause phantom keystrokes).
- **Screen flash:** separate 8 MB SPI flash, cannot be read back over USB. Clock face art lives at `0x000000–0x03FFFF`.
