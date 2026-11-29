<img src="https://vibegif.direct-img.link/mantis/pray.webp" width="64" align="right" alt="A praying mantis">

# LwHash

LwHash is another hash function built from the Speck block cipher. It was published in December 2024,
two years before SpeckHashX. This page says what it is, whether it is broken, and how it differs from SpeckHashX.

November 2026. Written by the author of SpeckHashX with an AI model (Claude), from the paper alone. Not an independent review.

## The short version

- **LwHash is broken, as its paper describes it.** For the 256-bit and 512-bit versions, a message can be computed for
  any hash you choose, in a handful of cipher calls. For all three sizes, swapping two blocks gives a second message with the same hash.
- **The fault is in how LwHash uses Speck, not in Speck.** None of the attacks looks inside the cipher,
  so they say nothing about Speck or about SpeckHashX.
- **LwHash and SpeckHashX share a cipher and little else.** The [comparison](#compared-with-speckhashx) is below.
- **Nothing here could be checked against the authors' own code.** They have not published code, a key or test vectors.
  The attacks were run on an implementation written from the paper.

## The paper

| | |
|---|---|
| Title | Design and Performance Analysis of a SPECK-Based Lightweight Hash Function |
| Authors | Abdullah Sevin and Ünal Çavuşoğlu, Sakarya University |
| Published | *Electronics* 13(23), 4767, 2 December 2024 |
| Link | [doi.org/10.3390/electronics13234767](https://doi.org/10.3390/electronics13234767), open access |
| Output | 128, 256 or 512 bits |
| Cipher | Speck128/128: 32 rounds, 128-bit key |

A search in November 2026 found no analysis of LwHash published by anyone else.

## How it works

This follows Algorithm 2 and Figure 1 of the paper. `E(key, v)` is Speck128/128.

1. **Pad.** A 1 bit, then 0 bits, up to a whole number of blocks. A block is as long as the hash: 16, 32 or 64 bytes,
   which is 1, 2 or 4 pieces of 16 bytes.
2. **Mask.** Speck encrypts a counter under a fixed key, and each result is XORed into one piece of the message.
   The counter starts at a nonce and goes up by one for every piece.
3. **Mini-hash.** The pieces of a block are XORed together and encrypted under the same key.
   The result, the block's mini-hash, is XORed into every piece of that block.
4. **Combine.** The blocks are folded into one running value, by addition and XOR in turn. That value is the hash.

```
c[i][j] = m[i][j] ^ E(key, nonce + 2·i + j)       for the 256-bit version: block i, piece j
t[i]    = E(key, c[i][0] ^ c[i][1])
b[i][j] = c[i][j] ^ t[i]
hash    = b[0] + b[1] ^ b[2] + b[3] ^ …           left to right, in the order of Figure 1
```

Each block is worked out on its own. No block's result goes into the next block's step.

### What the paper leaves out

- **The key and the nonce.** The key is not given. A figure shows the start of a nonce, `520c36fa…`,
  and the text calls it randomly generated.
- **The start of the running hash.** Figure 1 shows none: the first two blocks are combined directly.
- **The order of addition and XOR.** Algorithm 2 adds the first block and XORs the second. Figure 1 adds the first two.
- **The width of the additions.** The text keeps each piece in two 64-bit variables, so this page adds 64-bit words.
- **The padding.** Algorithm 1 as printed does not give a whole number of blocks, and the text applies padding only "if needed".
  If a message that already fills its blocks gets no padding, it has the same hash as the shorter message that pads to it.

So the six sample hashes in the paper cannot be reproduced. The attacks below were run with both orders and with random keys,
nonces and starting values. Where one of them depends on a gap, it says so.

## Is it broken?

Yes. A hash function has no secrets: anyone must be able to compute it, so the key and the nonce are known to the attacker.
The mask of step 2 is then a known pattern, the same for every message.

### 1. A message for any hash

*The 256-bit and 512-bit versions. Any key, nonce, starting value and order.*

Take a block of two pieces. Its output is `b0 = c0 ^ t` and `b1 = c1 ^ t`, where `t = E(key, c0 ^ c1)`.
XOR the two outputs and `t` cancels:

```
b0 ^ b1 = c0 ^ c1
```

So whoever holds a block's output can work out `t`, then `c0` and `c1`, then the message pieces. The block step runs
backwards as easily as forwards. With four pieces `t` cancels in the same way.

Blocks are not chained, and addition and XOR can both be undone. To hit a hash of your choice:

1. Pick the hash, and any ending for the message.
2. Undo the ending's blocks from the hash. What is left is the output the first block must have.
3. Run the first block backwards from that output.

The cost is 3 cipher calls for the 256-bit version and 5 for the 512-bit one, plus hashing the ending.
This breaks every property a hash is meant to have: a message for a given hash, a second message for a given message,
and two messages with the same hash.

The 128-bit version has one piece in a block, so `t` does not cancel and this attack does not apply to it.

### 2. Swapping two blocks

*All three sizes. Needs the running hash to start at zero, as in Figure 1.*

Every block goes through the same step with the same key. Only the mask depends on where the block sits.
Let `d` be the mask of block 0 XORed with the mask of block 1. Put `m[1] ^ d` first and `m[0] ^ d` second,
and the two blocks trade outputs. The first two blocks are combined by one addition or one XOR,
and both give the same result in either order, so the hash does not change.

### 3. Changes that pass straight through

*The 256-bit and 512-bit versions. No key or nonce needed.*

XOR the same change into every piece of one block. The mini-hash sees only the XOR of the pieces, where the change cancels,
so it stays the same, and the block's output changes by exactly what was put in.

A change to the top bit of a 64-bit word also passes through every later addition, because adding a top bit and XORing it
are the same thing. So flipping two bits of a message, the top bit of each piece of a block, flips exactly two bits of the 256-bit hash.
A secure hash would change about half of them.

The paper says that "any modification in a single block will result in a cascading change across the entire message".
This is a modification that does not. It needs no key, so it also breaks LwHash as a keyed hash:
from one message and its hash, anyone can give the hash of another message.

### Why the paper's tests passed

The paper's tests are statistics over random messages: how many output bits change when one input bit flips,
how often each hex digit appears, and how many characters two hashes share.
LwHash passes them, and a broken hash can, because none of the attacks above uses a random message.

Its cryptanalysis section gives the cost of brute force: 2¹²⁸ tries for two 256-bit hashes to match, and so on.
Those numbers are the cost when no shortcut exists. They are not a search for one.

SpeckHashX passes the same kind of statistical tests ([01](../cryptanalysis/01-reduced-rounds/README.md)).
LwHash is the reason not to count them for much.

### Check it yourself

LwHash as described above, and the three attacks. `p = 0` is the order of Algorithm 2 and `p = 1` the order of Figure 1.

```python
import os
from functools import reduce
from operator import xor

M = 2**64 - 1
rol = lambda v, r: (v << r | v >> 64 - r) & M
ror = lambda v, r: rol(v, 64 - r)
# Adds the two 64-bit words of a piece, or subtracts them when s is -1.
add = lambda a, b, s=1: ((a >> 64) + s * (b >> 64) & M) << 64 | a + s * b & M
cut = lambda b: [int.from_bytes(b[i:i + 16], "big") for i in range(0, len(b), 16)]
join = lambda v: b"".join(x.to_bytes(16, "big") for x in v)


def E(k, v):  # Speck128/128
    l, k, x, y = k >> 64, k & M, v >> 64 & M, v & M
    for i in range(32):
        x = (ror(x, 8) + y & M) ^ k
        y = rol(y, 3) ^ x
        l = (k + ror(l, 8) & M) ^ i
        k = rol(k, 3) ^ l
    return x << 64 | y


def blocks(m, n, key, nonce):  # steps 1 to 3
    c = [v ^ E(key, nonce + i) for i, v in enumerate(cut(m + b"\x80" + bytes(-(len(m) + 1) % n)))]
    c = [c[i:i + n // 16] for i in range(0, len(c), n // 16)]
    return [[v ^ E(key, reduce(xor, b)) for v in b] for b in c]


def lwhash(m, n, key, nonce, start, p):  # step 4: block i is added when i % 2 == p, and XORed otherwise
    h = cut(start)
    for i, b in enumerate(blocks(m, n, key, nonce)):
        h = [add(x, y) if i % 2 == p else x ^ y for x, y in zip(h, b)]
    return join(h)


def preimage(target, tail, n, key, nonce, start, p):  # attack 1
    h, b = cut(target), blocks(bytes(n) + tail, n, key, nonce)
    for i in range(len(b) - 1, 0, -1):
        h = [add(x, y, -1) if i % 2 == p else x ^ y for x, y in zip(h, b[i])]
    h = [add(x, y, -1) if p == 0 else x ^ y for x, y in zip(h, cut(start))]
    t = E(key, reduce(xor, h))
    return join(v ^ t ^ E(key, nonce + j) for j, v in enumerate(h)) + tail


def swap(m, n, key, nonce):  # attack 2
    d = join(E(key, nonce + j) ^ E(key, nonce + n // 16 + j) for j in range(n // 16))
    x = lambda a: bytes(u ^ v for u, v in zip(a, d))
    return x(m[n:2 * n]) + x(m[:n]) + m[2 * n:]


def flip(m, n, i):  # attack 3: the top bit of every piece of block i
    return bytes(v ^ 128 * (j // n == i and j % 16 == 0) for j, v in enumerate(m))


R = lambda n: int.from_bytes(os.urandom(n), "big")
for _ in range(100):
    key, nonce = R(16), R(16)
    for n, p in (16, 0), (16, 1), (32, 0), (32, 1), (64, 0), (64, 1):
        start, m = os.urandom(n), os.urandom(3 * n + R(1))
        H = lambda m, s=start: lwhash(m, n, key, nonce, s, p)
        assert swap(m, n, key, nonce) != m and H(swap(m, n, key, nonce), bytes(n)) == H(m, bytes(n))
        if n > 16:
            target, tail = os.urandom(n), os.urandom(R(1))
            assert H(preimage(target, tail, n, key, nonce, start, p)) == target
            assert H(flip(m, n, 1)) == flip(H(m), n, 0)
print("600 settings: every attack worked")

key, nonce = int.from_bytes(bytes(range(16)), "big"), 0
m = preimage(b"This hash was chosen in advance.", b" Any ending works.", 32, key, nonce, bytes(32), 0)
print("message ", m[:32].hex().upper(), "then", m[32:])
print("hash    ", lwhash(m, 32, key, nonce, bytes(32), 0))
```

```
600 settings: every attack worked
message  952B024BA9F996CAFE524A099DA8FB1931797A37CCC32C2BB81D30304EC9C416 then b' Any ending works.'
hash     b'This hash was chosen in advance.'
```

The last two lines are a message whose 256-bit hash, under the key `00 01 … 0F` and a nonce of zero,
is the 32 bytes of a sentence picked beforehand.

## Speed

The paper reports LwHash as faster than everything it was timed against.

- **The machine.** An Intel Core i7-7700HQ from 2017, which has no SHA instructions. C++ in Visual Studio 2017 on Windows 10.
- **The others.** Keccak-512, BLAKE-512, Grøstl-512, JH-512, SipHash-64, Lesamnta-256, QUARK-256, PHOTON-256 and SPONGENT-256.
  The last three are designed for small circuits, not for software. SHA-256 was not timed.
- **The numbers.** One chart, in milliseconds for messages of 1 KB to 1 MB. No cycles per byte.
- **Why it is fast.** The key never changes, so the key schedule runs once, and the 256-bit version makes 3 cipher calls for every
  32 bytes. SpeckHashX makes 4, each under a new key. Part of LwHash's speed comes from what makes it weak: a fixed key and no chaining.

## Compared with SpeckHashX

| | LwHash | SpeckHashX |
|---|---|---|
| Cipher | Speck128/128, 32 rounds | Speck128/256, 34 rounds |
| Cipher key | Fixed | New in every step: the message chunk and half of the state |
| Where the message goes | XORed with a fixed mask | Into the key |
| Chaining | None: each block on its own | Every step starts from the state the last one left |
| Message length | Not mixed in | A byte count in every step, and a flag on the last chunk |
| Output length | 128, 256 or 512 bits | Any number of bytes, mixed in at the start |
| The counter | Masks the input | Stretches the final state into the output |
| Based on | A structure new in its paper | [Hirose's construction](../spec.md#related-constructions) from 2006 |
| Best attack known | A message for any 256-bit hash, in 3 cipher calls | Two messages with the same hash at 3 of 34 rounds ([cryptanalysis](../cryptanalysis/README.md)) |
| Independent review | None found | None |

## Which one would you rather use?

On 29 November 2026, after the attacks above were found, the author of SpeckHashX asked the AI model (Claude) that had worked through the paper:

> wait LwHash is broken but ours isnt? which one would you rather use if u had to pick one?

Its answer, as given:

> Between the two, I'd pick SpeckHashX without hesitation. But "ours isn't broken" is a bit too strong: it means
> **no one has found a break yet**, which isn't the same as being proven secure. The difference from LwHash is real, though.
>
> **Why SpeckHashX is the better design:**
> - **The message goes into the cipher's key.** Each chunk becomes half of Speck's key, so it gets the full nonlinear mixing
>   of all 34 rounds. In LwHash, the message is only XORed with a fixed pattern, and you can run each block backwards.
> - **The state chains from chunk to chunk.** Each step depends on every earlier one, and a length count and last-chunk flag
>   are mixed in. LwHash handles its blocks separately and merges them at the end, which is exactly what the attack uses.
> - **The step follows a published construction.** It's Hirose's double-block-length construction from FSE 2006, which has
>   a security proof if the cipher behaves ideally. LwHash's structure was made up for the paper and comes with no proof.
> - **It has had attacks tried on it.** Per `docs/cryptanalysis/README.md`:
>   - Collisions were only found with Speck cut to 3 of its 34 rounds.
>   - Preimages were only found at 4 rounds.
>   - Even with an attacker allowed to set the inner state, two different states were only made to give the same step
>     output at 12 rounds.
>
>   LwHash only ran statistical tests. SpeckHashX passes those tests too, but so did LwHash, which shows they don't tell
>   a strong design from a broken one.
>
> **Where SpeckHashX is still weak:**
> - **Nobody independent has reviewed it.** All of its cryptanalysis came from you and an AI model, running automated
>   tools for a few hours.
> - **Speck is being used in a setting it wasn't designed for.** Speck was designed and mostly analysed for encryption
>   under a secret key. Here the attacker chooses the key, because the key is their message. Hirose's proof assumes the
>   cipher holds up in that setting, and that's the least studied part. Your open targets list notes that rotational,
>   boomerang, linear and algebraic attacks haven't been tried.
>
> **What I'd actually use:**
> - **For anything an attacker might target** (signatures, passwords, integrity checks that matter): neither. I'd use
>   SHA-256, BLAKE3 or SHA-3, which have years of public cryptanalysis behind them.
> - **For IDs, checksums, deduplication or experiments:** SpeckHashX is fine, and it's what I'd choose over LwHash every time.

One correction to that answer: passwords need a password hash such as Argon2. A plain hash of any kind, SHA-256 included, is too fast for them.

## What this page does not show

- **That the authors' code has these faults.** It may differ from their paper. If they publish it, or test vectors with a key, this page should be redone against it.
- **More about the 128-bit version than attack 2.** Its block step cannot be run backwards this way. By brute force, two 128-bit hashes that match cost about 2⁶⁴ tries whatever the design.
- **Anything about SpeckHashX.** That LwHash fell quickly is not evidence that SpeckHashX will not.
