//! Browser demo for rtcm3. The page writes its input into the input buffer,
//! calls [`decode`], and reads the result text back out of the output buffer.
//! No wasm-bindgen: three exports and a few lines of JavaScript.

use std::cell::RefCell;

const INPUT_CAP: usize = 4096;

thread_local! {
    static INPUT: RefCell<Vec<u8>> = RefCell::new(vec![0; INPUT_CAP]);
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Returns the address of the input buffer the page writes into.
#[unsafe(no_mangle)]
pub extern "C" fn input_ptr() -> *mut u8 {
    INPUT.with(|b| b.borrow_mut().as_mut_ptr())
}

/// Decodes the first `len` bytes of the input buffer and returns the length
/// of the result text, which [`output_ptr`] points at.
#[unsafe(no_mangle)]
pub extern "C" fn decode(len: usize) -> usize {
    let text = INPUT.with(|b| {
        let b = b.borrow();
        let s = core::str::from_utf8(&b[..len.min(INPUT_CAP)]).unwrap_or("");
        render(s.trim())
    });
    OUTPUT.with(|o| {
        *o.borrow_mut() = text;
        o.borrow().len()
    })
}

/// Returns the address of the last result text.
#[unsafe(no_mangle)]
pub extern "C" fn output_ptr() -> *const u8 {
    OUTPUT.with(|o| o.borrow().as_ptr())
}

fn parse_hex(s: &str) -> Result<Vec<u8>, String> {
    let digits: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if digits.len() % 2 != 0 {
        return Err(format!("odd number of hex digits ({})", digits.len()));
    }
    (0..digits.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&digits[i..i + 2], 16).map_err(|_| format!("not hex at {i}")))
        .collect()
}

fn render(input: &str) -> String {
    let bytes = match parse_hex(input) {
        Ok(b) => b,
        Err(e) => return format!("input error: {e}"),
    };
    match rtcm3::decode(&bytes) {
        Ok(msg) => format!("{msg:#?}"),
        Err(e) => format!("error: {e}"),
    }
}
