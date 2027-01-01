//! Issue link table の字（日本語と英語）。小さな表（[`WORDS`]）を鍵で引く。
//!
//! - 言語は、egui の画面と同じくブラウザの言葉で決める（[`Lang::from_browser`]。`ja` で始まれば日本語、ほかは英語）。
//! - 差し込みは、egui の画面の訳の file（`crates/app/locales/*/main.ftl`）と同じ書き方（`{ $名 }`）。同じ鍵の字は、
//!   その file と同じ字にする（試験が突き合わせる）。上の帯の見方の名・状態・結びの種類・server が答えに書く訳
//!   （`server-`・`upstream-`）は、みな同じ字になる。
//! - 引けない鍵は作りの誤り（試験と手元の debug の build で panic）。server が書いた訳（[`Text`]）の知らない鍵は、
//!   鍵と値をそのまま出す（開いたままの画面が、バージョンの新しい server の訳を受けることが在る）。
use local_issues_view_core::text::{Arg, Text};

/// 画面の言語。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Ja,
    En,
}

impl Lang {
    /// id（`ja`・`en`。`data-lang` と、HTML の `lang` に書く）。
    pub fn id(self) -> &'static str {
        match self {
            Self::Ja => "ja",
            Self::En => "en",
        }
    }

    /// ブラウザの言葉（`navigator.language`）: `ja` で始まれば日本語、ほかは英語。
    pub fn from_browser(tag: &str) -> Self {
        if tag.to_ascii_lowercase().starts_with("ja") {
            Self::Ja
        } else {
            Self::En
        }
    }
}

