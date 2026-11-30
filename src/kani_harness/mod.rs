//! Bounded Kani verification harnesses for `compute_share` rounding modes (Issue #465).
//!
//! Enabled only with `--features kani` so default `cargo test` / CI are unaffected.
//! Proofs exhaustively cover `amount ∈ [-2^32, 2^32]` and `bps ∈ [0, 10_000]`,
//! plus a full-`i128` no-panic harness for `compute_share`.
//!
//! ## How to run
//!
//! ```sh
//! # Symbolic proofs (requires the Kani toolchain; not run in default CI):
//! cargo kani --features kani
//!
//! # Concrete shims that mirror every proof (run in ordinary CI, no Kani needed):
//! cargo test --lib kani_harness
//! ```
//!
//! ## Proved properties (`compute_share`)
//!
//! - `result ∈ [0, amount]` for `amount >= 0`, `bps <= 10_000`.
//! - `share_and_dust` reconstruction: `share * 10_000 + dust == amount * bps`.
//! - Monotonic in `bps` for fixed `amount` (non-decreasing if `amount >= 0`,
//!   non-increasing if `amount <= 0`).
//! - No panic for any `i128` `amount` including `i128::MAX`/`i128::MIN`.
//! - Bounds, rounding-direction, and full-share identities (see
//!   `compute_share` module header for the harness table).

#[cfg(any(feature = "kani", test))]
pub mod compute_share;

/// Kani bounded verification harness for `cancel_issuer_transfer` (Issue #577).
///
/// The harness models the issuer-transfer state machine as a pure-Rust function
/// and proves:
/// - No orphan `PendingIssuerTransfer` storage key after a successful cancel.
/// - The offering's issuer field is unchanged by cancel.
/// - Cancel with no proposal pending returns `NoTransferPending`.
/// - Propose → Cancel leaves storage identical to the pre-propose baseline.
/// - Stored `expiry_secs` is always `0` or within `[MIN_EXPIRY, MAX_EXPIRY]`.
/// - Double-cancel is rejected with `NoTransferPending`.
/// - Unauthorised cancel is rejected.
///
/// The `#[cfg(test)]` shims run as ordinary cargo tests in CI without the Kani toolchain.
pub mod issuer_transfer_cancel;
