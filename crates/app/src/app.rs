//! 画面の全部の状態と、描く所。
//!
//! HTTP・URL・ブラウザには触れない。頼みたいことは [`Effect`] で出し、外（ブラウザの入口 `web.rs` か、試験）が行う。
//! 課題と結びは `GET /api/board` から読み、60 秒ごとに読み直す（読み直している間と、読み直せなかった時も、前の答えを出す）。
use egui::{Button, CentralPanel, Frame, Panel, RichText, Stroke, Ui};
use local_issues_view_core::board::Board;
use local_issues_view_core::{NAME, VERSION};

use crate::chart::draw::{self, Pick};
use crate::chart::layout::visible;
use crate::detail;
use crate::i18n::{self, Lang, t, t_with, text};
use crate::query::{Only, Query};
use crate::remote::{Failure, Fetch, Remote};
use crate::theme;

/// 読み直す間（秒）。
pub const REFRESH: f64 = 60.0;
/// 右の板の幅（点）。
const DETAIL: f32 = 240.0;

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
}

/// 画面の今の状態（ブラウザでは `document.body` の `data-` の欄に書く。ブラウザの試験が読む）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    /// `ready`（描けた）。
    pub state: &'static str,
    /// 今の言葉（`ja`・`en`）。
    pub lang: &'static str,
    /// `/api/board` の読み（`loading`・`ready`・`failed`）。
    pub board: &'static str,
    /// 星図に出している課題の数（読めるまでは空）。
    pub issues: String,
    /// そのうち、上げた印のある課題の数（読めるまでは空）。
    pub raised: String,
    /// 選んだ課題の番号（無ければ空）。
    pub issue: String,
}

/// 画面の全部。
pub struct App {
    lang: Lang,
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
    /// 言語 `lang` で、URL の引数 `search`（`?…`）の画面を開く。
    pub fn new(lang: Lang, search: &str) -> Self {
        let mut app = Self {
            lang,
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

    /// URL の引数が替わった（ブラウザの戻ると進む）。読む物は同じなので、読み直さない。
    pub fn moved(&mut self, search: &str) {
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
        let (issues, raised) = match self.board.data() {
            Some(board) => {
                let shown = visible(board, &self.query);
                let raised = shown
                    .iter()
                    .filter(|&&i| board.issues[i].raised.is_some())
                    .count();
                (shown.len().to_string(), raised.to_string())
            }
            None => (String::new(), String::new()),
        };
        Status {
            state: "ready",
            lang: self.lang.id(),
            board: self.board.state(),
            issues,
            raised,
            issue: self.query.issue.clone().unwrap_or_default(),
        }
    }

    /// URL の引数を替える。使う人が替えた（`chosen`）なら履歴に積み、画面が自ら直しただけなら今の履歴を替える。
    fn navigate(&mut self, query: Query, chosen: bool) {
        if query != self.query {
            self.query = query;
            let url = self.query.url("/");
            self.effects.push(if chosen {
                Effect::Push(url)
            } else {
                Effect::Replace(url)
            });
        }
    }

    /// 描く: 上の帯（製品の名と版と 3 つの見方の名・済みも出す）、下の凡例、右の板、真ん中に結びの星図。
    /// 見方のうち、今あるのは結びの星図（`/`）だけ。先回りの板（`/order`）と結びの織物（`/weave`）は、足すまで「準備中」で押せない。
    pub fn ui(&mut self, ui: &mut Ui) {
        i18n::set(self.lang);
        let wait = self.tick(ui.input(|input| input.time));
        ui.ctx().request_repaint_after_secs(wait as f32);

        let mut query = self.query.clone();
        Panel::top("bar").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(NAME).size(17.0));
                let version = t_with("version", [("version", VERSION.into())]);
                ui.label(RichText::new(version).small().color(theme::MUTE));
                ui.separator();
                // 今の見方（押しても移らない）。
                ui.add(Button::selectable(true, t("view-chart")));
                for view in [t("view-order"), t("view-weave")] {
                    let soon = t_with("view-soon", [("view", view.into())]);
                    ui.add_enabled(false, Button::new(soon));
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
                Panel::bottom("legend").show(ui, draw::legend);
                Panel::right("detail")
                    .exact_size(DETAIL)
                    .resizable(false)
                    .show(ui, |ui| {
                        pick = detail::show(ui, board, query.issue.as_deref());
                    });
                CentralPanel::default()
                    .frame(Frame::NONE.fill(theme::NIGHT))
                    .show(ui, |ui| {
                        if let Some(chart) = chart(ui, board, &query) {
                            pick = Some(chart);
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
        let chosen = query != self.query;
        if self.reveal
            && let Some(board) = self.board.data()
        {
            self.reveal = false;
            query.reveal(board);
        }
        self.navigate(query, chosen);
    }
}

/// 星図（出す課題が無ければ、その旨）。
fn chart(ui: &mut Ui, board: &Board, query: &Query) -> Option<Pick> {
    if visible(board, query).is_empty() {
        ui.label(RichText::new(t("chart-empty")).color(theme::MUTE));
        return None;
    }
    draw::show(ui, board, query)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fetches(app: &mut App) -> Vec<u64> {
        app.take_effects()
            .into_iter()
            .filter_map(|effect| match effect {
                Effect::Fetch(fetch) => Some(fetch.id),
                Effect::Push(_) | Effect::Replace(_) => None,
            })
            .collect()
    }

    #[test]
    fn 開くと読み_60_秒ごとに読み直し_答えの来ない頼みは見捨てて頼み直す() {
        let mut app = App::new(Lang::Ja, "");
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
}
