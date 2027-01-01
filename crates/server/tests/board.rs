//! `GET /api/board`: 課題と結び。組む計算の細かい決まりは core の試験が見る。ここは、local-issues への問い（ページ・Host）・
//! 答えの形・local-issues に聞けない時の答えを見る。
mod common;

use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::RawQuery;
use axum::http::{HeaderMap, StatusCode, header};
use axum::routing::get as route;
use common::local_issues::{asked, copied, host_refused, issue, link, page, refusal};
use common::{Fake, NOWHERE, app_on, get, json, problem, read, send, with_host};
use local_issues_view_core::board::{Board, LinkKind, PeerKind, Status, WaitKind};
use local_issues_view_core::text::Text;
use serde_json::{Value, json};

const PATH: &str = "/api/board";

/// 引数 `nextToken` の値。
fn token(raw: Option<&str>) -> Option<String> {
    raw.unwrap_or_default()
        .split('&')
        .find_map(|pair| pair.strip_prefix("nextToken="))
        .map(str::to_owned)
}

/// 本物と同じく Host を見て、`answer`（`nextToken` の値から答えを決める）で答える偽の local-issues。
fn issues_route(answer: fn(Option<String>) -> Value) -> Router {
    Router::new().route(
        "/issues",
        route(
            move |headers: HeaderMap, RawQuery(raw): RawQuery| async move {
                let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
                if let Some(refused) = host_refused(host) {
                    return refused;
                }
                json(StatusCode::OK, &answer(token(raw.as_deref())).to_string())
            },
        ),
    )
}

/// 2 ページ: 初めは local-2（上げた印・待ちつき）と local-1、次は local-3。
fn two_pages(token: Option<String>) -> Value {
    match token.as_deref() {
        None => {
            let mut raised = issue(
                2,
                vec![
                    link("local-3", "blocked_by"),
                    copied("EXAMPLE-1"),
                    link("t-ab12", "related"),
                ],
            );
            raised["status"] = json!("in_progress");
            raised["raised"] =
                json!({"at": "2026-12-03T00:00:00Z", "by": "example-ceo", "words": "見本の言葉"});
            raised["expectedWait"] = json!({"kind": "build", "minutes": 15});
            let plain = issue(
                1,
                vec![link("local-2", "related"), link("EXAMPLE-1", "part_of")],
            );
            page(vec![raised, plain], Some("p2"))
        }
        Some("p2") => page(
            vec![issue(
                3,
                vec![
                    link("local-2", "related"),
                    link("example/repo#1", "related"),
                ],
            )],
            None,
        ),
        Some(other) => panic!("知らない印: {other}"),
    }
}

#[tokio::test]
async fn ページをたどり_並びのまま_結びと相手を組んで返す() {
    let fake = Fake::start(issues_route(two_pages)).await;
    let board: Board = read(&app_on(&fake.url()), PATH).await;

    // 並びは一覧のまま（並べ替えない）。
    let keys: Vec<&str> = board.issues.iter().map(|i| i.key.as_str()).collect();
    assert_eq!(keys, ["local-2", "local-1", "local-3"]);
    let incoming: Vec<u32> = board.issues.iter().map(|i| i.incoming).collect();
    assert_eq!(incoming, [2, 0, 1]);

    let raised = &board.issues[0];
    assert_eq!(raised.status, Status::InProgress);
    let mark = raised.raised.as_ref().unwrap();
    assert_eq!(
        (
            mark.at,
            mark.by.as_str(),
            mark.words.as_str(),
            mark.reason.as_deref()
        ),
        (1_796_256_000_000, "example-ceo", "見本の言葉", None)
    );
    let wait = raised.expected_wait.unwrap();
    assert_eq!((wait.kind, wait.minutes), (WaitKind::Build, 15));
    let links: Vec<(&str, LinkKind, PeerKind)> = raised
        .links
        .iter()
        .map(|l| (l.target.as_str(), l.kind, l.peer))
        .collect();
    assert_eq!(
        links,
        [
            ("local-3", LinkKind::BlockedBy, PeerKind::Local),
            ("EXAMPLE-1", LinkKind::Related, PeerKind::External),
            ("t-ab12", LinkKind::Related, PeerKind::Task),
        ]
    );
    // 上げた印・待ちの無い課題。
    let plain = &board.issues[1];
    assert_eq!((plain.raised.as_ref(), plain.expected_wait), (None, None));
    assert_eq!(plain.created_at, 1_796_083_200_000);

    let peers: Vec<(&str, PeerKind, Vec<&str>)> = board
        .peers
        .iter()
        .map(|p| {
            let from = p.from.iter().map(String::as_str).collect();
            (p.target.as_str(), p.kind, from)
        })
        .collect();
    assert_eq!(
        peers,
        [
            ("EXAMPLE-1", PeerKind::External, vec!["local-2", "local-1"]),
            ("t-ab12", PeerKind::Task, vec!["local-2"]),
            ("example/repo#1", PeerKind::External, vec!["local-3"]),
        ]
    );
    let example = &board.peers[0];
    assert_eq!(example.tool.as_deref(), Some("jira"));
    assert_eq!(
        example.url.as_deref(),
        Some("https://example.atlassian.net/browse/EXAMPLE-1")
    );
    assert_eq!(example.title.as_deref(), Some("見本の外の課題 EXAMPLE-1"));
    assert_eq!(example.state.as_deref(), Some("To Do"));
    assert_eq!(board.peers[1].url, None);

    // 問いは 2 つ。どれも GET で、1 ページ 100、2 つ目は前の答えの印を渡す。絞りは渡さない。
    let seen = fake.seen();
    assert_eq!(seen.len(), 2);
    assert!(seen.iter().all(|s| s.method == "GET"));
    assert_eq!(
        asked(&seen, "maxResults"),
        [Some("100".to_owned()), Some("100".to_owned())]
    );
    assert_eq!(asked(&seen, "nextToken"), [None, Some("p2".to_owned())]);
    assert_eq!(asked(&seen, "status"), [None, None]);
    assert!(seen.iter().all(|s| s.header("host") == Some("127.0.0.1")));
    // 読んだ時刻は、server の今。
    let now = time::OffsetDateTime::now_utc().unix_timestamp() * 1000;
    assert!((now - board.as_of).abs() < 60_000, "{}", board.as_of);
}

