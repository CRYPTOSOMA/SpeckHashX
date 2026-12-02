# Naming

SpeckHashX can return any number of bytes, and each output length produces its own unrelated hash.
This page defines the vocabulary for naming and tagging a SpeckHashX hash by its output length.

## The short version

- **Use `SHX-<bits>`**, with a hyphen and the output length in **bits**: `SHX-128` for 16 bytes, `SHX-256` for 32 bytes, `SHX-512` for 64 bytes, `SHX-768` for 96 bytes.
- **Always count in bits, not bytes.** Multiply the byte length `n` by 8. A 32-byte hash is `SHX-256`, never `SHX-32` (`SHX-32` is 4 bytes).
- **Every length follows the same rule.** There is no fixed list of blessed sizes: 96 bytes is `SHX-768`, 100 bytes is `SHX-800`, 1 byte is `SHX-8`.
- **Use `SpeckHashX` for the algorithm in general**, and `SHX-<bits>` when tagging a specific length. Do not use bare `SHX` to mean `SHX-256`.
