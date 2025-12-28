use actix_web::{HttpResponse, error, http::StatusCode};
use derive_more::{Display, Error};

use crate::domain::ApiResponse;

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
