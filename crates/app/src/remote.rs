//! server から読む課題と結び（`GET /api/board`）の、頼みと答え。誤りの答えは、画面が読む道の形 `{"message":…,"why":…}`
//! から訳を取る（アクセス制御の層が断った答えのように形が違えば、状態の数だけを出す）。画面は HTTP を持たず、頼みを出して、
//! 答えを渡される。
use local_issues_view_core::board::{API, Board};
use local_issues_view_core::problem::Problem;
use local_issues_view_core::text::Text;

/// 読みの頼み。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetch {
    /// 答えを渡す時に添える番号。
    pub id: u64,
    /// 読む path（`/api/board`）。
    pub url: String,
}

/// 読めなかった訳。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// server に届かない。
    Unreachable,
    /// server が 2xx でない答えを返した。
    Answered { status: u16, body: Vec<u8> },
}

impl Failure {
    /// 画面に出す訳。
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

/// 課題と結びの読み。
#[derive(Clone, Debug, Default)]
pub struct Remote {
    /// 待っている頼みの番号。
    waiting: Option<u64>,
    /// いちばん新しい読めた答え。読み直している間も、読み直しに失敗しても、残す。
    data: Option<Board>,
    /// いちばん新しい読みに失敗した訳。
    failed: Option<Text>,
}

impl Remote {
    /// 読む（読み直す）。待っていた頼みの答えは、もう使わない。
    pub fn fetch(&mut self, id: u64) -> Fetch {
        self.waiting = Some(id);
        Fetch {
            id,
            url: API.to_owned(),
        }
    }

    /// 答えを待っているか。
    pub fn waiting(&self) -> bool {
        self.waiting.is_some()
    }

    /// 答えを受ける。待っている頼みの番号でなければ、何もしない。
    pub fn answered(&mut self, id: u64, answer: &Result<Vec<u8>, Failure>) {
        if self.waiting != Some(id) {
            return;
        }
        self.waiting = None;
        let read = match answer {
            Ok(body) => serde_json::from_slice(body).map_err(|_| Text::new("server-unreadable")),
            Err(failure) => Err(failure.why()),
        };
        match read {
            Ok(data) => (self.data, self.failed) = (Some(data), None),
            Err(why) => self.failed = Some(why),
        }
    }

    /// 読めた答え。
    pub fn data(&self) -> Option<&Board> {
        self.data.as_ref()
    }

    /// いちばん新しい読みに失敗した訳。
    pub fn failed(&self) -> Option<&Text> {
        self.failed.as_ref()
    }

    /// 様子の名（`loading`・`ready`・`failed`。まだ頼んでいなければ空）。読み直している間は `loading`。
    pub fn state(&self) -> &'static str {
        match self {
            Self {
                waiting: Some(_), ..
            } => "loading",
            Self {
                failed: Some(_), ..
            } => "failed",
            Self { data: Some(_), .. } => "ready",
            _ => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: &[u8] = br#"{"asOf":1,"issues":[],"peers":[]}"#;

    #[test]
    fn 読み直しの間も_失敗しても_前の答えを残し_古い頼みの答えは捨てる() {
        let mut remote = Remote::default();
        assert_eq!(remote.state(), "");
        let first = remote.fetch(1);
        assert_eq!(first.url, "/api/board");
        remote.answered(1, &Ok(EMPTY.to_vec()));
        assert_eq!(remote.state(), "ready");
        remote.fetch(2);
        assert_eq!(remote.state(), "loading");
        assert!(remote.data().is_some());
        // 前の頼みの答えが、遅れて届いた。
        remote.answered(1, &Err(Failure::Unreachable));
        assert_eq!(remote.state(), "loading");
        remote.answered(2, &Err(Failure::Unreachable));
        assert_eq!(remote.state(), "failed");
        assert!(remote.data().is_some());
        assert_eq!(remote.failed(), Some(&Text::new("server-unreachable")));
        remote.fetch(3);
        remote.answered(3, &Ok(b"{".to_vec()));
        assert_eq!(remote.failed(), Some(&Text::new("server-unreadable")));
        remote.fetch(4);
        remote.answered(4, &Ok(EMPTY.to_vec()));
        assert_eq!((remote.state(), remote.failed()), ("ready", None));
    }

    #[test]
    fn 誤りの答えは_server_の訳を取り_形が違えば状態の数を出す() {
        let why = Text::new("upstream-failed")
            .with("service", "local-issues")
            .with("why", Text::new("upstream-slow"));
        let body = serde_json::to_vec(&Problem::new(why.clone())).unwrap();
        let failure = Failure::Answered { status: 503, body };
        assert_eq!(failure.why(), why);
        let other = Failure::Answered {
            status: 403,
            body: br#"{"message":"x","code":"errors.host","values":{}}"#.to_vec(),
        };
        assert_eq!(
            other.why(),
            Text::new("server-returned").with("status", 403_u16)
        );
    }
}
