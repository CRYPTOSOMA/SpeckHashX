// What Cloudflare Workers load in place of index.js. They refuse to compile wasm from bytes,
// so their build compiles speckhashx.wasm and this import is the module it made.
import m from './speckhashx.wasm'
import make from './core.js'

export const { Hasher, shx } = make(new WebAssembly.Instance(m).exports)
