//! local-issues-view の画面（egui）。WebAssembly にして、server が配る。
//!
//! HUMAN と AI だけが使うローカルの課題管理（local-issues）の課題と結びを見せる画面。見方は 3 つ（`/` の Issue links・
//! `/order` の Start order・`/weave` の Issue link table）。この crate が描くのは Issue links と Start order で、どちらも
//! `GET /api/board` を読んで描く。Issue link table は別の wasm（`crates/weave`）で、上の帯の名から page ごと移る（[`Effect::Open`]）。
//! - [`App`]: 画面の状態。HTTP を持たない（読みは [`Effect`] で頼み、答えを [`App::answered`] で受ける。ブラウザの言葉と
//!   URL の path と引数も外から渡す）。だから native の試験が、画面を見られる。
//! - [`chart`]: Issue links（並べる計算・光る物の一覧・描く所・GPU の描き手）。[`order`]: Start order（札と時の軸。egui の形だけで
//!   描く）。`detail`: 右の板（どちらの見方も使う）。
//! - [`theme`] は、色と、egui の見た目の決まり（暗い地だけ）。[`i18n`] は、字の言葉（日本語と英語。`locales/*/main.ftl`）。
//! - `web`（wasm の時だけ）: ブラウザの入口。JavaScript（`boot.js`）が呼ぶ `WebHandle`。
mod app;
pub mod chart;
mod detail;
pub mod i18n;
pub mod order;
mod remote;
pub mod theme;
#[cfg(target_arch = "wasm32")]
mod web;

pub use app::{App, Effect, REFRESH, Status};
// URL の引数は、Issue link table（`crates/weave`）も読むので、芯に置く。ここからも `query` の名で引ける。
pub use i18n::Lang;
pub use local_issues_view_core::query;
pub use remote::{Failure, Fetch};
