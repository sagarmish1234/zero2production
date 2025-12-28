use actix_web::{HttpResponse, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_aux::field_attributes::deserialize_number_from_string;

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
