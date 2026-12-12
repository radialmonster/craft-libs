"""Reproduce the short-tree search in sony-differential.md (Python 3, standard library)."""

from itertools import permutations
from pathlib import Path
from struct import unpack_from
import sys


def strip_bits(path):
    # Only the classic TIFF LONG offsets in the six measurement files.
    data = Path(path).read_bytes()
    order = "<" if data[:2] == b"II" else ">"

    def offset(directory, tag):
        count, = unpack_from(order + "H", data, directory)
        for i in range(count):
            key, kind, n, value = unpack_from(order + "HHII", data, directory + 2 + 12*i)
            if (key, kind, n) == (tag, 4, 1):
                return value
        raise ValueError(f"expected scalar LONG {tag} in {path}")

    first, = unpack_from(order + "I", data, 4)
    raw = offset(first, 330)
    start = offset(raw, 273)
    return "".join(f"{b:08b}" for b in data[start:start + 37504])


def trees(leaves, path=""):
    """All ordered full binary trees with this many leaves."""
    if leaves == 1:
        yield (path,)
    for n in range(1, leaves):
        for left in trees(n, path + "0"):
            for right in trees(leaves - n, path + "1"):
                yield left + right


def fits(bits, codes):
    p = value = 0
    for _ in range(9000):
        width = next(n for n, code in enumerate(codes) if bits.startswith(code, p))
        p += len(codes[width])
        if width == len(codes) - 1:
            end = bits.index("1", p)
            width += end - p
            p = end + 1
        if width > 12:
            return False
        if width:
            payload = int(bits[p:p+width], 2)
            value += payload if bits[p] == "1" else payload + 1 - (1 << width)
            p += width
            if not 0 <= value <= 4095:
                return False
    return True


if __name__ == "__main__":
    if len(sys.argv) != 7:
        sys.exit("pass the six ARWs listed in sony-differential.md")
    strips = list(map(strip_bits, sys.argv[1:]))
    for m in range(3, 6):
        for tree in trees(m + 1):
            for candidate in permutations(tree):
                if candidate[0] in ("011", "110", "101") and all(fits(s, candidate) for s in strips):
                    print("first unary width", m, *candidate)
