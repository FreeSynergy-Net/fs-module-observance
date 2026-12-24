//! Pattern: Adapter – the seam of the crate: the trait behind which the sun crate can be swapped.
//! The interface of "where the sun is".

use fs_kernel_types::coded::Coded;

use crate::{SunCode, SunQuery, SunTimes};

/// Pattern: Strategy (and Adapter seam) – one way to compute the sun's day; the crate behind it can be swapped
/// without a change for the caller.
pub trait SunSource {
    /// The sun's day for the query.
    ///
    /// # Errors
    /// [`SunCode::OutsideModel`] for a day the model does not cover, [`SunCode::Calculation`] when it fails.
    /// Polar day and night are NOT errors: they are `SunEvent::Always` and `SunEvent::Never`.
    fn times(&self, query: &SunQuery) -> Result<SunTimes, Coded<SunCode>>;
}
