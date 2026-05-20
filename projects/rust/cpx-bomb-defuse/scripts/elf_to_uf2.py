#!/usr/bin/env python3
"""Convert a Rust ARM ELF firmware artifact to UF2 for SAMD21 bootloaders."""

from __future__ import annotations

import argparse
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path


UF2_MAGIC_START0 = 0x0A324655
UF2_MAGIC_START1 = 0x9E5D5157
UF2_MAGIC_END = 0x0AB16F30
UF2_FLAG_FAMILY_ID_PRESENT = 0x00002000
DEFAULT_BASE_ADDRESS = 0x2000
SAMD21_FAMILY_ID = 0x68ED2B88
PAYLOAD_SIZE = 256


def find_objcopy() -> str:
    rust_objcopy = shutil.which("rust-objcopy")
    if rust_objcopy:
        return rust_objcopy

    rustc = shutil.which("rustc")
    if not rustc:
        raise SystemExit("rustc not found; source $HOME/.cargo/env first")

    sysroot = subprocess.check_output([rustc, "--print", "sysroot"], text=True).strip()
    host = subprocess.check_output([rustc, "-vV"], text=True)
    host_triple = ""
    for line in host.splitlines():
        if line.startswith("host: "):
            host_triple = line.split(": ", 1)[1]
            break
    if not host_triple:
        raise SystemExit("could not determine rustc host triple")

    candidate = Path(sysroot) / "lib" / "rustlib" / host_triple / "bin" / "llvm-objcopy"
    if not candidate.exists():
        raise SystemExit("llvm-objcopy not found; run `rustup component add llvm-tools-preview`")
    return str(candidate)


def elf_to_binary(elf_path: Path) -> bytes:
    with tempfile.NamedTemporaryFile(suffix=".bin") as tmp:
        subprocess.run(
            [find_objcopy(), "-O", "binary", str(elf_path), tmp.name],
            check=True,
        )
        return Path(tmp.name).read_bytes()


def to_uf2(binary: bytes, base_address: int, family_id: int) -> bytes:
    blocks = []
    block_count = (len(binary) + PAYLOAD_SIZE - 1) // PAYLOAD_SIZE

    for block_no in range(block_count):
        offset = block_no * PAYLOAD_SIZE
        payload = binary[offset : offset + PAYLOAD_SIZE]
        payload = payload + bytes(PAYLOAD_SIZE - len(payload))
        header = struct.pack(
            "<IIIIIIII",
            UF2_MAGIC_START0,
            UF2_MAGIC_START1,
            UF2_FLAG_FAMILY_ID_PRESENT,
            base_address + offset,
            PAYLOAD_SIZE,
            block_no,
            block_count,
            family_id,
        )
        blocks.append(header + payload + bytes(476 - PAYLOAD_SIZE) + struct.pack("<I", UF2_MAGIC_END))

    return b"".join(blocks)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser()
    parser.add_argument("elf", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--base", type=lambda value: int(value, 0), default=DEFAULT_BASE_ADDRESS)
    parser.add_argument("--family", type=lambda value: int(value, 0), default=SAMD21_FAMILY_ID)
    return parser.parse_args()


def main() -> int:
    args = parse_args()
    binary = elf_to_binary(args.elf)
    args.output.write_bytes(to_uf2(binary, args.base, args.family))
    print(f"wrote {args.output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
