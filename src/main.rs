use axum::{Router, routing::get};

mod blog;

fn init_tracing() {
    tracing::subscriber::set_global_default(tracing_subscriber::FmtSubscriber::default())
        .expect("Failed to initialize tracing");
}

#[tokio::main]
async fn main() {
    init_tracing();

    let app = Router::new().route("/", get(|| async { "bruh" }));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:2999")
        .await
        .expect("Failed to listen to tcp.");

    axum::serve(listener, app).await.expect("Server failed");
}
