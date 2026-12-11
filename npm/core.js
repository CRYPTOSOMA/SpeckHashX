// Everything but loading the wasm: given its exports `x`, returns what the package exports.
export default x => {
  // A call's input goes in the S bytes of wasm memory at p, and its output comes back there.
  // Everything is copied in through I, a view of just those bytes, so nothing can be written past them.
  const S = 65536, p = x.shx_alloc(S), te = new TextEncoder, td = new TextDecoder
  // Cloudflare Workers dated before 5 May 2025 have no FinalizationRegistry: there a hasher's bytes of wasm memory stay taken.
  const reg = new (globalThis.FinalizationRegistry ?? class { register() {} })(x.shx_drop)
  const HEX = Array.from({ length: 256 }, (_, i) => (i + 256).toString(16).slice(1).toUpperCase())
  // The length a typed array really has, whatever a `length` put on it says; anything else is refused.
  const size = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(Uint8Array.prototype), 'length').get

  // Wasm memory as bytes, and the S bytes at p. Growing the memory empties both, so they are made again.
  let M = new Uint8Array, I
  const mem = () => M.length ? M : (I = (M = new Uint8Array(x.memory.buffer)).subarray(p, p + S), M)
  const at = () => (mem(), I)

  // The bytes of a hash, with methods that give them as text.
  class Hash extends Uint8Array {
    base(r) {
      const n = size.call(this)
      if (!Number.isInteger(r) || r != 64 && (r < 2 || r > 62)) throw RangeError('base must be an integer from 2 to 62, or 64')
      if (r & r - 1 && n > 1024) throw RangeError('bases other than 2, 4, 8, 16, 32 and 64 take at most 1024 bytes')
      if (9 * n <= S) {
        // The bytes go at p and their text after them: at most 8 characters for each.
        at().set(this)
        if (r == 16 && n <= 64) {
          let s = ''
          for (let i = 0; i < n; i++) s += HEX[M[p + i]]
          return s
        }
        const l = x.shx_base(p, n, r, p + n, S - n)
        return td.decode(mem().subarray(p + n, p + n + l))
      }
      // A longer hash is in base 2, 4, 8, 16, 32 or 64, where the length of the text is known. Too long a one traps.
      const t = Math.ceil(r == 64 ? 4 * n / 3 : 8 * n / (31 - Math.clz32(r))), c = Math.min(n + t, 2 ** 32 - 1), i = x.shx_alloc(c) >>> 0
      try {
        mem().subarray(i, i + n).set(this)
        const l = x.shx_base(i, n, r, i + n, t)
        return td.decode(mem().subarray(i + n, i + n + l))
      } finally {
        x.shx_free(i, c)
      }
    }

    hex() {
      return this.base(16)
    }
  }

  const len = n => {
    if (!Number.isInteger(n) || n < 0 || n > 2 ** 30) throw RangeError('output length must be an integer from 0 to 2^30 bytes')
    return n
  }

  // Puts `d` at p and returns its length, or returns its bytes when they may not fit.
  const put = d => {
    if (typeof d == 'string') {
      if (d.length * 3 <= S) return te.encodeInto(d, at()).written
      d = te.encode(d)
    } else if (ArrayBuffer.isView(d)) d = new Uint8Array(d.buffer, d.byteOffset, d.byteLength)
    else if (d instanceof ArrayBuffer) d = new Uint8Array(d)
    else throw TypeError('data must be a string, ArrayBuffer or typed array')
    if (d.length > S) return d
    at().set(d)
    return d.length
  }

  // Feeds a hasher what `put` returned.
  const feed = (h, d) => {
    if (typeof d == 'number') return x.shx_update(h, p, d)
    for (let i = 0; i < d.length; i += S) {
      const c = d.subarray(i, i + S)
      at().set(c)
      x.shx_update(h, p, c.length)
    }
  }

  // The `n` bytes at `o` as a hash.
  const take = (o, n) => {
    const r = new Hash(n), m = mem()
    if (n > 64) r.set(m.subarray(o, o + n))
    else for (let i = 0; i < n; i++) r[i] = m[o + i]
    return r
  }

  // A hasher's output: at p when it fits there, otherwise in memory of its own.
  const fin = (h, n) => {
    const o = n > S ? x.shx_alloc(n) >>> 0 : p
    try {
      x.shx_finalize(h, o)
      return take(o, n)
    } finally {
      if (n > S) x.shx_free(o, n)
    }
  }

  class Hasher {
    #h
    #n

    constructor(n = 32) {
      reg.register(this, this.#h = x.shx_new(this.#n = len(n)))
    }

    update(d) {
      feed(this.#h, put(d))
      return this
    }

    digest() {
      return fin(this.#h, this.#n)
    }
  }

  // One call when the input and the output both fit at p; otherwise a hasher, freed on the way out.
  const shx = (d, n = 32) => {
    const l = put((len(n), d))
    if (typeof l == 'number' && n <= S) return x.shx_hash(p, l, n), take(p, n)
    const h = x.shx_new(n)
    try {
      feed(h, l)
      return fin(h, n)
    } finally {
      x.shx_drop(h)
    }
  }

  return { Hasher, shx }
}
