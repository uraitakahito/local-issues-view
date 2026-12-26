//! 画面（[`App`]）の試験。egui_kittest で部品を名で引いて見る（絵の比べはしない。光る物は GPU の時だけ描くので、ここでは
//! 名札・札・右の板・凡例を見る）。
//!
//! 日本語の字は、試験の font に無いので、描けない字を許す（部品は名で引くので、字が描けなくても見られる）。
#![cfg(not(target_arch = "wasm32"))]

mod common;

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use local_issues_view_app::{App, Effect, Failure, Lang, Status};
use local_issues_view_core::VERSION;
use local_issues_view_core::problem::Problem;
use local_issues_view_core::text::Text;

#[test]
fn 上の帯に題と版と_3_つの見方を出し_今あるのは結びの星図だけ_読むまでは読んでいる字() {
    for (lang, version, chart, soon, body) in [
        (
            Lang::Ja,
            format!("版 {VERSION}"),
            "結びの星図",
            ["先回りの板（準備中）", "結びの織物（準備中）"],
            "課題を読んでいます…",
        ),
        (
            Lang::En,
            format!("Version {VERSION}"),
            "Star chart of links",
            ["Order board (coming soon)", "Weave of links (coming soon)"],
            "Loading the issues…",
        ),
    ] {
        let harness = common::harness(App::new(lang, ""));
        harness.get_by_label("local-issues-view");
        harness.get_by_label(&version);
        assert!(!harness.get_by_label(chart).accesskit_node().is_disabled());
        for view in soon {
            assert!(
                harness.get_by_label(view).accesskit_node().is_disabled(),
                "{view} は押せない"
            );
        }
        harness.get_by_label(body);
        assert_eq!(harness.state().lang(), lang);
        assert_eq!(
            harness.state().status(),
            Status {
                state: "ready",
                lang: lang.id(),
                board: "loading",
                issues: String::new(),
                raised: String::new(),
                issue: String::new(),
            }
        );
    }
}

#[test]
fn 星図に課題の名札と相手の名と_上げた札と凡例を出す() {
    let harness = common::loaded("");
    for name in [
        "local-4 見本の課題 D",
        "local-2 見本の課題 B",
        "local-1 見本の課題 A",
        "t-ab12",
        "EXAMPLE-1",
        "上げた: local-4（見本の言葉 4）",
        // 訳が在れば、言葉でなく訳を出す。
        "上げた: local-2（見本の訳）",
        "待たされる",
        "t- の課題",
    ] {
        harness.get_by_label(name);
    }
    let status = harness.state().status();
    assert_eq!(
        (status.board, status.issues.as_str(), status.raised.as_str()),
        ("ready", "3", "2")
    );
    // 選んでいなければ、右の板はまとめ。
    harness.get_by_label("課題 4 個");
    harness.get_by_label("local-2: 見本の訳");
}

#[test]
fn 済みは隠し_済みも出すを押すと出して_url_に残す() {
    let mut harness = common::loaded("");
    assert!(harness.query_by_label("local-5 見本の課題 E").is_none());
    harness.get_by_label("済みも出す").click();
    harness.run();
    harness.get_by_label("local-5 見本の課題 E");
    assert_eq!(harness.state().status().issues, "4");
    let effects = harness.state_mut().take_effects();
    assert_eq!(effects, [Effect::Push("/?done=1".into())]);

    // URL の引数で開いても出す。
    let harness = common::loaded("?done=1");
    harness.get_by_label("local-5 見本の課題 E");
}

#[test]
fn 課題を押すと右の板に中身を出し_url_に残す() {
    let mut harness = common::loaded("");
    harness.get_by_label("local-2 見本の課題 B").click();
    harness.run();
    for text in [
        "見本の課題 B",
        "上げた（example-ceo）",
        "上げた言葉: 見本の言葉 2",
        "上げた訳: 見本の訳",
        "build の待ち（20 分）",
        "結び 2 つ",
        "local-1 見本の課題 A（進行中）",
        "結んでくる課題 0",
    ] {
        harness.get_by_label(text);
    }
    assert_eq!(harness.state().status().issue, "local-2");
    let effects = harness.state_mut().take_effects();
    assert_eq!(effects, [Effect::Push("/?issue=local-2".into())]);

    // 右の板の、ローカルの相手を押すと、その課題に移る。外の相手は、写しの題と状態を出す。
    harness
        .get_by_label("local-1 見本の課題 A（進行中）")
        .click();
    harness.run();
    harness.get_by_label("見本の外の課題 1");
    harness.get_by_label("[To Do]");
    harness.get_by_label("結んでくる課題 3");
    // 選びを外す。
    harness.get_by_label("選びを外す").click();
    harness.run();
    harness.get_by_label("課題 4 個");
    assert_eq!(harness.state().status().issue, "");
}

#[test]
fn 読めなければ_server_の訳を出す() {
    let why = Text::new("upstream-failed")
        .with("service", "local-issues")
        .with("why", Text::new("upstream-slow"));
    let failure = || Failure::Answered {
        status: 503,
        body: serde_json::to_vec(&Problem::new(why.clone())).unwrap(),
    };
    let expected =
        "local-issues に聞けません（時間内に答えがありません）。少し待ってから読み直してください";
    let harness = common::opened("", Err(failure()));
    harness.get_by_label("課題を読めません");
    harness.get_by_label(expected);
    assert_eq!(harness.state().status().board, "failed");

    let harness = common::opened("", Err(Failure::Unreachable));
    harness.get_by_label("server に届きません");
}
