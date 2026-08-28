//! Cross-validated against a bulk decode of real captured RTCM3 frames from
//! `pyrtcm`'s own test corpus
//! (<https://github.com/semuconsulting/pyrtcm/tree/main/tests>:
//! `pygpsdata-RTCM3.log`, a mixed NMEA/UBX/RTCM3 stream, and
//! `pygpsdata-1230.bin`), independently decoded with `pyrtcm` itself (not
//! hand-derived). `tests/fixtures/pyrtcm_sample.txt` holds one
//! `HEX|TYPE|...fields...` line per frame of a type this crate decodes
//! that `pyrtcm` found in either source.

use rtcm3::{Frame, Rtcm3Message};

const FIXTURES: &str = include_str!("fixtures/pyrtcm_sample.txt");

fn hex_decode(hex: &str) -> std::vec::Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

fn parse_opt_i32(s: &str) -> Option<i32> {
    if s.is_empty() { None } else { s.parse().ok() }
}

#[test]
fn matches_pyrtcm_on_real_captured_frames() {
    let mut checked = 0usize;

    for line in FIXTURES.lines() {
        let mut parts = line.split('|');
        let hex = parts.next().unwrap();
        let msg_type = parts.next().unwrap();

        let raw = hex_decode(hex);
        let frame = Frame::parse(&raw).unwrap_or_else(|e| panic!("failed to parse {hex}: {e}"));
        let message = Rtcm3Message::decode(frame.payload())
            .unwrap_or_else(|e| panic!("failed to decode {hex}: {e}"));

        match msg_type {
            "1005" => {
                let station_id: u16 = parts.next().unwrap().parse().unwrap();
                let x: f64 = parts.next().unwrap().parse().unwrap();
                let y: f64 = parts.next().unwrap().parse().unwrap();
                let z: f64 = parts.next().unwrap().parse().unwrap();

                let Rtcm3Message::StationArp(m) = message else {
                    panic!("expected StationArp for {hex}");
                };
                assert_eq!(m.reference_station_id, station_id, "station id for {hex}");
                assert!((m.x_meters() - x).abs() < 1e-3, "x for {hex}");
                assert!((m.y_meters() - y).abs() < 1e-3, "y for {hex}");
                assert!((m.z_meters() - z).abs() < 1e-3, "z for {hex}");
            }
            "1230" => {
                let station_id: u16 = parts.next().unwrap().parse().unwrap();
                let l1_ca = parse_opt_i32(parts.next().unwrap());
                let l1_p = parse_opt_i32(parts.next().unwrap());
                let l2_ca = parse_opt_i32(parts.next().unwrap());
                let l2_p = parse_opt_i32(parts.next().unwrap());

                let Rtcm3Message::GlonassBias(m) = message else {
                    panic!("expected GlonassBias for {hex}");
                };
                assert_eq!(m.reference_station_id, station_id, "station id for {hex}");
                assert_eq!(m.l1_ca_bias_raw, l1_ca, "l1_ca for {hex}");
                assert_eq!(m.l1_p_bias_raw, l1_p, "l1_p for {hex}");
                assert_eq!(m.l2_ca_bias_raw, l2_ca, "l2_ca for {hex}");
                assert_eq!(m.l2_p_bias_raw, l2_p, "l2_p for {hex}");
            }
            "1077" => {
                let station_id: u16 = parts.next().unwrap().parse().unwrap();
                let tow_ms: u32 = parts.next().unwrap().parse().unwrap();
                let nsat: u32 = parts.next().unwrap().parse().unwrap();
                let nsig: u32 = parts.next().unwrap().parse().unwrap();
                let ncell: u32 = parts.next().unwrap().parse().unwrap();
                let sat0_rough_range: u8 = parts.next().unwrap().parse().unwrap();

                let Rtcm3Message::GpsMsm7(m) = message else {
                    panic!("expected GpsMsm7 for {hex}");
                };
                assert_eq!(m.reference_station_id, station_id, "station id for {hex}");
                assert_eq!(m.gps_epoch_time_tow_ms, tow_ms, "tow_ms for {hex}");
                assert_eq!(m.num_satellites(), nsat, "num_satellites for {hex}");
                assert_eq!(m.num_signals(), nsig, "num_signals for {hex}");
                assert_eq!(m.num_cells(), ncell, "num_cells for {hex}");
                assert_eq!(
                    m.satellites[0].rough_range_ms_raw, sat0_rough_range,
                    "sat0 rough range for {hex}"
                );
            }
            other => panic!("unknown fixture message type {other}"),
        }
        checked += 1;
    }

    assert!(
        checked >= 8,
        "expected at least 8 real fixtures, only checked {checked}"
    );
}
