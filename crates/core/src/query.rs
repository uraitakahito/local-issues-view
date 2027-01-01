//! 画面の URL の引数（3 つの見方が同じ名で使う。egui の画面 `crates/app` と、Issue link table `crates/weave` の両方が読む）。
//!
//! - `issue`: 選んだ課題の番号（`local-12`）。`local-<数>` の形でなければ、無いのと同じ。
//! - `done`: `1` なら、済みの課題も出す。
//! - `only`: 絞り（`raised`・`waiting`・`outside`・`paired`。無ければ、すべて）。[`Only`]。
//!
//! ほかの引数と、知らない値は読まず、URL を組み直す時に落とす。
use crate::board::{Board, BoardIssue, PeerKind, Status};

/// URL の引数。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub issue: Option<String>,
    pub done: bool,
    pub only: Only,
}

/// 絞り（1 つだけ選ぶ）。済みを出すかは、別に決める（[`Query::done`]）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Only {
    /// すべて。
    #[default]
    All,
    /// 上げた印のある課題。
    Raised,
    /// 待ちの課題（状態が待ちか、待ちの長さと種類が在る）。
    Waiting,
    /// ローカルでない相手（外の課題か t- の課題）に結んでいる課題。
    Outside,
    /// 対の課題（Jira・GitHub の共有の課題と対の課題）。
    Paired,
}

impl Only {
    /// 並べる順。
    pub const ALL: [Self; 5] = [
        Self::All,
        Self::Raised,
        Self::Waiting,
        Self::Outside,
        Self::Paired,
    ];

    /// URL の値（すべては、引数ごと無い）。
    pub fn id(self) -> Option<&'static str> {
        match self {
            Self::All => None,
            Self::Raised => Some("raised"),
            Self::Waiting => Some("waiting"),
            Self::Outside => Some("outside"),
            Self::Paired => Some("paired"),
        }
    }

    /// `issue` を出すか。
    pub fn keeps(self, issue: &BoardIssue) -> bool {
        match self {
            Self::All => true,
            Self::Raised => issue.raised.is_some(),
            Self::Waiting => issue.status == Status::Waiting || issue.expected_wait.is_some(),
            Self::Outside => issue.links.iter().any(|link| link.peer != PeerKind::Local),
            Self::Paired => issue.counterpart.is_some(),
        }
    }
}

impl Query {
    /// `location.search`（`?…`。頭の `?` は無くてもよい）を読む。同じ名が 2 度在れば、後の物。
    pub fn parse(search: &str) -> Self {
        let mut query = Self::default();
        for pair in search.trim_start_matches('?').split('&') {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            match name {
                "issue" => {
                    query.issue =
                        (PeerKind::of(value) == PeerKind::Local).then(|| value.to_owned());
                }
                "done" => query.done = value == "1",
                "only" => {
                    query.only = Only::ALL
                        .into_iter()
                        .find(|only| only.id() == Some(value))
                        .unwrap_or_default();
                }
                _ => {}
            }
        }
        query
    }

    /// `issue` を出すか（済みは `done` の時だけ、絞りから外れた課題は出さない）。
    pub fn shows(&self, issue: &BoardIssue) -> bool {
        (self.done || issue.status != Status::Done) && self.only.keeps(issue)
    }

    /// 選んだ課題が隠れていれば、見えるようにする: 済みなら済みも出し、絞りから外れていれば絞りを外す（すべて）。
    /// 選んだ課題が `board` に無ければ、何もしない。替えたら `true`。
    pub fn reveal(&mut self, board: &Board) -> bool {
        let Some(issue) = self
            .issue
            .as_ref()
            .and_then(|key| board.issues.iter().find(|issue| &issue.key == key))
        else {
            return false;
        };
        let before = self.clone();
        if issue.status == Status::Done {
            self.done = true;
        }
        if !self.only.keeps(issue) {
            self.only = Only::All;
        }
        *self != before
    }

