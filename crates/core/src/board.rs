//! `GET /api/board` の答え（[`Board`]）と、local-issues の一覧からそれを組む計算（[`Board::build`]）。
//!
//! - 課題の並びは、local-issues の一覧の並びのまま（上げた印のある課題が上げた時刻の新しい順に頭、その後に番号の順）。
//!   ここでも画面でも並べ替えない。
//! - 時刻は、みな UNIX のミリ秒（`i64`）。
//! - 結ぶ相手は、Key の形で 3 つに分ける（[`PeerKind::of`]）: ローカルの課題（`local-3`）・t- の課題（`t-ab12`）・外の課題
//!   （Jira の `ABC-12`、GitHub の `owner/repo#12` など、ほかの形のみな）。
//! - ローカルでない相手は、[`Board::peers`] に 1 度ずつ並べる（初めて出た順）。外の課題の写し（Key・URL・題・状態）は、
//!   どれかの課題の結びに在れば、初めの物を使う。
//!
//! HTTP・時計に触れない（今の時刻は、呼ぶ側が渡す）。
use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

/// 画面が読む道。
pub const API: &str = "/api/board";

/// `GET /api/board` の答え。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    /// server が読んだ時刻（ミリ秒）。
    pub as_of: i64,
    /// 課題のみな（済みも入れる。絞るのは画面）。並びは local-issues の一覧のまま。
    pub issues: Vec<BoardIssue>,
    /// ローカルでない結ぶ相手（初めて出た順に 1 度ずつ）。
    pub peers: Vec<Peer>,
}

/// 課題 1 つ。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardIssue {
    /// 番号（`local-12`。いつも小文字）。
    pub key: String,
    pub title: String,
    pub status: Status,
    /// 作った時刻（ミリ秒）。
    pub created_at: i64,
    /// 上げた印。無ければ欄ごと無い。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raised: Option<Raised>,
    /// 待ちの長さと種類。無ければ欄ごと無い。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_wait: Option<Wait>,
    /// この課題から相手への結び（local-issues の並びのまま。相手の Key の順）。
    pub links: Vec<BoardLink>,
    /// ほかのローカルの課題のうち、この課題に結んでいる物の数（1 つの課題からの結びは、種類が違っても 1 つに数える）。
    pub incoming: u32,
}

/// 課題の状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Todo,
    InProgress,
    Waiting,
    Done,
}

impl Status {
    /// local-issues の字（`todo`・`in_progress`・`waiting`・`done`）。ほかの字は `None`。
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "todo" => Some(Self::Todo),
            "in_progress" => Some(Self::InProgress),
            "waiting" => Some(Self::Waiting),
            "done" => Some(Self::Done),
            _ => None,
        }
    }
}

/// 上げた印（CEO が、先に始める物として指した）。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Raised {
    /// 上げた時刻（ミリ秒）。
    pub at: i64,
    /// 上げた人。
    pub by: String,
    /// CEO の言葉（そのまま）。
    pub words: String,
    /// 訳。無ければ欄ごと無い。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// 待ちの長さと種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Wait {
    pub kind: WaitKind,
    /// 待つ長さの見込み（分）。
    pub minutes: u32,
}

/// 待つ物。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WaitKind {
    /// compile・image の build。
    Build,
    /// 置く・起こし直す。
    Deploy,
    /// ほかの字（local-issues が種類を足した時）。画面は「待ち」とだけ出す。local-issues は種類を enum でなく字で持つので、
    /// 知らない字でも課題を落とさない（計画の「local-issues と揃える所」）。
    Other,
}

impl WaitKind {
    /// local-issues の字（`build`・`deploy`）。ほかの字は [`WaitKind::Other`]。
    pub fn parse(text: &str) -> Self {
        match text {
            "build" => Self::Build,
            "deploy" => Self::Deploy,
            _ => Self::Other,
        }
    }
}

/// 課題から相手への結び 1 つ。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardLink {
    /// 相手の Key。
    pub target: String,
    pub kind: LinkKind,
    /// 相手の種類（Key の形で決める）。
    pub peer: PeerKind,
}

/// 結びの種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkKind {
    /// 関わる。
    Related,
    /// 分けた一部。
    PartOf,
    /// 待たされる。
    BlockedBy,
}

