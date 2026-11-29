<img src="https://vibegif.direct-img.link/mantis/pray.webp" width="64" align="right" alt="A praying mantis">

# Maru

Maru is a small string hash built from the Speck block cipher, written by Odzhan in 2017, nine years before SpeckHashX.
This page says what it is, whether it is broken, and how it differs from SpeckHashX.

November 2026. Written by the author of SpeckHashX with an AI model (Claude), from the repository alone. Not an independent review.

## The short version

- **As a cryptographic hash, Maru is broken, and it does not claim to be one.** Its README opens with a warning
  that it is not intended for secure purposes.
- **The reason given here is its size.** The hash is 64 bits, so two strings with the same hash turn up after about 2³² tries.
  That is a few billion, within reach of one ordinary computer.
- **This page goes no further than that.** It does not analyse how Maru is built, so 2³² is the most a collision can cost, not the least.

## The repository

| | |
|---|---|
| Name | Maru hash |
| Author | Odzhan |
| Written | August 2017 |
| Link | [github.com/skyformat99/maruhash](https://github.com/skyformat99/maruhash), a copy. The original, `odzhan/maruhash`, was not found in November 2026 |
| Output | 64 bits |
| Cipher | Speck64/128: 64-bit block, 128-bit key, 27 rounds |
| Input | A string of up to 32 bytes, and a 64-bit key chosen by the caller |

The repository also holds Maru2, a variant with a 128-bit hash. This page does not cover it.

## What it says about itself

The README starts with:

> WARNING: This hash isn't intended for secure purposes.

It describes Maru as "a string hash function that uses the Davies-Meyer construction", with Speck as the compression function.
In Davies–Meyer each block of the message is the cipher's key. The code in this copy does not do that:
the cipher's key comes from the caller's key, and the string is what gets encrypted.
So the README and `maru.c` describe two different things, and the hashes come from `maru.c`.

## Is it broken?

For anything that needs a cryptographic hash, yes.

Every hash of a fixed size has two inputs that give the same hash. What matters is how many tries it takes to find them.
With a 64-bit hash, each new string has a small chance of matching one already seen, and the chances add up fast:

| Strings hashed | Chance that two of them share a hash |
|---|---|
| 1 million | 1 in 37 million |
| 100 million | 1 in 3,700 |
| 1 billion | 1 in 37 |
| 4.3 billion, which is 2³² | 39% |
| 5.1 billion | 50% |
| 10 billion | 93% |

These numbers hold for any 64-bit hash, however well it is built. No design can make 64 bits collision resistant,
which is why the hashes used for security give 256 bits or more.

A SpeckHashX hash cut to 8 bytes has the same numbers ([output length](../output-length.md)).
The difference is that 8 bytes is all Maru gives, and SpeckHashX gives 32 bytes unless asked for fewer.

By accident, a collision is unlikely: a program that hashes a few thousand strings will almost never see one.
On purpose, by someone who wants two strings with the same hash, it is a small job.

## Compared with SpeckHashX

| | Maru | SpeckHashX |
|---|---|---|
| Cipher | Speck64/128, 27 rounds | Speck128/256, 34 rounds |
| Output | 64 bits | Any number of bytes, 32 unless asked otherwise |
| Input | A string of up to 32 bytes | A message of any length |
| Key | 64 bits, chosen by the caller | None |
| Cipher key | From the caller's key | New in every step: the message chunk and half of the state |
| Meant for security | No, by its own README | Yes, but [unreviewed](../cryptanalysis/README.md) |
| Tries to find two inputs with the same hash, at most | 2³² | 2¹²⁸ at 32 bytes |

## What this page does not show

- **How Maru holds up beyond its size.** Its structure was not analysed here. A weakness in it would only lower the 2³².
- **Anything about Maru2.**
- **That Maru fails at what it was written for.** It was published as a demonstration, with a warning attached.
- **Anything about SpeckHashX.**
