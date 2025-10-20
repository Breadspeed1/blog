use std::{path::PathBuf, sync::Arc};

use axum::{
    Extension,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use axum_safe_path::SafePath;
use markdown_it_heading_anchors::HeadingAnchorOptions;
use maud::{PreEscaped, html};
use serde::Deserialize;
use thiserror::Error;
use tokio::io;
use tracing::{error, info};

pub struct BlogService {
    base_path: PathBuf,
    parser: markdown_it::MarkdownIt,
}

#[derive(Debug, Deserialize)]
pub struct ArticleMetadata {
    pub title: String,
    pub description: String,
    pub author: String,
    pub date: String,
    pub tags: Vec<String>,
}

#[derive(Error, Debug)]
pub enum Error {
    #[error("Encountered an IO Error")]
    IO(io::Error),
    #[error("Article not found")]
    NotFound,
    #[error("Article did not contain adequate metadata")]
    NoMetadata,
}

impl Into<Response> for Error {
    fn into(self) -> Response {
        match self {
            Error::IO(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
            Error::NotFound | Error::NoMetadata => StatusCode::NOT_FOUND.into_response(),
        }
    }
}

impl From<io::Error> for Error {
    fn from(value: io::Error) -> Self {
        match value.kind() {
            std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => Self::NotFound,
            _ => Self::IO(value),
        }
    }
}

impl BlogService {
    pub fn new(base_path: PathBuf) -> Self {
        let mut parser = markdown_it::MarkdownIt::new();
        let anchor_opts = HeadingAnchorOptions {
            position: markdown_it_heading_anchors::AnchorPosition::Start,
            inner_html: "".into(),
            ..Default::default()
        };

        markdown_it::plugins::cmark::add(&mut parser);
        markdown_it::plugins::extra::add(&mut parser);
        markdown_it_heading_anchors::add_with_options(&mut parser, anchor_opts);

        Self { base_path, parser }
    }

    async fn load(&self, path: &PathBuf) -> Result<(String, ArticleMetadata), Error> {
        let buf = tokio::fs::read_to_string(self.base_path.join(path)).await?;

        let (frontmatter, body): (ArticleMetadata, _) = toml_frontmatter::parse(&buf)
            .inspect_err(|e| {
                error!("frontmatter failed: {}", e);
            })
            .map_err(|_| Error::NoMetadata)?;

        // unwrap because it can't fail with gfm
        let html = self.parser.parse(body).render();

        Ok((html, frontmatter))
    }
}

pub async fn serve_blog(
    Extension(blog_service): Extension<Arc<BlogService>>,
    SafePath(path): SafePath,
) -> Result<Response, Response> {
    info!("Attempting to access article at {:?}", path);

    let (markup, metadata) = blog_service
        .load(&path)
        .await
        .inspect_err(|e| error!("Encountered error when accessing article: {}", e))
        .map_err(Into::into)?;

    Ok(html! {
        (maud::DOCTYPE)

        head {
            meta charset="utf-8";
            title {
                (&metadata.title)
            }

            link rel="stylesheet" href="https://cdn.simplecss.org/simple.min.css";
            link rel="stylesheet" href="/resources/styles.css";
        }

        body {
            main.article {
                (PreEscaped(markup))
            }
        }
    }
    .into_response())
}
