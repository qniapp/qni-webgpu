mod ogp;

use std::env;
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, HeaderValue, Request, StatusCode, Uri};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use percent_encoding::{percent_decode_str, utf8_percent_encode, AsciiSet, CONTROLS};
use serde::Deserialize;
use serde_json::Value;
use tower::ServiceExt;
use tower_http::compression::CompressionLayer;
use tower_http::services::ServeDir;

use ogp::{OgpRenderer, OGP_HEIGHT, OGP_WIDTH};

const DEFAULT_TITLE: &str = "Qni";
const DEFAULT_DESCRIPTION: &str = "A quantum live-programming app that runs in your browser.";
const DEFAULT_TWITTER_TITLE: &str = "qniapp.net";
const DEFAULT_ORIGIN: &str = "https://qniapp.net";

const URL_ENCODE_SET: &AsciiSet = &CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'`')
    .add(b'{')
    .add(b'}');

const PATH_ENCODE_SET: &AsciiSet = &URL_ENCODE_SET.add(b'/').add(b'\\');
const QUERY_ENCODE_SET: &AsciiSet = &URL_ENCODE_SET.add(b'&').add(b'=').add(b'+');

#[derive(Clone)]
struct AppState {
    index_html: Arc<String>,
    ogp: Arc<OgpRenderer>,
    web_root: Arc<PathBuf>,
}

#[derive(Deserialize)]
struct OgpQuery {
    c: String,
}

#[derive(Debug, PartialEq, Eq)]
struct CircuitMeta {
    raw_json: String,
    title: Option<String>,
}

#[tokio::main]
async fn main() {
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);
    let web_root = env::var("QNI_WEB_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("apps/web/dist"));

    let app = build_router(&web_root).unwrap_or_else(|err| {
        eprintln!("Failed to initialize qni-server: {err}");
        std::process::exit(1);
    });

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|err| {
            eprintln!("Failed to bind {addr}: {err}");
            std::process::exit(1);
        });
    eprintln!(
        "qni-server listening on http://{addr} (web root: {})",
        web_root.display()
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap_or_else(|err| {
            eprintln!("Server error: {err}");
            std::process::exit(1);
        });
}

fn build_router(web_root: &Path) -> Result<Router, String> {
    let index_path = web_root.join("index.html");
    let index_html = fs::read_to_string(&index_path)
        .map_err(|err| format!("failed to read {}: {err}", index_path.display()))?;
    let ogp = Arc::new(OgpRenderer::new(web_root)?);
    let state = AppState {
        index_html: Arc::new(index_html),
        ogp,
        web_root: Arc::new(web_root.to_path_buf()),
    };

    Ok(Router::new()
        .route("/health", get(health))
        .route("/ogp/default.png", get(serve_default_ogp))
        .route("/ogp", get(serve_circuit_ogp))
        .route("/", get(serve_index))
        .fallback(serve_static_or_index)
        .with_state(state)
        .layer(CompressionLayer::new()))
}

async fn serve_static_or_index(State(state): State<AppState>, req: Request<Body>) -> Response {
    let path = req.uri().path();
    let skip_fs = path.len() > 200
        || path.starts_with("/{")
        || path.starts_with("/%7B")
        || path.starts_with("/%7b");
    if !skip_fs {
        let service = ServeDir::new(state.web_root.as_ref())
            .append_index_html_on_directories(false)
            .fallback(get(serve_index).with_state(state.clone()));
        let Ok(res) = service.oneshot(req).await;
        return res.into_response();
    }
    serve_index(State(state), req.headers().clone(), req.uri().clone()).await
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, "ok")
}

async fn serve_default_ogp(State(state): State<AppState>) -> Response {
    let bytes = state.ogp.default_png();
    png_response((*bytes).clone(), "public, max-age=86400")
}

