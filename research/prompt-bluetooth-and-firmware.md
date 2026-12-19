Research question: can the Zuoya GMK87 keyboard be configured over Bluetooth, and where can its stock firmware be obtained for static analysis?

Context (facts already established — do not re-research these):
- Zuoya GMK87: 87-key keyboard with a small screen and a knob. It connects three ways: USB cable (VID 0x320F, PID 0x5055, "ZUOYA GMK87", manufacturer "RDR"), a 2.4 GHz receiver (VID 0x320F, PID 0x5088, "Wireless Gaming Keyboard", manufacturer "Telink"), and Bluetooth LE with 3 slots (VID 0x245A, PID 0x8276, name "ZUOYA GMK87-1/-2/-3").
- The chip is almost certainly a Telink TLSR9 / B91-family RISC-V SoC (gmk87-mods RESEARCH.md; the sister board Wobkey Rainy 75 Pro uses a TLSR9511).
- Over the cable and receiver the keyboard exposes VIA raw HID (usage page 0xFF60) and a vendor config channel (0xFF1C, 64-byte reports, report ID 4). The owner's firmware is V0112, VIA protocol 11.
- Over Bluetooth it exposes only keyboard, consumer, system control, mouse and one undocumented vendor HID collection: usage page 0xFF01, usage 0x01. No 0xFF60, no 0xFF1C.
- Known projects that do NOT do Bluetooth: velislavr/gmk87-mods, codedgar/gmk87-node (says Bluetooth won't work), SrilalS/GMK87Control, ikkentim/gmk87-usb-reverse.
- Bluetooth GATT services the keyboard publishes (listed 2026-12-19, nothing read or written): Device Information 0x180A (PnP ID only), Battery 0x180F, and the Telink OTA service 00010203-0405-0607-0809-0a0b0c0d1912 with characteristics …0D2B12 (read, write-without-response) and 6971656b-676e-6179-6971-656b676e6179 (read; ASCII "iqekgnayiqekgnay"). No custom configuration service. macOS hides the HID service 0x1812 from apps.
- A Zuoya updater named `ZUOYA-GMK87-CS3655-V0109-20240622.exe` exists (gmk87-mods' extract_stock.py checks it by hash), but no public download URL is known.

Find, with sources (prefer primary sources: GitHub code and issues, vendor pages, SDK docs, forum posts with files or captures):

1. Firmware files and updaters for the GMK87 (any version, especially V0112 or newer than V0109).
   - Any download link for `ZUOYA-GMK87-CS3655-*.exe` or other GMK87 updaters.
   - Check Zuoya's own site, `zuoya.rdmctmzt.com` (a "Web Driver" listed for the GMK68), mkb.gg, Mecha (mecha.com.my), AliExpress/Amazon seller pages, Reddit r/BudgetMechKeyboards and r/MechanicalKeyboards, Discord or forum shares, and YouTube video descriptions (e.g. MechTech Keyboards' "stuck in Mac mode" fix).
   - Firmware for sister boards that share the 0x320F:0x5055/0x5088 IDs (Wobkey Rainy 75 Pro and others) counts too: say which board each file is for.
2. Any web or desktop configurator for this keyboard family that works over Bluetooth. A WebHID or Web Bluetooth "web driver" (like the rdmctmzt one) would be especially valuable: record its URL and whether it states Bluetooth support.
3. What vendor HID usage page 0xFF01 / usage 0x01 is used for on Telink BLE keyboards: Telink B91/TLSR9 BLE SDK keyboard demos, HID report maps in Telink sample code, other keyboards from the same OEM (manufacturer "RDR" or "Telink").
4. Custom GATT services on Telink keyboards: the Telink OTA service UUID (00010203-0405-0607-0809-0a0b0c0d1912), any Telink "SPP"/data-transfer service UUIDs, and whether keyboards built on the Telink SDK use them for configuration. (We will never use the OTA service; we need its UUID only to recognise and avoid it.)
5. Anyone who has configured lighting, keymap or the screen of a GMK87 or a Rainy 75 Pro over Bluetooth (e.g. scholzri/rainy75-zmk notes on the stock firmware's Bluetooth behaviour).

6. The characteristic 6971656b-676e-6179-6971-656b676e6179 ("iqekgnay" repeated, i.e. "yangkeqi" reversed) inside the Telink OTA service: is it a known Telink SDK or OEM tag, and what does reading it return?

Secondary questions from the rest of the app (answer briefly, same labels; skip any you can't source):

7. Logo Bar mode names for modes 0–2 (Settings Block offset 28; mode 3 = fixed colour, mode 4 blinks the whole keyboard). Any manual, vendor tool string table or VIA JSON naming them.
8. Which of the 19 Key Lighting effects (0 Off, 1 Wave, 2 Colour Cloud, 3 Vortex, 4 Mix Colour, 5 Breathe, 6 Light, 7 Slowly Off, 8 Stone, 9 Laser, 10 Starry, 11 Flowers Open, 12 Traverse, 13 Wave Bar, 14 Meteor, 15 Rain, 16 Scan, 17 Trigger Colour, 18 Centre Spread) use the custom colour, always rainbow, or a fixed palette.
9. The vendor keycodes 0x7F00–0x7F0A on VIA protocol 11 (Fn layer: lighting, 2.4G/BT1–3 connection mode, screen page, Logo Bar): an official list of names and functions, e.g. from the vendor VIA JSON's customKeycodes.
10. Reports of GMK87 VIA or vendor commands through the 2.4 GHz receiver on Windows: do they work, or turn into phantom keystrokes? (On macOS the receiver's vendor 0xFF1C collection shares a USB interface with the keyboard and needs Input Monitoring.)
11. Battery level over 2.4 GHz or the cable: is there a documented vendor or VIA command that reports it?
12. GMK87 firmware versions after V0109 (V0110, V0111, V0112, newer): release notes or changelogs, and what each changed.

Output: a Markdown report with one section per numbered item. For each finding give the URL, what it shows, and a label: CONFIRMED (seen directly in a file, code or capture), REPORTED (someone says so without evidence), or INFERRED (your reasoning). List dead ends separately so they aren't searched again. Do not download or run any executable. Save the report as `research/bluetooth-and-firmware-findings.md`.
