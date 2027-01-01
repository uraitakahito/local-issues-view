//! 画面の全部の状態と、描く所。
//!
//! HTTP・URL・ブラウザには触れない。頼みたいことは [`Effect`] で出し、外（ブラウザの入口 `web.rs` か、試験）が行う。
//! 課題と結びは `GET /api/board` から読み、60 秒ごとに読み直す（読み直している間と、読み直せなかった時も、前の答えを出す）。
//! 見方は、開いた URL の path で決める（[`View`]。`/` は Issue links、`/order` は Start order）。URL の引数は、どの見方も同じ。
//! Issue link table（`/weave`）は別の wasm の page なので、上の帯の名を押すと、page ごと移る（[`Effect::Open`]）。
use egui::{Button, CentralPanel, Frame, Panel, RichText, Stroke, Ui};
use local_issues_view_core::board::{Board, BoardIssue};
use local_issues_view_core::{NAME, VERSION};

use crate::chart::draw::{self, Pick};
use crate::chart::layout::visible;
use crate::detail;
use crate::i18n::{self, Lang, t, t_with, text};
use crate::order;
use crate::query::{Only, Query};
use crate::remote::{Failure, Fetch, Remote};
use crate::theme;

/// 読み直す間（秒）。
pub const REFRESH: f64 = 60.0;
/// Issue link table の path（別の wasm の page。`crates/weave`）。
const WEAVE: &str = "/weave";
/// 右の板の幅（点）。
const DETAIL: f32 = 240.0;

/// この画面が描く見方（URL の path）。Issue link table（`/weave`）は別の page（[`WEAVE`]）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum View {
    /// Issue links（`/`）。
    #[default]
    Chart,
    /// Start order（`/order`）。
    Order,
}

impl View {
    /// URL の path（`location.pathname`）から決める。知らない path は、Issue links。
    fn of(path: &str) -> Self {
        match path {
            "/order" => Self::Order,
            _ => Self::Chart,
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::Chart => "/",
            Self::Order => "/order",
        }
    }

    /// `data-view` に書く名。
    fn id(self) -> &'static str {
        match self {
            Self::Chart => "chart",
            Self::Order => "order",
        }
    }
}

/// 画面の外に頼むこと。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// server から読む。答えは [`App::answered`] に渡す。
    Fetch(Fetch),
    /// 今の URL をこの path と引数に替え、履歴に 1 つ積む（使う人が選んだ・替えた時）。
    Push(String),
    /// 今の URL をこの path と引数に替え、履歴は積まない（画面が自ら直した時。開いた・戻る・進むの後に、選んだ課題が
    /// 見えるように済みや絞りを替えた）。
    Replace(String),
    /// この tab で、別の page（path と引数）を開く（Issue link table。別の wasm なので、この画面の中では移れない）。
    Open(String),
}

/// 画面の今の状態（ブラウザでは `document.body` の `data-` の欄に書く。ブラウザの試験が読む）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    /// `ready`（描けた）。
    pub state: &'static str,
    /// 今の言葉（`ja`・`en`）。
    pub lang: &'static str,
    /// 今の見方（`chart`・`order`）。
    pub view: &'static str,
    /// `/api/board` の読み（`loading`・`ready`・`failed`）。
    pub board: &'static str,
    /// Issue links に出している課題の数（読めるまでは空）。
    pub issues: String,
    /// そのうち、上げた印のある課題の数（読めるまでは空）。
    pub raised: String,
    /// 選んだ課題の番号（無ければ空）。
    pub issue: String,
    /// Start order の札の並び（課題の番号を `,` でつなぐ。Start order でない時と、読めるまでは空）。
    pub order: String,
    /// そのうち、待ちの帯を出す課題の番号（`,` でつなぐ。並びは札と同じ）。
    pub bars: String,
}

/// 画面の全部。
pub struct App {
    lang: Lang,
    /// 今の見方（URL の path）。
    view: View,
    /// 今の URL の引数。
    query: Query,
    board: Remote,
    effects: Vec<Effect>,
    /// 次の読みの頼みの番号。
    next_id: u64,
    /// 次に読み直す時刻（egui の時刻。秒）。初めの描きで決める。
    next_at: Option<f64>,
    /// 選んだ課題が隠れていれば、見えるように済みと絞りを替える（[`Query::reveal`]。開いた・移った・選んだ後に 1 度、課題が
    /// 読めてから見る）。
    reveal: bool,
}

impl App {
    /// 言語 `lang` で、URL の path `path`（`/`・`/order`）と引数 `search`（`?…`）の画面を開く。
    pub fn new(lang: Lang, path: &str, search: &str) -> Self {
        let mut app = Self {
            lang,
            view: View::of(path),
            query: Query::parse(search),
            board: Remote::default(),
            effects: Vec::new(),
            next_id: 0,
            next_at: None,
            reveal: true,
        };
        app.reload();
        app
    }

