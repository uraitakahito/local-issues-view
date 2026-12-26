//! `GET /api/board`: 課題と結び。local-issues の課題の一覧をみな引き、芯の計算（[`Board::build`]）で画面の形にして返す。
//!
//! - 引数は無い（済みの課題も返し、絞るのは画面）。URL の引数は読まない。
//! - 課題の並びは、local-issues の一覧の並びのまま。
//! - 引けなければ、誤りの答え（503 `Unavailable`。[`crate::errors::Refusal`]）。答えは控えない（聞かれるたびに聞き直す）。
use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use local_issues_view_core::board::Board;

use crate::errors::Refusal;
use crate::upstream::Upstreams;

pub async fn board(State(upstreams): State<Arc<Upstreams>>) -> Result<Json<Board>, Refusal> {
    let local_issues = &upstreams.local_issues;
    let listed = local_issues
        .list_all()
        .await
        .map_err(|e| e.refusal(local_issues.name))?;
    // 読み終えた時刻。i64 のミリ秒に入らない時刻は来ない（西暦 2 億年を超えない）。
    let now = time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000;
    let as_of = i64::try_from(now).unwrap_or(i64::MAX);
    Ok(Json(Board::build(as_of, listed)))
}
