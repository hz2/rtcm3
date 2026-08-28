//! Error types for frame parsing and message decoding/encoding.

/// A framing-level error: wrong length, bad preamble, or a failed CRC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FrameError {
    /// The buffer was too short to hold even a minimal frame header.
    TooShort,
}
