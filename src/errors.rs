use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum HttpError {
    #[error("Failed to parse HTTP request: {0}")]
    ParseError(String),
    #[error("Resource not found")]
    NotFound,
    #[error("Rate limit exceeded")]
    RateLimitExceeded,
    #[error("Internal server error")]
    InternalServerError,
}
