use actix_web::{HttpResponse, error, http::StatusCode};
use derive_more::{Display, Error};
use nutype::nutype;
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_aux::field_attributes::deserialize_number_from_string;

static EMAIL_REGEX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").expect("Invalid Email")
});

#[derive(Serialize, Deserialize)]
pub struct ApiResponse {
    pub message: String,

    #[serde(deserialize_with = "deserialize_number_from_string")]
    pub status: u16,
}

impl ApiResponse {
    pub fn new(message: String, status: u16) -> Self {
        Self { message, status }
    }
}

impl From<ApiResponse> for HttpResponse {
    fn from(val: ApiResponse) -> Self {
        match serde_json::to_string(&val) {
            Ok(json) => {
                HttpResponse::build(StatusCode::from_u16(val.status).expect("Invalid status code"))
                    .body(json)
            }
            Err(_) => HttpResponse::InternalServerError().body("Internal Server Error"),
        }
    }
}

#[derive(Debug, Display, Error)]
pub enum ValidationError {
    #[display("Invalid email format")]
    InvalidEmail,
    #[display("Name should not be empty")]
    EmptyName,
}
impl error::ResponseError for ValidationError {
    fn error_response(&self) -> HttpResponse {
        ApiResponse::new(self.to_string(), StatusCode::BAD_REQUEST.into()).into()
    }
    fn status_code(&self) -> StatusCode {
        StatusCode::BAD_REQUEST
    }
}

#[derive(Debug, Deserialize)]
pub struct FormData {
    pub email: String,
    pub name: String,
}

#[nutype(
    sanitize(trim, lowercase),
    validate(with=validate_email, error=ValidationError),
    derive(Debug, AsRef,Serialize, Deserialize)
)]
pub struct ValidEmail(String);

#[nutype(
    sanitize(trim, lowercase),
    validate(not_empty, len_char_max = 256),
    derive(Debug, AsRef, Serialize, Deserialize)
)]
pub struct ValidName(String);

#[derive(Deserialize)]
pub struct ValidatedSubscriber {
    pub email: ValidEmail,
    pub name: ValidName,
}

impl TryFrom<FormData> for ValidatedSubscriber {
    type Error = ValidationError;

    fn try_from(value: FormData) -> Result<Self, Self::Error> {
        Ok(Self {
            name: ValidName::try_new(&value.name).map_err(|_| ValidationError::EmptyName)?,
            email: ValidEmail::try_new(&value.email)?,
        })
    }
}

fn validate_email(email: &str) -> Result<(), ValidationError> {
    match EMAIL_REGEX.is_match(email) {
        true => Ok(()),
        false => Err(ValidationError::InvalidEmail),
    }
}
