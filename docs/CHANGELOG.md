# Changelog

What changed in each release of SpeckHashX, newest first.

Each entry starts by saying whether the hash or its text changed:
after such a release, outputs from earlier versions no longer match.

## 1.4.0

11 December 2026. **The hash and its text are unchanged.** This release is the npm package only; the Rust crate stays at 1.3.1.

- **The npm package works in Cloudflare Workers.** Workers refuse to compile wasm from bytes, which is how the package loads it everywhere else, so a Worker that imported it failed to start. The package now also carries the wasm as a file, and Wrangler and the Cloudflare Vite plugin pick it up with no setup.
- **In a Worker with a compatibility date before 5 May 2025, a `Hasher` is not freed.** Those have no `FinalizationRegistry`, so each `Hasher` keeps about 100 bytes until the Worker restarts. `shx()` is not affected.
- **Only `speckhashx` itself can be imported.** A path inside the package, such as `speckhashx/wasm.js`, no longer resolves.

## 1.3.1

3 December 2026. **The hash and its text are unchanged.** This release is about speed.

- **Hashing is about 1.3 times as fast in Rust.** The cipher loop runs three rounds per pass, and a short output computes only the blocks it uses.
- **Text is 2 to 6 times as fast in Rust.** Hex has its own loop, and the other bases write their digits straight into place with far less division.
- **Short calls are 2 to 4 times as fast in JavaScript.** A hash is one call into wasm with no allocation, strings are encoded straight into wasm memory, and hex of up to 64 bytes is written in JavaScript.
- **The npm package loads in about half the time.**
- **Long inputs in Node take as long as before.**
- **`hex()` and `base()` called on something that is not a typed array now throw a `TypeError`.** Before, a plain array happened to be accepted.
- **Long outputs and long text work once the wasm memory has grown past 2 GiB.** Before, they threw a `RangeError`.

The speeds were measured on one machine; other processors differ.

## 1.3.0

23 November 2026. **The hash is unchanged. Its text in bases 11 to 36 changed:** the letters are uppercase.

- **One alphabet for bases 2 to 62:** `0-9`, then `A-Z`, then `a-z`, so `A` is 10 and `a` is 36 in every base.
- **Hex and base 36 are uppercase.**
- **Bases 37 to 62 are new.**
- Base 64 is unchanged.

## 1.2.0

22 November 2026. **The hash is unchanged.** Text in bases other than 16 is new.

- **JavaScript: `shx(data, n)` replaces `hash()` and `hex()`.** It returns the bytes of the hash as a `Uint8Array` with two methods, `hex()` and `base(r)`. `Hasher.digest()` returns the same.
- **Rust: `base(bytes, r)` is new.** It writes bytes as text in bases 2 to 36 and in base 64.
- **A one-shot hash in JavaScript frees its memory on the way out.** Before, a million calls in a loop held about 240 MB until the garbage collector ran.

## 1.1.0

15 November 2026. **The hash changed:** every output but that of the empty message differs from 1.0.0.

- **The last chunk carries its byte count.** In 1.0.0 the count could cancel a difference in the state, so collisions took about 2¹²⁶ work instead of 2¹²⁸, and second preimages about 2²⁵² instead of 2²⁵⁶.
- **JavaScript: `update()` hashes an `ArrayBuffer`, typed array or `DataView` as its bytes and throws a `TypeError` for anything else.** Before, it hashed some of these as the empty message and cut other typed arrays to one byte per element.

## 1.0.0

15 November 2026. The first release: a Rust crate and a WebAssembly npm package from one source. It has been withdrawn from crates.io in favour of 1.1.0.
