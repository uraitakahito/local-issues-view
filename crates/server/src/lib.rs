//! local-issues-view の server: local-issues の課題と結びを見せる画面を配る所。
//!
//! 今あるのは: 設定（[`config`]）・アクセス制御の層（`guard.rs`。断る答えの形は `errors.rs`）・`/healthz`・画面を配るパス
//! （`/` と見方の `/order`、Issue link table の `/weave`、その script・style・wasm・tab の印。`web.rs`）・画面と一緒に配る物の許しの文（`/licenses/<名>`。`licenses.rs`）・
//! 画面が読むパス（`/api/board`。`board.rs`。local-issues の課題の一覧を読んで、芯の計算で画面の形にして返す。呼ぶ所は
//! `upstream.rs`）。
//! data は持たない（読んだ答えも控えない）。鍵も token も持たない。
mod board;
pub mod config;
mod errors;
mod guard;
mod licenses;
mod upstream;
mod web;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::Path;
use axum::http::{HeaderMap, header};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use tower_http::compression::CompressionLayer;

use crate::upstream::Upstreams;

pub use crate::licenses::{DEFAULT_DIR as DEFAULT_LICENSES_DIR, HTML_CSP as LICENSES_HTML_CSP};

/// 画面の応答に付ける Content-Security-Policy。script と style は、local-issues-view 自身が配る file だけを許す。
/// 画面は WebAssembly で配るので、`'wasm-unsafe-eval'` で wasm を組んで動かすことだけを許す。
/// JavaScript の `eval`（`'unsafe-eval'`）と inline の script・`<style>` は許さない。
/// 要素の `style` 属性だけは `style-src-attr 'unsafe-inline'` で許す。egui の Web バージョン（eframe 0.38）は、文字の入力を受ける
/// 見えない要素などの位置を `style` 属性に書くため（断ると console に CSP の違反が出る）。
pub const CSP: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; style-src-attr 'unsafe-inline'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'";

/// Issue link table（`/weave`）の入口の HTML の `Content-Security-Policy`。[`CSP`] から `style-src-attr 'unsafe-inline'` を除いた物
/// （Issue link table は egui を使わず、位置と色を CSSOM で書くので、`style` 属性の許しが要らない）。
pub const WEAVE_CSP: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'";

/// 1 つの問い合わせにかけてよい長さ。過ぎれば 503 `Unavailable` で返す（呼ぶ先を待つのは、[`upstream::TIMEOUT`] の 4 秒まで）。
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

/// 本文の上限（axum の既定と同じ 2 MiB）。超えれば 413 `PayloadTooLarge` で返す。
pub const BODY_LIMIT: usize = 2 * 1024 * 1024;

/// アクセス制御の層・許しの文のパス・画面が読むパスの設定（既定は、それぞれの定数。試験は短くする・folder や聞く先を替える）。
#[derive(Clone, Debug)]
pub struct Config {
    /// 1 つの問い合わせにかけてよい長さ（既定は [`REQUEST_TIMEOUT`]）。
    pub timeout: Duration,
    /// `/licenses/<名>` が読む folder（既定は [`DEFAULT_LICENSES_DIR`]。image の `/licenses`）。
    pub licenses_dir: PathBuf,
    /// local-issues の API の聞く先（`http://<host>:<port>`。既定は [`config::DEFAULT_UPSTREAM_URL`]）。
    pub upstream: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            timeout: REQUEST_TIMEOUT,
            licenses_dir: PathBuf::from(DEFAULT_LICENSES_DIR),
            upstream: config::DEFAULT_UPSTREAM_URL.to_owned(),
        }
    }
}

impl Config {
    /// 読んだ設定（環境変数）の聞く先を使う設定。ほかは既定。
    pub fn from_settings(settings: &config::Settings) -> Self {
        Self {
            upstream: settings.upstream.url(),
            ..Self::default()
        }
    }
}

/// 動かす Router。
pub fn app() -> Router {
    app_with(Config::default())
}

/// 動かす Router（設定を渡す）。
pub fn app_with(config: Config) -> Router {
    let upstreams = Arc::new(Upstreams::new(&config.upstream));
    let licenses_dir = Arc::new(config.licenses_dir);
    let mut router = Router::new()
        .route("/healthz", get(healthz))
        .route(
            licenses::PATH,
            get(move |Path(name): Path<String>| async move {
                licenses::serve(&licenses_dir, &name).await
            }),
        )
        .route(
            local_issues_view_core::board::API,
            get(board::board).with_state(upstreams),
        );
    for (n, asset) in web::ASSETS.iter().enumerate() {
        router = router.route(
            asset.path,
            get(move |headers: HeaderMap| web::serve(n, headers)),
        );
    }
    // 見方の path（`/order`）も、入口の HTML を配る。
    for path in web::VIEWS {
        router = router.route(path, get(|headers: HeaderMap| web::serve(0, headers)));
    }
    router
        // 一番内に置く: パスの答え（画面の file・`/healthz`・`/api/…` の JSON など）だけを、`Accept-Encoding: gzip` の問いに gzip で返す。
        // アクセス制御の層が断る答えは縮めない。`HEAD` の本文を捨てる層（guard）より内なので、`HEAD` の header は `GET` と同じ。
        .layer(CompressionLayer::new())
        .layer(middleware::from_fn(guard::limit))
        .layer(middleware::from_fn_with_state(
            config.timeout,
            guard::timeout,
        ))
        .layer(middleware::from_fn(guard::guard))
        // 一番外に置く。guard が断った答えにも付く。
        .layer(middleware::from_fn(guard::stamp))
}

/// `GET /healthz`: local-issues-view 自身が生きているか。local-issues には依らない。
async fn healthz() -> Response {
    let now = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default();
    let body = serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION"),
        "now": now,
        // 埋め込んだ画面が、build した物（built）か、代わりの物（placeholder）か。
        "web": web::KIND,
    });
    (
        [(header::CONTENT_TYPE, "application/json")],
        body.to_string(),
    )
        .into_response()
}
