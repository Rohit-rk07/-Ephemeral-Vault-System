use axum::{
    body::Body,
    extract::Request,
    middleware::Next,
    response::Response,
};

pub async fn log_requests(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();

    tracing::info!("{} {}", method, uri);

    next.run(req).await
}
