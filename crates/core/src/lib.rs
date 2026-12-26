//! local-issues-view の芯: server と画面（`crates/app`）の両方が使う物。
//!
//! ここには、native でも WebAssembly でも build できる物だけを置く（HTTP・時計・file には触れない）。
//!
//! - [`NAME`]・[`VERSION`]: 製品の名と版。
//! - [`text`]: 画面に出す字（訳の鍵と値）。server が答えに書き、画面が選んだ言語で組む。

pub mod text;

/// 製品の名（画面の題・記録の行に出す字）。
pub const NAME: &str = "local-issues-view";

/// 版（workspace の `Cargo.toml` の `version`）。
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 名と版() {
        assert_eq!(NAME, "local-issues-view");
        // 版は `<数>.<数>.<数>` の形。
        let parts: Vec<&str> = VERSION.split('.').collect();
        assert_eq!(parts.len(), 3, "{VERSION}");
        assert!(
            parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit())),
            "{VERSION}"
        );
    }
}
