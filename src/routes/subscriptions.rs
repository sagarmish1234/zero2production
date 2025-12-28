use actix_web::{
    HttpResponse,
    http::StatusCode,
    post,
    web::{self, Form},
};
use sqlx::PgPool;

use crate::{
    database::insert_subscriber,
    domain::{ApiResponse, FormData, ValidatedSubscriber, ValidationError},
};

#[tracing::instrument(
    name = "Adding a new subscriber",
    skip(form, pool),
    fields(
        subscriber_email = %form.email,
        subscriber_name= %form.name
    )
)]
#[post("/subscriptions")]
pub async fn subscribe(
    form: Form<FormData>,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ValidationError> {
    let new_subscriber = ValidatedSubscriber::try_from(form.0)?;
    match insert_subscriber(&new_subscriber, &pool).await {
        Ok(_) => Ok(ApiResponse::new(
            "Subscriber saved successfully".into(),
            StatusCode::OK.as_u16(),
        )
        .into()),
        Err(err) => Ok(ApiResponse::new(
            err.to_string(),
            StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
        )
        .into()),
    }
}
