use crate::{ASSETS, Access, Input, PathBuf, Server, app, open_database};
use anyhow::Result;
use axum::http::{StatusCode, header};
use axum::{body::Body, extract::Request};
use std::{
    fs,
    io::{ErrorKind, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::Path,
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};
use tower::ServiceExt;

fn cancel(_: Input, _: &AtomicBool) -> Result<Option<PathBuf>> {
    Ok(None)
}

fn fixtures() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for name in ASSETS {
        fs::write(dir.path().join(name), "test").unwrap();
    }
    dir
}

// a connect can race socket teardown on macOS, but the old app must never respond
fn assert_stopped(address: SocketAddr, request: &[u8]) {
    let deadline = Instant::now() + Duration::from_secs(1);
    let remaining = || {
        deadline
            .checked_duration_since(Instant::now())
            .expect("port still open")
    };
    loop {
        let mut socket = match TcpStream::connect_timeout(&address, remaining()) {
            Err(error) if error.kind() == ErrorKind::ConnectionRefused => return,
            result => result.unwrap(),
        };
        socket.set_write_timeout(Some(remaining())).unwrap();
        let _ = socket.write_all(request);
        socket.set_read_timeout(Some(remaining())).unwrap();
        match socket.read(&mut [0]) {
            Ok(0) => (),
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::ConnectionReset
                        | ErrorKind::NotConnected
                        | ErrorKind::ConnectionAborted
                ) => {}
            result => panic!("unexpected read after shutdown: {result:?}"),
        }
    }
}

#[tokio::test]
async fn port_and_credentials_belong_to_one_window() {
    let folder = fixtures();
    let dir = folder.path();
    let desktop = Server::desktop(dir, dir, cancel).await.unwrap();
    let address = desktop.listener.local_addr().unwrap();
    assert_eq!(address.ip(), Ipv4Addr::LOCALHOST);
    assert!(address.port() > 0);
    let host = address.to_string();
    let origin = desktop.origin();
    assert_eq!(origin, format!("http://{address}"));
    let agent = desktop.user_agent().unwrap().to_owned();
    let other_port = format!("127.0.0.1:{}", address.port().wrapping_add(1));
    for (request, status) in [
        (
            Request::get("/").header(header::HOST, &host),
            StatusCode::FORBIDDEN,
        ),
        (
            Request::get("/pkg/bluecrafting_web.js")
                .header(header::HOST, &host)
                .header(header::USER_AGENT, "other"),
            StatusCode::FORBIDDEN,
        ),
        (
            Request::get("/api/status")
                .header(header::HOST, &other_port)
                .header(header::USER_AGENT, &agent),
            StatusCode::FORBIDDEN,
        ),
        (
            Request::get("/")
                .header(header::HOST, format!("localhost:{}", address.port()))
                .header(header::USER_AGENT, &agent),
            StatusCode::FORBIDDEN,
        ),
        (
            Request::get("/api/status")
                .header(header::HOST, &host)
                .header(header::USER_AGENT, &agent)
                .header("sec-fetch-site", "cross-site"),
            StatusCode::FORBIDDEN,
        ),
        (
            Request::post("/api/worlds")
                .header(header::HOST, &host)
                .header(header::USER_AGENT, &agent),
            StatusCode::FORBIDDEN,
        ),
        (
            Request::post("/api/worlds")
                .header(header::HOST, &host)
                .header(header::USER_AGENT, &agent)
                .header(header::ORIGIN, format!("http://{other_port}")),
            StatusCode::FORBIDDEN,
        ),
        (
            Request::post("/api/worlds")
                .header(header::HOST, &host)
                .header(header::USER_AGENT, &agent)
                .header(header::ORIGIN, &origin),
            StatusCode::OK,
        ),
        (
            Request::get("/start.js")
                .header(header::HOST, &host)
                .header(header::USER_AGENT, &agent),
            StatusCode::OK,
        ),
    ] {
        let response = desktop
            .router
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), status);
        if status == StatusCode::OK {
            let headers = response.headers();
            assert_eq!(headers[header::CACHE_CONTROL], "no-store");
            assert!(
                headers[header::CONTENT_SECURITY_POLICY]
                    .to_str()
                    .unwrap()
                    .contains("connect-src 'self'")
            );
        }
    }
    let task = tokio::spawn(desktop.serve());
    let request = format!(
        "GET /api/status HTTP/1.1\r\nHost: {host}\r\nUser-Agent: {agent}\r\nConnection: close\r\n\r\n"
    );
    let (response, request) = tokio::task::spawn_blocking(move || {
        let mut socket = TcpStream::connect(address).unwrap();
        socket.write_all(request.as_bytes()).unwrap();
        let mut response = String::new();
        socket.read_to_string(&mut response).unwrap();
        (response, request)
    })
    .await
    .unwrap();
    assert!(response.starts_with("HTTP/1.1 200"));
    assert!(!response.contains(&agent));
    assert!(Server::desktop(dir, dir, cancel).await.is_err());
    assert!(Server::development(dir, dir, None, None).await.is_err());
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    assert_stopped(address, request.as_bytes());
    let fresh = Server::desktop(dir, dir, cancel).await.unwrap();
    assert_ne!(fresh.user_agent().unwrap(), agent);
}

#[tokio::test]
async fn reopening_one_page_invalidates_only_its_world_handles() {
    let first = fixtures();
    let second = fixtures();
    let mut windows = Vec::new();
    for folder in [&first, &second] {
        let server = Server::desktop(folder.path(), folder.path(), cancel)
            .await
            .unwrap();
        let response = server
            .router
            .clone()
            .oneshot(
                Request::post("/api/worlds")
                    .header(header::HOST, &server.access.host)
                    .header(header::USER_AGENT, server.user_agent().unwrap())
                    .header(header::ORIGIN, server.origin())
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let id = axum::body::to_bytes(response.into_body(), 64)
            .await
            .unwrap();
        let request = Request::get(format!("/api/worlds/{}", std::str::from_utf8(&id).unwrap()))
            .header(header::HOST, &server.access.host)
            .header(header::USER_AGENT, server.user_agent().unwrap())
            .body(Body::empty())
            .unwrap();
        windows.push((server, request));
    }
    windows[0].0.world_session().cancel_all();
    for ((server, request), expected) in windows
        .into_iter()
        .zip([StatusCode::NOT_FOUND, StatusCode::OK])
    {
        let response = server.router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), expected);
    }
}

#[tokio::test]
async fn development_accepts_only_the_fixed_port() {
    let dir = fixtures();
    let router = app(
        open_database(dir.path()).await.unwrap(),
        dir.path(),
        dir.path(),
        Default::default(),
        Access::development(),
    )
    .unwrap();
    for (host, status) in [
        ("127.0.0.1:4317", StatusCode::OK),
        ("localhost:4317", StatusCode::OK),
        ("127.0.0.1:4318", StatusCode::FORBIDDEN),
        ("localhost:4318", StatusCode::FORBIDDEN),
    ] {
        let request = Request::get("/")
            .header(header::HOST, host)
            .body(Body::empty())
            .unwrap();
        assert_eq!(
            router.clone().oneshot(request).await.unwrap().status(),
            status
        );
    }
    assert!(
        Server::desktop(Path::new(""), dir.path(), cancel)
            .await
            .is_err()
    );
}
