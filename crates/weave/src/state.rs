//! Issue link table の状態（[`Weave`]）。HTTP・URL・ブラウザには触れない（読みの頼みと答え・URL の替えは、外の `web.rs` がする）。
//!
//! - 課題と結びは `GET /api/board` から読み、60 秒ごとに読み直す（読み直している間と、読み直せなかった時も、前の答えを出す）。
//!   前の頼みの答えがまだ無くても頼み直し、遅れて届いた答えは捨てる（egui の画面と同じ）。
//! - URL の引数は egui の画面と同じ（[`Query`]）。使う人が替えた時は履歴に積み（[`Nav::Push`]）、選んだ課題が隠れていて画面が
//!   自ら済みや絞りを替えた時（開いた・戻る・進むの後）は、今の履歴を替える（[`Nav::Replace`]）。
use local_issues_view_core::board::Board;
use local_issues_view_core::problem::Problem;
use local_issues_view_core::query::{Only, Query};
use local_issues_view_core::text::Text;

use crate::loom::Loom;
use crate::words::Lang;

/// 読み直す間（ミリ秒）。
pub const REFRESH_MS: i32 = 60_000;
/// この見方の path。
pub const PATH: &str = "/weave";

/// 読めなかった訳。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// server に届かない。
    Unreachable,
    /// server が 2xx でない答えを返した。
    Answered { status: u16, body: Vec<u8> },
}

impl Failure {
    /// 画面に出す訳（誤りの答えの形 `{"message":…,"why":…}` から。形が違えば状態の数だけ）。
    pub fn why(&self) -> Text {
        match self {
            Self::Unreachable => Text::new("server-unreachable"),
            Self::Answered { status, body } => match serde_json::from_slice::<Problem>(body) {
                Ok(problem) => problem.why,
                Err(_) => Text::new("server-returned").with("status", *status),
            },
        }
    }
}

/// URL の替え方。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Nav {
    /// 今の URL を替え、履歴に 1 つ積む（使う人が替えた）。
    Push(String),
    /// 今の URL を替え、履歴は積まない（画面が自ら直した）。
    Replace(String),
}

/// 使う人のした事。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// 課題を選ぶ（糸の名・結び目・右の板の結び）。
    Pick(String),
    /// 選びを外す。
    Clear,
    /// 済みも出すか。
    Done(bool),
    /// 絞り。
    Only(Only),
}

/// 画面の今の状態（ブラウザでは `document.body` の `data-` の欄に書く。ブラウザの試験が読む）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// 今の言葉（`ja`・`en`）。
    pub lang: &'static str,
    /// `/api/board` の読み（`loading`・`ready`・`failed`）。
    pub board: &'static str,
    /// 出している課題の数（読めるまでは空。下も同じ）。
    pub issues: String,
    /// そのうち、上げた課題の数。
    pub raised: String,
    /// 選んだ課題の番号（無ければ空）。
    pub issue: String,
    /// 横の糸の並び（課題の番号を `,` でつなぐ）。
    pub rows: String,
    /// 縦の糸の並び（相手の Key を `,` でつなぐ）。
    pub columns: String,
    /// 結び目の数。
    pub knots: String,
    /// 右の弧の数。
    pub arcs: String,
}

/// Issue link table の全部。
#[derive(Clone, Debug)]
pub struct Weave {
    pub lang: Lang,
    pub query: Query,
    /// いちばん新しい読めた答え。
    board: Option<Board>,
    /// いちばん新しい読みに失敗した訳。
    failed: Option<Text>,
    /// 待っている頼みの番号。
    waiting: Option<u64>,
    next_id: u64,
    /// 選んだ課題が隠れていれば、見えるように済みと絞りを替える（開いた・戻る・進むの後に 1 度。課題が読めてから）。
    reveal: bool,
}

impl Weave {
    /// 言語 `lang` で、URL の引数 `search`（`?…`）の画面を開く。
    pub fn new(lang: Lang, search: &str) -> Self {
        Self {
            lang,
            query: Query::parse(search),
            board: None,
            failed: None,
            waiting: None,
            next_id: 0,
            reveal: true,
        }
    }

    /// 読む（読み直す）。頼みの番号を返す。待っていた頼みの答えは、もう使わない。
    pub fn fetch(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.waiting = Some(id);
        id
    }

