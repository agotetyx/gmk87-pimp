#!/usr/bin/env python3
"""Turn USBPcap .pcapng captures of the vendor app into text fixtures for the protocol tests.

Each output line is one HID report on the GMK87 vendor interface:
    > <hex>   host -> keyboard (interrupt OUT, endpoint 0x05, 64 bytes)
    < <hex>   keyboard -> host (interrupt IN,  endpoint 0x83, 8 bytes)

Usage: python3 -I tools/extract_captures.py <capture.pcapng> <out.txt>
"""
import struct
import sys

OUT_EP, IN_EP = 0x05, 0x83
USBPCAP_LINKTYPE = 249


def packets(path):
    data = open(path, "rb").read()
    i = 0
    while i + 12 <= len(data):
        block_type, block_len = struct.unpack_from("<II", data, i)
        if block_len < 12:
            raise ValueError(f"corrupt block at {i}")
        if block_type == 1:
            linktype = struct.unpack_from("<H", data, i + 8)[0]
            if linktype != USBPCAP_LINKTYPE:
                raise ValueError(f"expected USBPcap captures, got linktype {linktype}")
        elif block_type == 6:
            captured = struct.unpack_from("<I", data, i + 20)[0]
            record = data[i + 28 : i + 28 + captured]
            header_len = struct.unpack_from("<H", record, 0)[0]
            _info, _bus, _dev, endpoint, transfer, _length = struct.unpack_from("<BHHBBI", record, 16)
            payload = record[header_len:]
            if transfer == 1 and payload:  # interrupt transfers only
                if endpoint == OUT_EP:
                    yield ">", payload
                elif endpoint == IN_EP:
                    yield "<", payload
        i += block_len


def main(src, dst):
    lines = [f"> {p.hex()}" if d == ">" else f"< {p.hex()}" for d, p in packets(src)]
    with open(dst, "w") as f:
        f.write(f"# Extracted from {src.rsplit('/', 1)[-1]}: USB capture of the vendor Image Custom Tool.\n")
        f.write("# Source: github.com/codedgar/gmk87-node (MIT), gmk87-sniffed-reports/.\n")
        f.write("\n".join(lines) + "\n")
    print(f"{dst}: {sum(l[0] == '>' for l in lines)} out, {sum(l[0] == '<' for l in lines)} in")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
