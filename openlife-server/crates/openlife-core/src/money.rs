use serde::{Deserialize, Serialize};

/// ISO 4217 currency code. v1 does not convert between currencies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Currency(pub String);

impl Default for Currency {
    fn default() -> Self {
        Self("UAH".into())
    }
}

/// Amount in minor units (kopiiky, cents). Always stored as a positive integer
/// on transactions; the sign comes from `income` / `expense` / `transfer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MinorUnits(pub i64);

impl MinorUnits {
    pub fn new(value: i64) -> Result<Self, &'static str> {
        if value <= 0 {
            Err("amount_minor must be > 0")
        } else {
            Ok(Self(value))
        }
    }
}
