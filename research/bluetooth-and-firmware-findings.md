# GMK87 Bluetooth and stock firmware • 2026-12-19

**INFERRED** Keep stock Bluetooth discovery-only. Neither a working configuration protocol nor a verified public GMK87 updater URL emerged. The strongest comparative leads are Wobkey files for different boards. No executable was obtained or run and no device was accessed. CONFIRMED for a listing means the link or text was visible, without verifying its target bytes.

## 1. Firmware sources

- **CONFIRMED** The [project brief](prompt-bluetooth-and-firmware.md) identifies [gmk87-mods](https://github.com/velislavr/gmk87-mods) as the hash reference for `ZUOYA-GMK87-CS3655-V0109-20240622.exe`. No matching public file located.
- **REPORTED** The [March 2024 BudgetKeebs thread](https://www.reddit.com/r/BudgetKeebs/comments/1br3l6f/zuoya_gmk_firmware_updates_gmk67s_gmk81_gmk87/) advertises files for three models. Its original post predates the June date in that filename. [LinuxTek Canada](https://www.linuxtek.ca/2024/10/20/hardware-adventure-journey-to-a-quiet-mechanical-keyboard/) reports applying an update on Windows associated with mode switching and a restored side LED. Neither identifies a verified version.
- **CONFIRMED** [Wobkey Rainy 75 downloads](https://wiki.wobkey.com/en/products/rainy-75/driver-firmware) lists [Rainy75-CSE057-V0116-20260606.exe](https://drive.wobkey.com/f/OGBtJ/Rainy75-CSE057-V0116-20260606.exe) for RGB Standard / Pro. Lite and DE/UK ISO have separate links. The June 23 release note describes lighting retention after restart.
- **CONFIRMED** The [Crush 80 RGB project inventory](https://github.com/Desz01ate/Wobkey_Crush_80_Patched_Firmware) lists [firmware/](https://github.com/Desz01ate/Wobkey_Crush_80_Patched_Firmware/tree/main/firmware) with stock `firmware.bin`, `code_2M.bin` and `Crush80-RGB-Firmware.exe` alongside explicitly patched images. **INFERRED** Shared IDs alone establish no image compatibility with GMK87.

## 2. Configurators

**CONFIRMED** [Mecha](https://www.mecha.com.my/pages/downloads) and [MKB](https://mkb.gg/pages/download-center) list wired and 2.4 GHz VIA definitions and Image Custom Tool for GMK87. Neither GMK87 entry advertises Bluetooth. The [vendor tool string](phase1-findings.md) restricts screen uploads to wired mode. [Zuoya Web Driver](https://zuoya.rdmctmzt.com/) was inaccessible, leaving model support, browser API and transport unverified.

## 3. Vendor HID FF01/01

**REPORTED** The [Crush 80 investigation](https://github.com/Desz01ate/Wobkey_Crush_80_Patched_Firmware/blob/main/INVESTIGATION.md) lists a four-byte Bluetooth Feature report ID 5 on FF01 for a board with wired 320F:5055. Pairing or battery use remains speculative. [GMK87 enumeration §7c](../docs/protocol.md) establishes only the collection. **CONFIRMED** The [Telink B91 guide](https://doc.telink-semi.cn/doc/en/software/res/sdk/ble/b91_ble_single_connection_en/b91_ble_single_connection_en/) describes customizable app_att.c services. Its FF01 OTA opcode has a different namespace and supplies no HID meaning.

**CONFIRMED** Telink’s [B91 sample reportMap](https://github.com/telink-semi/telink_b91_ble_single_connection_sdk_matter/blob/c613eabf013254088a712985660fa687434f7c64/eagle_ble_sdk/vendor/B91_ble_sample/app_att.c) contains keyboard input, lock LED output and consumer control input. It has no FF01 collection. Its OTA table also lacks the extra UUID in §6.

## 4. Custom services

**CONFIRMED** Telink’s [B91 uuid.h](https://github.com/telink-semi/telink_b91_ble_single_connection_sdk_matter/blob/c613eabf013254088a712985660fa687434f7c64/eagle_ble_sdk/stack/ble/service/uuid.h) defines the following UUIDs in little-endian byte order. The [B91 module attribute table](https://github.com/telink-semi/telink_b91_ble_single_connection_sdk_matter/blob/c613eabf013254088a712985660fa687434f7c64/eagle_ble_sdk/vendor/B91_module/app_att.c) assigns SPP and OTA separate services. Append each suffix to `00010203-0405-0607-0809-0a0b0c0d` for canonical display.

| Service | Characteristics | GMK87 observation in [Gate K](../docs/protocol.md) |
|---|---|---|
| SPP `1910` | `2b10` server to client, `2b11` client to server | Absent from discovery |
| OTA `1912` | `2b12` firmware update | Present alongside the extra characteristic in §6. Avoid the entire service. |

**INFERRED** The module example shows generic data transfer. It provides no evidence of keyboard settings over SPP.

**CONFIRMED** [TelinkOTA.html](https://github.com/pvvx/AdScanerTrg/blob/master/TelinkOTA.html) pairs service `00010203-0405-0607-0809-0a0b0c0d1912` with characteristic ending `2b12`, matching [Gate K](../docs/protocol.md). Exclude the entire service. [SmartLight constants](https://github.com/zhourenjun/BleMeshLib/blob/master/BluetoothLightLib/src/main/java/com/telink/bluetooth/light/UuidInformation.java) use the same prefix with service 1910, notify 1911 and command **characteristic** 1912. [TLSR8258 notes §12.3](https://github.com/devbis/tlsr8258_ble_rs/blob/main/docs/ble_hardware_reference.md) discuss SPP. **INFERRED** No evidence connects this second service to GMK87 configuration. Gate K showed no 1910 service among those visible to CoreBluetooth.

## 5. Bluetooth success reports

**REPORTED** [Rainy75-ZMK](https://github.com/scholzri/rainy75-zmk) supports live remapping via [ZMK Studio](https://zmk.studio/) over Bluetooth on replacement firmware. No stock Rainy 75 Pro or GMK87 Bluetooth lighting, keymap or screen configuration demonstrated in the sources reviewed.

## 6. iqekgnay

**CONFIRMED** [Gate K](../docs/protocol.md) records readable UUID `6971656b-676e-6179-6971-656b676e6179`. Its displayed bytes spell iqekgnay twice. No value was read. **INFERRED** Reversing each half gives yangkeqi, insufficient for SDK or author attribution. No exact UUID documentation located. Payload unknown.

## 7. Logo Bar names

**CONFIRMED** [Owner observations §4](../docs/protocol.md) establish 3 as fixed colour and 4 as whole-board blinking. No verified names for 0–2.

## 8. Effect palettes

**CONFIRMED** [Gate J](../docs/protocol.md) observed Wave (1) with rainbow enabled ignore hue changes but turn white at zero saturation. **INFERRED** This does not establish permanent rainbow. Off (0) has no visible colour. No reliable per-effect classification for 1–18. Reactivity in §7 is independent of palette.

**CONFIRMED** The [wired V2 JSON](#9-custom-codes) exposes the Color control on channel 3, ID 4 for all listed effects 1–18. Its visibility rule excludes 0, 24, 28, 29 and 32. Only 0 appears among the listed effects. **INFERRED** That rule describes the UI and cannot establish which effects honour the selected colour.

## 9. Custom codes

**CONFIRMED** [Original map](keymap-original-2026-12-06.json) and [§7](../docs/protocol.md) document the installed Fn layer. [MKB wired V2 archive](https://cdn.shopify.com/s/files/1/0747/6654/9304/files/GMK87_VIA_JSON_File_Wired_V2.JSON.zip?v=1733851825) contains `GMK87 VIA JSON File (Wired) V2.JSON` for `320F:5055`. Its `customKeycodes` array gives the following labels in order. **INFERRED** Numeric assignments use the owner’s VIA 11 base of `0x7F00` plus array index. The JSON contains no explicit numeric codes or firmware version. These are labels, without live verification of the actions.

| Code | JSON name |
|---|---|
| 0x7F00 | 2.4G MODE |
| 0x7F01 | Bluetooth 1 |
| 0x7F02 | Bluetooth 2 |
| 0x7F03 | Bluetooth 3 |
| 0x7F04 | LOCK WIN KEY |
| 0x7F05 | LED LOGO MODE |
| 0x7F06 | LED LOGO COLOUR |
| 0x7F07 | OLED SET DOWN |
| 0x7F08 | KEY SCAN DELAY |
| 0x7F09 | OLED POWER SET |
| 0x7F0A | VIA V2 V3 |

**INFERRED** The Bluetooth keys select connections. Their presence in a wired definition provides no evidence of configuring the keyboard via Bluetooth.

## 10. Windows receiver

**CONFIRMED** [§7b](../docs/protocol.md) documents macOS VIA writes with no phantom keys, unreliable lighting reads and denied vendor access before transmission. **REPORTED** [Earlier warning](phase1-findings.md) concerns vendor commands. No Windows-specific reproduction or clean Windows capture located. The receiver JSON listing alone cannot resolve this.

## 11. Battery

**CONFIRMED** [Protocol §§3, 6, 7c](../docs/protocol.md) documents BLE Battery Level under 180F. No battery query identified in the reviewed USB vendor or VIA commands. Receiver support remains unknown.

## 12. Later releases

**CONFIRMED** [Owner baseline](baseline-2026-12-06.md) and [protocol §§1–2](../docs/protocol.md) identify V0112 with VIA 11. No sourced V0110, V0111, V0112 or later GMK87 release notes located. Neither the undated-version LED fix in §1 nor Wobkey version numbers establish a GMK87 release history.

## Dead ends and coverage limits

- [GMK firmware video](https://www.youtube.com/watch?v=9mnbZLc3T9A) indexed by title only. Description and MechTech fix attachment unverified. [r/qmk lead](https://www.reddit.com/r/qmk/comments/1f8pn9t) unavailable in full.
- Targeted searches of Zuoya domains, r/BudgetMechKeyboards, r/MechanicalKeyboards, AliExpress and public Discord/forum shares yielded no verified updater link. Amazon blocked automated access. Private Discord history and seller messages were outside the search.
- Exact CS3655 filename stem and V0112 searches produced no verified mirror. Retailer VIA JSON versions V1/V2 are file labels with no demonstrated firmware mapping.
