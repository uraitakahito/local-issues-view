//! canvas の上に置く HTML（wasm の時だけ）: 上の帯・横の糸の名・縦の糸の名と数・右の板・下の凡例・読みの字。
//! 字はみな HTML の字（`textContent`。HTML として読ませない）なので、選べて、ブラウザの検索で引ける。
//! 置き場所は `loom.rs` の数（CSS の px）。style は `weave.css` に書き、ここは位置（`top`・`left`）と色だけを CSSOM で置く。
//! 押した時の動き（`data-pick`・`data-only`・`data-act`）は `web.rs` が、`document` で 1 度だけ聞く。
use local_issues_view_core::board::{
    Board, BoardIssue, Counterpart, LinkKind, PeerKind, Status, WaitKind,
};
use local_issues_view_core::query::{Only, Query};
use local_issues_view_core::{NAME, VERSION};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, HtmlElement, HtmlInputElement};

use crate::loom::{FOOT, HEAD, Loom, ROW};
use crate::paint::{css, link_color, peer_color, status_color, tool_color};
use crate::state::{PATH, Weave};
use crate::words::{Lang, length, t, t_with, text};

/// 子の名の字下げ（CSS の px。1 段ごと）と、段の上限（egui の画面の Start order と同じ）。
const INDENT: f32 = 20.0;
const MAX_DEPTH: usize = 4;
/// 横の糸の名の左の空き（`weave.css` の `.row` の `padding-left` と同じ）。
const ROW_PAD: f32 = 14.0;

/// Issue links と Start order の path（egui の画面。上の帯の link）。
const OTHERS: [(&str, &str); 2] = [("/", "view-chart"), ("/order", "view-order")];

/// 字を置く要素（`weave.html` に在る物）。
pub struct Page {
    doc: Document,
    band: Element,
    cloth: HtmlElement,
    rows: Element,
    columns: Element,
    counts: Element,
    note: Element,
    detail: Element,
    legend: Element,
}

impl Page {
    /// `weave.html` の要素を引く。
    pub fn find(doc: Document) -> Result<Self, JsValue> {
        let get = |id: &str| {
            doc.get_element_by_id(id)
                .ok_or_else(|| JsValue::from_str(&format!("#{id} が無い")))
        };
        Ok(Self {
            band: get("band")?,
            cloth: get("cloth")?.dyn_into()?,
            rows: get("rows")?,
            columns: get("columns")?,
            counts: get("counts")?,
            note: get("note")?,
            detail: get("detail")?,
            legend: get("legend")?,
            doc,
        })
    }

    fn make(&self, tag: &str, class: &str, words: &str) -> Result<Element, JsValue> {
        let element = self.doc.create_element(tag)?;
        if !class.is_empty() {
            element.set_class_name(class);
        }
        if !words.is_empty() {
            element.set_text_content(Some(words));
        }
        Ok(element)
    }

    /// `parent` の下に足す。
    fn add(
        &self,
        parent: &Element,
        tag: &str,
        class: &str,
        words: &str,
    ) -> Result<Element, JsValue> {
        let element = self.make(tag, class, words)?;
        parent.append_child(&element)?;
        Ok(element)
    }

    /// みな描き直す（上の帯・糸の名・右の板・凡例・読みの字）。
    pub fn render(&self, weave: &Weave, loom: Option<&Loom>) -> Result<(), JsValue> {
        // 描き直すと要素が作り直されるので、focus を持っていた要素の印を覚え、後で同じ印の要素へ戻す（キーボードで続けて選べる）。
        let focused = self.focused();
        self.draw(weave, loom)?;
        if let Some(selector) = focused
            && let Some(element) = self.doc.query_selector(&selector)?
            && let Ok(element) = element.dyn_into::<HtmlElement>()
        {
            element.focus()?;
        }
        Ok(())
    }

    /// focus を持つ要素を、描き直した後に引ける selector（糸の名・相手の link・絞り・「済みも出す」の箱）。
    fn focused(&self) -> Option<String> {
        let element = self.doc.active_element()?;
        if element.id() == "done" {
            return Some("#done".to_owned());
        }
        let tag = element.tag_name().to_ascii_lowercase();
        ["data-pick", "data-only"].into_iter().find_map(|name| {
            let value = element.get_attribute(name)?;
            let value = value.replace('\\', "\\\\").replace('"', "\\\"");
            Some(format!("{tag}[{name}=\"{value}\"]"))
        })
    }

