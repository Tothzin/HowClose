# How Is This Related to e?

An experimental mathematical web app built with `SvelteKit` + `Rust` compiled to `WebAssembly`.

The app accepts any positive number and generates six playful but mathematically grounded ways it
relates to Euler's number `e`, including:

- exact exponential form `x = e^ln(x)`
- additive, multiplicative, and logarithmic distance from `e`
- decompositions using `e`, `e^n`, `e^e`, and nearby expressions
- continued-fraction inspired approximations using convergents of `e`
- natural-process relationships such as growth, decay, entropy, Stirling, and Poisson
- a deterministic "e-compatibility" score

It also includes an animated gravity visualization that shows the number spiraling inward toward
`e` on a logarithmic scale, plus a toggle to reveal why each section is actually mathematically
meaningful.

## Structure

- `engine/` — Rust math engine exposed through `wasm-bindgen`
- `web/` — SvelteKit frontend, canvas visualization, and section UI
- `scripts/build-wasm.sh` — builds the Rust crate into `web/src/lib/wasm/pkg`

## Requirements

- Node.js / npm
- Rust + Cargo
- `wasm-pack`

## Development

```bash
cd web
npm run dev
```

That command rebuilds the WASM package first, then starts the Svelte dev server.

## Verification

```bash
cd engine
cargo test

cd ../web
npm run check
npm run build
```