/// 鍵・日本語・英語。
pub const WORDS: &[(&str, &str, &str)] = &[
    // 上の帯（egui の画面と同じ字）
    ("version", "バージョン { $version }", "Version { $version }"),
    ("view-chart", "Issue links", "Issue links"),
    ("view-order", "Start order", "Start order"),
    ("view-weave", "Issue link table", "Issue link table"),
    ("show-done", "済みも出す", "Show done"),
    ("filter", "絞り", "Only"),
    ("filter-all", "すべて", "All"),
    ("filter-raised", "上げた", "Raised"),
    ("filter-waiting", "待ち", "Waiting"),
    ("filter-outside", "外の課題", "Linked outside"),
    ("filter-paired", "対", "Paired"),
    // 課題の読み
    (
        "chart-loading",
        "課題を読んでいます…",
        "Loading the issues…",
    ),
    ("chart-failed", "課題を読めません", "Cannot read the issues"),
    (
        "chart-stale",
        "読み直せません（{ $why }）。前に読めた物を出しています",
        "Cannot reload ({ $why }). Showing what was read before",
    ),
    ("chart-empty", "出す課題がありません", "No issues to show"),
    // 課題の状態
    ("status-todo", "未着手", "To do"),
    ("status-in-progress", "進行中", "In progress"),
    ("status-waiting", "待ち", "Waiting"),
    ("status-done", "済み", "Done"),
    // 結びの種類
    ("link-related", "関わる", "Related"),
    ("link-part-of", "分けた一部", "Part of"),
    ("link-blocked-by", "待たされる", "Blocked by"),
    // ローカルでない相手
    ("peer-jira", "Jira", "Jira"),
    ("peer-github", "GitHub", "GitHub"),
    ("peer-task", "t- の課題", "t- task"),
    ("peer-external", "ほかの外の課題", "Other external"),
    // 右の板（選んだ課題）
    ("raised-by", "上げた（{ $by }）", "Raised (by { $by })"),
    (
        "detail-words",
        "上げた言葉: { $words }",
        "Words: { $words }",
    ),
    (
        "detail-reason",
        "上げた訳: { $reason }",
        "Reason: { $reason }",
    ),
    (
        "wait-build",
        "build の待ち（{ $minutes } 分）",
        "Waiting for a build ({ $minutes } min)",
    ),
    (
        "wait-deploy",
        "置く・起こし直す待ち（{ $minutes } 分）",
        "Waiting for a deploy ({ $minutes } min)",
    ),
    (
        "wait-other",
        "待ち（{ $minutes } 分）",
        "Waiting ({ $minutes } min)",
    ),
    ("detail-links", "結び { $count } つ", "{ $count } links"),
    ("detail-no-links", "結びはありません", "No links"),
    (
        "detail-missing",
        "{ $key }（一覧に無い）",
        "{ $key } (not in the list)",
    ),
    (
        "detail-incoming",
        "結んでくる課題 { $count }",
        "Linked from { $count } issues",
    ),
    (
        "detail-pair",
        "対の外の課題（正本）",
        "Outside issue (the source)",
    ),
    (
        "detail-pair-state",
        "外の状態: { $state }",
        "State outside: { $state }",
    ),
    (
        "detail-pair-copied",
        "{ $length }前に写した",
        "Copied { $length } ago",
    ),
    (
        "detail-pair-lost",
        "外の課題を読めない",
        "Cannot read the outside issue",
    ),
    (
        "detail-pair-source",
        "対の状態は外の課題から（ここでは替えない）",
        "The state comes from the outside issue (not changed here)",
    ),
    ("detail-parent", "親", "Parent"),
    (
        "detail-parent-done",
        "親は済み。この課題は開いたまま",
        "The parent is done. This issue is still open",
    ),
    (
        "detail-children",
        "子 { $count } つのうち { $done } つ済み",
        "{ $done } of { $count } children done",
    ),
    (
        "detail-children-done",
        "子はみな済み。外の課題を替える時",
        "All children are done. Time to update the outside issue",
    ),
    // 長さ（写した時刻から今まで。Start order と同じ字）
    ("order-minutes", "{ $minutes } 分", "{ $minutes } min"),
    ("order-hours", "{ $hours } 時間", "{ $hours } h"),
    (
        "order-hours-minutes",
        "{ $hours } 時間 { $minutes } 分",
        "{ $hours } h { $minutes } min",
    ),
    ("detail-close", "選びを外す", "Clear selection"),
    (
        "read-only",
        "読むだけ。上げる・下げる・結ぶのは local-issues で",
        "Read only. Raise, lower and link in local-issues",
    ),
    // 右の板（まとめ）
    ("summary-issues", "課題 { $count } 個", "{ $count } issues"),
    (
        "summary-raised",
        "上げた課題 { $count } 個",
        "{ $count } raised issues",
    ),
    (
        "summary-no-raised",
        "上げた課題はありません",
        "No raised issues",
    ),
    // Issue link table だけの字
    (
        "weave-hint",
        "糸の名か結び目を押すと、ここに中身を出します",
        "Click a thread name or a knot to see it here",
    ),
    (
        "weave-column",
        "{ $target } に結ぶ課題 { $count }",
        "{ $count } issues linked to { $target }",
    ),
    (
        "weave-legend-thread",
        "横の糸 = ローカルの課題・縦の糸 = 外の課題と t- の課題",
        "Rows = local issues, columns = external issues and t- tasks",
    ),
    (
        "weave-legend-knot",
        "結び目 = 結び（色は種類）",
        "Knots = links (colour by kind)",
    ),
    (
        "weave-legend-arc",
        "右の弧 = ローカルの課題どうし",
        "Arcs on the right = between local issues",
    ),
    (
        "weave-legend-raised",
        "白く太い糸 = 上げた課題",
        "White thick threads = raised issues",
    ),
    (
        "weave-legend-waiting",
        "ゆっくり明滅する糸 = 待ち",
        "Slowly glowing threads = waiting",
    ),
    (
        "weave-legend-child",
        "字下げした名 = 子の課題",
        "Indented names = child issues",
    ),
    (
        "legend-warn",
        "橙の縁 = 外の課題を読めない対・親が済んで開いた子",
        "Orange edges = outside issue unreadable, or parent done and child open",
    ),
    // 並べる字の区切り
    ("list-separator", "・", ", "),
    // server を読めない
    (
        "server-unreachable",
        "server に届きません",
        "Cannot reach the server",
    ),
    (
        "server-returned",
        "server が { $status } を返しました",
        "The server returned { $status }",
    ),
    (
        "server-unreadable",
        "server の答えを読めません",
        "Cannot read the server's answer",
    ),
    // 呼ぶ先を読めない（server が答えに書く訳）
    (
        "upstream-slow",
        "時間内に答えがありません",
        "no answer in time",
    ),
    ("upstream-unreachable", "つながりません", "cannot connect"),
    (
        "upstream-unreadable",
        "答えを読めません",
        "unreadable answer",
    ),
    (
        "upstream-returned",
        "{ $status } が返りました",
        "returned { $status }",
    ),
    (
        "upstream-next-page",
        "続きを断られました（{ $detail }）",
        "refused the next page ({ $detail })",
    ),
    (
        "upstream-endless",
        "続きが終わりません（{ $pages } ページで止めました）",
        "the pages do not end (stopped at { $pages } pages)",
    ),
    (
        "upstream-failed",
        "{ $service } に聞けません（{ $why }）。少し待ってから読み直してください",
        "Cannot ask { $service } ({ $why }). Wait a little and reload",
    ),
];

