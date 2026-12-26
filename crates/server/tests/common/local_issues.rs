//! 偽の local-issues の、課題の一覧（ListIssues）。作り物の data。
use axum::http::{HeaderName, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

use super::Seen;

/// 一覧の課題 1 つ（要る欄だけ。上げた印も待ちも無い。結びは `links`）。
pub fn issue(n: u32, links: Vec<Value>) -> Value {
    let at = "2026-12-01T00:00:00Z";
    json!({
        "key": format!("local-{n}"), "title": format!("見本の課題 {n}"), "status": "todo",
        "createdAt": at, "createdBy": "example-actor", "updatedAt": at, "updatedBy": "example-actor",
        "links": links,
    })
}

/// 結び 1 つ（写しは無い）。
pub fn link(target: &str, kind: &str) -> Value {
    json!({"target": target, "kind": kind})
}

/// 外の課題の写しの付いた結び（Jira の形）。
pub fn copied(target: &str) -> Value {
    json!({"target": target, "kind": "related", "ref": {
        "key": target, "tool": "jira", "url": format!("https://example.atlassian.net/browse/{target}"),
        "title": format!("見本の外の課題 {target}"), "state": "To Do", "copiedAt": "2026-12-02T00:00:00Z",
    }})
}

/// ListIssues の答えの 1 ページ。`next` が在れば、次のページの印を付ける。
pub fn page(issues: Vec<Value>, next: Option<&str>) -> Value {
    let mut page = json!({"issues": issues});
    if let Some(next) = next {
        page["nextToken"] = json!(next);
    }
    page
}

/// 呼ぶ先の誤りの答え。
pub fn refusal(status: StatusCode, kind: &'static str, message: &str) -> Response {
    let body = json!({"message": message}).to_string();
    (
        status,
        [
            (header::CONTENT_TYPE, "application/json"),
            (HeaderName::from_static("x-amzn-errortype"), kind),
        ],
        body,
    )
        .into_response()
}

/// 本物と同じく、`Host` が 127.0.0.1・localhost（port は問わない）でなければ断る。断るなら、その答え。
pub fn host_refused(host: Option<&str>) -> Option<Response> {
    let name = host.map(|h| h.rsplit_once(':').map_or(h, |(name, _)| name));
    match name {
        Some("127.0.0.1" | "localhost") => None,
        _ => Some(refusal(
            StatusCode::FORBIDDEN,
            "Forbidden",
            "Host は 127.0.0.1 か localhost だけを受ける",
        )),
    }
}

/// 受けた要求のうち `/issues` への物の、引数 `name` の値（問いごと。無ければ `None`）。
pub fn asked(seen: &[Seen], name: &str) -> Vec<Option<String>> {
    seen.iter()
        .filter(|s| s.uri.split('?').next() == Some("/issues"))
        .map(|s| {
            s.query()
                .into_iter()
                .find(|(n, _)| n == name)
                .map(|(_, v)| v)
        })
        .collect()
}