    fn draw(&self, weave: &Weave, loom: Option<&Loom>) -> Result<(), JsValue> {
        let lang = weave.lang;
        if let Some(root) = self.doc.document_element() {
            root.set_attribute("lang", lang.id())?;
        }
        self.band(weave)?;
        for list in [
            &self.rows,
            &self.columns,
            &self.counts,
            &self.detail,
            &self.legend,
        ] {
            list.set_text_content(None);
        }
        let note = match (weave.board(), loom) {
            (Some(board), Some(loom)) => {
                self.loom(weave, board, loom)?;
                self.detail(weave, board)?;
                self.legend(lang)?;
                loom.rows.is_empty().then(|| t(lang, "chart-empty"))
            }
            _ => Some(match weave.failed() {
                Some(why) => format!("{}: {}", t(lang, "chart-failed"), text(lang, why)),
                None => t(lang, "chart-loading"),
            }),
        };
        match note {
            Some(words) => {
                self.note.set_text_content(Some(&words));
                self.note.remove_attribute("hidden")?;
            }
            None => self.note.set_attribute("hidden", "")?,
        }
        Ok(())
    }

    /// 上の帯: 製品の名とバージョン・3 つの見方（今の見方のほかは link。URL の引数をそのままに移る）・済みも出す・絞り・読み直せない訳。
    fn band(&self, weave: &Weave) -> Result<(), JsValue> {
        let (lang, query) = (weave.lang, &weave.query);
        let band = &self.band;
        band.set_text_content(None);
        self.add(band, "strong", "name", NAME)?;
        self.add(
            band,
            "span",
            "version",
            &t_with(lang, "version", &[("version", VERSION)]),
        )?;
        let views = self.add(band, "nav", "views", "")?;
        for (path, key) in OTHERS {
            let link = self.add(&views, "a", "view", &t(lang, key))?;
            link.set_attribute("href", &query.url(path))?;
        }
        let here = self.add(&views, "span", "view current", &t(lang, "view-weave"))?;
        here.set_attribute("aria-current", "page")?;

        let done = self.add(band, "label", "done", "")?;
        let input: HtmlInputElement = self.make("input", "", "")?.dyn_into()?;
        input.set_type("checkbox");
        input.set_id("done");
        input.set_checked(query.done);
        done.append_child(&input)?;
        self.add(&done, "span", "", &t(lang, "show-done"))?;

        self.add(band, "span", "mute", &t(lang, "filter"))?;
        for only in Only::ALL {
            let key = match only {
                Only::All => "filter-all",
                Only::Raised => "filter-raised",
                Only::Waiting => "filter-waiting",
                Only::Outside => "filter-outside",
                Only::Paired => "filter-paired",
            };
            let button = self.add(band, "button", "only", &t(lang, key))?;
            button.set_attribute("type", "button")?;
            button.set_attribute("data-only", only.id().unwrap_or("all"))?;
            button.set_attribute(
                "aria-pressed",
                if query.only == only { "true" } else { "false" },
            )?;
        }
        // 読み直せなかったが、前の答えが在る。
        if let (Some(why), Some(_)) = (weave.failed(), weave.board()) {
            let stale = t_with(lang, "chart-stale", &[("why", &text(lang, why))]);
            self.add(band, "span", "stale", &stale)?;
        }
        Ok(())
    }

