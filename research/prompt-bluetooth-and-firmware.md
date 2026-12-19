Research question: can the Zuoya GMK87 keyboard be configured over Bluetooth, and where can its stock firmware be obtained for static analysis?

Context (facts already established — do not re-research these):
- Zuoya GMK87: 87-key keyboard with a small screen and a knob. It connects three ways: USB cable (VID 0x320F, PID 0x5055, "ZUOYA GMK87", manufacturer "RDR"), a 2.4 GHz receiver (VID 0x320F, PID 0x5088, "Wireless Gaming Keyboard", manufacturer "Telink"), and Bluetooth LE with 3 slots (VID 0x245A, PID 0x8276, name "ZUOYA GMK87-1/-2/-3").
- The chip is almost certainly a Telink TLSR9 / B91-family RISC-V SoC (gmk87-mods RESEARCH.md; the sister board Wobkey Rainy 75 Pro uses a TLSR9511).
- Over the cable and receiver the keyboard exposes VIA raw HID (usage page 0xFF60) and a vendor config channel (0xFF1C, 64-byte reports, report ID 4). The owner's firmware is V0112, VIA protocol 11.
- Over Bluetooth it exposes only keyboard, consumer, system control, mouse and one undocumented vendor HID collection: usage page 0xFF01, usage 0x01. No 0xFF60, no 0xFF1C.
- Known projects that do NOT do Bluetooth: velislavr/gmk87-mods, codedgar/gmk87-node (says Bluetooth won't work), SrilalS/GMK87Control, ikkentim/gmk87-usb-reverse.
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

Output: a Markdown report with one section per numbered item. For each finding give the URL, what it shows, and a label: CONFIRMED (seen directly in a file, code or capture), REPORTED (someone says so without evidence), or INFERRED (your reasoning). List dead ends separately so they aren't searched again. Do not download or run any executable. Save the report as `research/bluetooth-and-firmware-findings.md`.
