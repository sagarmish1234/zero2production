use std::net::TcpListener;

use sqlx::PgPool;
use zero2prod::{configuration::get_configuration, run};

#[actix_web::main]
async fn main() -> std::result::Result<(), std::io::Error> {
    let settings = get_configuration().expect("Failed to load configuration");
    let address = format!("127.0.0.1:{}", settings.application_port);

    let database_connection_pool = PgPool::connect(&settings.database.connection_string())
        .await
        .expect("Failed to connect to pool");
    let msg = &format!("Failed to bind {} port", settings.application_port);
    let listener = TcpListener::bind(address).expect(msg);
    run(listener, database_connection_pool)?.await
}
