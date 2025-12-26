use std::{net::TcpListener, time::Duration};

use secrecy::ExposeSecret;
use sqlx::postgres::PgPoolOptions;

use zero2prod::{configuration::get_configuration, run, telemetry::init_telemtry};
#[actix_web::main]
async fn main() -> std::result::Result<(), std::io::Error> {
    init_telemtry("zero2prod".into(), "info".into(), std::io::stdout);
    let settings = get_configuration().expect("Failed to load configuration");
    let address = format!(
        "{}:{}",
        settings.application.host, settings.application.port
    );
    let database_connection_pool = PgPoolOptions::new()
        .acquire_timeout(Duration::from_secs(2))
        .connect_lazy(settings.database.connection_string().expose_secret())
        .expect("Failed to connect to pool");
    let msg = &format!("Failed to bind address {}", address);
    let listener = TcpListener::bind(address).expect(msg);
    run(listener, database_connection_pool)?.await
}