    /// 今の言葉。
    pub fn lang(&self) -> Lang {
        self.lang
    }

    /// 頼みたいことを取り出す。
    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    /// 読みの答えを受ける。
    pub fn answered(&mut self, id: u64, answer: Result<Vec<u8>, Failure>) {
        self.board.answered(id, &answer);
    }

    /// URL の path と引数が替わった（ブラウザの戻ると進む）。読む物はどの見方も同じなので、読み直さない。
    pub fn moved(&mut self, path: &str, search: &str) {
        self.view = View::of(path);
        self.query = Query::parse(search);
        self.reveal = true;
    }

    /// 読み直す。
    fn reload(&mut self) {
        let id = self.next_id;
        self.next_id += 1;
        self.effects.push(Effect::Fetch(self.board.fetch(id)));
    }

    /// 時刻 `now`（秒）に、読み直す時が来ていれば読み直す。次に読み直すまでの秒を返す。
    /// 頼みは [`REFRESH`] ごとに 1 つなので、時が来てまだ答えを待っている頼みは、頼んでから [`REFRESH`] を過ぎた物。それは
    /// 見捨てて頼み直す（遅れて届いた前の答えは、頼みの番号が違うので捨てる）。
    fn tick(&mut self, now: f64) -> f64 {
        let next = *self.next_at.get_or_insert(now + REFRESH);
        if now < next {
            return next - now;
        }
        self.reload();
        self.next_at = Some(now + REFRESH);
        REFRESH
    }

    /// 画面の今の状態。
    pub fn status(&self) -> Status {
        let (mut issues, mut raised, mut cards, mut bars) =
            (String::new(), String::new(), String::new(), String::new());
        if let Some(board) = self.board.data() {
            let shown = visible(board, &self.query);
            let count = shown
                .iter()
                .filter(|&&i| board.issues[i].raised.is_some())
                .count();
            issues = shown.len().to_string();
            raised = count.to_string();
            if self.view == View::Order {
                let keys = |keep: fn(&BoardIssue) -> bool| {
                    let keys: Vec<&str> = shown
                        .iter()
                        .map(|&i| &board.issues[i])
                        .filter(|issue| keep(issue))
                        .map(|issue| issue.key.as_str())
                        .collect();
                    keys.join(",")
                };
                cards = keys(|_| true);
                bars = keys(|issue| crate::order::bar_wait(issue).is_some());
            }
        }
        Status {
            state: "ready",
            lang: self.lang.id(),
            view: self.view.id(),
            board: self.board.state(),
            issues,
            raised,
            issue: self.query.issue.clone().unwrap_or_default(),
            order: cards,
            bars,
        }
    }

    /// 見方と URL の引数を替える。使う人が替えた（`chosen`）なら履歴に積み、画面が自ら直しただけなら今の履歴を替える。
    fn navigate(&mut self, view: View, query: Query, chosen: bool) {
        if view != self.view || query != self.query {
            self.view = view;
            self.query = query;
            let url = self.query.url(self.view.path());
            self.effects.push(if chosen {
                Effect::Push(url)
            } else {
                Effect::Replace(url)
            });
        }
    }