    /// 横の糸の名・縦の糸の名・縦の糸の下の数。canvas の大きさも、ここで Issue link table に合わせる。
    fn loom(&self, weave: &Weave, board: &Board, loom: &Loom) -> Result<(), JsValue> {
        let lang = weave.lang;
        place(
            &self.cloth,
            &[("width", loom.width), ("height", loom.height)],
        )?;
        let selected = weave.query.issue.as_deref();
        let picked_row = loom
            .rows
            .iter()
            .position(|row| Some(board.issues[row.issue].key.as_str()) == selected);
        let (near_columns, near_rows) = picked_row.map(|row| loom.linked(row)).unwrap_or_default();

        for (r, row) in loom.rows.iter().enumerate() {
            let issue = &board.issues[row.issue];
            let mut class = String::from("row");
            for (on, name) in [
                (row.raised, " raised"),
                (row.waiting, " waiting"),
                (issue.status == Status::Done, " done"),
                (picked_row == Some(r), " selected"),
                (near_rows.contains(&r), " near"),
                // 外の課題を読めない対と、親が済んで開いた子（右の板に字で訳を出す）。
                (issue.lost() || board.left_open(issue), " warn"),
            ] {
                if on {
                    class.push_str(name);
                }
            }
            let item = self.add(&self.rows, "li", &class, "")?;
            item.set_attribute("data-pick", &issue.key)?;
            item.set_attribute("tabindex", "0")?;
            item.set_attribute("role", "button")?;
            item.set_attribute(
                "aria-pressed",
                if picked_row == Some(r) {
                    "true"
                } else {
                    "false"
                },
            )?;
            item.set_attribute(
                "title",
                &format!(
                    "{} {} / {}",
                    issue.key,
                    issue.title,
                    status_name(lang, issue.status)
                ),
            )?;
            let depth = row.depth.min(MAX_DEPTH);
            if depth > 0 {
                item.set_attribute("data-depth", &depth.to_string())?;
            }
            place(
                &item,
                &[
                    ("top", row.y - ROW / 2.0),
                    ("height", ROW),
                    ("padding-left", ROW_PAD + INDENT * depth as f32),
                ],
            )?;
            let key = self.add(&item, "span", "key", &issue.key)?;
            paint_text(&key, &css(status_color(issue.status)))?;
            if let Some(pair) = &issue.counterpart {
                self.pair(lang, &item, pair)?;
            }
            self.add(&item, "span", "title", &issue.title)?;
        }

        for (c, column) in loom.columns.iter().enumerate() {
            let peer = &board.peers[column.peer];
            let class = if near_columns.contains(&c) {
                "column near"
            } else {
                "column"
            };
            let item = self.add(&self.columns, "li", class, "")?;
            place(&item, &[("left", column.x), ("top", HEAD - 14.0)])?;
            let name = match &peer.url {
                Some(url) => {
                    // 外の課題は、新しいタブで開く（Issue link table を開いたままにする）。
                    let link = self.add(&item, "a", "peer", &peer.target)?;
                    link.set_attribute("href", url)?;
                    link.set_attribute("target", "_blank")?;
                    link.set_attribute("rel", "noopener noreferrer")?;
                    link
                }
                None => self.add(&item, "span", "peer", &peer.target)?,
            };
            paint_text(&name, &css(peer_color(peer)))?;
            let mut about = peer_kind_name(lang, peer.kind, peer.tool.as_deref());
            if let Some(title) = &peer.title {
                about = format!("{about}: {title}");
            }
            if let Some(state) = &peer.state {
                about = format!("{about} [{state}]");
            }
            name.set_attribute("title", &about)?;

            let count = column.count.to_string();
            let item = self.add(&self.counts, "li", "count", &count)?;
            place(
                &item,
                &[("left", column.x), ("top", loom.height - FOOT + 8.0)],
            )?;
            let words = t_with(
                lang,
                "weave-column",
                &[("target", &peer.target), ("count", &count)],
            );
            item.set_attribute("title", &words)?;
        }
        Ok(())
    }

    /// 右の板: 選んだ課題の中身。選んでいなければ、まとめ。
    fn detail(&self, weave: &Weave, board: &Board) -> Result<(), JsValue> {
        let lang = weave.lang;
        let issue = weave
            .query
            .issue
            .as_deref()
            .and_then(|key| board.issues.iter().find(|issue| issue.key == key));
        match issue {
            Some(issue) => self.issue(weave, board, issue)?,
            None => self.summary(weave, board)?,
        }
        self.add(&self.detail, "p", "mute small", &t(lang, "read-only"))?;
        Ok(())
    }

    /// 対の札（`Jira EXAMPLE-1`）。写しの URL が在れば、正本を新しいタブで開く link（押しても課題は選ばない。`web.rs`）。
    fn pair(&self, lang: Lang, parent: &Element, pair: &Counterpart) -> Result<Element, JsValue> {
        let tag = pair_tag(lang, pair);
        let chip = match &pair.url {
            Some(url) => {
                let link = self.add(parent, "a", "pair", &tag)?;
                link.set_attribute("href", url)?;
                link.set_attribute("target", "_blank")?;
                link.set_attribute("rel", "noopener noreferrer")?;
                link
            }
            None => self.add(parent, "span", "pair", &tag)?,
        };
        paint_text(&chip, &css(tool_color(pair.tool.as_deref())))?;
        Ok(chip)
    }

