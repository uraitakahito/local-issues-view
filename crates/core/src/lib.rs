//! local-issues-view の芯: server と画面（egui の `crates/app` と、Issue link table の `crates/weave`）が使う物。
//!
//! ここには、native でも WebAssembly でも build できる物だけを置く（HTTP・時計・file には触れない。今の時刻は、呼ぶ側が渡す）。
//!
//! - [`NAME`]・[`VERSION`]: 製品の名とバージョン。
//! - [`text`]・[`problem`]: 画面に出す字（訳の鍵と値。server が答えに書き、画面が選んだ言語で組む）・誤りの答えの本文。
//! - [`board`]: `GET /api/board` の答え（課題と結び）と、local-issues の一覧からそれを組む計算。
//! - [`query`]: 画面の URL の引数（`issue=`・`done=1`・`only=`。3 つの見方が同じ名で使う）。

pub mod board;
pub mod problem;
pub mod query;
pub mod text;

/// 製品の名（画面の題・記録の行に出す字）。
pub const NAME: &str = "local-issues-view";

/// バージョン（workspace の `Cargo.toml` の `version`）。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 名とバージョン() {
        assert_eq!(NAME, "local-issues-view");
        // バージョンは `<数>.<数>.<数>` の形か、rc の `<数>.<数>.<数>-rc.<数>` の形（docs/src/release.md の「rc」）。
        let (core, rc) = match VERSION.split_once("-rc.") {
            Some((core, rc)) => (core, Some(rc)),
            None => (VERSION, None),
        };
        let number = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
        let parts: Vec<&str> = core.split('.').collect();
        assert_eq!(parts.len(), 3, "{VERSION}");
        assert!(parts.iter().all(|p| number(p)), "{VERSION}");
        assert!(rc.is_none_or(number), "{VERSION}");
    }
}