    /// 答えを受ける。待っている頼みの番号でなければ、何もしない。課題が読めて、選んだ課題が隠れていれば、済みと絞りを替える
    /// （その URL を返す）。描き直す物が替わったかも返す。
    pub fn answered(&mut self, id: u64, answer: Result<Vec<u8>, Failure>) -> (bool, Option<Nav>) {
        if self.waiting != Some(id) {
            return (false, None);
        }
        self.waiting = None;
        let read = match answer {
            Ok(body) => {
                serde_json::from_slice::<Board>(&body).map_err(|_| Text::new("server-unreadable"))
            }
            Err(failure) => Err(failure.why()),
        };
        let changed = match read {
            Ok(board) => {
                // 読んだ時刻のほかが同じなら、描き直さない（選んだ字が外れないように）。
                let same = self
                    .board
                    .as_ref()
                    .is_some_and(|old| old.issues == board.issues && old.peers == board.peers);
                let changed = !same || self.failed.is_some();
                (self.board, self.failed) = (Some(board), None);
                changed
            }
            Err(why) => {
                let changed = self.failed.as_ref() != Some(&why);
                self.failed = Some(why);
                changed
            }
        };
        let nav = self.fix();
        (changed || nav.is_some(), nav)
    }

    /// URL の引数が替わった（戻る・進む）。
    pub fn moved(&mut self, search: &str) -> Option<Nav> {
        self.query = Query::parse(search);
        self.reveal = true;
        self.fix()
    }

    /// 使う人のした事。URL が替われば、履歴に積む URL を返す。
    pub fn act(&mut self, act: Act) -> Option<Nav> {
        let mut query = self.query.clone();
        match act {
            Act::Pick(key) => {
                query.issue = Some(key);
                if let Some(board) = &self.board {
                    query.reveal(board);
                }
            }
            Act::Clear => query.issue = None,
            Act::Done(done) => query.done = done,
            Act::Only(only) => query.only = only,
        }
        if query == self.query {
            return None;
        }
        self.query = query;
        Some(Nav::Push(self.query.url(PATH)))
    }

    /// 開いた・戻る・進むの後、課題が読めていれば 1 度だけ、選んだ課題を見えるようにする。
    fn fix(&mut self) -> Option<Nav> {
        let board = self.board.as_ref().filter(|_| self.reveal)?;
        self.reveal = false;
        self.query
            .reveal(board)
            .then(|| Nav::Replace(self.query.url(PATH)))
    }

    /// 読めた答え。
    pub fn board(&self) -> Option<&Board> {
        self.board.as_ref()
    }

    /// いちばん新しい読みに失敗した訳。
    pub fn failed(&self) -> Option<&Text> {
        self.failed.as_ref()
    }

    /// 今の並び（読めるまでは無い）。
    pub fn loom(&self) -> Option<Loom> {
        self.board
            .as_ref()
            .map(|board| Loom::new(board, &self.query))
    }

