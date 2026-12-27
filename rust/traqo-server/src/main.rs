mod db;
mod routes;

use axum::body::Body;
use axum::extract::Request;
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use db::Database;
use routes::{build_api_router, AppState};
use serde_json::json;
use std::io::{self, Read};
use std::path::{Component, Path as FsPath, PathBuf};
use std::sync::Arc;
use subtle::ConstantTimeEq;
use tokio::net::TcpListener;
use tokio::sync::{oneshot, Semaphore};
use tower_http::services::ServeDir;

fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    ab.len() == bb.len() && bool::from(ab.ct_eq(bb))
}

fn apply_security_headers(headers: &mut HeaderMap) {
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(
            "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self'; object-src 'none'; base-uri 'self'; frame-ancestors 'none'; form-action 'self'",
        ),
    );
}

fn discover_pdf_helper(backend_dir: &FsPath) -> Option<(PathBuf, Vec<String>)> {
    if let Ok(explicit) = std::env::var("TRAQO_PDF_HELPER") {
        let p = PathBuf::from(&explicit);
        if p.is_file() {
            if p.extension().and_then(|e| e.to_str()) == Some("py") {
                if let Ok(py) = std::env::var("TRAQO_BACKEND_PYTHON") {
                    return Some((PathBuf::from(py), vec![explicit]));
                }
            } else {
                return Some((p, Vec::new()));
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let exe_name = if cfg!(windows) {
                "traqu-pdf-helper.exe"
            } else {
                "traqu-pdf-helper"
            };
            let sibling = dir.join(exe_name);
            if sibling.is_file() {
                return Some((sibling, Vec::new()));
            }
            if let Some(parent) = dir.parent() {
                let nested = parent.join("traqu-pdf-helper").join(exe_name);
                if nested.is_file() {
                    return Some((nested, Vec::new()));
                }
            }
        }
    }
    let script = backend_dir.join("pdf_cli.py");
    if script.is_file() {
        if let Ok(py) = std::env::var("TRAQO_BACKEND_PYTHON") {
            if FsPath::new(&py).is_file() {
                return Some((
                    PathBuf::from(py),
                    vec![script.to_string_lossy().into_owned()],
                ));
            }
        }
        let root = backend_dir.parent().unwrap_or(backend_dir);
        let venv_py = if cfg!(windows) {
            root.join(".venv-desktop")
                .join("Scripts")
                .join("python.exe")
        } else {
            root.join(".venv-desktop").join("bin").join("python")
        };
        if venv_py.is_file() {
            return Some((venv_py, vec![script.to_string_lossy().into_owned()]));
        }
    }
    None
}

fn is_safe_spa_subpath(path: &str) -> bool {
    let trimmed = path.trim_start_matches('/');
    !trimmed.is_empty()
        && FsPath::new(trimmed)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        && !trimmed.rsplit('/').next().unwrap_or("").contains('.')
}

async fn desktop_middleware(
    token: Arc<String>,
    frontend_dir: Arc<PathBuf>,
    req: Request,
    next: Next,
) -> Response {
    let host = req
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let bare_host = host.split(':').next().unwrap_or(host);
    if bare_host != "127.0.0.1" {
        let mut resp = (StatusCode::BAD_REQUEST, "Invalid host header").into_response();
        apply_security_headers(resp.headers_mut());
        return resp;
    }

    let path = req.uri().path().to_string();
    let method = req.method().clone();
    if path == "/api" || path.starts_with("/api/") {
        let supplied = req
            .headers()
            .get("x-traqo-desktop-token")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !constant_time_eq(supplied, &token) {
            let mut resp = (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "detail": "Desktop session required." })),
            )
                .into_response();
            apply_security_headers(resp.headers_mut());
            return resp;
        }
    }

    let mut resp = next.run(req).await;
    if resp.status() == StatusCode::NOT_FOUND
        && !path.starts_with("/api")
        && matches!(method, Method::GET | Method::HEAD)
        && is_safe_spa_subpath(&path)
    {
        let index_path = frontend_dir.join("index.html");
        if let Ok(html) = tokio::fs::read(&index_path).await {
            let mut fallback = Response::new(Body::from(html));
            fallback.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            );
            resp = fallback;
        }
    }
    apply_security_headers(resp.headers_mut());
    resp
}

#[tokio::main]
async fn main() {
    let data_dir =
        PathBuf::from(std::env::var("TRAQO_DATA_DIR").expect("TRAQO_DATA_DIR is required"));
    let frontend_dir =
        PathBuf::from(std::env::var("TRAQO_FRONTEND_DIR").expect("TRAQO_FRONTEND_DIR is required"));
    let token = std::env::var("TRAQO_DESKTOP_TOKEN").expect("TRAQO_DESKTOP_TOKEN is required");
    if token.len() < 32 {
        eprintln!("A private desktop session token is required.");
        std::process::exit(1);
    }
    std::fs::create_dir_all(&data_dir).expect("Failed to create data directory");
    let db_path = data_dir.join("roadmap.db");
    let pdf_helper = discover_pdf_helper(&data_dir).or_else(|| {
        let cwd_backend = std::env::current_dir().ok()?.join("backend");
        discover_pdf_helper(&cwd_backend)
    });
    let database = Arc::new(Database::open(&db_path).expect("Failed to open SQLite database"));
    let state = AppState {
        db: database,
        pdf_helper,
        pdf_limiter: Arc::new(Semaphore::new(2)),
    };
    let api_router = build_api_router(state);
    let serve_dir = ServeDir::new(&frontend_dir).append_index_html_on_directories(true);
    let token_arc = Arc::new(token);
    let fe_arc = Arc::new(frontend_dir);

    let app = Router::new()
        .nest("/api", api_router)
        .route(
            "/api/",
            get(|| async { Json(json!({ "message": "Welcome to Roadmap Tracer API" })) }),
        )
        .fallback_service(serve_dir)
        .layer(middleware::from_fn(move |req, next| {
            let t = token_arc.clone();
            let f = fe_arc.clone();
            desktop_middleware(t, f, req, next)
        }));

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("Failed to bind loopback port");
    let port = listener.local_addr().unwrap().port();
    println!("{}", json!({ "event": "listening", "port": port }));
    let _ = std::io::Write::flush(&mut std::io::stdout());

    let (tx, rx) = oneshot::channel::<()>();
    std::thread::spawn(move || {
        let mut buf = [0u8; 64];
        while let Ok(n) = io::stdin().read(&mut buf) {
            if n == 0 {
                break;
            }
        }
        let _ = tx.send(());
    });

    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = rx.await;
        })
        .await
        .expect("Desktop server failed");
}
