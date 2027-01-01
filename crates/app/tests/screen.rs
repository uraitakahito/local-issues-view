//! 画面（[`App`]）の試験。egui_kittest で部品を名で引いて見る（絵の比べはしない。光る物は GPU の時だけ描くので、ここでは
//! 名札・札・右の板・凡例を見る）。
//!
//! 日本語の字は、試験の font に無いので、描けない字を許す（部品は名で引くので、字が描けなくても見られる）。
#![cfg(not(target_arch = "wasm32"))]

mod common;

use egui::Role;
use egui::accesskit::Toggled;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use local_issues_view_app::{App, Effect, Failure, Lang, Status};
use local_issues_view_core::VERSION;
use local_issues_view_core::problem::Problem;
use local_issues_view_core::text::Text;

#[test]
fn 上の帯に題とバージョンと_3_つの見方を出し_どれも押せ_読むまでは読んでいる字() {
    for (lang, version, views, body) in [
        (
            Lang::Ja,
            format!("バージョン {VERSION}"),
            ["Issue links", "Start order", "Issue link table"],
            "課題を読んでいます…",
        ),
        (
            Lang::En,
            format!("Version {VERSION}"),
            ["Issue links", "Start order", "Issue link table"],
            "Loading the issues…",
        ),
    ] {
        let harness = common::harness(App::new(lang, "/", ""));
        harness.get_by_label("local-issues-view");
        harness.get_by_label(&version);
        for view in views {
            assert!(
                !harness.get_by_label(view).accesskit_node().is_disabled(),
                "{view} は押せる"
            );
        }
        harness.get_by_label(body);
        assert_eq!(harness.state().lang(), lang);
        assert_eq!(
            harness.state().status(),
            Status {
                state: "ready",
                lang: lang.id(),
                view: "chart",
                board: "loading",
                issues: String::new(),
                raised: String::new(),
                issue: String::new(),
                order: String::new(),
                bars: String::new(),
            }
        );
    }
}

#[test]
fn issue_links_に課題の名札と相手の名と_上げた札と凡例を出す() {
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

#[test]
fn 絞りは_1_つを選び_出す課題を絞って_url_に残す() {
    let mut harness = common::loaded("");
    harness.get_by_role_and_label(Role::Button, "待ち").click();
    harness.run();
    // 待ち: 状態が待ちか、待ちの長さの在る local-2 だけ。
    assert_eq!(harness.state().status().issues, "1");
    assert!(harness.query_by_label("local-1 見本の課題 A").is_none());
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Push("/?only=waiting".into())]
    );
    // 外の課題: t- の課題に結ぶ local-2 と、外の課題に結ぶ local-1。
    harness
        .get_by_role_and_label(Role::Button, "外の課題")
        .click();
    harness.run();
    assert_eq!(harness.state().status().issues, "2");
    let harness = common::loaded("?only=raised");
    assert_eq!(harness.state().status().issues, "2");
    harness.get_by_label("上げた: local-4（見本の言葉 4）");
}

#[test]
fn 開いた_戻った課題が済みなら_済みも出して今の履歴を替え_積まない() {
    let mut harness = common::loaded("?issue=local-5");
    let status = harness.state().status();
    assert_eq!(
        (status.issue.as_str(), status.issues.as_str()),
        ("local-5", "4")
    );
    harness.get_by_label("local-5 見本の課題 E");
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Replace("/?issue=local-5&done=1".into())]
    );

    // 戻るで、済みを隠した URL に来た: 直すが、履歴は積まない。
    let mut harness = common::loaded("");
    harness.state_mut().moved("/", "?issue=local-5");
    harness.run();
    assert_eq!(harness.state().status().issues, "4");
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Replace("/?issue=local-5&done=1".into())]
    );
}

#[test]
fn 選んだ課題が絞りから外れれば絞りを外し_開いた時は替え_選んだ時は積む() {
    // 開いた: local-1 は上げていないので、上げたの絞りを外す。
    let mut harness = common::loaded("?only=raised&issue=local-1");
    assert_eq!(harness.state().status().issues, "3");
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Replace("/?issue=local-1".into())]
    );

    // 選んだ: 待ちに絞って local-2 を選んだ所から、右の板の local-1（進行中）へ移る。
    let mut harness = common::loaded("?issue=local-2&only=waiting");
    assert_eq!(harness.state().status().issues, "1");
    assert!(harness.state_mut().take_effects().is_empty());
    harness
        .get_by_label("local-1 見本の課題 A（進行中）")
        .click();
    harness.run();
    assert_eq!(harness.state().status().issues, "3");
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Push("/?issue=local-1".into())]
    );
}