    /// 課題を選ぶ link（`href` は、その課題を選んだ URL。押すと `web.rs` が履歴に積む）。
    fn pick_link(
        &self,
        parent: &Element,
        query: &Query,
        key: &str,
        words: &str,
    ) -> Result<Element, JsValue> {
        let link = self.add(parent, "a", "pick", words)?;
        let picked = Query {
            issue: Some(key.to_owned()),
            ..query.clone()
        };
        link.set_attribute("href", &picked.url(PATH))?;
        link.set_attribute("data-pick", key)?;
        Ok(link)
    }

    fn issue(&self, weave: &Weave, board: &Board, issue: &BoardIssue) -> Result<(), JsValue> {
        let (lang, detail) = (weave.lang, &self.detail);
        self.add(detail, "h2", "key", &issue.key)?;
        self.add(detail, "p", "title", &issue.title)?;
        let state = self.add(detail, "p", "status", &status_name(lang, issue.status))?;
        paint_text(&state, &css(status_color(issue.status)))?;
        if let Some(raised) = &issue.raised {
            self.add(
                detail,
                "p",
                "raised",
                &t_with(lang, "raised-by", &[("by", &raised.by)]),
            )?;
            self.add(
                detail,
                "p",
                "",
                &t_with(lang, "detail-words", &[("words", &raised.words)]),
            )?;
            if let Some(reason) = &raised.reason {
                self.add(
                    detail,
                    "p",
                    "mute",
                    &t_with(lang, "detail-reason", &[("reason", reason)]),
                )?;
            }
        }
        if let Some(wait) = &issue.expected_wait {
            let key = match wait.kind {
                WaitKind::Build => "wait-build",
                WaitKind::Deploy => "wait-deploy",
                WaitKind::Other => "wait-other",
            };
            let minutes = wait.minutes.to_string();
            self.add(
                detail,
                "p",
                "wait",
                &t_with(lang, key, &[("minutes", &minutes)]),
            )?;
        }
        if let Some(pair) = &issue.counterpart {
            self.pair_box(lang, board, pair)?;
        }
        self.family(weave, board, issue)?;
        let count = issue.links.len().to_string();
        if issue.links.is_empty() {
            self.add(detail, "p", "", &t(lang, "detail-no-links"))?;
        } else {
            self.add(
                detail,
                "p",
                "",
                &t_with(lang, "detail-links", &[("count", &count)]),
            )?;
        }
        for kind in [LinkKind::BlockedBy, LinkKind::PartOf, LinkKind::Related] {
            let links: Vec<_> = issue
                .links
                .iter()
                .filter(|link| link.kind == kind)
                .collect();
            if links.is_empty() {
                continue;
            }
            let head = self.add(detail, "h3", "kind", &link_name(lang, kind))?;
            paint_text(&head, &css(link_color(kind)))?;
            let list = self.add(detail, "ul", "links", "")?;
            for link in links {
                let item = self.add(&list, "li", "", "")?;
                if link.peer == PeerKind::Local {
                    match board.issues.iter().find(|other| other.key == link.target) {
                        Some(other) => {
                            let words = format!("{} {}", other.key, other.title);
                            self.pick_link(&item, &weave.query, &other.key, &words)?;
                            self.add(
                                &item,
                                "span",
                                "mute",
                                &format!("（{}）", status_name(lang, other.status)),
                            )?;
                        }
                        None => {
                            item.set_text_content(Some(&t_with(
                                lang,
                                "detail-missing",
                                &[("key", &link.target)],
                            )));
                        }
                    }
                } else {
                    let peer = board.peers.iter().find(|peer| peer.target == link.target);
                    let name = match peer.and_then(|peer| peer.url.as_deref()) {
                        Some(url) => {
                            let a = self.add(&item, "a", "peer", &link.target)?;
                            a.set_attribute("href", url)?;
                            a.set_attribute("target", "_blank")?;
                            a.set_attribute("rel", "noopener noreferrer")?;
                            a
                        }
                        None => self.add(&item, "span", "peer", &link.target)?,
                    };
                    if let Some(peer) = peer {
                        paint_text(&name, &css(peer_color(peer)))?;
                        if let Some(title) = &peer.title {
                            self.add(&item, "span", "", &format!(" {title}"))?;
                        }
                        if let Some(state) = &peer.state {
                            self.add(&item, "span", "mute", &format!(" [{state}]"))?;
                        }
                    }
                }
            }
        }
        let incoming = issue.incoming.to_string();
        self.add(
            detail,
            "p",
            "",
            &t_with(lang, "detail-incoming", &[("count", &incoming)]),
        )?;
        let close = self.add(detail, "button", "close", &t(lang, "detail-close"))?;
        close.set_attribute("type", "button")?;
        close.set_attribute("data-act", "clear")?;
        Ok(())
    }