#[tokio::test]
async fn 聞く先の_host_が違っても_host_は_127_0_0_1_で送り_ブラウザの_header_は渡さない() {
    let fake = Fake::start(issues_route(two_pages)).await;
    let app = app_on(&format!("http://localhost:{}", fake.port()));
    let mut request = with_host("GET", PATH, "localhost:8823");
    request
        .headers_mut()
        .insert(header::COOKIE, "example=1".parse().unwrap());
    let (status, _, body) = send(&app, request).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let seen = fake.seen();
    assert_eq!(seen.len(), 2);
    for s in &seen {
        assert_eq!(s.header("host"), Some("127.0.0.1"));
        assert_eq!(s.header("cookie"), None);
    }
}

/// 503 `Unavailable` の答えの訳が、`local-issues` に聞けない訳 `why` か。
fn assert_failed(status: StatusCode, headers: &HeaderMap, body: &str, why: Text) {
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    let expected = Text::new("upstream-failed")
        .with("service", "local-issues")
        .with("why", why);
    let problem = problem(headers, body, "Unavailable");
    assert_eq!(problem.why, expected);
    // 聞く先の URL と、呼ぶ先の誤りの字は、答えに出さない（例外は、次の印を断られた時の detail だけ。下の試験）。
    assert!(!body.contains("127.0.0.1"), "{body}");
}

async fn board_on(routes: Router) -> (StatusCode, HeaderMap, String, Fake) {
    let fake = Fake::start(routes).await;
    let (status, headers, body) = send(&app_on(&fake.url()), get(PATH)).await;
    (status, headers, body, fake)
}

#[tokio::test]
async fn local_issues_が断れば_503_で返った状態を訳にする() {
    let forbidden = Router::new().route(
        "/issues",
        route(|| async { refusal(StatusCode::FORBIDDEN, "Forbidden", "見本の断り") }),
    );
    let (status, headers, body, _fake) = board_on(forbidden).await;
    assert_failed(
        status,
        &headers,
        &body,
        Text::new("upstream-returned").with("status", 403),
    );
    assert!(!body.contains("見本の断り"), "{body}");
}

#[tokio::test]
async fn local_issues_につながらなければ_503() {
    let (status, headers, body) = send(&app_on(NOWHERE), get(PATH)).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    let why = Text::new("upstream-failed")
        .with("service", "local-issues")
        .with("why", Text::new("upstream-unreachable"));
    assert_eq!(problem(&headers, &body, "Unavailable").why, why);
}

