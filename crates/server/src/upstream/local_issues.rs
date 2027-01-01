//! local-issues を呼ぶ所（決まりは [`super`]）。使うのは、課題の一覧（`ListIssues`）だけ。
use std::collections::HashSet;

use aws_smithy_types::error::metadata::ProvideErrorMetadata;
use local_issues_client::Client;
use local_issues_client::operation::list_issues::ListIssuesOutput;
use local_issues_client::types::{ExternalRef, IssueSummary, Link};
use local_issues_view_core::board::{
    Counterpart, ExternalCopy, LinkKind, Listed, ListedLink, Raised, Status, Wait, WaitKind,
};
use local_issues_view_core::text::Text;
use tokio::time::{Instant, timeout_at};

use super::{Failure, TIMEOUT, Upstream, ask, millis, slow};

/// ListIssues の 1 ページの数（local-issues の上限）と、引くページの上限（1 万の課題まで）。
const PAGE_SIZE: i32 = 100;
pub const MAX_PAGES: usize = 100;

const OPERATION: &str = "ListIssues";

impl Upstream<Client> {
    /// 課題のみな（一覧の並びのまま）。次のページの印をたどって、みな引く（[`MAX_PAGES`] ページまで）。
    ///
    /// 待つのは、全部のページで [`TIMEOUT`] まで。結ぶ数は課題のみなから数えるので、途中までの分は返さない
    /// （間に合わない・ページが終わらない・同じ印が 2 度返る時は、誤り）。
    pub async fn list_all(&self) -> Result<Vec<Listed>, Failure> {
        let deadline = Instant::now() + TIMEOUT;
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        let mut token = None;
        for asked in 1.. {
            let Ok(page) = timeout_at(deadline, self.page(token.take())).await else {
                self.log(OPERATION, "timeout");
                return Err(Failure(slow()));
            };
            let page = page?;
            for issue in page.issues {
                out.push(self.listed(issue)?);
            }
            let Some(next) = page.next_token else { break };
            if asked == MAX_PAGES {
                self.log(OPERATION, "too many pages");
                return Err(Failure(endless()));
            }
            if !seen.insert(next.clone()) {
                self.log(OPERATION, "next token repeated");
                return Err(Failure(endless()));
            }
            token = Some(next);
        }
        Ok(out)
    }

    /// ListIssues の 1 ページ。次のページの印（`token`）を断られたら、その訳の字を持たせる。
    async fn page(&self, token: Option<String>) -> Result<ListIssuesOutput, Failure> {
        let next = token.is_some();
        self.client
            .list_issues()
            .max_results(PAGE_SIZE)
            .set_next_token(token)
            .customize()
            .mutate_request(ask())
            .send()
            .await
            .map_err(|e| {
                let why = self.reason(&e);
                match e.as_service_error() {
                    Some(service) if next && service.is_validation_error() => {
                        let detail = service.message().unwrap_or_default().to_owned();
                        Failure(Text::new("upstream-next-page").with("detail", detail))
                    }
                    _ => Failure(why),
                }
            })
    }

    /// 生成した client の型を、芯の型に写す。生成した client は、答えに無い要る欄を空の字・1970-01-01・0 で埋めるので
    /// （`serde_util.rs` の `*_correct_errors`）、番号の形・状態と結びの種類の字・時刻（0 も）・待つ分（1〜1440）・
    /// 上げた人と言葉・写しの道具と URL・親の番号の形・対の Key を確かめ、合わなければ読めない答えとする。待ちの種類だけは、
    /// 知らない字も受ける（[`WaitKind::Other`]）。対・親・読めない印の欄は、local-issues 0.3.0 から（前のバージョンの答えには無く、
    /// 無ければ欄ごと無いとして読む）。
    fn listed(&self, issue: IssueSummary) -> Result<Listed, Failure> {
        let bad = || Failure(self.unreadable(OPERATION));
        if !local(&issue.key) {
            return Err(bad());
        }
        let parent = match issue.parent {
            Some(parent) if local(&parent) => Some(parent),
            Some(_) => return Err(bad()),
            None => None,
        };
        let counterpart = match issue.counterpart {
            Some(key) => Some(
                paired(
                    filled(key).ok_or_else(bad)?,
                    issue.counterpart_ref,
                    issue.counterpart_lost_at,
                )
                .ok_or_else(bad)?,
            ),
            None => None,
        };
        let raised = match issue.raised {
            Some(raise) => Some(Raised {
                at: time(&raise.at).ok_or_else(bad)?,
                by: filled(raise.by).ok_or_else(bad)?,
                words: filled(raise.words).ok_or_else(bad)?,
                reason: raise.reason,
            }),
            None => None,
        };
        let expected_wait = match issue.expected_wait {
            Some(wait) => Some(Wait {
                kind: WaitKind::parse(&wait.kind),
                minutes: u32::try_from(wait.minutes)
                    .ok()
                    .filter(|m| (1..=1440).contains(m))
                    .ok_or_else(bad)?,
            }),
            None => None,
        };
        let links = issue
            .links
            .into_iter()
            .map(|link| linked(link).ok_or_else(bad))
            .collect::<Result<_, _>>()?;
        Ok(Listed {
            status: Status::parse(&issue.status).ok_or_else(bad)?,
            created_at: time(&issue.created_at).ok_or_else(bad)?,
            key: issue.key,
            title: issue.title,
            raised,
            expected_wait,
            links,
            counterpart,
            parent,
        })
    }
}

/// ローカルの課題の番号の形（`local-<数>`）か。
fn local(key: &str) -> bool {
    key.strip_prefix("local-")
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// 対の外の課題（写しの道具か URL が空・写した時刻か読めない印の時刻が入らないか 0 なら `None`）。
fn paired(
    key: String,
    copy: Option<ExternalRef>,
    lost_at: Option<aws_smithy_types::DateTime>,
) -> Option<Counterpart> {
    let lost_at = match lost_at {
        Some(at) => Some(time(&at)?),
        None => None,
    };
    let mut pair = Counterpart {
        key,
        tool: None,
        url: None,
        state: None,
        copied_at: None,
        lost_at,
    };
    if let Some(copy) = copy {
        pair.tool = Some(filled(copy.tool)?);
        pair.url = Some(filled(copy.url)?);
        pair.state = Some(copy.state);
        pair.copied_at = Some(time(&copy.copied_at)?);
    }
    Some(pair)
}

/// 結び 1 つ（相手の Key が空・種類の字が違う・写しの道具か URL が空なら `None`）。
fn linked(link: Link) -> Option<ListedLink> {
    if link.target.is_empty() {
        return None;
    }
    let copy = match link.r#ref {
        Some(copy) => Some(ExternalCopy {
            tool: filled(copy.tool)?,
            url: filled(copy.url)?,
            title: copy.title,
            state: copy.state,
        }),
        None => None,
    };
    Some(ListedLink {
        kind: LinkKind::parse(&link.kind)?,
        copy,
        target: link.target,
    })
}

/// 時刻（ミリ秒）。生成した client が埋めた 1970-01-01（0）は、欄の無い答えとして読まない。
fn time(at: &aws_smithy_types::DateTime) -> Option<i64> {
    millis(at).filter(|&ms| ms != 0)
}

/// 空でない字（生成した client が埋めた空の字は、欄の無い答えとして読まない）。
fn filled(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

/// ページが終わらない（上限を超えた・同じ印が 2 度返った）訳。
fn endless() -> Text {
    Text::new("upstream-endless").with("pages", MAX_PAGES)
}
