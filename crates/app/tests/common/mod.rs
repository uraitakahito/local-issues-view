//! 画面の試験に共通の道具。作り物の課題と結び（[`board`]）を、読みの答えとして渡す。
// 試験の file ごとに、使う物が違う。
#![allow(dead_code)]

use egui_kittest::Harness;
use local_issues_view_app::{App, Effect, Failure, Lang};
use local_issues_view_core::board::{
    Board, BoardIssue, BoardLink, LinkKind, Peer, PeerKind, Raised, Status, Wait, WaitKind,
};

/// 画面を、試験の枠に載せる。日本語の字は試験の font に無いので、幅は見ない。
pub fn harness(app: App) -> Harness<'static, App> {
    let mut harness = Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .allow_missing_glyphs()
        .build_ui_state(|ui, app: &mut App| app.ui(ui), app);
    harness.run();
    harness
}

/// 結びの星図（`/`）を引数 `search` で開き、初めの読みに `answer` を渡した画面。
pub fn opened(search: &str, answer: Result<Vec<u8>, Failure>) -> Harness<'static, App> {
    opened_at("/", search, answer)
}

/// path `path` を引数 `search` で開き、初めの読みに `answer` を渡した画面。
pub fn opened_at(
    path: &str,
    search: &str,
    answer: Result<Vec<u8>, Failure>,
) -> Harness<'static, App> {
    let mut app = App::new(Lang::Ja, path, search);
    answer_fetch(&mut app, answer);
    harness(app)
}

/// 結びの星図（`/`）で、作り物の課題と結びを読めた画面。
pub fn loaded(search: &str) -> Harness<'static, App> {
    loaded_at("/", search)
}

/// path `path` で、作り物の課題と結びを読めた画面。
pub fn loaded_at(path: &str, search: &str) -> Harness<'static, App> {
    opened_at(path, search, Ok(serde_json::to_vec(&board()).unwrap()))
}

/// 頼まれた読み（`/api/board`）に答える。
pub fn answer_fetch(app: &mut App, answer: Result<Vec<u8>, Failure>) {
    let effects = app.take_effects();
    let id = effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Fetch(fetch) if fetch.url == "/api/board" => Some(fetch.id),
            _ => None,
        })
        .unwrap_or_else(|| panic!("/api/board を読んでいない: {effects:?}"));
    app.answered(id, answer);
}

fn link(target: &str, kind: LinkKind) -> BoardLink {
    BoardLink {
        target: target.into(),
        kind,
        peer: PeerKind::of(target),
    }
}

fn issue(n: u32, status: Status, links: Vec<BoardLink>) -> BoardIssue {
    BoardIssue {
        key: format!("local-{n}"),
        title: format!(
            "見本の課題 {}",
            char::from(b'A' + u8::try_from(n - 1).unwrap())
        ),
        status,
        created_at: 1_797_000_000_000,
        raised: None,
        expected_wait: None,
        links,
        incoming: 0,
    }
}

/// 作り物の課題 4 つ（並びは一覧のまま: 上げた local-4・local-2 が頭）。local-5 は済み。
pub fn board() -> Board {
    let raised = |n: u32, reason: Option<&str>| Raised {
        at: 1_798_000_000_000 + i64::from(n),
        by: "example-ceo".into(),
        words: format!("見本の言葉 {n}"),
        reason: reason.map(str::to_owned),
    };
    let mut four = issue(4, Status::Todo, vec![link("local-1", LinkKind::Related)]);
    four.raised = Some(raised(4, None));
    let mut two = issue(
        2,
        Status::Waiting,
        vec![
            link("local-1", LinkKind::BlockedBy),
            link("t-ab12", LinkKind::Related),
        ],
    );
    two.raised = Some(raised(2, Some("見本の訳")));
    two.expected_wait = Some(Wait {
        kind: WaitKind::Build,
        minutes: 20,
    });
    let mut one = issue(
        1,
        Status::InProgress,
        vec![link("EXAMPLE-1", LinkKind::PartOf)],
    );
    one.incoming = 3;
    // 済みの課題にも、待ちの欄が残ることがある（先回りの板は、済みには帯を出さない）。
    let mut five = issue(5, Status::Done, vec![link("local-1", LinkKind::PartOf)]);
    five.expected_wait = Some(Wait {
        kind: WaitKind::Deploy,
        minutes: 90,
    });
    Board {
        as_of: 1_798_000_100_000,
        issues: vec![four, two, one, five],
        peers: vec![
            Peer {
                target: "t-ab12".into(),
                kind: PeerKind::Task,
                tool: None,
                url: None,
                title: None,
                state: None,
                from: vec!["local-2".into()],
            },
            Peer {
                target: "EXAMPLE-1".into(),
                kind: PeerKind::External,
                tool: Some("jira".into()),
                url: Some("https://example.atlassian.net/browse/EXAMPLE-1".into()),
                title: Some("見本の外の課題 1".into()),
                state: Some("To Do".into()),
                from: vec!["local-1".into()],
            },
        ],
    }
}

/// 狭い枠に詰めて並べる、`n` 個の課題（どれも進行中で、長い題を持ち、次の課題に結ぶ）。
pub fn crowded(n: u32) -> Board {
    let issues = (1..=n)
        .map(|k| {
            let next = format!("local-{}", k % n + 1);
            let mut issue = issue(1, Status::InProgress, vec![link(&next, LinkKind::Related)]);
            issue.key = format!("local-{k}");
            issue.title = format!("とても長い見本の課題の題 {k}");
            issue
        })
        .collect();
    Board {
        as_of: 1,
        issues,
        peers: Vec::new(),
    }
}