#[tokio::test]
async fn local_issues_が遅ければ_待つ長さで切って_503() {
    let slow = Router::new().route(
        "/issues",
        route(|| async {
            tokio::time::sleep(Duration::from_secs(30)).await;
            json(StatusCode::OK, &page(vec![], None).to_string())
        }),
    );
    let started = Instant::now();
    let (status, headers, body, _fake) = board_on(slow).await;
    assert_failed(status, &headers, &body, Text::new("upstream-slow"));
    // 守りの層の時間切れ（5 秒）より先に切る。
    assert!(
        started.elapsed() < Duration::from_millis(4_900),
        "{:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn 同じ次の印が_2_度返れば_断る() {
    let (status, headers, body, fake) =
        board_on(issues_route(|_| page(vec![issue(1, vec![])], Some("same")))).await;
    assert_failed(
        status,
        &headers,
        &body,
        Text::new("upstream-endless").with("pages", 100),
    );
    assert_eq!(fake.seen().len(), 2);
}

#[tokio::test]
async fn ページが_100_を超えれば_断る() {
    fn endless(token: Option<String>) -> Value {
        let n: u32 = token.as_deref().map_or(0, |t| t.parse().unwrap());
        page(vec![issue(n + 1, vec![])], Some(&(n + 1).to_string()))
    }
    let (status, headers, body, fake) = board_on(issues_route(endless)).await;
    assert_failed(
        status,
        &headers,
        &body,
        Text::new("upstream-endless").with("pages", 100),
    );
    assert_eq!(fake.seen().len(), 100);
}

#[tokio::test]
async fn 次の印を断られれば_その訳を返す() {
    let routes = Router::new().route(
        "/issues",
        route(|RawQuery(raw): RawQuery| async move {
            match token(raw.as_deref()) {
                None => json(
                    StatusCode::OK,
                    &page(vec![issue(1, vec![])], Some("p2")).to_string(),
                ),
                Some(_) => refusal(
                    StatusCode::BAD_REQUEST,
                    "ValidationException",
                    "見本の印の誤り",
                ),
            }
        }),
    );
    let (status, headers, body, _fake) = board_on(routes).await;
    assert_failed(
        status,
        &headers,
        &body,
        Text::new("upstream-next-page").with("detail", "見本の印の誤り"),
    );
}

#[tokio::test]
async fn 知らない字の答えは_読めない答えとする() {
    for (field, value) in [
        ("status", json!("closed")),
        ("key", json!("EXAMPLE-1")),
        ("expectedWait", json!({"kind": "build", "minutes": 0})),
        ("expectedWait", json!({"kind": "build"})),
        ("createdAt", json!(null)),
        (
            "raised",
            json!({"at": "2026-12-26T00:00:00Z", "by": "example-ceo"}),
        ),
        (
            "links",
            json!([{"target": "EXAMPLE-1", "kind": "related", "ref": {
                "key": "EXAMPLE-1", "tool": "jira", "title": "見本", "state": "To Do", "copiedAt": "2026-12-02T00:00:00Z",
            }}]),
        ),
        ("links", json!([{"target": "local-2", "kind": "blocks"}])),
    ] {
        let routes = Router::new().route(
            "/issues",
            route(move || {
                let mut one = issue(1, vec![]);
                one[field] = value.clone();
                async move { json(StatusCode::OK, &page(vec![one], None).to_string()) }
            }),
        );
        let (status, headers, body, _fake) = board_on(routes).await;
        assert_failed(status, &headers, &body, Text::new("upstream-unreadable"));
    }
}

#[tokio::test]
async fn 知らない待ちの種類は_課題を落とさず_other_にする() {
    let routes = Router::new().route(
        "/issues",
        route(|| async {
            let mut one = issue(1, vec![]);
            one["expectedWait"] = json!({"kind": "review", "minutes": 5});
            json(StatusCode::OK, &page(vec![one], None).to_string())
        }),
    );
    let (status, _, body, _fake) = board_on(routes).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let board: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        board["issues"][0]["expectedWait"],
        json!({"kind": "other", "minutes": 5})
    );
}

/// 対と子: local-1 は Jira の対（子は local-2 と済みの local-4）、local-2 の子が local-3、local-5 は読めない GitHub の対、
/// local-6 は写しのまだ無い対。一覧は番号の順なので、子を親の直後に寄せると local-1・local-2・local-3・local-4 の順。
fn pairs(_: Option<String>) -> Value {
    let mut one = issue(1, vec![]);
    one["counterpart"] = json!("EXAMPLE-1");
    one["counterpartRef"] = json!({
        "key": "EXAMPLE-1", "tool": "jira", "url": "https://example.atlassian.net/browse/EXAMPLE-1",
        "title": "見本の課題 1", "state": "In Progress", "copiedAt": "2026-12-02T00:00:00Z",
    });
    let mut four = issue(4, vec![]);
    four["parent"] = json!("local-1");
    four["status"] = json!("done");
    let mut two = issue(2, vec![]);
    two["parent"] = json!("local-1");
    let mut three = issue(3, vec![]);
    three["parent"] = json!("local-2");
    let mut five = issue(5, vec![]);
    five["counterpart"] = json!("example/repo#1");
    five["counterpartRef"] = json!({
        "key": "example/repo#1", "tool": "github", "url": "https://github.com/example/repo/issues/1",
        "title": "見本の課題 5", "state": "open", "copiedAt": "2026-12-02T00:00:00Z",
    });
    five["counterpartLostAt"] = json!("2026-12-03T00:00:00Z");
    let mut six = issue(6, vec![]);
    six["counterpart"] = json!("EXAMPLE-2");
    // 一覧の並びは番号の順（local-4 は local-3 より先に来る）。
    page(vec![one, two, four, three, five, six], None)
}

