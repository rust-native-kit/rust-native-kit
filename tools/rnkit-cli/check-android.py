"""Check the shipped ABI set, ELF load segments and uncompressed APK offsets."""

import argparse
from pathlib import Path
from struct import unpack_from
from zipfile import ZIP_STORED, ZipFile

# ELF class and machine number.
MACHINES = {"arm64-v8a": (2, 183), "armeabi-v7a": (1, 40), "x86_64": (2, 62), "x86": (1, 3)}
HOST = "librnkit_host_android.so"
PAGE = 16384


def check(ok, message):
    if not ok:
        raise ValueError(message)


def segments(data, name, abi, stripped):
    check(data[:4] == b"\x7fELF" and data[5] == 1, f"{name} expected a little-endian ELF")
    machine = unpack_from("<H", data, 18)[0]
    check((data[4], machine) == MACHINES[abi], f"{name} unexpected architecture")
    large = data[4] == 2
    start = unpack_from("<Q" if large else "<I", data, 32 if large else 28)[0]
    size, count = unpack_from("<HH", data, 54 if large else 42)
    check(size >= (56 if large else 32) and start + count * size <= len(data),
          f"{name} invalid program header table")
    if stripped:
        sections = unpack_from("<Q" if large else "<I", data, 40 if large else 32)[0]
        stride, length = unpack_from("<HH", data, 58 if large else 46)
        check(not length or stride >= (64 if large else 40)
              and sections + stride * length <= len(data), f"{name} invalid section headers")
        for index in range(length):
            kind = unpack_from("<I", data, sections + index * stride + 4)[0]
            check(kind != 2, f"{name} retains a static symbol table. Check the Gradle NDK path")
    loads = 0
    for index in range(count):
        header = start + index * size
        if unpack_from("<I", data, header)[0] != 1:
            continue
        offset, addr = unpack_from("<QQ" if large else "<II", data, header + (8 if large else 4))
        align = unpack_from("<Q" if large else "<I", data, header + (48 if large else 28))[0]
        check(align >= PAGE and align & (align - 1) == 0 and (addr - offset) % align == 0,
              f"{name} PT_LOAD #{index} is not 16 KB compatible (alignment {align})")
        loads += 1
    check(loads, f"{name} missing PT_LOAD")
    return loads


def verify(artifact, expected, stripped=False, host=HOST):
    bundle = artifact.suffix == ".aab"
    prefix = "base/lib/" if bundle else "lib/"
    found = set()
    with artifact.open("rb") as raw, ZipFile(artifact) as package:
        for entry in package.infolist():
            name = entry.filename
            if not (name.startswith(prefix) and name.endswith(".so")):
                continue
            abi, filename = name[len(prefix):].split("/", 1)
            check(abi in MACHINES, f"Unknown ABI {abi}")
            if filename == host:
                check(abi not in found, f"Duplicate host for {abi}")
                found.add(abi)
            elif MACHINES[abi][0] != 2:
                continue
            loads = segments(package.read(entry), name, abi, stripped and filename == host)
            if not bundle and entry.compress_type == ZIP_STORED and MACHINES[abi][0] == 2:
                raw.seek(entry.header_offset)
                header = raw.read(30)
                check(header[:4] == b"PK\x03\x04", f"{name} invalid ZIP entry")
                file_length, extra = unpack_from("<HH", header, 26)
                check((raw.tell() + file_length + extra) % PAGE == 0,
                      f"{name} uncompressed library is not on a 16 KB boundary")
            print(f"{artifact.name} {name} checked {loads} load segments")
    check(found == set(expected), f"{artifact} found {sorted(found)}, expected {sorted(expected)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", default=HOST, help="Host library file name in each ABI directory")
    parser.add_argument("--stripped", action="store_true",
                        help="Require that Gradle stripped the shipped host libraries")
    parser.add_argument("artifact", type=Path)
    parser.add_argument("abis", nargs="+", choices=MACHINES)
    args = parser.parse_args()
    try:
        verify(args.artifact, args.abis, args.stripped, args.host)
    except ValueError as error:
        parser.error(str(error))
