//! A `no_std`, allocation-free parser and encoder for RTCM3 GNSS RTK
//! correction messages, the binary wire format used to distribute
//! differential GNSS/RTK corrections between base stations, NTRIP
//! casters, and rover receivers.
//!
//! This crate is a skeleton under active development; frame parsing and
//! message decoding are not yet implemented.
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod bits;
pub mod crc;
pub mod error;
pub mod frame;
