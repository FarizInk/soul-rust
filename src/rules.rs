//! Validation rules for PHP rules that laravel-rust has no exact match for.

use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime};
use laravel::validation::{Field, InputValue, RuleError, ValidationRule};

/// PHP's `date` rule for the formats soul's clients send: RFC 3339 (`toISOString()`),
/// `Y-m-d H:i:s`, `Y-m-d\TH:i[:s]` and `Y-m-d`. Times without an offset are UTC, soul's
/// app timezone.
pub struct PhpDate;

impl ValidationRule for PhpDate {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()).and_then(parse_php_date) {
            Some(_) => Ok(()),
            None => Err(field.reject("The :attribute field must be a valid date.")),
        }
    }
}

/// PHP's `after:now`.
pub struct AfterNow;

impl ValidationRule for AfterNow {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()).and_then(parse_php_date) {
            Some(date) if date > laravel::now().timestamp() => Ok(()),
            _ => Err(field.reject("The :attribute field must be a date after now.")),
        }
    }
}

pub fn parse_php_date(value: &str) -> Option<Timestamp> {
    let value = value.trim();

    if let Ok(timestamp) = value.parse::<Timestamp>() {
        return Some(timestamp);
    }
    if let Ok(datetime) = value.parse::<DateTime>() {
        return datetime.in_tz("UTC").ok().map(|zoned| zoned.timestamp());
    }

    value
        .parse::<Date>()
        .ok()
        .and_then(|date| date.in_tz("UTC").ok())
        .map(|zoned| zoned.timestamp())
}

/// PHP's `array` rule, which takes a JSON object as well as a list.
pub struct PhpArray;

impl ValidationRule for PhpArray {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value {
            Some(InputValue::Array(_) | InputValue::Object(_)) | None => Ok(()),
            Some(_) => Err(field.reject("The :attribute field must be an array.")),
        }
    }
}
