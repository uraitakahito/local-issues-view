//! 画面（[`App`]）の試験。egui_kittest で部品を名で引いて見る（絵の比べはしない）。
//!
//! 日本語の字は、試験の font に無いので、描けない字を許す（部品は名で引くので、字が描けなくても見られる）。
#![cfg(not(target_arch = "wasm32"))]

mod common;

use egui_kittest::kittest::{NodeT as _, Queryable as _};
use local_issues_view_app::{App, Lang, Status};
use local_issues_view_core::VERSION;

#[test]
fn 上の帯に題と版と_3_つの見方を出し_今あるのは結びの星図だけ() {
    for (lang, version, chart, soon, body) in [
        (
            Lang::Ja,
            format!("版 {VERSION}"),
            "結びの星図",
            ["先回りの板（準備中）", "結びの織物（準備中）"],
            "課題の画面（作りかけ）",
        ),
        (
            Lang::En,
            format!("Version {VERSION}"),
            "Star chart of links",
            ["Order board (coming soon)", "Weave of links (coming soon)"],
            "The issues screen (work in progress)",
        ),
    ] {
        let harness = common::harness(App::new(lang));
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
            }
        );
    }
}
