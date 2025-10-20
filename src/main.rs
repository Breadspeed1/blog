use std::{path::PathBuf, sync::Arc};

use axum::{Extension, Router, routing::get};
use serde::Deserialize;
use tower_http::services::ServeDir;

use crate::blog::BlogService;

mod blog;

#[derive(Debug, Deserialize)]
struct Config {
    blogs: PathBuf,
    resources: PathBuf,
}

fn init_tracing() {
    tracing::subscriber::set_global_default(tracing_subscriber::FmtSubscriber::default())
        .expect("Failed to initialize tracing");
}

#[tokio::main]
async fn main() {
    let config: Config = toml::from_slice(
        tokio::fs::read("config.toml")
            .await
            .expect("Could not load config file")
            .as_slice(),
    )
    .expect("Could not parse config file");

    let blog_service = BlogService::new(config.blogs);

    init_tracing();

    let app = Router::new()
        .route("/", get(|| async { "bruh" }))
        .route("/blogs/{*path}", get(blog::serve_blog))
        .nest_service("/resources", ServeDir::new(config.resources))
        .layer(Extension(Arc::new(blog_service)));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:2999")
        .await
        .expect("Failed to listen to tcp.");

    axum::serve(listener, app).await.expect("Server failed");
}
