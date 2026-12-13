#!/usr/bin/env python3
"""Convert an RP2040 ELF to UF2 for drag-and-drop flashing (BOOTSEL mode).

From PortaSorta (tools/elf2uf2.py).

Usage: elf2uf2.py firmware.elf firmware.uf2

Only the standard library is used, so CI and any laptop can run it. Loadable
segments are placed at their physical (load) addresses in flash, in 256-byte
UF2 blocks with the RP2040 family ID.
"""

import struct
import sys

UF2_MAGIC_START0 = 0x0A324655
UF2_MAGIC_START1 = 0x9E5D5157
UF2_MAGIC_END = 0x0AB16F30
UF2_FLAG_FAMILY_ID = 0x00002000
RP2040_FAMILY_ID = 0xE48BFF56
FLASH_START = 0x10000000
FLASH_END = 0x11000000
PAYLOAD = 256
PT_LOAD = 1


def flash_image(elf: bytes) -> dict[int, bytes]:
    if elf[:4] != b"\x7fELF" or elf[4] != 1 or elf[5] != 1:
        sys.exit("not a 32-bit little-endian ELF")
    e_phoff, = struct.unpack_from("<I", elf, 28)
    e_phentsize, e_phnum = struct.unpack_from("<HH", elf, 42)
    pages: dict[int, bytearray] = {}
    for i in range(e_phnum):
        p_type, p_offset, _vaddr, p_paddr, p_filesz, _memsz, _flags, _align = struct.unpack_from(
            "<8I", elf, e_phoff + i * e_phentsize
        )
        if p_type != PT_LOAD or p_filesz == 0:
            continue
        if not FLASH_START <= p_paddr < FLASH_END:
            sys.exit(f"segment at {p_paddr:#x} is outside flash")
        data = elf[p_offset : p_offset + p_filesz]
        for j, byte in enumerate(data):
            addr = p_paddr + j
            page = addr & ~(PAYLOAD - 1)
            pages.setdefault(page, bytearray(PAYLOAD))[addr - page] = byte
    return {k: bytes(v) for k, v in sorted(pages.items())}


def uf2(pages: dict[int, bytes]) -> bytes:
    out = bytearray()
    n = len(pages)
    for i, (addr, data) in enumerate(pages.items()):
        header = struct.pack(
            "<8I",
            UF2_MAGIC_START0,
            UF2_MAGIC_START1,
            UF2_FLAG_FAMILY_ID,
            addr,
            PAYLOAD,
            i,
            n,
            RP2040_FAMILY_ID,
        )
        block = header + data + bytes(476 - PAYLOAD) + struct.pack("<I", UF2_MAGIC_END)
        assert len(block) == 512
        out += block
    return bytes(out)


def main() -> None:
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    with open(sys.argv[1], "rb") as f:
        pages = flash_image(f.read())
    with open(sys.argv[2], "wb") as f:
        f.write(uf2(pages))
    print(f"{sys.argv[2]}: {len(pages)} blocks, {len(pages) * PAYLOAD // 1024} KiB")


if __name__ == "__main__":
    main()
