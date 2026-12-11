import b from './wasm.js'
import make from './core.js'

// The wasm as bytes: in one call where the runtime has it, otherwise by a loop, which starts up far faster than a callback.
const raw = s => {
  const u = new Uint8Array(s.length)
  for (let i = 0; i < s.length; i++) u[i] = s.charCodeAt(i)
  return u
}
export const { Hasher, shx } = make((await WebAssembly.instantiate(Uint8Array.fromBase64?.(b) ?? raw(atob(b)))).instance.exports)
