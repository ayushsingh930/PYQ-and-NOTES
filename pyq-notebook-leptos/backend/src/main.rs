mod admin_routes;
mod auth;
mod db;
mod models;
mod routes;

use axum::{
    http::{header, HeaderValue},
    routing::{get, patch, post},
    Router,
};
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse().unwrap()))
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set (PostgreSQL / Supabase connection string)");

    let pool = db::init_db(&database_url)
        .await
        .expect("Failed to connect to PostgreSQL and run startup migration");

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let mut app = Router::new()
        .route("/health", get(|| async { (axum::http::StatusCode::OK, "OK") }))
        // Public API (Modules 2 & 3)
        .route("/api/universities", get(routes::list_universities))
        .route("/api/papers", get(routes::list_papers))
        .route("/api/papers/:id", get(routes::get_paper_by_id))
        .route("/api/papers/:id/file", get(routes::serve_paper_pdf))
        // Protected Admin API (Module 5)
        .route("/api/admin/login", post(auth::admin_login))
        .route("/api/admin/hierarchy", post(admin_routes::create_hierarchy))
        .route(
            "/api/admin/universities/:id",
            axum::routing::delete(admin_routes::delete_university),
        )
        .route("/api/admin/papers", post(admin_routes::upload_paper_multipart))
        .route(
            "/api/admin/papers/:id",
            patch(admin_routes::update_paper).delete(admin_routes::delete_paper),
        )
        .with_state(pool);

    // Production static WASM serving (single-container / single-binary mode)
    if let Ok(static_dir) = std::env::var("STATIC_DIR") {
        let index_path = format!("{static_dir}/index.html");
        let serve_spa = ServeDir::new(&static_dir).not_found_service(ServeFile::new(index_path));
        app = app.fallback_service(serve_spa).layer(
            SetResponseHeaderLayer::if_not_present(
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=3600"),
            ),
        );
    }

    let app = app
        .layer(CompressionLayer::new()) // Gzip + Brotli compression
        .layer(cors);

    let bind_addr = if let Ok(port) = std::env::var("PORT") {
        format!("0.0.0.0:{port}")
    } else {
        std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string())
    };
    tracing::info!("PYQ NOTEBOOK Axum server listening on http://{}", bind_addr);

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("Failed to bind TCP listener");
    axum::serve(listener, app).await.expect("Axum server failed");
}
