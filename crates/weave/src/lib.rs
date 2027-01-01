//! local-issues-view の Issue link table（案 3。`/weave`）。egui を使わない 2 つ目の wasm で、server が配る。
//!
//! 横の糸がローカルの課題（`/api/board` の並び。済みは既定で隠す）、縦の糸がローカルでない相手（外の課題と t- の課題）、
//! 交わる所の光る結び目が結び（色は結びの種類。Issue links の凡例と同じ意味）。ローカルの課題どうしの結びは、横の糸の右の端を
//! 括る弧。上げた課題は白く太い糸、待ちの課題の糸はゆっくり明滅する。地は紫の夜。
//!
//! - [`loom`]: 並べる計算（糸・結び目・弧の位置・押した所）。[`paint`]: GPU で描く物の一覧と色。
//! - [`state`]: 画面の状態（読みの頼みと答え・URL の引数・`data-` の欄）。[`words`]: 字（日本語と英語の小さな表）。
//! - wasm の時だけ: `web`（ブラウザの入口 `start`・fetch・出来事・履歴）・`page`（canvas の上の HTML の字）・`gl`（WebGL2）。
//!
//! 字（上の帯・糸の名・右の板）は HTML なので、選べて、ブラウザの検索で引ける。URL の引数は、ほかの 2 つの見方と同じ。
#[cfg(target_arch = "wasm32")]
mod gl;
pub mod loom;
#[cfg(target_arch = "wasm32")]
mod page;
pub mod paint;
pub mod state;
#[cfg(target_arch = "wasm32")]
mod web;
pub mod words;