    /// 様子の名（`loading`・`ready`・`failed`）。
    fn state(&self) -> &'static str {
        if self.waiting.is_some() {
            "loading"
        } else if self.failed.is_some() {
            "failed"
        } else if self.board.is_some() {
            "ready"
        } else {
            "loading"
        }
    }

    /// 画面の今の状態。
    pub fn status(&self) -> Status {
        let mut status = Status {
            lang: self.lang.id(),
            board: self.state(),
            issue: self.query.issue.clone().unwrap_or_default(),
            ..Status::default()
        };
        if let (Some(board), Some(loom)) = (&self.board, self.loom()) {
            let raised = loom.rows.iter().filter(|row| row.raised).count();
            let rows: Vec<&str> = loom
                .rows
                .iter()
                .map(|row| board.issues[row.issue].key.as_str())
                .collect();
            let columns: Vec<&str> = loom
                .columns
                .iter()
                .map(|column| board.peers[column.peer].target.as_str())
                .collect();
            status.issues = loom.rows.len().to_string();
            status.raised = raised.to_string();
            status.rows = rows.join(",");
            status.columns = columns.join(",");
            status.knots = loom.knots.len().to_string();
            status.arcs = loom.arcs.len().to_string();
        }
        status
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loom::tests::board;

    fn answer() -> Result<Vec<u8>, Failure> {
        Ok(serde_json::to_vec(&board()).unwrap())
    }

    #[test]
    fn 読めると並びを出し_読み直しの失敗では前の答えを残し_古い頼みの答えは捨てる() {
        let mut weave = Weave::new(Lang::Ja, "");
        let first = weave.fetch();
        assert_eq!(weave.status().board, "loading");
        assert_eq!(weave.answered(first, answer()), (true, None));
        let status = weave.status();
        assert_eq!(status.board, "ready");
        assert_eq!(status.rows, "local-4,local-2,local-1,local-3");
        assert_eq!(status.columns, "EXAMPLE-2,t-ab12,EXAMPLE-1");
        assert_eq!(
            (
                status.issues.as_str(),
                status.raised.as_str(),
                status.knots.as_str()
            ),
            ("4", "1", "4")
        );
        assert_eq!(status.arcs, "3");
        // 同じ答えなら、描き直さない。
        let again = weave.fetch();
        assert_eq!(weave.answered(again, answer()), (false, None));
        let late = weave.fetch();
        let next = weave.fetch();
        // 前の頼みの答えが、遅れて届いた。
        assert_eq!(
            weave.answered(late, Err(Failure::Unreachable)),
            (false, None)
        );
        assert_eq!(weave.status().board, "loading");
        assert_eq!(
            weave.answered(next, Err(Failure::Unreachable)),
            (true, None)
        );
        assert_eq!(weave.status().board, "failed");
        assert!(weave.board().is_some());
        assert_eq!(weave.failed(), Some(&Text::new("server-unreachable")));
        let bad = weave.fetch();
        weave.answered(bad, Ok(b"{".to_vec()));
        assert_eq!(weave.failed(), Some(&Text::new("server-unreadable")));
    }

    #[test]
    fn 誤りの答えは_server_の訳を取り_形が違えば状態の数を出す() {
        let why = Text::new("upstream-failed")
            .with("service", "local-issues")
            .with("why", Text::new("upstream-slow"));
        let body = serde_json::to_vec(&Problem::new(why.clone())).unwrap();
        assert_eq!(Failure::Answered { status: 503, body }.why(), why);
        let other = Failure::Answered {
            status: 403,
            body: br#"{"message":"x"}"#.to_vec(),
        };
        assert_eq!(
            other.why(),
            Text::new("server-returned").with("status", 403_u16)
        );
    }

    #[test]
    fn 開いた_url_の課題が隠れていれば_読めた後に済みと絞りを替え_履歴は積まない() {
        let mut weave = Weave::new(Lang::Ja, "?issue=local-5&only=raised");
        let id = weave.fetch();
        assert_eq!(
            weave.answered(id, answer()),
            (
                true,
                Some(Nav::Replace("/weave?issue=local-5&done=1".into()))
            )
        );
        assert_eq!(weave.status().issues, "5");
        // 直すのは 1 度だけ（読み直しの後には、使う人の替えを戻さない）。
        weave.act(Act::Done(false));
        let id = weave.fetch();
        assert_eq!(weave.answered(id, answer()), (false, None));
        assert_eq!(weave.query.url(PATH), "/weave?issue=local-5");
        // 戻る・進むで来た URL も、同じく直す。
        assert_eq!(
            weave.moved("?issue=local-3&only=outside"),
            Some(Nav::Replace("/weave?issue=local-3".into()))
        );
        assert_eq!(weave.moved("?issue=local-3"), None);
    }

    #[test]
    fn 使う人の替えは履歴に積み_選んだ課題が隠れていれば一緒に見えるようにする() {
        let mut weave = Weave::new(Lang::En, "?only=waiting");
        let id = weave.fetch();
        weave.answered(id, answer());
        assert_eq!(weave.status().rows, "local-2,local-3");
        assert_eq!(weave.status().lang, "en");
        assert_eq!(
            weave.act(Act::Pick("local-4".into())),
            Some(Nav::Push("/weave?issue=local-4".into()))
        );
        assert_eq!(weave.status().issue, "local-4");
        assert_eq!(weave.act(Act::Pick("local-4".into())), None);
        assert_eq!(
            weave.act(Act::Done(true)),
            Some(Nav::Push("/weave?issue=local-4&done=1".into()))
        );
        assert_eq!(
            weave.act(Act::Only(Only::Outside)),
            Some(Nav::Push("/weave?issue=local-4&done=1&only=outside".into()))
        );
        assert_eq!(
            weave.act(Act::Clear),
            Some(Nav::Push("/weave?done=1&only=outside".into()))
        );
    }
}