    /// 描く: 上の帯（製品の名とバージョンと 3 つの見方の名・済みも出す・絞り）、下の凡例、右の板、真ん中に今の見方。
    /// 名を押すと、URL の引数をそのままに見方を移る。Issue links（`/`）と Start order（`/order`）は、この画面の中で移り、
    /// 履歴に積む。Issue link table（`/weave`）は別の page なので、page ごと開く（[`Effect::Open`]）。
    pub fn ui(&mut self, ui: &mut Ui) {
        i18n::set(self.lang);
        let wait = self.tick(ui.input(|input| input.time));
        ui.ctx().request_repaint_after_secs(wait as f32);

        let mut view = self.view;
        let mut query = self.query.clone();
        Panel::top("bar").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(NAME).size(17.0));
                let version = t_with("version", [("version", VERSION.into())]);
                ui.label(RichText::new(version).small().color(theme::MUTE));
                ui.separator();
                // 見方（今の見方は選んだ形。押すと、その見方へ移る）。
                for (each, name) in [
                    (View::Chart, t("view-chart")),
                    (View::Order, t("view-order")),
                ] {
                    if ui.add(Button::selectable(view == each, name)).clicked() {
                        view = each;
                    }
                }
                // Issue link table は別の page。今の URL の引数を付けて開く。
                if ui.add(Button::selectable(false, t("view-weave"))).clicked() {
                    self.effects.push(Effect::Open(self.query.url(WEAVE)));
                }
                ui.separator();
                // 箱の地は帯の色に近いので、縁を付けて見えるようにする。
                ui.scope(|ui| {
                    let widgets = &mut ui.visuals_mut().widgets;
                    widgets.inactive.bg_stroke = Stroke::new(1.0, theme::MUTE);
                    widgets.hovered.bg_stroke = Stroke::new(1.0, theme::FG);
                    ui.checkbox(&mut query.done, t("show-done"));
                });
                ui.separator();
                // 絞り（1 つだけ選ぶ）。
                ui.label(RichText::new(t("filter")).color(theme::MUTE));
                for only in Only::ALL {
                    let name = match only {
                        Only::All => t("filter-all"),
                        Only::Raised => t("filter-raised"),
                        Only::Waiting => t("filter-waiting"),
                        Only::Outside => t("filter-outside"),
                        Only::Paired => t("filter-paired"),
                    };
                    if ui
                        .add(Button::selectable(query.only == only, name))
                        .clicked()
                    {
                        query.only = only;
                    }
                }
                // 読み直せなかったが、前の答えが在る。
                if let (Some(why), Some(_)) = (self.board.failed(), self.board.data()) {
                    let stale = t_with("chart-stale", [("why", text(why).into())]);
                    ui.label(RichText::new(stale).color(theme::WAITING));
                }
            });
        });
        let mut pick = None;
        match self.board.data() {
            Some(board) => {
                let legend = match view {
                    View::Chart => draw::legend as fn(&mut Ui),
                    View::Order => order::legend,
                };
                Panel::bottom("legend").show(ui, legend);
                Panel::right("detail")
                    .exact_size(DETAIL)
                    .resizable(false)
                    .show(ui, |ui| {
                        pick = detail::show(ui, board, query.issue.as_deref());
                    });
                CentralPanel::default()
                    .frame(Frame::NONE.fill(theme::NIGHT))
                    .show(ui, |ui| {
                        if let Some(picked) = body(ui, view, board, &query) {
                            pick = Some(picked);
                        }
                    });
            }
            None => {
                CentralPanel::default().show(ui, |ui| match self.board.failed() {
                    Some(why) => {
                        ui.label(RichText::new(t("chart-failed")).strong());
                        ui.label(RichText::new(text(why)).color(theme::WAITING));
                    }
                    None => {
                        ui.label(RichText::new(t("chart-loading")).color(theme::MUTE));
                    }
                });
            }
        }
        match pick {
            Some(Pick::Issue(key)) => {
                query.issue = Some(key);
                self.reveal = true;
            }
            Some(Pick::Clear) => query.issue = None,
            None => {}
        }
        // 使う人が替えたか（直しの前に見る）。
        let chosen = view != self.view || query != self.query;
        if self.reveal
            && let Some(board) = self.board.data()
        {
            self.reveal = false;
            query.reveal(board);
        }
        self.navigate(view, query, chosen);
    }
}

/// 今の見方の、Issue links か Start order（出す課題が無ければ、その旨）。
fn body(ui: &mut Ui, view: View, board: &Board, query: &Query) -> Option<Pick> {
    if visible(board, query).is_empty() {
        ui.label(RichText::new(t("chart-empty")).color(theme::MUTE));
        return None;
    }
    match view {
        View::Chart => draw::show(ui, board, query),
        View::Order => order::show(ui, board, query),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fetches(app: &mut App) -> Vec<u64> {
        app.take_effects()
            .into_iter()
            .filter_map(|effect| match effect {
                Effect::Fetch(fetch) => Some(fetch.id),
                Effect::Push(_) | Effect::Replace(_) | Effect::Open(_) => None,
            })
            .collect()
    }

    #[test]
    fn 開くと読み_60_秒ごとに読み直し_答えの来ない頼みは見捨てて頼み直す() {
        let mut app = App::new(Lang::Ja, "/", "");
        assert_eq!(fetches(&mut app), [0]);
        assert_eq!(app.tick(10.0), REFRESH);
        assert_eq!(app.tick(40.0), 30.0);
        // 答えが来たので、時が来たら読み直す。
        app.answered(0, Err(Failure::Unreachable));
        assert_eq!(app.tick(70.0), REFRESH);
        assert_eq!(fetches(&mut app), [1]);
        assert_eq!(app.tick(100.0), 30.0);
        assert!(fetches(&mut app).is_empty());
        // 1 の答えが来ないまま 60 秒たった: 頼み直す。
        assert_eq!(app.tick(130.0), REFRESH);
        assert_eq!(fetches(&mut app), [2]);
        // 1 の答えが遅れて届いても、捨てる（2 を待つ）。
        app.answered(1, Ok(br#"{"asOf":1,"issues":[],"peers":[]}"#.to_vec()));
        assert_eq!(app.status().board, "loading");
    }

    #[test]
    fn 見方は_path_で決め_知らない_path_は_issue_links() {
        for (path, view) in [
            ("/", View::Chart),
            ("/order", View::Order),
            ("/weave", View::Chart),
            ("/order/", View::Chart),
        ] {
            assert_eq!(View::of(path), view, "{path}");
        }
        for view in [View::Chart, View::Order] {
            assert_eq!(View::of(view.path()), view);
        }
    }
}
