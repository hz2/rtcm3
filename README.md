# rtcm3

[![crates.io](https://img.shields.io/crates/v/rtcm3.svg)](https://crates.io/crates/rtcm3)
[![docs.rs](https://img.shields.io/docsrs/rtcm3)](https://docs.rs/rtcm3)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![no_std](https://img.shields.io/badge/no__std-yes-brightgreen.svg)](#)

A `no_std`, allocation-free parser and encoder for **RTCM3** GNSS RTK
correction messages, the binary wire format used to distribute
differential GNSS/RTK corrections between base stations, NTRIP casters,
and rover receivers.

- **Three message types**, decode and encode: Stationary RTK Reference
  Station ARP (1005), GLONASS Code-Phase Biases (1230), and GPS MSM7
  (1077, the actual pseudorange/carrier-phase/Doppler/CNR observation
  data). Every test fixture is a real captured frame, cross-checked
  against [`pyrtcm`](https://github.com/semuconsulting/pyrtcm) and, for
  the harder MSM7 message, independently against
  [RTKLIB](https://github.com/tomojitakasu/RTKLIB)'s C source.
- **Fuzz-tested with [proptest](https://docs.rs/proptest)**: message
  decode never panics on arbitrary bytes, for both arbitrary and
  known-message-type payloads.
- **A genuine bit-level codec**: unlike a byte-aligned protocol, RTCM3
  packs arbitrary-bit-width fields MSB-first, including MSM's
  mask-driven, variable-length repeat groups (a satellite mask and signal
  mask determine a cell mask, and only after reading all three does the
  number of repeated field groups become known).
- **`no_std`, no `alloc`**: works on bare-metal targets with no allocator.
- **Zero mandatory dependencies.** The bit-level codec and CRC-24Q are
  hand-rolled.
- **`#![forbid(unsafe_code)]`.**
- **Formal verification** of the CRC-24Q, bit reader, frame layer and message decoders with
  [Kani](#formal-verification), not just tests.

**Try it in your browser:** [hz2.github.io/rtcm3](https://hz2.github.io/rtcm3/):
paste a RTCM 3 frame and it is decoded locally by this crate compiled to
WebAssembly. The page source and build script are in [`demo/`](demo).

## Crates

| Crate | Description |
| --- | --- |
| [`rtcm3`](crates/rtcm3) | The `no_std`, no-`alloc` parser/encoder library. |
| [`rtcm3-cli`](crates/rtcm3-cli) | A small command-line decoder (installs as `rtcm3`). |
| [`rtcm3-ffi`](crates/rtcm3-ffi) | C FFI bindings, for calling from C/C++. |

## Quick start

```rust
let message = rtcm3::decode(&frame_bytes)?;

let rtcm3::Rtcm3Message::StationArp(arp) = message else {
    panic!("expected a Stationary RTK Reference Station ARP message");
};
println!("x={:.4}m y={:.4}m z={:.4}m", arp.x_meters(), arp.y_meters(), arp.z_meters());
```

Add it to a project with:

```sh
cargo add rtcm3
```

## Message type coverage

| Type | What |
| --- | --- |
| 1005 | Stationary RTK Reference Station ARP |
| 1230 | GLONASS Code-Phase Biases |
| 1077 | GPS Full Pseudoranges and PhaseRanges plus CNR (MSM7) |

A real captured MSM7 frame can carry trailing padding bits beyond what
its own mask-derived field counts require (confirmed independently via
RTKLIB's own decoder, whose length check is `>=` not `==`); this crate's
decoder tolerates that the same way, documented in
[`crates/rtcm3/src/message/gps_msm7.rs`](crates/rtcm3/src/message/gps_msm7.rs).

See [`crates/rtcm3/src/lib.rs`](crates/rtcm3/src/lib.rs) for the crate's
module layout and [`crates/rtcm3/src/message`](crates/rtcm3/src/message)
for each message type, each with its own real-fixture tests.

## C FFI

[`rtcm3-ffi`](crates/rtcm3-ffi) exposes a C API over the core decoder: an
opaque message handle, a small error enum, and one
`rtcm3_message_as_<type>` accessor per message type. See
[`crates/rtcm3-ffi/include/rtcm3.h`](crates/rtcm3-ffi/include/rtcm3.h)
for the generated header and
[`crates/rtcm3-ffi/tests/smoke.c`](crates/rtcm3-ffi/tests/smoke.c) for a
worked example.

## Building

This project is built and checked with [Nix](https://nixos.org/):

```sh
nix develop        # dev shell: toolchain, rust-analyzer
nix flake check -L # fmt, clippy (pedantic), tests, no_std/no_alloc cross-compile, FFI header/smoke checks
nix build           # rtcm3-cli (default package)
nix build .#rtcm3
nix build .#rtcm3-ffi
```

`nix flake check -L` is the whole gate: it runs on our own machines before
every release, and there is no hosted CI.

Without Nix, a standard `cargo build` / `cargo test` from the workspace root
also works with a recent stable Rust toolchain (edition 2024, MSRV tracked
in `Cargo.toml`).

## Fuzzing

`fuzz/` holds [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) targets
that feed arbitrary bytes to the decoders, including targets that skip the
checksum so random inputs reach the message decoders instead of failing the
CRC. Last run 2026-12-09, five minutes per target, no crashes:

| target | input | runs |
| --- | --- | --- |
| `decode_frame` | whole frame | 53,280,298 |
| `decode_message` | message payload with framing and CRC skipped | 9,051,494 |

```sh
nix develop .#fuzz -c sh -c 'cd fuzz && cargo fuzz run decode_frame'
```

This is testing, not proof. Kani below proves the CRC, the frame layer and
each message decoder within stated bounds; a proof that the whole decoder
never panics is tracked in [#1](https://github.com/hz2/rtcm3/issues/1).

## Formal verification

The CRC-24Q checksum, the bit reader, the frame layer and the message
decoders are checked with [Kani](https://github.com/model-checking/kani), a
bounded model checker for Rust. The harnesses sit behind `#[cfg(kani)]`, so
they add nothing to normal builds.

Unrolling the bit reader's per-bit loop at every field read made a direct
proof of the whole decoder run out of memory. So the two loop-heavy leaves
carry Kani function contracts that are verified once, and the proofs above
them use `#[kani::stub_verified]` to call the contract instead of the loop:

- `BitReader::read_u64`: the result fits in the requested width, the
  position advances by exactly `nbits` on success and not at all on error,
  and the position stays inside the data.
- `crc::checksum`: the result fits in 24 bits.

What is proved (each harness is run on its own):

| harness | claim | bound | time |
| --- | --- | --- | --- |
| `bits::reader::kani_proofs::read_u64_contract` | the `read_u64` contract holds | slices up to 1023 bytes (the largest payload), any `nbits` | 92s |
| `crc::kani_proofs::checksum_contract` | the `checksum` contract holds | slices up to 128 bytes | 33s |
| `crc::kani_proofs::checksum_never_panics` | CRC never panics | exactly 16 bytes | 1s |
| `frame::kani_proofs::parse_any_frame_never_panics` | `Frame::parse` never panics, uses the CRC contract | every length up to `MAX_FRAME_LEN` (1029 bytes) | 3s |
| `frame::kani_proofs::parse_never_panics` | `Frame::parse` never panics, real CRC | 16 bytes | 2s |
| `frame::kani_proofs::encode_never_panics` | `encode` never panics | 8-byte payload | 2s |
| `frame::kani_proofs::encode_then_parse_round_trips` | encode then parse returns the payload | 8-byte payload | 4s |
| `message::station_arp::kani_proofs::decode_never_panics` | type 1005 decode never panics | up to 24 bytes | 3s |
| `message::glonass_bias::kani_proofs::decode_never_panics` | type 1230 decode never panics | up to 24 bytes | 3s |
| `message::gps_msm7::kani_proofs::decode_never_panics` | type 1077 decode never panics | up to 22 bytes | 41s |

Each proof carries `kani::cover!` checks so it is shown non-vacuous: a
valid frame parses `Ok`, a bad CRC, a bad preamble, set reserved bits and a
short buffer are each reachable in the frame proof, and each message
decoder reaches both `Ok` and `Err`.

Not covered:

- The whole decoder, `rtcm3::decode`, is not proved as one harness (issue
  [#1](https://github.com/hz2/rtcm3/issues/1) stays open). The frame layer
  and each message decoder are proved separately; their composition is not.
- Type 1077 only up to 22 bytes of payload, which is the header and masks
  but not a full satellite. The satellite and cell column loops are not
  proved for realistic message sizes. Contract checking and plain proofs of
  `GpsMsm7::decode` both exhaust 3 GB at 24 bytes, because the
  decoder builds two 64-entry arrays of structs.
- Types 1005 and 1230 are bounded at 24 bytes, which is longer than either
  message.
- Panic freedom only. Decoded values are not checked against the standard;
  the pyrtcm and RTKLIB cross-checks in the tests do that.
- The CRC contract is verified for inputs up to 128 bytes only (1029 bytes
  ran out of memory), yet the frame proof stubs it for frames up to 1029
  bytes. The 24-bit result follows from the final mask by inspection, but
  the proof does not show it beyond 128 bytes.

Kani needs its own toolchain download (a pinned nightly plus CBMC), which
needs network access and does not run inside the hermetic Nix sandbox, so it
is a manual step rather than part of `nix flake check`. The workspace
`Cargo.toml` enables the unstable `function-contracts` and `stubbing`
features, so a plain `cargo kani` picks them up. Run one harness at a time
under a memory cap:

```sh
cargo install --locked kani-verifier
cargo kani setup
systemd-run --user --scope -p MemoryMax=3G -p MemorySwapMax=0 \
  cargo kani -p rtcm3 --harness read_u64_contract
```

Replace `read_u64_contract` with any harness name from the table.

## License

MIT. See [LICENSE](LICENSE).
