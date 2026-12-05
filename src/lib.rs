//#![no_std]

use rschess::Move;
use wasm_bindgen::prelude::*;
mod puzzle;

#[wasm_bindgen]
pub fn attempt_move(uci: &str) -> bool {
    return Move::from_uci(uci).is_ok();
}
