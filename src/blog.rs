use std::path::PathBuf;

use axum::{Extension, response::Response};
use axum_safe_path::SafePath;

pub async fn serve_blog(
    Extension(base_path): Extension<PathBuf>,
    SafePath(path): SafePath,
) -> Result<Response, Response> {
    Ok(Response::default())
}