#[tokio::test]
async fn 対と親と子の数を返し_子は親の直後に寄せる() {
    let fake = Fake::start(issues_route(pairs)).await;
    let board: Board = read(&app_on(&fake.url()), PATH).await;
    let keys: Vec<&str> = board.issues.iter().map(|i| i.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "local-1", "local-2", "local-3", "local-4", "local-5", "local-6"
        ]
    );
    let one = &board.issues[0];
    let pair = one.counterpart.as_ref().unwrap();
    assert_eq!(
        (
            pair.key.as_str(),
            pair.tool.as_deref(),
            pair.url.as_deref(),
            pair.state.as_deref(),
            pair.copied_at,
            pair.lost_at,
        ),
        (
            "EXAMPLE-1",
            Some("jira"),
            Some("https://example.atlassian.net/browse/EXAMPLE-1"),
            Some("In Progress"),
            Some(1_796_169_600_000),
            None
        )
    );
    assert_eq!(
        (one.children, one.children_done, one.parent.as_deref()),
        (2, 1, None)
    );
    assert_eq!(board.issues[1].parent.as_deref(), Some("local-1"));
    assert_eq!(board.issues[1].children, 1);
    assert_eq!(board.issues[2].parent.as_deref(), Some("local-2"));
    let five = &board.issues[4];
    assert!(five.lost());
    assert_eq!(
        five.counterpart.as_ref().and_then(|p| p.lost_at),
        Some(1_796_256_000_000)
    );
    // 写しのまだ無い対は、Key だけ。
    let six = board.issues[5].counterpart.as_ref().unwrap();
    assert_eq!(
        (six.key.as_str(), six.tool.as_ref(), six.url.as_ref()),
        ("EXAMPLE-2", None, None)
    );
    // 対の外の課題は、結ぶ相手（peers）には入れない。
    assert!(board.peers.is_empty());
}

#[tokio::test]
async fn 対と親の欄の無い答え_前のバージョンの_local_issues_は_欄ごと無いまま読む() {
    let (status, _, body, _fake) = board_on(issues_route(two_pages)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let board: Value = serde_json::from_str(&body).unwrap();
    for issue in board["issues"].as_array().unwrap() {
        let issue = issue.as_object().unwrap();
        for field in ["counterpart", "parent", "children", "childrenDone"] {
            assert!(!issue.contains_key(field), "{field}: {issue:?}");
        }
    }
}

#[tokio::test]
async fn 対と親の欄が読めなければ_読めない答えとする() {
    let copy = json!({
        "key": "EXAMPLE-1", "tool": "jira", "url": "https://example.atlassian.net/browse/EXAMPLE-1",
        "title": "見本", "state": "To Do", "copiedAt": "2026-12-02T00:00:00Z",
    });
    let mut no_url = copy.clone();
    no_url.as_object_mut().unwrap().remove("url");
    let mut no_time = copy.clone();
    no_time.as_object_mut().unwrap().remove("copiedAt");
    for fields in [
        vec![("parent", json!("EXAMPLE-1"))],
        vec![("parent", json!("local-x"))],
        vec![("counterpart", json!(""))],
        vec![
            ("counterpart", json!("EXAMPLE-1")),
            ("counterpartRef", no_url),
        ],
        vec![
            ("counterpart", json!("EXAMPLE-1")),
            ("counterpartRef", no_time),
        ],
    ] {
        let routes = Router::new().route(
            "/issues",
            route(move || {
                let mut one = issue(1, vec![]);
                for (field, value) in &fields {
                    one[*field] = value.clone();
                }
                async move { json(StatusCode::OK, &page(vec![one], None).to_string()) }
            }),
        );
        let (status, headers, body, _fake) = board_on(routes).await;
        assert_failed(status, &headers, &body, Text::new("upstream-unreadable"));
    }
}

#[tokio::test]
async fn 課題が無ければ_空の板() {
    let (status, _, body, _fake) = board_on(issues_route(|_| page(vec![], None))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let board: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(board["issues"], json!([]));
    assert_eq!(board["peers"], json!([]));
}

#[tokio::test]
async fn 書く_method_は断り_head_は受ける() {
    let fake = Fake::start(issues_route(two_pages)).await;
    let app = app_on(&fake.url());
    let (status, _, body) = send(&app, with_host("POST", PATH, "127.0.0.1:8823")).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED, "{body}");
    let (status, _, body) = send(&app, with_host("HEAD", PATH, "127.0.0.1:8823")).await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, ""));
}
