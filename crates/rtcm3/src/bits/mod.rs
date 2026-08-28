//! MSB-first bit-level codec for RTCM3 message payloads.

mod reader;
mod writer;

pub use reader::BitReader;
pub use writer::BitWriter;
