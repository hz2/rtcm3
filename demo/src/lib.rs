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
        Ok(msg) => format!("{}\n--- decoded fields ---\n{msg:#?}", summary(&msg)),
        Err(e) => format!("error: {e}"),
    }
}

// one plain-language line per message, in everyday units
fn summary(msg: &rtcm3::Rtcm3Message) -> String {
    use rtcm3::Rtcm3Message as M;
    match msg {
        M::StationArp(a) => {
            let (x, y, z) = (a.x_meters(), a.y_meters(), a.z_meters());
            let (lat, lon, h) = ecef_to_geodetic(x, y, z);
            format!(
                "base station {}: ECEF x {x:.4} m, y {y:.4} m, z {z:.4} m\n= latitude {lat:.7}, longitude {lon:.7}, ellipsoid height {h:.3} m (WGS84)",
                a.reference_station_id
            )
        }
        M::GlonassBias(b) => format!(
            "GLONASS code-phase biases from station {}",
            b.reference_station_id
        ),
        M::GpsMsm7(m) => format!(
            "GPS observations (MSM7): {} satellites, {} signals, {} cells",
            m.num_satellites(),
            m.num_signals(),
            m.num_cells()
        ),
        // the enum is non_exhaustive
        other => format!(
            "{}",
            format!("{other:?}").split('(').next().unwrap_or_default()
        ),
    }
}

// standard closed-form ECEF to WGS84 conversion (Bowring), good to well under a millimetre here
fn ecef_to_geodetic(x: f64, y: f64, z: f64) -> (f64, f64, f64) {
    let a = 6_378_137.0_f64;
    let f = 1.0 / 298.257_223_563;
    let b = a * (1.0 - f);
    let e2 = f * (2.0 - f);
    let ep2 = (a * a - b * b) / (b * b);
    let p = x.hypot(y);
    let th = (z * a).atan2(p * b);
    let lat = (z + ep2 * b * th.sin().powi(3)).atan2(p - e2 * a * th.cos().powi(3));
    let n = a / (1.0 - e2 * lat.sin().powi(2)).sqrt();
    let h = p / lat.cos() - n;
    (lat.to_degrees(), y.atan2(x).to_degrees(), h)
}
