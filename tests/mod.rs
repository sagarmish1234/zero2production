use reqwest::Client;
use sqlx::{PgPool, Pool, Postgres};
use std::net::TcpListener;
use testcontainers::runners::AsyncRunner;
#[actix_web::test]
async fn health_check_works() {
    let (pool, container) = setup_test_db().await;
    let addr = spawn_app(pool);
    let client = Client::new();
    let response = client
        .get(format!("{}/health", addr))
        .send()
        .await
        .expect("Failed to send request");
    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length());
}

#[actix_web::test]
async fn subscribe_returns_200_for_valid_form_data() {
    let (pool, container) = setup_test_db().await;
    let addr = spawn_app(pool.clone());
    let client = Client::new();
    let body = "name=dummy%20name&email=dummy_email%40gmail.com";
    let response = client
        .post(format!("{}/subscriptions", addr))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request");
    assert_eq!(200, response.status());
    let saved = sqlx::query!("SELECT email,name FROM subscriptions")
        .fetch_one(&pool)
        .await
        .expect("Failed to fetch saved subscriptions");
    assert_eq!(saved.email, "dummy_email@gmail.com");
    assert_eq!(saved.name, "dummy name");
    _ = container.stop().await;
}

#[actix_web::test]
async fn subscribe_returns_400_for_invalid_form_data() {
    let (pool, _) = setup_test_db().await;
    let addr = spawn_app(pool);
    let client = Client::new();
    let test_cases = vec![
        ("dummy%20name", "missing the email"),
        ("dummy_email%40gmail.com", "missing the name"),
        ("", "missing both name and email"),
    ];
    for (invalid_body, error_message) in test_cases {
        // Act
        let response = client
            .post(format!("{}/subscriptions", addr))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(invalid_body)
            .send()
            .await
            .expect("Failed to execute request.");
        // Assert
        assert_eq!(
            400,
            response.status().as_u16(),
            // Additional customised error message on test failure
            "The API did not fail with 400 Bad Request when the payload was {}.",
            error_message
        );
    }
}

fn spawn_app(pool: Pool<Postgres>) -> std::string::String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    // We retrieve the port assigned to us by the OS
    let port = listener.local_addr().unwrap().port();

    let server = zero2prod::run(listener, pool).expect("Failed to bind address");
    _ = tokio::spawn(server);
    // We return the application address to the caller!
    format!("http://127.0.0.1:{}", port)
}
pub async fn setup_test_db() -> (
    PgPool,
    testcontainers::ContainerAsync<testcontainers_modules::postgres::Postgres>,
) {
    // Start the Postgres container
    let container = testcontainers_modules::postgres::Postgres::default()
        .start()
        .await
        .expect("Failed to start Postgres");

    let host_port = container.get_host_port_ipv4(5432).await.unwrap();
    let conn_str = format!(
        "postgres://postgres:postgres@127.0.0.1:{}/postgres",
        host_port
    );

    // Create the connection pool
    let pool = PgPool::connect(&conn_str)
        .await
        .expect("Failed to connect to pool");

    // Optional: Run migrations here
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Migration failed");

    (pool, container)
}
