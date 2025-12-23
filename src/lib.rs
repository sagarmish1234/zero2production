use std::net::TcpListener;

use actix_web::{
    App, HttpRequest, HttpResponse, HttpServer, Responder, Result, dev::Server, get, web,
};

async fn greet(req: HttpRequest) -> impl Responder {
    let name = req.match_info().get("name").unwrap_or("World");
    format!("Hello {}!", &name)
}

#[get("/health")]
async fn health_check(_req: HttpRequest) -> impl Responder {
    HttpResponse::Ok().finish()
}
pub fn run(lister: TcpListener) -> Result<Server, std::io::Error> {
    let server = HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(greet))
            // .route("/{name}", web::get().to(greet))
            .service(health_check)
    })
    .listen(lister)?
    .run();
    Ok(server)
}