impl LinkKind {
    /// local-issues の字（`related`・`part_of`・`blocked_by`）。ほかの字は `None`。
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "related" => Some(Self::Related),
            "part_of" => Some(Self::PartOf),
            "blocked_by" => Some(Self::BlockedBy),
            _ => None,
        }
    }
}

/// 結ぶ相手の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeerKind {
    /// ローカルの課題（`local-<数>`）。
    Local,
    /// t- の課題（`t-` と、小文字の英数字 4 つ）。
    Task,
    /// 外の課題（ほかの形のみな。Jira の `ABC-12`・GitHub の `owner/repo#12`）。
    External,
}

impl PeerKind {
    /// Key の形から、相手の種類を決める。local-issues は、ローカルの番号を小文字で返す。
    pub fn of(target: &str) -> Self {
        let digits = |rest: &str| {
            !rest.is_empty() && !rest.starts_with('0') && rest.bytes().all(|b| b.is_ascii_digit())
        };
        let task = |rest: &str| {
            rest.len() == 4
                && rest
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        };
        if target.strip_prefix("local-").is_some_and(digits) {
            Self::Local
        } else if target.strip_prefix("t-").is_some_and(task) {
            Self::Task
        } else {
            Self::External
        }
    }
}

/// ローカルでない結ぶ相手 1 つ。
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Peer {
    /// 相手の Key。
    pub target: String,
    /// `task` か `external`（`local` は入らない）。
    pub kind: PeerKind,
    /// 外の課題の写しの道具（`jira`・`github`）。写しが無ければ欄ごと無い（下の 3 つも同じ）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// 外の課題の URL。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// 外の課題の題（写した時の物）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// 外の道具の状態の字（そのまま）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// この相手に結んでいるローカルの課題の番号（課題の並びの順に 1 度ずつ）。
    pub from: Vec<String>,
}

/// 組む元: local-issues の一覧の課題 1 つ（server が、生成した client の型から写す）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listed {
    pub key: String,
    pub title: String,
    pub status: Status,
    pub created_at: i64,
    pub raised: Option<Raised>,
    pub expected_wait: Option<Wait>,
    pub links: Vec<ListedLink>,
}

/// 組む元の結び 1 つ。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedLink {
    pub target: String,
    pub kind: LinkKind,
    /// 外の課題の写し（在れば）。
    pub copy: Option<ExternalCopy>,
}

/// `http://`・`https://` で始まる URL か（2 つの画面が link にしてよい物。local-issues の定義は URL の形を決めていない）。
pub fn web_url(url: &str) -> bool {
    ["https://", "http://"].iter().any(|scheme| {
        url.len() > scheme.len()
            && url
                .get(..scheme.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    })
}

/// 外の課題の写し（Key は結びの相手と同じなので持たない。写した時刻は使わない）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternalCopy {
    pub tool: String,
    pub url: String,
    pub title: String,
    pub state: String,
}