/// 鍵 `key` の字の型（差し込む前）。無ければ `None`。
fn pattern(lang: Lang, key: &str) -> Option<&'static str> {
    WORDS
        .iter()
        .find(|(name, _, _)| *name == key)
        .map(|&(_, ja, en)| match lang {
            Lang::Ja => ja,
            Lang::En => en,
        })
}

/// 鍵 `key` の字（差し込みの無い字）。
pub fn t(lang: Lang, key: &str) -> String {
    t_with(lang, key, &[])
}

/// 鍵 `key` の字に、`args`（変数の名と値）を差し込んだ物。
pub fn t_with(lang: Lang, key: &str, args: &[(&str, &str)]) -> String {
    match pattern(lang, key) {
        Some(pattern) => fill(pattern, args),
        None => {
            debug_assert!(false, "{} に鍵が無い: {key}", lang.id());
            key.to_owned()
        }
    }
}

/// 型 `pattern` の `{ $名 }` を、`args` の値で埋める（無い名は、そのまま残す）。
fn fill(pattern: &str, args: &[(&str, &str)]) -> String {
    let mut out = pattern.to_owned();
    for (name, value) in args {
        out = out.replace(&format!("{{ ${name} }}"), value);
    }
    out
}

/// 長さの字（`20 分`・`2 時間`・`1 時間 30 分`。egui の画面の Start order と同じ）。
pub fn length(lang: Lang, minutes: u32) -> String {
    let (hours, rest) = (minutes / 60, minutes % 60);
    let (h, m) = (hours.to_string(), rest.to_string());
    if hours == 0 {
        t_with(lang, "order-minutes", &[("minutes", &minutes.to_string())])
    } else if rest == 0 {
        t_with(lang, "order-hours", &[("hours", &h)])
    } else {
        t_with(
            lang,
            "order-hours-minutes",
            &[("hours", &h), ("minutes", &m)],
        )
    }
}

/// server が書いた訳。
pub fn text(lang: Lang, text: &Text) -> String {
    match text {
        Text::Plain(text) => text.clone(),
        Text::Keyed { key, values } => match pattern(lang, key) {
            Some(pattern) => {
                let values: Vec<(&str, String)> = values
                    .iter()
                    .map(|(name, value)| (name.as_str(), arg(lang, value)))
                    .collect();
                let args: Vec<(&str, &str)> = values
                    .iter()
                    .map(|(name, value)| (*name, value.as_str()))
                    .collect();
                fill(pattern, &args)
            }
            None => text.to_string(),
        },
    }
}

