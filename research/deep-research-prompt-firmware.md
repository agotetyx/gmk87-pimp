# Research brief: Zuoya GMK87 hardware and firmware, for a custom firmware port

## Goal
I want to write and load my own firmware onto a Zuoya GMK87 mechanical keyboard. I want full control of its 240×135 colour screen, RGB lighting and keys, including drawing my own clock faces and widgets on the keyboard itself. Before anyone opens the keyboard or flashes anything, I need a complete, sourced picture of its hardware and its stock firmware. Research only: do not suggest flashing steps without a documented recovery path.

## What we already know (from our own analysis; do not re-derive, but flag anything that contradicts it)
- Wired USB ID: VID `0x320F`, PID `0x5055`. USB product string "ZUOYA GMK87", manufacturer string "RDR", bcdDevice `0x0112`, Full Speed (12 Mb/s).
- 2.4 GHz receiver: VID `0x320F`, PID `0x5088`, product "Wireless Gaming Keyboard", manufacturer "Telink" (so the receiver uses a Telink RF chip).
- The keyboard is tri-mode: USB-C wired, 2.4 GHz, Bluetooth. It has a 3000 mAh battery, a 240×135 TFT screen and per-key RGB.
- HID interfaces exposed when wired: boot keyboard, NKRO keyboard, a **VIA raw-HID interface (usage page `0xFF60`, usage `0x61`, 32-byte reports)**, and a vendor interface (usage page `0xFF1C`, usage `0x92`, 64-byte output) used for lighting, screen and clock.
- The VIA interface suggests the firmware is QMK-derived or a VIA-compatible clone, but no GMK87 definition is in `the-via/keyboards`, and no firmware source has been published that we know of.
- The vendor Windows app ("Image Custom Tool", July 2023) is built on an "Eevision" code base (C++ classes `CEevisionKeyboardDevice`, `CEevisionUSBDevice`), and VID `0x320F` belongs to that ecosystem (other `0x320F` devices: `0x221C`, `0x221D`, `0x1004`, `0x502A` Womier K87, `0x505D`). The app contains no firmware-update code.
- A similar-looking release repo exists: github.com/WestBerryVIA/via-releases. WestBerry makes the WB32 MCU family. This is only a hint that the MCU *might* be a WestBerry WB32; it is unverified.
- Open-source host tools exist: github.com/codedgar/gmk87-node and github.com/ikkentim/gmk87-usb-reverse (protocol only, no firmware info so far).

## Questions to answer
For each answer, label it **Confirmed** (cite a primary source: a photo, a datasheet, a filing, source code, a firmware file) or **Inferred** (say why), and give the URL.

### 1. Main MCU
1. What is the main microcontroller (exact part number and package)? Look for PCB photos, teardowns, reviews, and chip markings.
2. Its core, flash/RAM size, max clock, USB peripheral, and datasheet/reference manual links.
3. Does it have a built-in ROM USB bootloader (DFU/ISP)? How is it entered (BOOT pin, key held at plug-in, a VIA "bootloader jump")? What USB VID:PID does it show in bootloader mode?
4. Is read-out protection usually enabled on this vendor's boards? Is there a known way to dump the flash?
5. Debug interface (SWD/JTAG/other): which pins, and are test pads exposed on the GMK87 PCB?

### 2. Other chips and wiring
6. Wireless: which chip handles Bluetooth and 2.4 GHz on the keyboard side (Telink TLSR-series? Beken? Nordic?)? Is it a separate module talking to the MCU over UART/SPI? What protocol do they use between them, if documented anywhere for this or sister boards?
7. Screen: the TFT panel and its driver IC (e.g. ST7789-class), interface (SPI/8080), resolution, and colour format. Is there external SPI flash for images/fonts (part number, size)?
8. RGB LEDs: LED type (WS2812-style addressable vs. matrix driver IC such as IS31FL3733/AW20216), count, and which MCU pins drive them.
9. Battery charging and fuel-gauge ICs; real-time clock (separate RTC chip, or the MCU's RTC with backup battery?).
10. Key matrix: rows × columns, diodes, hot-swap sockets, rotary encoder/knob, and any volume/temperature sensor (the stock screen shows temperature and volume).
11. Any PCB revisions or sister boards with the same PCB (e.g. ZUOYA GMK104, GMK67, Skyloong/Womier/other rebrands of the same Eevision-family design).

### 3. Stock firmware
12. Does Zuoya or a reseller publish firmware update files for the GMK87 (check mkb.gg download center, Zuoya's own site, the manual's MediaFire links, AliExpress store pages, Discord/Reddit posts)? File names, versions, formats (`.bin`, `.hex`, packed inside an updater `.exe`), and download links.
13. Is the firmware QMK-based? Any GPL source release, or requests for one? Any QMK/VIA keyboard definitions (JSON) for `0x320F:0x5055`?
14. Any community custom firmware, QMK port, or ongoing reverse-engineering effort for this board or a board with the same MCU and PCB?

### 4. Regulatory filings (very likely to have internal photos)
15. FCC ID (and/or other certification IDs) for the GMK87 keyboard and its receiver. Link the FCC "internal photos" and "external photos" exhibits on fccid.io or fcc.gov, and describe what chips are readable in them.

### 5. Feasibility of a custom firmware
16. If the MCU is supported by QMK (or ChibiOS / Zephyr / Rust embassy), what exists already: USB HID, RGB, an SPI TFT driver (QMK Quantum Painter), wireless?
17. What is the realistic minimum to get a working keyboard with screen over USB only (ignoring wireless at first)?
18. What are the main bricking risks and the safest recovery path (ROM bootloader that can't be overwritten? SWD reflash?), and what hardware is needed (e.g. ST-Link/CMSIS-DAP clone, a USB-to-UART adapter)?

## Sources to prioritise
FCC ID filings; teardown videos and photos (YouTube, Reddit r/MechanicalKeyboards, r/BudgetKeebs, r/olkb, Bilibili, Chinese forums); vendor download pages; GitHub/GitLab (QMK forks, `qmk_firmware` PRs and issues mentioning `0x320F`, OpenRGB issues for `320F` devices); MCU datasheets; Discord/forum threads on Zuoya, Womier and other Eevision-family boards.

## Output format
1. **Summary table** with one row per question, the answer, Confirmed/Inferred, and source links.
2. **Hardware block diagram** (text) of MCU ↔ screen ↔ flash ↔ LEDs ↔ wireless chip ↔ battery/RTC.
3. **Firmware availability** section: where to get stock firmware, its format, and whether it can be analysed statically.
4. **Recommended next physical steps** for me: exactly what to photograph or measure on the PCB, and what to avoid (battery handling, ESD, warranty).
5. **Feasibility verdict** for a custom firmware, with the biggest unknowns ranked.
6. **Open questions** that only opening the keyboard can answer.

Do not present any guess as fact. If two sources disagree, show both.