impl Board {
    /// local-issues の一覧（並びのまま）から組む。`as_of` は、読んだ時刻（ミリ秒）。
    pub fn build(as_of: i64, listed: Vec<Listed>) -> Self {
        // 番号ごとの、結んでくるほかの課題。
        let mut incoming: HashMap<&str, HashSet<&str>> = HashMap::new();
        for issue in &listed {
            for link in &issue.links {
                if link.target != issue.key {
                    incoming
                        .entry(link.target.as_str())
                        .or_default()
                        .insert(issue.key.as_str());
                }
            }
        }
        let counts: HashMap<String, u32> = incoming
            .into_iter()
            .map(|(key, from)| {
                (
                    key.to_owned(),
                    u32::try_from(from.len()).unwrap_or(u32::MAX),
                )
            })
            .collect();

        let mut peers: Vec<Peer> = Vec::new();
        let mut at: HashMap<String, usize> = HashMap::new();
        let mut issues = Vec::with_capacity(listed.len());
        for issue in listed {
            let mut links = Vec::with_capacity(issue.links.len());
            for link in issue.links {
                let kind = PeerKind::of(&link.target);
                if kind != PeerKind::Local {
                    let n = *at.entry(link.target.clone()).or_insert_with(|| {
                        peers.push(Peer {
                            target: link.target.clone(),
                            kind,
                            tool: None,
                            url: None,
                            title: None,
                            state: None,
                            from: Vec::new(),
                        });
                        peers.len() - 1
                    });
                    let peer = &mut peers[n];
                    if !peer.from.contains(&issue.key) {
                        peer.from.push(issue.key.clone());
                    }
                    if let (None, Some(copy)) = (&peer.url, link.copy) {
                        peer.tool = Some(copy.tool);
                        // link にするのは web の URL だけ（`javascript:` などは字だけ出す）。
                        peer.url = Some(copy.url).filter(|url| web_url(url));
                        peer.title = Some(copy.title);
                        peer.state = Some(copy.state);
                    }
                }
                links.push(BoardLink {
                    target: link.target,
                    kind: link.kind,
                    peer: kind,
                });
            }
            issues.push(BoardIssue {
                incoming: counts.get(&issue.key).copied().unwrap_or(0),
                key: issue.key,
                title: issue.title,
                status: issue.status,
                created_at: issue.created_at,
                raised: issue.raised,
                expected_wait: issue.expected_wait,
                links,
            });
        }
        Self {
            as_of,
            issues,
            peers,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link(target: &str, kind: LinkKind) -> ListedLink {
        ListedLink {
            target: target.to_owned(),
            kind,
            copy: None,
        }
    }

    fn copied(target: &str, title: &str) -> ListedLink {
        ListedLink {
            copy: Some(ExternalCopy {
                tool: "jira".to_owned(),
                url: format!("https://example.atlassian.net/browse/{target}"),
                title: title.to_owned(),
                state: "To Do".to_owned(),
            }),
            ..link(target, LinkKind::Related)
        }
    }

    fn issue(key: &str, links: Vec<ListedLink>) -> Listed {
        Listed {
            key: key.to_owned(),
            title: format!("見本の課題 {key}"),
            status: Status::Todo,
            created_at: 1_000,
            raised: None,
            expected_wait: None,
            links,
        }
    }

    #[test]
    fn 相手の種類は_key_の形で決める() {
        for (target, kind) in [
            ("local-1", PeerKind::Local),
            ("local-120", PeerKind::Local),
            ("t-ab12", PeerKind::Task),
            ("t-0000", PeerKind::Task),
            ("EXAMPLE-1", PeerKind::External),
            ("example/repo#2", PeerKind::External),
            // 形の少し違う物は、外の課題。
            ("local-0", PeerKind::External),
            ("local-01", PeerKind::External),
            ("local-", PeerKind::External),
            ("LOCAL-1", PeerKind::External),
            ("t-abc", PeerKind::External),
            ("t-abcde", PeerKind::External),
            ("t-AB12", PeerKind::External),
            ("T-ab12", PeerKind::External),
        ] {
            assert_eq!(PeerKind::of(target), kind, "{target}");
        }
    }

    #[test]
    fn 結んでくる数は_ほかの課題ごとに_1_つ() {
        let board = Board::build(
            0,
            vec![
                issue(
                    "local-1",
                    vec![
                        link("local-2", LinkKind::Related),
                        // 自分への結びは数えない。
                        link("local-1", LinkKind::Related),
                    ],
                ),
                issue(
                    "local-2",
                    vec![
                        link("local-3", LinkKind::BlockedBy),
                        link("t-ab12", LinkKind::Related),
                    ],
                ),
                issue("local-3", vec![link("local-1", LinkKind::PartOf)]),
                // local-4 から local-3 へ、種類の違う結びが 2 つ: 1 つに数える。
                issue(
                    "local-4",
                    vec![
                        link("local-3", LinkKind::Related),
                        link("local-3", LinkKind::BlockedBy),
                    ],
                ),
            ],
        );
        let counts: Vec<(&str, u32)> = board
            .issues
            .iter()
            .map(|i| (i.key.as_str(), i.incoming))
            .collect();
        assert_eq!(
            counts,
            [
                ("local-1", 1),
                ("local-2", 1),
                ("local-3", 2),
                ("local-4", 0)
            ]
        );
        let peers: Vec<PeerKind> = board.issues[1].links.iter().map(|l| l.peer).collect();
        assert_eq!(peers, [PeerKind::Local, PeerKind::Task]);
    }

    #[test]
    fn ローカルでない相手は_初めて出た順に_1_度ずつ_写しはどれかの結びから() {
        let board = Board::build(
            0,
            vec![
                issue(
                    "local-5",
                    vec![
                        link("EXAMPLE-2", LinkKind::Related),
                        link("local-6", LinkKind::Related),
                        link("t-ab12", LinkKind::BlockedBy),
                    ],
                ),
                issue(
                    "local-6",
                    vec![
                        copied("EXAMPLE-2", "見本の外の課題 2"),
                        link("example/repo#1", LinkKind::PartOf),
                    ],
                ),
                issue("local-7", vec![copied("EXAMPLE-2", "後の写し")]),
            ],
        );
        let order: Vec<(&str, PeerKind, Vec<&str>)> = board
            .peers
            .iter()
            .map(|p| {
                (
                    p.target.as_str(),
                    p.kind,
                    p.from.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        assert_eq!(
            order,
            [
                (
                    "EXAMPLE-2",
                    PeerKind::External,
                    vec!["local-5", "local-6", "local-7"]
                ),
                ("t-ab12", PeerKind::Task, vec!["local-5"]),
                ("example/repo#1", PeerKind::External, vec!["local-6"]),
            ]
        );
        let example = &board.peers[0];
        assert_eq!(example.tool.as_deref(), Some("jira"));
        assert_eq!(example.title.as_deref(), Some("見本の外の課題 2"));
        assert_eq!(
            example.url.as_deref(),
            Some("https://example.atlassian.net/browse/EXAMPLE-2")
        );
        assert_eq!(board.peers[1].url, None);
    }

    #[test]
    fn 課題の並びは_一覧のまま() {
        let keys = ["local-9", "local-2", "local-10", "local-1"];
        let board = Board::build(7, keys.iter().map(|k| issue(k, vec![])).collect());
        let got: Vec<&str> = board.issues.iter().map(|i| i.key.as_str()).collect();
        assert_eq!(got, keys);
        assert_eq!(board.as_of, 7);
    }

    #[test]
    fn 上げた印と待ちの無い課題は_欄ごと書かない() {
        let mut raised = issue("local-2", vec![]);
        raised.raised = Some(Raised {
            at: 2_000,
            by: "ceo".to_owned(),
            words: "見本の言葉".to_owned(),
            reason: None,
        });
        raised.expected_wait = Some(Wait {
            kind: WaitKind::Build,
            minutes: 15,
        });
        raised.status = Status::InProgress;
        let board = Board::build(0, vec![raised, issue("local-1", vec![])]);
        let json = serde_json::to_value(&board).unwrap();
        let plain = json["issues"][1].as_object().unwrap();
        assert!(!plain.contains_key("raised"));
        assert!(!plain.contains_key("expectedWait"));
        assert_eq!(json["issues"][1]["links"], serde_json::json!([]));
        assert_eq!(json["issues"][0]["status"], "in_progress");
        assert_eq!(
            json["issues"][0]["raised"],
            serde_json::json!({"at": 2000, "by": "ceo", "words": "見本の言葉"})
        );
        assert_eq!(
            json["issues"][0]["expectedWait"],
            serde_json::json!({"kind": "build", "minutes": 15})
        );
        let back: Board = serde_json::from_value(json).unwrap();
        assert_eq!(back, board);
    }

    #[test]
    fn 字の種類は_決まった物だけを読む() {
        assert_eq!(Status::parse("in_progress"), Some(Status::InProgress));
        assert_eq!(Status::parse("closed"), None);
        assert_eq!(LinkKind::parse("blocked_by"), Some(LinkKind::BlockedBy));
        assert_eq!(LinkKind::parse("blocks"), None);
        assert_eq!(WaitKind::parse("deploy"), WaitKind::Deploy);
        assert_eq!(WaitKind::parse("review"), WaitKind::Other);
    }

    #[test]
    fn 写しの_url_は_web_の物だけを_link_にする() {
        for (url, web) in [
            ("https://example.atlassian.net/browse/EXAMPLE-1", true),
            ("HTTP://example.com/1", true),
            ("javascript:alert(1)", false),
            ("data:text/html,x", false),
            ("//example.com/1", false),
            ("https://", false),
            ("", false),
        ] {
            assert_eq!(web_url(url), web, "{url}");
        }
        let mut bad = copied("EXAMPLE-1", "見本の外の課題");
        if let Some(copy) = bad.copy.as_mut() {
            copy.url = "javascript:alert(1)".to_owned();
        }
        let board = Board::build(0, vec![issue("local-1", vec![bad])]);
        let peer = &board.peers[0];
        assert_eq!(peer.url, None);
        // 題と状態は、字として出す。
        assert_eq!(peer.title.as_deref(), Some("見本の外の課題"));
    }
}
