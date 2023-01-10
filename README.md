# rust-wasm-template

Starter: Rust crate -> wasm-bindgen -> typed TS
entry (2023).

## Layout
    src/lib.rs      rust code + #[wasm_bindgen] fns
    js/index.ts     thin typed wrapper (hand-kept
                    for now; seam-gen output goes
                    here when we adopt it)
    Cargo.toml      cdylib + wasm-bindgen

## Build
    wasm-pack build --target web
    # pkg/ is the publishable output

## Conventions
- no host imports in v1
- errors cross as {code, message}, codes from
  the seam-core table
- one crate per module; no workspace yet
