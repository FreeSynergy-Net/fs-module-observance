//! The horizon an event is counted at: a named angle.
//!
//! Pattern: Value object – a name and an angle in degrees (`Measure`, UCUM `deg`); the four well-known horizons are
//! DATA in one table ([`WELL_KNOWN`]), never a branch in code.

use fs_kernel_types::coded::Coded;
use fs_kernel_types::{Decimal, Measure, UnitRef};

use crate::SunCode;

/// The four well-known horizons, in ONE place: name and the elevation of the sun's centre in degrees (negative =
/// below the horizon). `sun-rise-set` is the conventional -50' (refraction 34' plus the sun's radius 16'), the value
/// the US Naval Observatory uses; the others are the twilight definitions. More horizons are made with
/// [`Horizon::custom`] from data.
pub const WELL_KNOWN: [(&str, &str); 4] = [
    ("sun-rise-set", "-0.83333"),
    ("civil", "-6"),
    ("nautical", "-12"),
    ("astronomical", "-18"),
];

const NAME_MAX: usize = 40;

/// The name of a horizon: lower-case words with `-` between them, e.g. `civil` or `fajr-18`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HorizonName(String);

impl HorizonName {
    /// Check and keep a name.
    ///
    /// # Errors
    /// [`SunCode::HorizonName`] when it is empty, longer than 40 characters, or not made of `a-z`, `0-9` and single
    /// `-` between words.
    pub fn new(name: &str) -> Result<Self, Coded<SunCode>> {
        let words_ok = name.split('-').all(|w| {
            !w.is_empty()
                && w.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        });
        if name.len() > NAME_MAX || !words_ok {
            return Err(SunCode::HorizonName.failure());
        }
        Ok(Self(name.to_owned()))
    }

    /// The name as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A horizon: a name and the elevation of the sun's centre as a `Measure` in degrees.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Horizon {
    name: HorizonName,
    angle: Measure,
}

impl Horizon {
    /// A well-known horizon by its name (`sun-rise-set`, `civil`, `nautical`, `astronomical`), `None` for any
    /// other name.
    #[must_use]
    pub fn well_known(name: &str) -> Option<Self> {
        let (_, angle) = WELL_KNOWN.iter().find(|(n, _)| *n == name)?;
        let degrees = UnitRef::ucum("deg").ok()?;
        Some(Self {
            name: HorizonName::new(name).ok()?,
            angle: Measure::new(Decimal::parse(angle).ok()?, degrees),
        })
    }

    /// The names of the well-known horizons, in table order.
    pub fn well_known_names() -> impl Iterator<Item = &'static str> {
        WELL_KNOWN.iter().map(|(name, _)| *name)
    }

    /// A horizon from data: any name and an angle in degrees between -90 and 90.
    ///
    /// # Errors
    /// [`SunCode::HorizonAngle`] when the unit is not UCUM `deg` or the value is outside -90..=90.
    pub fn custom(name: HorizonName, angle: Measure) -> Result<Self, Coded<SunCode>> {
        let degrees = UnitRef::ucum("deg").map_err(|_| SunCode::HorizonAngle.failure())?;
        if angle.unit.canonical() != degrees.canonical()
            || angle.value > Decimal::from_i64(90)
            || angle.value < Decimal::from_i64(-90)
        {
            return Err(SunCode::HorizonAngle.failure());
        }
        Ok(Self { name, angle })
    }

    /// The name.
    #[must_use]
    pub fn name(&self) -> &HorizonName {
        &self.name
    }

    /// The elevation of the sun's centre in degrees (UCUM `deg`); negative is below the horizon.
    #[must_use]
    pub fn angle(&self) -> &Measure {
        &self.angle
    }
}
