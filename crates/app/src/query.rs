//! 画面の URL の引数（3 つの見方が同じ名で使う）。
//!
//! - `issue`: 選んだ課題の番号（`local-12`）。`local-<数>` の形でなければ、無いのと同じ。
//! - `done`: `1` なら、済みの課題も出す。
//!
//! ほかの引数は読まず、URL を組み直す時に落とす。
use local_issues_view_core::board::PeerKind;

/// URL の引数。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Query {
    pub issue: Option<String>,
    pub done: bool,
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
                _ => {}
            }
        }
        query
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
        let query = Query::parse("?issue=local-2&done=1&x=y");
        assert_eq!(
            query,
            Query {
                issue: Some("local-2".into()),
                done: true
            }
        );
        assert_eq!(query.url("/"), "/?issue=local-2&done=1");
        assert_eq!(Query::parse(""), Query::default());
        assert_eq!(Query::default().url("/"), "/");
        // 形の違う番号と、1 でない done は、無いのと同じ。
        assert_eq!(Query::parse("issue=EXAMPLE-1&done=yes"), Query::default());
        assert_eq!(Query::parse("issue=local-01"), Query::default());
    }
}