#[test]
fn 名札が遠くに置かれても_ほかの課題の点を押すと_その課題を選ぶ() {
    // 狭い枠に、長い題の課題を並べる（名札は、点の近くに置けず遠くへ回る）。
    let board = common::crowded(12);
    let mut app = App::new(Lang::Ja, "/", "");
    common::answer_fetch(&mut app, Ok(serde_json::to_vec(&board).unwrap()));
    let mut harness = Harness::builder()
        .with_size(egui::vec2(760.0, 460.0))
        .allow_missing_glyphs()
        .build_ui_state(|ui, app: &mut App| app.ui(ui), app);
    harness.run();
    for issue in &board.issues {
        harness
            .get_by_role_and_label(Role::Button, &issue.key)
            .click();
        harness.run();
        assert_eq!(
            harness.state().status().issue,
            issue.key,
            "{} の点",
            issue.key
        );
    }
}

#[test]
fn start_order_は_課題を一覧の並びのまま札にし_待ちの帯は待ちの在る課題だけ() {
    let harness = common::loaded_at("/order", "");
    // 並びは /api/board のまま（上げた local-4・local-2 が頭）。済みの local-5 は隠す。
    for card in [
        "1. local-4 見本の課題 D",
        "2. local-2 見本の課題 B",
        "3. local-1 見本の課題 A",
    ] {
        harness.get_by_role_and_label(Role::Button, card);
    }
    assert!(harness.query_by_label_contains("local-5").is_none());
    let status = harness.state().status();
    assert_eq!(
        (
            status.view,
            status.issues.as_str(),
            status.order.as_str(),
            status.bars.as_str()
        ),
        ("order", "3", "local-4,local-2,local-1", "local-2")
    );
    // 札の中身: 上げた言葉・待ち・結ぶ外の課題と t- の課題。
    for text in [
        "上げた: 見本の言葉 4",
        "上げた: 見本の言葉 2",
        "build の待ち 20 分",
        "t-ab12",
        "EXAMPLE-1",
    ] {
        harness.get_by_label(text);
    }
    // 帯は待ちの在る local-2 だけ。時の軸は 1 時間（目盛りは今と 1 時間後）。
    harness.get_by_label("local-2 の待ち 20 分");
    assert_eq!(harness.state().status().bars, "local-2");
    harness.get_by_label("今");
    harness.get_by_label("1 時間後");
    // 右の板は、Issue links と同じ（選んでいなければ、まとめ）。
    harness.get_by_label("課題 4 個");
}

#[test]
fn start_order_も_済みは隠し_done_1_で出す() {
    let harness = common::loaded_at("/order", "?done=1");
    harness.get_by_role_and_label(Role::Button, "4. local-5 見本の課題 E");
    assert_eq!(
        harness.state().status().order,
        "local-4,local-2,local-1,local-5"
    );
    // 済みの local-5 は待ちの欄を持つが、これから始めないので帯を出さない（時の軸も 1 時間のまま）。
    assert_eq!(harness.state().status().bars, "local-2");
    harness.get_by_label("1 時間後");
    // 絞りも Issue links と同じ: 待ちに絞ると、待ちの長さの在る local-2 だけ。
    let harness = common::loaded_at("/order", "?only=waiting");
    assert_eq!(harness.state().status().order, "local-2");
}

#[test]
fn start_order_で開いた_url_の課題が隠れていれば_直しは_start_order_の_url_に替え_履歴に積まない() {
    let mut harness = common::loaded_at("/order", "?issue=local-5");
    assert_eq!(
        harness.state().status().order,
        "local-4,local-2,local-1,local-5"
    );
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Replace("/order?issue=local-5&done=1".into())]
    );
    // 絞りの外の課題も、Issue links と同じく絞りを外す（Issue links の URL には移らない）。
    let mut harness = common::loaded_at("/order", "?only=raised&issue=local-1");
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Replace("/order?issue=local-1".into())]
    );
}

#[test]
fn start_order_の札を押すと選び_右の板に中身を出して_url_に残す() {
    let mut harness = common::loaded_at("/order", "");
    harness
        .get_by_role_and_label(Role::Button, "3. local-1 見本の課題 A")
        .click();
    harness.run();
    assert_eq!(harness.state().status().issue, "local-1");
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Push("/order?issue=local-1".into())]
    );
    harness.get_by_label("結んでくる課題 3");
    assert_eq!(
        harness
            .get_by_role_and_label(Role::Button, "3. local-1 見本の課題 A")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True)
    );
}

#[test]
fn 上の帯の見方の名を押すと_url_の引数をそのままに見方を移り_履歴に積む() {
    let mut harness = common::loaded_at("/order", "?done=1");
    let order = harness.get_by_label("Start order");
    assert!(!order.accesskit_node().is_disabled());
    assert_eq!(order.accesskit_node().toggled(), Some(Toggled::True));
    assert_eq!(
        harness
            .get_by_label("Issue links")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False)
    );
    assert_eq!(
        harness
            .get_by_label("Issue link table")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False)
    );
    harness.get_by_label("Issue links").click();
    harness.run();
    assert_eq!(harness.state().status().view, "chart");
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Push("/?done=1".into())]
    );
    harness.get_by_label("local-5 見本の課題 E");
    harness.get_by_label("Start order").click();
    harness.run();
    assert_eq!(
        harness.state().status().order,
        "local-4,local-2,local-1,local-5"
    );
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Push("/order?done=1".into())]
    );
    // 戻るで Issue links の URL に来た: 見方を替え、履歴は積まない。
    harness.state_mut().moved("/", "?done=1");
    harness.run();
    assert_eq!(harness.state().status().view, "chart");
    assert!(harness.state_mut().take_effects().is_empty());
}