    /// 対の外の課題: 正本の link（新しいタブで開く）・外の状態の名・写した時刻。読めない対は橙の縁。
    fn pair_box(&self, lang: Lang, board: &Board, pair: &Counterpart) -> Result<(), JsValue> {
        let lost = pair.lost_at.is_some();
        let frame = self.add(
            &self.detail,
            "div",
            if lost {
                "box warn pair-box"
            } else {
                "box pair-box"
            },
            "",
        )?;
        self.add(&frame, "p", "mute small", &t(lang, "detail-pair"))?;
        let line = self.add(&frame, "p", "", "")?;
        self.pair(lang, &line, pair)?;
        if let Some(state) = &pair.state {
            self.add(
                &frame,
                "p",
                "",
                &t_with(lang, "detail-pair-state", &[("state", state)]),
            )?;
        }
        if let Some(at) = pair.copied_at {
            let minutes = u32::try_from((board.as_of - at).max(0) / 60_000).unwrap_or(u32::MAX);
            let since = length(lang, minutes);
            self.add(
                &frame,
                "p",
                "mute",
                &t_with(lang, "detail-pair-copied", &[("length", &since)]),
            )?;
        }
        if lost {
            self.add(&frame, "p", "warn-text", &t(lang, "detail-pair-lost"))?;
        }
        self.add(&frame, "p", "mute small", &t(lang, "detail-pair-source"))?;
        Ok(())
    }

    /// 親と子: 親（押すと移る。親が済んで、この課題が開いていれば橙の縁）・子の数と済みの数・子（押すと移る）・子がみな済んだ
    /// 対の知らせ。
    fn family(&self, weave: &Weave, board: &Board, issue: &BoardIssue) -> Result<(), JsValue> {
        let (lang, detail) = (weave.lang, &self.detail);
        if let Some(key) = &issue.parent {
            let open = board.left_open(issue);
            let frame = self.add(
                detail,
                "div",
                if open {
                    "box warn parent-box"
                } else {
                    "box parent-box"
                },
                "",
            )?;
            self.add(&frame, "p", "mute small", &t(lang, "detail-parent"))?;
            let line = self.add(&frame, "p", "", "")?;
            match board.parent_of(issue) {
                Some(parent) => {
                    let words = format!("{} {}", parent.key, parent.title);
                    self.pick_link(&line, &weave.query, &parent.key, &words)?;
                    self.add(
                        &line,
                        "span",
                        "mute",
                        &format!("（{}）", status_name(lang, parent.status)),
                    )?;
                }
                None => {
                    line.set_text_content(Some(&t_with(lang, "detail-missing", &[("key", key)])));
                }
            }
            if open {
                self.add(&frame, "p", "warn-text", &t(lang, "detail-parent-done"))?;
            }
        }
        if issue.children > 0 {
            let (count, done) = (issue.children.to_string(), issue.children_done.to_string());
            self.add(
                detail,
                "p",
                "children",
                &t_with(
                    lang,
                    "detail-children",
                    &[("count", &count), ("done", &done)],
                ),
            )?;
            let list = self.add(detail, "ul", "links", "")?;
            for child in board.children_of(issue) {
                let item = self.add(&list, "li", "", "")?;
                let words = format!("{} {}", child.key, child.title);
                self.pick_link(&item, &weave.query, &child.key, &words)?;
                self.add(
                    &item,
                    "span",
                    "mute",
                    &format!("（{}）", status_name(lang, child.status)),
                )?;
            }
            if issue.children_finished() {
                self.add(detail, "p", "finished", &t(lang, "detail-children-done"))?;
            }
        }
        Ok(())
    }

