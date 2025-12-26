use std::net::TcpListener;

use actix_web::{App, HttpServer, dev::Server, web};
use sqlx::{Pool, Postgres};
use tracing_actix_web::TracingLogger;

use crate::routes::{health_check, subscribe};

pub fn run(lister: TcpListener, pool: Pool<Postgres>) -> Result<Server, std::io::Error> {
    let pool = web::Data::new(pool);
    let server = HttpServer::new(move || {
        App::new()
            .wrap(TracingLogger::default())
            .app_data(pool.clone())
            .service(health_check)
            .service(subscribe)
    })
    .listen(lister)?
    .run();
    Ok(server)
}
