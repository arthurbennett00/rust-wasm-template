//! Starter lib: one transform + a version.
//! The shape is the seam convention: bytes in,
//! bytes out, errors as {code, message} (the
//! seam-core Code table).
use wasm_bindgen::prelude::*;

/// Transform: reverse the buffer and append a
/// checksum byte. Boring on purpose — the template
/// should do nothing clever.
#[wasm_bindgen]
pub fn process(input: Uint8Array) -> Uint8Array {
    let mut out = input.to_vec();
    out.reverse();
    let sum: u8 = out.iter().fold(0u8, |a, &b| a.wrapping_add(b));
    out.push(sum);
    Uint8Array::from(out)
}

/// Version string. The CI stamps it; a mismatch
/// between the .wasm and the .js is the classic
/// failure mode of hand-deployed modules.
#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn process_reverses_and_sums() {
        // (run under wasm-pack test --node)
        let out = process(Uint8Array::from(&[1u8, 2, 3]));
        assert_eq!(out.to_vec(), vec![3, 2, 1, 6]);
    }
}
