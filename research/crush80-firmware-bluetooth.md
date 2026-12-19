# Crush 80 stock firmware: what Bluetooth `0xFF01` does (2026-12-19)

Static analysis only; nothing was run or flashed and nothing was sent to any keyboard.

**Target:** Wobkey/RDR Crush 80 stock `firmware.bin` (121,332 bytes, sha256 `f8042ea15d9edaa1ce66fb898ac3cb0e1e5626fc96399d16e5ea42c45f72bd66`), from `github.com/Desz01ate/Wobkey_Crush_80_Patched_Firmware` `firmware/sources/`. Sibling of the GMK87: same maker "RDR", same wired IDs `320F:5055`, VIA protocol 11, Telink TLSR9 RISC-V (Andes V5). **Not the GMK87's own firmware**, so everything below is evidence by analogy.

**Tools:** Python byte scans; Ghidra 12.2 headless, language `RISCV:LE:32:AndeStar_v5`, image at `0x20000000`, DLM RAM block at `0x80000`, `gp = 0x80800` (from the entry's `auipc gp` + `addi`), forced linear disassembly of `0x20000030–0x2001B000` (105 KB of instructions). REA's raw-image loader has no RISC-V option, so Ghidra was driven directly.

## Findings

1. **The Bluetooth HID report map** is at file offset `0x1C954` (252 bytes, referenced by the GATT table entry at `0x1C7E4`). Reports: 1 keyboard, 2 consumer, 3 system control, 4 mouse, 6 NKRO bitmap (120 keys), and **5 = usage page `0xFF01`, usage 5, four bytes, Feature (Data, Var)**. Nothing else is in the `0xFF01` collection. This matches the GMK87's Bluetooth enumeration (protocol.md §7c). (CONFIRMED in this image.)
2. **The GATT table** (24-byte Telink `attribute_t` entries, `0x1C364–0x1C85B`): Battery service, Telink OTA service (with the "iqekgnay" characteristic, an 8-byte read-only value), and the HID service. The 4-byte report characteristic (value handle `0x3B`, properties read/write/notify) stores its value at RAM `0x80A9C` with **no write callback**. Only the CCCD entries (`0x20008F94`, notification enable) and the OTA characteristic (`0x20016414`) have write callbacks. (CONFIRMED.)
3. **No code references the feature report's value (`0x80A9C`–`0x80A9F`) or its Report Reference (`0x80944`)**, while the surrounding variables at `0x80A00`–`0x80B00` have dense references. A Bluetooth host writing report 5 therefore only stores 4 bytes that nothing reads. (INFERRED, strong: a handler keyed on ATT handle `0x3B` elsewhere can't be completely ruled out.)
4. **Conclusion:** on this firmware family, `0xFF01` is a placeholder feature report, not a configuration channel. **Bluetooth offers no way to change lighting, keymap or the screen.** Nothing on Bluetooth is worth testing on the GMK87; its only other services are standard Battery and the forbidden OTA service.

## Related: VIA colour (hue) on this firmware family

The Crush 80 project documents a stock bug: the VIA colour handler (`0xDA20` in that image) stores the hue byte but doesn't convert it to RGB, so **hue set over VIA has no visible effect** (their patch fixes it). The GMK87 showed the same symptom at Gate J, which we attributed to rainbow being on. If the GMK87 shares the bug, the wireless colour picker can't change the hue. Settle it on the owner's keyboard with one gate: rainbow off over the cable, then a VIA hue change.

**Settled at Gate L (2026-12-19):** the GMK87 V0112 shows VIA hue correctly (red, then blue, with rainbow off). It does not have the Crush 80 bug.
