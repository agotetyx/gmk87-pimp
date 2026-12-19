# Device safety rules

The app only ever talks to a device whose USB product string is "ZUOYA GMK87" (VID/PID `0x320F:0x5055` is shared by other brands' boards), only on the vendor (`0xFF1C`) and VIA (`0xFF60`) interfaces. Over the 2.4 GHz Receiver it opens **only the VIA interface**: on the Receiver the vendor collection shares a USB interface with the keyboard and mouse, which macOS opens only with Input Monitoring (Gate I1), a permission the app will not ask friends for. It never opens the firmware-update interface (`0xFFEF`) or the Bluetooth Telink OTA service (`00010203-0405-0607-0809-0a0b0c0d1912`), not even to read, and never sends vendor commands `0x22` (Boot Animation) or `0x24` (Clock Face Assets), because their effects cannot be read back or undone. Every vendor command goes through an allow-list, the Settings Block is always read and written back as all 64 bytes, and VIA's bulk keymap write (`0x13`) is not used on V0112, where it acts as a single-key write.

## Consequences

- Writes are allowed only on firmware versions we support (V0112, and V0104-line behaviour); other versions are read-only.
- Slots are capped at 86 Frames in total, the most seen working on the owner's Keyboard (30 + 56, 2026-12-06). Raised from 36.
- Logo Bar mode 4 is never written: it makes the whole Keyboard blink one colour.
- Over 2.4 GHz the app sends VIA commands only (keymap, effect, brightness, speed, colour). VIA lighting reads over the Receiver are not trusted and not used.
- The first use of any write path on a real Keyboard needs the owner's explicit approval.