async fn serve_circuit_ogp(
    State(state): State<AppState>,
    Query(query): Query<OgpQuery>,
) -> Response {
    match state.ogp.render_circuit_png(&query.c) {
        Ok(bytes) => png_response((*bytes).clone(), "public, max-age=31536000, immutable"),
        Err(_) => (StatusCode::BAD_REQUEST, "invalid circuit JSON").into_response(),
    }
}

fn png_response(bytes: Vec<u8>, cache_control: &'static str) -> Response {
    let mut response = bytes.into_response();
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static(cache_control),
    );
    response
}

async fn serve_index(State(state): State<AppState>, headers: HeaderMap, uri: Uri) -> Response {
    let origin = request_origin(&headers);
    let circuit = extract_circuit_meta(uri.path());
    let rendered = render_index_html(&state.index_html, &origin, circuit.as_ref());

    let mut response = Html(rendered).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    response
}

fn request_origin(headers: &HeaderMap) -> String {
    let host = headers
        .get("x-forwarded-host")
        .or_else(|| headers.get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|h| !h.is_empty() && !h.contains('/') && !h.contains(' '));

    let Some(host) = host else {
        return DEFAULT_ORIGIN.to_string();
    };

    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|p| *p == "http" || *p == "https")
        .unwrap_or("https");

    format!("{proto}://{host}")
}

fn extract_circuit_meta(path: &str) -> Option<CircuitMeta> {
    let trimmed = path.trim_start_matches('/');
    if trimmed.is_empty() {
        return None;
    }

    let decoded = percent_decode_str(trimmed).decode_utf8().ok()?;
    let value: Value = serde_json::from_str(&decoded).ok()?;
    let obj = value.as_object()?;
    if !obj.get("cols").is_some_and(Value::is_array) {
        return None;
    }

    let title = obj
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string);

    Some(CircuitMeta {
        raw_json: decoded.into_owned(),
        title,
    })
}

fn render_index_html(template: &str, origin: &str, circuit: Option<&CircuitMeta>) -> String {
    let page_title = circuit
        .and_then(|c| c.title.as_deref())
        .unwrap_or(DEFAULT_TITLE);

    let mut head_tags = String::from("\n    <base href=\"/\" />");
    head_tags.push_str(&format!(
        "\n    <meta name=\"description\" content=\"{}\" />",
        html_escape(DEFAULT_DESCRIPTION)
    ));
    head_tags.push_str("\n    <meta name=\"twitter:card\" content=\"summary_large_image\" />");
    head_tags.push_str(&format!(
        "\n    <meta name=\"twitter:title\" content=\"{}\" />",
        html_escape(DEFAULT_TWITTER_TITLE)
    ));

    let (og_url, og_description, og_image) = match circuit {
        Some(meta) => {
            let encoded_path = utf8_percent_encode(&meta.raw_json, PATH_ENCODE_SET).to_string();
            let encoded_query = utf8_percent_encode(&meta.raw_json, QUERY_ENCODE_SET).to_string();
            let desc = meta.title.as_deref().unwrap_or("No title");
            (
                format!("{origin}/{encoded_path}"),
                desc,
                format!("{origin}/ogp?c={encoded_query}"),
            )
        }
        None => (
            format!("{origin}/"),
            DEFAULT_DESCRIPTION,
            format!("{origin}/ogp/default.png"),
        ),
    };

    head_tags.push_str(&format!(
        "\n    <meta name=\"twitter:description\" content=\"{}\" />",
        html_escape(og_description)
    ));
    head_tags.push_str(&format!(
        "\n    <meta name=\"twitter:image\" content=\"{}\" />",
        html_escape(&og_image)
    ));
    head_tags.push_str(&format!(
        "\n    <meta property=\"og:title\" content=\"{}\" />",
        html_escape(page_title)
    ));
    head_tags.push_str(&format!(
        "\n    <meta property=\"og:url\" content=\"{}\" />",
        html_escape(&og_url)
    ));
    head_tags.push_str(&format!(
        "\n    <meta property=\"og:description\" content=\"{}\" />",
        html_escape(og_description)
    ));
    head_tags.push_str(&format!(
        "\n    <meta property=\"og:image\" content=\"{}\" />",
        html_escape(&og_image)
    ));
    head_tags.push_str(&format!(
        "\n    <meta property=\"og:image:width\" content=\"{OGP_WIDTH}\" />"
    ));
    head_tags.push_str(&format!(
        "\n    <meta property=\"og:image:height\" content=\"{OGP_HEIGHT}\" />"
    ));
    head_tags.push_str("\n    <meta property=\"og:image:type\" content=\"image/png\" />");
    head_tags.push_str(
        "\n    <script defer data-domain=\"qniapp.net\" src=\"https://plausible.io/js/plausible.js\"></script>",
    );

    let escaped_title = html_escape(page_title);
    let with_title = if template.contains("<title>Qni</title>") {
        template.replacen(
            "<title>Qni</title>",
            &format!("<title>{escaped_title}</title>{head_tags}"),
            1,
        )
    } else if let Some(idx) = template.find("</head>") {
        let mut out = String::with_capacity(template.len() + head_tags.len());
        out.push_str(&template[..idx]);
        out.push_str(&head_tags);
        out.push_str(&template[idx..]);
        out
    } else {
        template.to_string()
    };

    with_title
}

fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn test_app() -> (tempfile::TempDir, Router) {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::write(
            dir.path().join("index.html"),
            "<!doctype html><html><head><title>Qni</title></head><body>ok</body></html>",
        )
        .unwrap();
        fs::write(dir.path().join("qni-web.js"), "console.log('hi');").unwrap();
        let app = build_router(dir.path()).expect("router");
        (dir, app)
    }

    async fn body_string(res: Response) -> String {
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn health_returns_ok() {
        let (_dir, app) = test_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "ok");
    }

    #[tokio::test]
    async fn serves_static_assets() {
        let (_dir, app) = test_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/qni-web.js")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(body_string(res).await, "console.log('hi');");
    }

    #[tokio::test]
    async fn root_injects_default_ogp_and_base() {
        let (_dir, app) = test_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .header(header::HOST, "qniapp.net")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let html = body_string(res).await;
        assert!(html.contains("<title>Qni</title>"));
        assert!(html.contains("<base href=\"/\" />"));
        assert!(html.contains("property=\"og:url\" content=\"https://qniapp.net/\""));
        assert!(
            html.contains("property=\"og:image\" content=\"https://qniapp.net/ogp/default.png\"")
        );
        assert!(
            html.contains("name=\"twitter:image\" content=\"https://qniapp.net/ogp/default.png\"")
        );
        assert!(html.contains("property=\"og:image:width\" content=\"1200\""));
        assert!(html.contains("property=\"og:image:height\" content=\"630\""));
        assert!(html.contains("name=\"twitter:title\" content=\"qniapp.net\""));
        assert!(html.contains(
            "<script defer data-domain=\"qniapp.net\" src=\"https://plausible.io/js/plausible.js\"></script>"
        ));
    }

    #[tokio::test]
    async fn circuit_path_injects_title_and_escapes_html() {
        let (_dir, app) = test_app();
        let encoded = "%7B%22cols%22%3A%5B%5B%22H%22%5D%5D%2C%22title%22%3A%22Bell%20%3CState%3E%20%26%20%5C%22Fun%5C%22%22%7D";
        let res = app
            .oneshot(
                Request::builder()
                    .uri(format!("/{encoded}"))
                    .header(header::HOST, "qniapp.net")
                    .header("x-forwarded-proto", "https")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let html = body_string(res).await;
        assert!(html.contains("<title>Bell &lt;State&gt; &amp; &quot;Fun&quot;</title>"));
        assert!(html.contains(
            "property=\"og:description\" content=\"Bell &lt;State&gt; &amp; &quot;Fun&quot;\""
        ));
        assert!(html.contains("property=\"og:url\" content=\"https://qniapp.net/%7B"));
    }

    #[tokio::test]
    async fn circuit_og_url_keeps_json_in_one_path_segment() {
        let (_dir, app) = test_app();
        let encoded = "%7B%22cols%22:[],%22title%22:%22A%2F..%2FB%20%5C%22C%5C%22%22%7D";
        let res = app
            .oneshot(
                Request::builder()
                    .uri(format!("/{encoded}"))
                    .header(header::HOST, "qniapp.net")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let html = body_string(res).await;
        let (_, content) = html
            .split_once("property=\"og:url\" content=\"")
            .expect("og:url meta tag");
        assert_eq!(
            content.split_once('"').unwrap().0,
            format!("https://qniapp.net/{encoded}")
        );
    }

    #[tokio::test]
    async fn circuit_without_title_uses_no_title_description() {
        let (_dir, app) = test_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/%7B%22cols%22%3A%5B%5B%22H%22%5D%5D%7D")
                    .header(header::HOST, "qniapp.net")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let html = body_string(res).await;
        assert!(html.contains("<title>Qni</title>"));
        assert!(html.contains("property=\"og:description\" content=\"No title\""));
    }

    #[tokio::test]
    async fn invalid_json_path_falls_back_to_default_meta() {
        let (_dir, app) = test_app();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/not-a-circuit")
                    .header(header::HOST, "qniapp.net")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let html = body_string(res).await;
        assert!(html.contains("<title>Qni</title>"));
        assert!(html.contains("property=\"og:url\" content=\"https://qniapp.net/\""));
    }

    #[tokio::test]
    async fn long_circuit_path_over_255_bytes_does_not_return_500() {
        let (_dir, app) = test_app();
        let cols: Vec<Vec<&str>> = (0..26)
            .map(|_| vec!["H", "X", "Ry(-π_2)", "•", "X", "H"])
            .collect();
        let json = serde_json::json!({ "title": "Long 6q Circuit", "cols": cols }).to_string();
        let encoded = utf8_percent_encode(&json, PATH_ENCODE_SET).to_string();
        assert!(
            encoded.len() > 500,
            "test URL must exceed Linux 255-byte NAME_MAX"
        );

        let res = app
            .oneshot(
                Request::builder()
                    .uri(format!("/{encoded}"))
                    .header(header::HOST, "qniapp.net")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let html = body_string(res).await;
        assert!(html.contains("<title>Long 6q Circuit</title>"));
        assert!(html.contains("property=\"og:image\" content=\"https://qniapp.net/ogp?c="));
    }

    #[tokio::test]
    async fn ogp_default_and_circuit_endpoints_return_png() {
        let (_dir, app) = test_app();

        let default_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/ogp/default.png")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(default_res.status(), StatusCode::OK);
        assert_eq!(
            default_res.headers().get(header::CONTENT_TYPE).unwrap(),
            "image/png"
        );
        let bytes = default_res.into_body().collect().await.unwrap().to_bytes();
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

        let circuit_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/ogp?c=%7B%22title%22%3A%22Bell%20State%22%2C%22cols%22%3A%5B%5B%22H%22%5D%2C%5B%22%E2%80%A2%22%2C%22X%22%5D%5D%7D")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(circuit_res.status(), StatusCode::OK);
        assert_eq!(
            circuit_res.headers().get(header::CONTENT_TYPE).unwrap(),
            "image/png"
        );
        assert_eq!(
            circuit_res.headers().get(header::CACHE_CONTROL).unwrap(),
            "public, max-age=31536000, immutable"
        );
        let cbytes = circuit_res.into_body().collect().await.unwrap().to_bytes();
        assert!(cbytes.starts_with(b"\x89PNG\r\n\x1a\n"));

        let bad_res = app
            .oneshot(
                Request::builder()
                    .uri("/ogp?c=not-json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bad_res.status(), StatusCode::BAD_REQUEST);
    }
}
