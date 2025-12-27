use actix_web::{
    HttpResponse, post,
    web::{self, Form},
};
use sqlx::{
    PgPool,
    types::{Uuid, chrono::Utc},
};

use crate::domain::{FormData, ValidatedSubscriber, ValidationError};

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
        Ok(_) => Ok(HttpResponse::Ok().finish()),
        Err(_) => Ok(HttpResponse::InternalServerError().finish()),
    }
}

#[tracing::instrument(
    name = "Saving new subscriber details in the database",
    skip(form, pool)
)]
async fn insert_subscriber(form: &ValidatedSubscriber, pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
            INSERT INTO subscriptions (id, email, name, subscribed_at)
            VALUES ($1, $2, $3, $4)
        "#,
        Uuid::new_v4(),
        form.email.as_ref(),
        form.name.as_ref(),
        Utc::now()
    )
    .execute(pool)
    .await
    .map_err(|e| {
        tracing::error!("Failed to execute query: {:?}", e);
        e
    })?;
    Ok(())
}
