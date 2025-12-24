use actix_web::{
    App, HttpRequest, HttpResponse, HttpServer, Responder, Result,
    dev::Server,
    get, post,
    web::{self, Form},
};
use serde::Deserialize;
use std::net::TcpListener;

#[derive(Deserialize)]
struct FormData {
    name: String,
    email: String,
}

async fn greet(req: HttpRequest) -> impl Responder {
    let name = req.match_info().get("name").unwrap_or("World");
    format!("Hello {}!", &name)
}

#[post("/subscriptions")]
async fn subscribe(form: Form<FormData>) -> impl Responder {
    HttpResponse::Ok().finish()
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
            .service(subscribe)
    })
    .listen(lister)?
    .run();
    Ok(server)
}