#[test]
fn issue_link_table_の名を押すと_url_の引数をそのままに_別の_page_の_weave_を開く() {
    let mut harness = common::loaded_at("/order", "?done=1&issue=local-2&only=waiting");
    assert!(harness.state_mut().take_effects().is_empty());
    harness.get_by_label("Issue link table").click();
    harness.run();
    // 別の wasm の page なので、この画面の見方と URL は替えず、page ごと開く頼みだけを出す。
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Open(
            "/weave?issue=local-2&done=1&only=waiting".into()
        )]
    );
    assert_eq!(harness.state().status().view, "order");
}

#[test]
fn 対の課題は名札に対の札を出し_右の板に正本の_link_と外の状態と子の数を出す() {
    let mut harness = common::family_at("/", "");
    // 済みを隠す: local-1・local-2・local-4・local-7。
    assert_eq!(harness.state().status().issues, "4");
    harness.get_by_label("local-1 Jira EXAMPLE-1 見本の課題 A");
    harness.get_by_label("local-4 GitHub example/repo#1 見本の課題 D");
    harness.get_by_label("local-2 見本の課題 B");
    harness.get_by_label("親から子");
    harness
        .get_by_label("local-1 Jira EXAMPLE-1 見本の課題 A")
        .click();
    harness.run();
    assert_eq!(harness.state().status().issue, "local-1");
    for text in [
        "対の外の課題（正本）",
        "外の状態: In Progress",
        "30 分前に写した",
        "対の状態は外の課題から（ここでは替えない）",
        "子 2 つのうち 1 つ済み",
        "local-3 見本の課題 C（済み）",
    ] {
        harness.get_by_label(text);
    }
    // 正本の link（新しいタブで開く）。
    harness.get_by_role_and_label(Role::Link, "Jira EXAMPLE-1");
    // 子がまだ開いているので、外の課題を替える時とは言わない。外の課題も読めている。
    assert!(
        harness
            .query_by_label("子はみな済み。外の課題を替える時")
            .is_none()
    );
    assert!(harness.query_by_label("外の課題を読めない").is_none());
    // 子を押すと、その子に移り、親を出す。
    harness
        .get_by_label("local-2 見本の課題 B（未着手）")
        .click();
    harness.run();
    assert_eq!(harness.state().status().issue, "local-2");
    harness.get_by_label("親");
    harness.get_by_label("local-1 見本の課題 A（進行中）");
}

#[test]
fn 読めない対と_子がみな済んだ対と_親が済んで開いた子を_字で知らせる() {
    let harness = common::family_at("/", "?issue=local-4");
    for text in [
        "外の課題を読めない",
        "子 1 つのうち 1 つ済み",
        "子はみな済み。外の課題を替える時",
        "3 時間前に写した",
    ] {
        harness.get_by_label(text);
    }
    harness.get_by_role_and_label(Role::Link, "GitHub example/repo#1");

    let harness = common::family_at("/", "?issue=local-7");
    harness.get_by_label("local-6 見本の課題 F（済み）");
    harness.get_by_label("親は済み。この課題は開いたまま");
}

#[test]
fn start_order_は_子を親の直後に並べ_対の札と知らせを札に出す() {
    let mut harness = common::family_at("/order", "");
    assert_eq!(
        harness.state().status().order,
        "local-1,local-2,local-4,local-7"
    );
    for card in [
        "1. local-1 見本の課題 A",
        "2. local-2 見本の課題 B",
        "3. local-4 見本の課題 D",
        "4. local-7 見本の課題 G",
    ] {
        harness.get_by_role_and_label(Role::Button, card);
    }
    harness.get_by_label("外の課題を読めない");
    harness.get_by_label("親は済み。この課題は開いたまま");
    harness.get_by_label("字下げした札 = 子の課題");
    // 対の札は正本の link。押しても、札の課題は選ばない（新しいタブで開く）。
    harness
        .get_by_role_and_label(Role::Link, "Jira EXAMPLE-1")
        .click();
    harness.run();
    assert_eq!(harness.state().status().issue, "");
    assert!(harness.state_mut().take_effects().is_empty());
    harness.get_by_role_and_label(Role::Link, "GitHub example/repo#1");
}

#[test]
fn 対の絞りは_対の課題だけを出し_url_に残す() {
    let mut harness = common::family_at("/", "");
    harness.get_by_role_and_label(Role::Button, "対").click();
    harness.run();
    assert_eq!(harness.state().status().issues, "2");
    assert_eq!(
        harness.state_mut().take_effects(),
        [Effect::Push("/?only=paired".into())]
    );
    let harness = common::family_at("/order", "?only=paired");
    assert_eq!(harness.state().status().order, "local-1,local-4");
}
