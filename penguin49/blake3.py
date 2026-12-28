"""Small, dependency-free BLAKE3 implementation for PENGUIN-49.

Implements unkeyed 32-byte BLAKE3 only. No keyed/hash-derive modes.
"""
from __future__ import annotations

_IV = (0x6A09E667, 0xBB67AE85, 0x3C6EF372, 0xA54FF53A,
       0x510E527F, 0x9B05688C, 0x1F83D9AB, 0x5BE0CD19)
_PERM = (2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8)
_CHUNK_START, _CHUNK_END, _PARENT, _ROOT = 1, 2, 4, 8
_MASK = 0xFFFFFFFF


def _ror(x: int, n: int) -> int:
    return ((x >> n) | (x << (32 - n))) & _MASK


def _g(s: list[int], a: int, b: int, c: int, d: int, x: int, y: int) -> None:
    s[a] = (s[a] + s[b] + x) & _MASK
    s[d] = _ror(s[d] ^ s[a], 16)
    s[c] = (s[c] + s[d]) & _MASK
    s[b] = _ror(s[b] ^ s[c], 12)
    s[a] = (s[a] + s[b] + y) & _MASK
    s[d] = _ror(s[d] ^ s[a], 8)
    s[c] = (s[c] + s[d]) & _MASK
    s[b] = _ror(s[b] ^ s[c], 7)


def _round(s: list[int], m: list[int]) -> None:
    _g(s, 0, 4, 8, 12, m[0], m[1]); _g(s, 1, 5, 9, 13, m[2], m[3])
    _g(s, 2, 6, 10, 14, m[4], m[5]); _g(s, 3, 7, 11, 15, m[6], m[7])
    _g(s, 0, 5, 10, 15, m[8], m[9]); _g(s, 1, 6, 11, 12, m[10], m[11])
    _g(s, 2, 7, 8, 13, m[12], m[13]); _g(s, 3, 4, 9, 14, m[14], m[15])


def _compress(cv: tuple[int, ...], block: tuple[int, ...], counter: int,
              block_len: int, flags: int) -> tuple[int, ...]:
    s = list(cv) + list(_IV[:4]) + [counter & _MASK, (counter >> 32) & _MASK, block_len, flags]
    m = list(block)
    for r in range(7):
        _round(s, m)
        if r != 6:
            m = [m[i] for i in _PERM]
    return tuple((s[i] ^ s[i + 8]) & _MASK for i in range(8)) + tuple(
        (s[i + 8] ^ cv[i]) & _MASK for i in range(8))


class _Output:
    def __init__(self, cv: tuple[int, ...], block: tuple[int, ...], counter: int,
                 block_len: int, flags: int):
        self.cv, self.block, self.counter = cv, block, counter
        self.block_len, self.flags = block_len, flags

    def chaining_value(self) -> tuple[int, ...]:
        return _compress(self.cv, self.block, self.counter, self.block_len, self.flags)[:8]

    def root_bytes(self, length: int = 32) -> bytes:
        out = bytearray(); output_block = 0
        while len(out) < length:
            words = _compress(self.cv, self.block, output_block, self.block_len, self.flags | _ROOT)
            out.extend(b''.join(w.to_bytes(4, 'little') for w in words))
            output_block += 1
        return bytes(out[:length])


def _words(block: bytes) -> tuple[int, ...]:
    return tuple(int.from_bytes(block[i:i + 4].ljust(4, b'\0'), 'little') for i in range(0, 64, 4))


def _chunk_output(chunk: bytes, chunk_counter: int) -> _Output:
    cv = _IV
    blocks = [chunk[i:i + 64] for i in range(0, len(chunk), 64)] or [b'']
    for i, block in enumerate(blocks):
        flags = (_CHUNK_START if i == 0 else 0) | (_CHUNK_END if i == len(blocks) - 1 else 0)
        output = _Output(cv, _words(block), chunk_counter, len(block), flags)
        if i != len(blocks) - 1:
            cv = output.chaining_value()
    return output


def _parent_output(left: tuple[int, ...], right: tuple[int, ...]) -> _Output:
    return _Output(_IV, tuple(left + right), 0, 64, _PARENT)


def _subtree_output(chunks: list[bytes], start: int, count: int) -> _Output:
    if count == 1:
        return _chunk_output(chunks[start], start)
    split = 1 << ((count - 1).bit_length() - 1)
    left = _subtree_output(chunks, start, split).chaining_value()
    right = _subtree_output(chunks, start + split, count - split).chaining_value()
    return _parent_output(left, right)


def digest(data: bytes, length: int = 32) -> bytes:
    if not isinstance(data, bytes):
        raise TypeError('BLAKE3 input must be bytes')
    if length < 1:
        raise ValueError('length must be positive')
    chunks = [data[i:i + 1024] for i in range(0, len(data), 1024)] or [b'']
    return _subtree_output(chunks, 0, len(chunks)).root_bytes(length)


def hexdigest(data: bytes) -> str:
    return digest(data).hex()