    /// 見方の path（`/`）に、引数を付けた URL。引数が無ければ path だけ。
    pub fn url(&self, path: &str) -> String {
        let mut pairs = Vec::new();
        if let Some(issue) = &self.issue {
            pairs.push(format!("issue={issue}"));
        }
        if self.done {
            pairs.push("done=1".to_owned());
        }
        if let Some(only) = self.only.id() {
            pairs.push(format!("only={only}"));
        }
        if pairs.is_empty() {
            path.to_owned()
        } else {
            format!("{path}?{}", pairs.join("&"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 選んだ課題と済みを読み_組み直す() {
        let query = Query::parse("?issue=local-2&done=1&x=y&only=waiting");
        assert_eq!(
            query,
            Query {
                issue: Some("local-2".into()),
                done: true,
                only: Only::Waiting,
            }
        );
        assert_eq!(query.url("/"), "/?issue=local-2&done=1&only=waiting");
        for only in Only::ALL {
            let query = Query {
                only,
                ..Query::default()
            };
            assert_eq!(Query::parse(&query.url("/")[1..]), query);
        }
        assert_eq!(Query::parse("only=all").only, Only::All);
        assert_eq!(Query::parse(""), Query::default());
        assert_eq!(Query::default().url("/"), "/");
        // 形の違う番号と、1 でない done は、無いのと同じ。
        assert_eq!(Query::parse("issue=EXAMPLE-1&done=yes"), Query::default());
        assert_eq!(Query::parse("issue=local-01"), Query::default());
    }

    #[test]
    fn 選んだ課題が隠れていれば_済みと絞りを替えて見えるようにする() {
        use crate::board::{BoardLink, Counterpart, LinkKind};
        let issue = |n: u32, status: Status, external: bool| BoardIssue {
            key: format!("local-{n}"),
            title: String::new(),
            status,
            created_at: 1,
            raised: None,
            expected_wait: None,
            links: external
                .then(|| BoardLink {
                    target: "EXAMPLE-1".into(),
                    kind: LinkKind::Related,
                    peer: PeerKind::External,
                })
                .into_iter()
                .collect(),
            incoming: 0,
            counterpart: None,
            parent: None,
            children: 0,
            children_done: 0,
        };
        let mut paired = issue(3, Status::Todo, false);
        paired.counterpart = Some(Counterpart {
            key: "EXAMPLE-2".into(),
            tool: None,
            url: None,
            state: None,
            copied_at: None,
            lost_at: None,
        });
        let board = Board {
            as_of: 1,
            issues: vec![
                issue(1, Status::Done, true),
                issue(2, Status::Todo, false),
                paired,
            ],
            peers: Vec::new(),
        };
        let mut query = Query::parse("issue=local-1&only=raised");
        assert!(query.reveal(&board));
        assert_eq!(query.url("/"), "/?issue=local-1&done=1");
        // 見えていれば、替えない。
        let mut query = Query::parse("issue=local-1&done=1&only=outside");
        assert!(!query.reveal(&board));
        // 選んでいない・一覧に無い課題は、替えない。
        let mut query = Query::parse("only=waiting");
        assert!(!query.reveal(&board));
        let mut query = Query::parse("issue=local-9&only=waiting");
        assert!(!query.reveal(&board));
        let mut query = Query::parse("issue=local-2&only=outside");
        assert!(query.reveal(&board));
        assert_eq!(query.only, Only::All);
        // 対の絞り: 対の課題だけを出し、対でない課題を選べば絞りを外す。
        let paired = Query::parse("only=paired");
        assert_eq!(paired.only, Only::Paired);
        let shown: Vec<&str> = board
            .issues
            .iter()
            .filter(|issue| paired.shows(issue))
            .map(|issue| issue.key.as_str())
            .collect();
        assert_eq!(shown, ["local-3"]);
        let mut query = Query::parse("issue=local-3&only=paired");
        assert!(!query.reveal(&board));
        let mut query = Query::parse("issue=local-2&only=paired");
        assert!(query.reveal(&board));
        assert_eq!(query.url("/"), "/?issue=local-2");
    }
}
