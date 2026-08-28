//! Human-readable printing of decoded RTCM3 messages.

use rtcm3::Rtcm3Message;

pub fn print_message(message: &Rtcm3Message) {
    match message {
        Rtcm3Message::StationArp(m) => {
            println!(
                "MT1005 station={} x={:.4}m y={:.4}m z={:.4}m gps={} glonass={} galileo={}",
                m.reference_station_id,
                m.x_meters(),
                m.y_meters(),
                m.z_meters(),
                m.gps_indicator,
                m.glonass_indicator,
                m.galileo_indicator
            );
        }
        Rtcm3Message::GlonassBias(m) => {
            println!(
                "MT1230 station={} l1_ca={:?} l1_p={:?} l2_ca={:?} l2_p={:?}",
                m.reference_station_id,
                m.l1_ca_bias_meters(),
                m.l1_p_bias_meters(),
                m.l2_ca_bias_meters(),
                m.l2_p_bias_meters()
            );
        }
        Rtcm3Message::GpsMsm7(m) => {
            println!(
                "MT1077 station={} tow_ms={} satellites={} signals={} cells={}",
                m.reference_station_id,
                m.gps_epoch_time_tow_ms,
                m.num_satellites(),
                m.num_signals(),
                m.num_cells()
            );
        }
        other => println!("<unhandled message: {other:?}>"),
    }
}
