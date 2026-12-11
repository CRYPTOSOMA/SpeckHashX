# Build

```sh
cargo test                              # Rust crate
cd npm && bun run build && bun test     # wasm + npm package
cd site && bun install && bun run build  # the site, which uses the published npm package
```

`npm/build.js` compiles the crate for `wasm32-unknown-unknown` and inlines the result as
base64 in `npm/wasm.js`, so the package has no dependencies and needs no bundler setup.

Cloudflare Workers refuse to compile wasm from bytes, so the build also writes `npm/speckhashx.wasm`.
Their builds (Wrangler and the Cloudflare Vite plugin) pick `npm/workerd.js` through the `workerd`
condition in `package.json`, compile that file and hand it over as a module.
`npm/core.js` is the rest of the package, shared by both entries.
