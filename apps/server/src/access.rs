use axum::{
    extract::{Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

#[derive(Clone)]
pub(super) struct Access {
    pub host: String,
    localhost: Option<String>,
    pub agent: Option<String>,
}

impl Access {
    pub fn new(port: u16, desktop: bool) -> Self {
        Self {
            host: format!("127.0.0.1:{port}"),
            localhost: (!desktop).then(|| format!("localhost:{port}")),
            // WebKit supplies this on the first document as well as modules, fonts and API calls
            agent: desktop.then(|| {
                format!(
                    "Bluecrafting/{} {}",
                    env!("CARGO_PKG_VERSION"),
                    Uuid::new_v4().simple()
                )
            }),
        }
    }

    #[cfg(test)]
    pub fn development() -> Self {
        Self::new(super::ADDRESS.port(), false)
    }
}

pub(super) async fn local_only(
    State(access): State<Access>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let headers = request.headers();
    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .ok_or(StatusCode::FORBIDDEN)?;
    if headers.get_all(header::HOST).iter().count() != 1
        || (host != access.host && access.localhost.as_deref() != Some(host))
        || access.agent.as_ref().is_some_and(|agent| {
            headers
                .get(header::USER_AGENT)
                .is_none_or(|value| value != agent)
        })
        || (!request.method().is_safe() && !headers.contains_key(header::ORIGIN))
        || headers
            .get_all("sec-fetch-site")
            .iter()
            .any(|v| v == "cross-site")
        || headers
            .get_all(header::ORIGIN)
            .iter()
            .any(|origin| *origin != format!("http://{host}"))
    {
        return Err(StatusCode::FORBIDDEN);
    }
    let api = request.uri().path().starts_with("/api/");
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    if api || access.agent.is_some() {
        headers.insert(
            header::CACHE_CONTROL,
            header::HeaderValue::from_static("no-store"),
        );
    }
    if access.agent.is_some() {
        headers.insert(
            header::CONTENT_SECURITY_POLICY,
            header::HeaderValue::from_static(concat!(
                "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; ",
                "style-src 'self' 'unsafe-inline'; img-src 'self' blob: data:; font-src 'self'; ",
                "base-uri 'none'; form-action 'none'; frame-ancestors 'none'"
            )),
        );
    }
    headers.insert(
        header::X_FRAME_OPTIONS,
        header::HeaderValue::from_static("DENY"),
    );
    Ok(response)
}

#[cfg(test)]
mod tests;
