#![no_main]
// skips framing and crc so the message decoders see every input
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = rtcm3::Rtcm3Message::decode(data);
});