fn arg(lang: Lang, value: &Arg) -> String {
    match value {
        Arg::Num(n) => n.to_string(),
        Arg::Str(text) => text.clone(),
        Arg::List { list } => list.join(&t(lang, "list-separator")),
        Arg::Text(inner) => text(lang, inner),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::*;

    /// egui の画面の訳の file の鍵と字（`鍵 = 字` の行だけ。字が Fluent の字の式（`{ "…" }`）の物は除く）。
    fn ftl(source: &str) -> BTreeMap<&str, &str> {
        source
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split_once(" = "))
            .filter(|(_, value)| !value.starts_with("{ \""))
            .collect()
    }

    #[test]
    fn 言葉はブラウザの言葉から決める() {
        assert_eq!(Lang::from_browser("ja-JP"), Lang::Ja);
        assert_eq!(Lang::from_browser("JA"), Lang::Ja);
        assert_eq!(Lang::from_browser("en-US"), Lang::En);
        assert_eq!(Lang::from_browser(""), Lang::En);
    }

    #[test]
    fn 鍵は重ならず_同じ鍵の字は_egui_の画面の訳の_file_と同じ() {
        let keys: BTreeSet<&str> = WORDS.iter().map(|(key, _, _)| *key).collect();
        assert_eq!(keys.len(), WORDS.len(), "重なる鍵が在る");
        for (lang, source) in [
            (Lang::Ja, include_str!("../../app/locales/ja/main.ftl")),
            (Lang::En, include_str!("../../app/locales/en/main.ftl")),
        ] {
            let app = ftl(source);
            for &(key, ja, en) in WORDS {
                assert!(!ja.is_empty() && !en.is_empty(), "{key}");
                let ours = if lang == Lang::Ja { ja } else { en };
                if let Some(theirs) = app.get(key) {
                    assert_eq!(ours, *theirs, "{}: {key}", lang.id());
                }
            }
            // server が答えに書く訳は、みな引ける。
            for key in app.keys() {
                if key.starts_with("server-") || key.starts_with("upstream-") {
                    assert!(keys.contains(key), "{key} が無い");
                }
            }
        }
    }

    #[test]
    fn 差し込みを埋め_server_の訳の中の訳と名の並びも組む() {
        assert_eq!(
            t_with(Lang::Ja, "version", &[("version", "1.2.3")]),
            "バージョン 1.2.3"
        );
        assert_eq!(t(Lang::En, "view-weave"), "Issue link table");
        let nested = Text::new("upstream-failed")
            .with("service", "local-issues")
            .with("why", Text::new("upstream-returned").with("status", 503));
        assert_eq!(
            text(Lang::Ja, &nested),
            "local-issues に聞けません（503 が返りました）。少し待ってから読み直してください"
        );
        assert!(text(Lang::En, &nested).starts_with("Cannot ask local-issues (returned 503)"));
        assert_eq!(length(Lang::Ja, 30), "30 分");
        assert_eq!(length(Lang::Ja, 180), "3 時間");
        assert_eq!(length(Lang::En, 90), "1 h 30 min");
        assert_eq!(
            t_with(
                Lang::Ja,
                "detail-children",
                &[("count", "2"), ("done", "1")]
            ),
            "子 2 つのうち 1 つ済み"
        );
        let listed = Text::new("upstream-next-page").with("detail", ["a", "b"]);
        assert_eq!(text(Lang::Ja, &listed), "続きを断られました（a・b）");
        assert_eq!(text(Lang::En, &listed), "refused the next page (a, b)");
        // 知らない鍵は鍵と値をそのまま、鍵の無い字はそのまま出す。
        let unknown = Text::new("upstream-new").with("status", 1);
        assert_eq!(text(Lang::Ja, &unknown), unknown.to_string());
        assert_eq!(text(Lang::Ja, &Text::plain("断った訳")), "断った訳");
    }
}
