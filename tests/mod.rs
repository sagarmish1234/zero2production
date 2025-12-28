use once_cell::sync::Lazy;
use reqwest::Client;
use sqlx::{PgPool, Pool, Postgres};
use std::net::TcpListener;
use testcontainers::{ContainerAsync, runners::AsyncRunner};
use zero2prod::{domain::ApiResponse, telemetry::init_telemtry};

static TRACING: Lazy<()> = Lazy::new(|| {
    let default_filter_level = "info".to_string();
    let subscriber_name = "test".to_string();
    if std::env::var("TEST_LOG").is_ok() {
        init_telemtry(subscriber_name, default_filter_level, std::io::stdout);
    } else {
        init_telemtry(subscriber_name, default_filter_level, std::io::sink);
    };
});

pub struct TestApp {
    pub address: String,
    pub db_pool: PgPool,
    pub _container: testcontainers::ContainerAsync<testcontainers_modules::postgres::Postgres>,
}
#[actix_web::test]
async fn health_check_works() {
    let (pool, container) = setup_test_db().await;
    let app = spawn_app(pool, container);
    let client = Client::new();
    let response = client
        .get(format!("{}/health", &app.address))
        .send()
        .await
        .expect("Failed to send request");
    claim::assert_matches!(response.status().is_success(), true);
    assert_eq!(Some(0), response.content_length());
}

#[actix_web::test]
async fn subscribe_returns_200_for_valid_form_data() {
    let (pool, container) = setup_test_db().await;
    let app = spawn_app(pool.clone(), container);
    let client = Client::new();
    let body = "name=dummy%20name&email=dummy_email%40gmail.com";
    let response = client
        .post(format!("{}/subscriptions", &app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request");
    assert_eq!(200, response.status());
    let saved = sqlx::query!("SELECT email,name FROM subscriptions")
        .fetch_one(&app.db_pool)
        .await
        .expect("Failed to fetch saved subscriptions");
    assert_eq!(saved.email, "dummy_email@gmail.com");
    assert_eq!(saved.name, "dummy name");
}

#[actix_web::test]
async fn subscribe_returns_400_for_invalid_form_data() {
    let (pool, container) = setup_test_db().await;
    let app = spawn_app(pool, container);
    let client = Client::new();
    let test_cases = vec![
        ("dummy%20name", "missing the email"),
        ("dummy_email%40gmail.com", "missing the name"),
        ("", "missing both name and email"),
    ];
    for (invalid_body, error_message) in test_cases {
        // Act
        let response = client
            .post(format!("{}/subscriptions", &app.address))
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

#[actix_web::test]
async fn subscribe_returns_400_for_empty_name() {
    let (pool, container) = setup_test_db().await;
    let app = spawn_app(pool, container);
    let client = Client::new();
    let body = "name=&email=dummy_email%40gmail.com";
    let response = client
        .post(format!("{}/subscriptions", &app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request.");
    // Assert
    assert_eq!(400, response.status().as_u16());

    let api_response: ApiResponse =
        serde_json::from_str(&response.text().await.expect("Cannot fetch response body"))
            .expect("Cannot convert response body to hashmap");
    assert_eq!(api_response.message, "Name should not be empty")
}

#[actix_web::test]
async fn subscribe_returns_400_for_invalid_email() {
    let (pool, container) = setup_test_db().await;
    let app = spawn_app(pool, container);
    let client = Client::new();
    let body = "name=John%20Doe&email=dummy_emailgmail.com";
    let response = client
        .post(format!("{}/subscriptions", &app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("Failed to execute request.");
    // Assert

    assert_eq!(400, response.status().as_u16(),);
    let api_response: ApiResponse =
        serde_json::from_str(&response.text().await.expect("Cannot fetch response body"))
            .expect("Cannot convert response body to hashmap");
    assert_eq!(api_response.message, "Invalid email format")
}

#[actix_web::test]
async fn subscribe_returns_500_for_duplicate_email() {
    let (pool, container) = setup_test_db().await;
    let app = spawn_app(pool, container);
    let client = Client::new();
    let body1 = "name=John%20Doe&email=dummy_email%40gmail.com";
    let body2 = "name=John%20Doe&email=dummy_email%40gmail.com";
    let response1 = client
        .post(format!("{}/subscriptions", &app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body1)
        .send()
        .await
        .expect("Failed to execute request.");
    // Assert

    let response2 = client
        .post(format!("{}/subscriptions", &app.address))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body2)
        .send()
        .await
        .expect("Failed to execute request.");
    assert_eq!(200, response1.status().as_u16());
    assert_ne!(200, response2.status().as_u16());
}
fn spawn_app(
    pool: Pool<Postgres>,
    container: ContainerAsync<testcontainers_modules::postgres::Postgres>,
) -> TestApp {
    Lazy::force(&TRACING);
    let listener = TcpListener::bind("127.0.0.1:0").expect("Failed to bind random port");
    // We retrieve the port assigned to us by the OS
    let port = listener.local_addr().unwrap().port();

    let server = zero2prod::run(listener, pool.clone()).expect("Failed to bind address");
    _ = tokio::spawn(server);
    // We return the application address to the caller!
    TestApp {
        address: format!("http://127.0.0.1:{}", port),
        db_pool: pool,
        _container: container,
    }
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