    fn summary(&self, weave: &Weave, board: &Board) -> Result<(), JsValue> {
        let (lang, detail) = (weave.lang, &self.detail);
        let total = board.issues.len().to_string();
        self.add(
            detail,
            "h2",
            "",
            &t_with(lang, "summary-issues", &[("count", &total)]),
        )?;
        for status in [
            Status::InProgress,
            Status::Waiting,
            Status::Todo,
            Status::Done,
        ] {
            let count = board
                .issues
                .iter()
                .filter(|issue| issue.status == status)
                .count();
            let line = self.add(
                detail,
                "p",
                "status",
                &format!("{} {count}", status_name(lang, status)),
            )?;
            paint_text(&line, &css(status_color(status)))?;
        }
        let raised: Vec<&BoardIssue> = board
            .issues
            .iter()
            .filter(|issue| issue.raised.is_some())
            .collect();
        if raised.is_empty() {
            self.add(detail, "p", "mute", &t(lang, "summary-no-raised"))?;
        } else {
            let count = raised.len().to_string();
            self.add(
                detail,
                "p",
                "",
                &t_with(lang, "summary-raised", &[("count", &count)]),
            )?;
            let list = self.add(detail, "ul", "links", "")?;
            for issue in raised {
                let why = issue.raised.as_ref().map_or("", |raised| {
                    raised.reason.as_deref().unwrap_or(&raised.words)
                });
                let item = self.add(&list, "li", "", "")?;
                self.pick_link(
                    &item,
                    &weave.query,
                    &issue.key,
                    &format!("{}: {why}", issue.key),
                )?;
            }
        }
        self.add(detail, "p", "mute small", &t(lang, "weave-hint"))?;
        Ok(())
    }

    /// 下の凡例。
    fn legend(&self, lang: Lang) -> Result<(), JsValue> {
        for kind in [LinkKind::Related, LinkKind::PartOf, LinkKind::BlockedBy] {
            let item = self.add(&self.legend, "li", "", "")?;
            let mark = self.add(&item, "span", "mark", "●")?;
            paint_text(&mark, &css(link_color(kind)))?;
            self.add(&item, "span", "", &link_name(lang, kind))?;
        }
        for key in [
            "weave-legend-thread",
            "weave-legend-knot",
            "weave-legend-arc",
            "weave-legend-raised",
            "weave-legend-waiting",
            "weave-legend-child",
            "legend-warn",
        ] {
            self.add(&self.legend, "li", "", &t(lang, key))?;
        }
        Ok(())
    }
}

/// 位置と大きさ（CSS の px）を、CSSOM で置く（`style` 属性の字は書かない）。
fn place(element: &Element, values: &[(&str, f32)]) -> Result<(), JsValue> {
    let style = element
        .dyn_ref::<HtmlElement>()
        .ok_or("HTML の要素でない")?
        .style();
    for (name, value) in values {
        style.set_property(name, &format!("{value}px"))?;
    }
    Ok(())
}

/// 字の色を、GPU の色と揃える。
fn paint_text(element: &Element, color: &str) -> Result<(), JsValue> {
    let style = element
        .dyn_ref::<HtmlElement>()
        .ok_or("HTML の要素でない")?
        .style();
    style.set_property("color", color)
}

fn status_name(lang: Lang, status: Status) -> String {
    t(
        lang,
        match status {
            Status::Todo => "status-todo",
            Status::InProgress => "status-in-progress",
            Status::Waiting => "status-waiting",
            Status::Done => "status-done",
        },
    )
}

fn link_name(lang: Lang, kind: LinkKind) -> String {
    t(
        lang,
        match kind {
            LinkKind::Related => "link-related",
            LinkKind::PartOf => "link-part-of",
            LinkKind::BlockedBy => "link-blocked-by",
        },
    )
}

/// 対の札の字（`Jira EXAMPLE-1`・`GitHub example/repo#1`。egui の画面と同じ）。知らない道具は写しの道具の字のまま、
/// 写しが無ければ Key だけ。
fn pair_tag(lang: Lang, pair: &Counterpart) -> String {
    match pair.tool.as_deref() {
        Some("jira") => format!("{} {}", t(lang, "peer-jira"), pair.key),
        Some("github") => format!("{} {}", t(lang, "peer-github"), pair.key),
        Some(tool) => format!("{tool} {}", pair.key),
        None => pair.key.clone(),
    }
}

fn peer_kind_name(lang: Lang, kind: PeerKind, tool: Option<&str>) -> String {
    t(
        lang,
        match (kind, tool) {
            (PeerKind::Task, _) => "peer-task",
            (_, Some("jira")) => "peer-jira",
            (_, Some("github")) => "peer-github",
            _ => "peer-external",
        },
    )
}
