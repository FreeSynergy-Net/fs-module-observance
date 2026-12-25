//! Why a sun time cannot be given, as codes (ADR 0057).
//!
//! Pattern: Value object – the catalog of this crate behind the shared `ErrorCode` of `fs-kernel-types`; a failure is a
//! `Coded<SunCode>`, and the program words it under `sun-error-<name>`.

use fs_kernel_types::coded::{Coded, ErrorCode};

/// What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SunCode {
    /// A horizon name that is empty, not lower-case kebab words, or too long.
    HorizonName,
    /// A horizon angle that is not degrees (UCUM `deg`) or not between -90 and 90.
    HorizonAngle,
    /// A window whose length is outside the allowed bounds (a day is about 24 hours; 23 and 25 are allowed).
    WindowLength,
    /// A day outside the years the astronomy model covers.
    OutsideModel,
    /// The calculation itself failed (the crate behind the adapter refused or could not resolve it).
    Calculation,
}

impl ErrorCode for SunCode {
    const PREFIX: &'static str = "sun-error-";

    const ALL: &'static [Self] = &[
        Self::HorizonName,
        Self::HorizonAngle,
        Self::WindowLength,
        Self::OutsideModel,
        Self::Calculation,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::HorizonName => "horizon-name",
            Self::HorizonAngle => "horizon-angle",
            Self::WindowLength => "window-length",
            Self::OutsideModel => "outside-model",
            Self::Calculation => "calculation",
        }
    }
}

impl SunCode {
    /// This code as a failure without parameters.
    pub(crate) fn failure(self) -> Coded<Self> {
        Coded::new(self)
    }
}
