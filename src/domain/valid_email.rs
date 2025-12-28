use nutype::nutype;
use once_cell::sync::Lazy;
use regex::Regex;

use crate::domain::ValidationError;

static EMAIL_REGEX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").expect("Invalid Email")
});

#[nutype(
    sanitize(trim, lowercase),
    validate(with=validate_email, error=ValidationError),
    derive(Debug, AsRef,Serialize, Deserialize)
)]
pub struct ValidEmail(String);

fn validate_email(email: &str) -> Result<(), ValidationError> {
    match EMAIL_REGEX.is_match(email) {
        true => Ok(()),
        false => Err(ValidationError::InvalidEmail),
    }
}
