//! Start order（`/order`）: 左に「先に始める順」の札、右に今からの時の軸と、待ちの見込みの光る帯。
//!
//! - 札の並びは `/api/board` の並びのまま（上げた課題が上げた時刻の新しい順に頭、その後に番号の順。子の課題は親の直後）。
//!   並べ替えない。済みと絞りは、Issue links と同じ（[`visible`]）。子の札は、親の札を出している時だけ字下げする（[`INDENT`]）。
//! - 札: 並びの番号・番号（Key）と対の札（`Jira EXAMPLE-1`。押すと正本を新しいタブで開く）と題・状態・上げた印（番号の
//!   まわりの白い環と、上げた言葉）・待ち（種類と長さ）・結ぶ外の課題と t- の課題の小さな札。押すと選ぶ（右の板に中身を出す）。
//!   外の課題を読めない対と、親が済んで開いた子は、橙の縁と字で知らせる。
//! - 帯: 待ちの長さと種類が在る課題だけ。今（`asOf`）に始めた時に、待ちが明けるまでを、札と同じ行に描く。軸の目盛りは時間。
//!
//! 描くのは egui の形と部品だけ（自前の shader は使わない）。光って見える帯は、薄い四角を重ねて描く。字と押す所には、
//! 試験とブラウザの読み上げが名で引けるように、部品の名（accesskit の label）も付ける。
use egui::{
    Color32, FontId, Id, Pos2, Rangef, Rect, Role, ScrollArea, Sense, Stroke, StrokeKind, Ui,
    UiBuilder, WidgetInfo, pos2, vec2,
};
use local_issues_view_core::board::{
    Board, BoardIssue, Counterpart, PeerKind, Status, Wait, WaitKind,
};

use crate::chart::draw::{Mark, Pick, name_tag, swatch};
use crate::chart::layout::{short, visible};
use crate::chart::{PeerLook, pair_tag, status_color, status_name};
use crate::i18n::{t, t_with};
use crate::query::Query;
use crate::theme;

/// 札の幅（点）。
const CARD: f32 = 400.0;
/// 札の、いちばん狭い幅（点）。
const CARD_MIN: f32 = 240.0;
/// 札の行の高さ（点。札と、その間の空き）。
const ROW: f32 = 76.0;
/// 札と時の軸の間（点）。
const GAP: f32 = 28.0;
/// 端の空き（点）。
const PAD: f32 = 12.0;
/// 見出しと目盛りの字の帯の高さ（点）。
const HEAD: f32 = 44.0;
/// 時の軸の、いちばん狭い幅（点）。
const LANE: f32 = 160.0;
/// 帯の高さ（点）。
const BAR: f32 = 14.0;
/// 帯の、いちばん短い幅（点。数分の待ちも見えるように）。
const MIN_BAR: f32 = 4.0;
/// 札に出す上げた言葉の長さ（字）。
const WORDS: usize = 20;
/// 子の札の字下げ（点。1 段ごと）。
pub const INDENT: f32 = 20.0;
/// 字下げの段の上限（深い子も、札の幅を残す）。
const MAX_DEPTH: usize = 4;

/// 字下げの幅（点）。
pub fn indent(depth: usize) -> f32 {
    INDENT * depth.min(MAX_DEPTH) as f32
}

/// 待ちの長さの字（`20 分`・`2 時間`・`1 時間 30 分`）。
pub fn length(minutes: u32) -> String {
    let (hours, rest) = (minutes / 60, minutes % 60);
    if hours == 0 {
        t_with("order-minutes", [("minutes", minutes.into())])
    } else if rest == 0 {
        t_with("order-hours", [("hours", hours.into())])
    } else {
        t_with(
            "order-hours-minutes",
            [("hours", hours.into()), ("minutes", rest.into())],
        )
    }
}

/// 待ちの種類と長さの字（札に出す）。
fn wait_text(kind: WaitKind, minutes: u32) -> String {
    let long = length(minutes);
    match kind {
        WaitKind::Build => t_with("order-wait-build", [("length", long.into())]),
        WaitKind::Deploy => t_with("order-wait-deploy", [("length", long.into())]),
        WaitKind::Other => t_with("order-wait-other", [("length", long.into())]),
    }
}

/// 時の軸の長さ（時間）: いちばん長い待ちが入る、きりのよい時間。待ちが無くても 1 時間。
pub fn axis_hours(waits: impl IntoIterator<Item = u32>) -> u32 {
    waits.into_iter().max().unwrap_or(0).div_ceil(60).max(1)
}

/// 目盛りの間（時間）。目盛りが 8 つほどまでに収まるように。
pub fn tick_step(hours: u32) -> u32 {
    hours.div_ceil(8).max(1)
}

/// 帯の横の範囲。`lane` は時の軸（左の端が今、右の端が `hours` 時間後）。待ちが `minutes` 分なら、今から明けるまで。
/// 軸より長い待ちは右の端で止め、短い待ちも [`MIN_BAR`] の幅は取る。
pub fn bar(lane: Rangef, hours: u32, minutes: u32) -> Rangef {
    let share = (minutes as f32 / (hours.max(1) * 60) as f32).min(1.0);
    let end = (lane.min + lane.span() * share)
        .max(lane.min + MIN_BAR)
        .min(lane.max);
    Rangef::new(lane.min, end)
}

/// 帯を描く待ち。済みの課題は、これから始めないので、待ちの欄が残っていても帯を出さない。
pub fn bar_wait(issue: &BoardIssue) -> Option<Wait> {
    issue.expected_wait.filter(|_| issue.status != Status::Done)
}

/// 札の幅。窓が狭い時は、時の軸の幅（`LANE`）を残すように縮める（`CARD_MIN` より狭くはしない）。
pub fn card_width(width: f32) -> f32 {
    (width - PAD * 2.0 - GAP - LANE - 16.0).clamp(CARD_MIN, CARD)
}

/// Start order を、`ui` の残りの枠に描く。押した物（札を押した課題）を返す。
pub fn show(ui: &mut Ui, board: &Board, query: &Query) -> Option<Pick> {
    let shown = visible(board, query);
    let selected = query.issue.as_deref();
    let hours = axis_hours(
        shown
            .iter()
            .filter_map(|&i| bar_wait(&board.issues[i]).map(|wait| wait.minutes)),
    );
    let step = tick_step(hours);
    let ticks: Vec<u32> = (0..=hours).step_by(step as usize).collect();

    // 見出しと目盛りの字（流さない。札と帯の行だけを流す）。
    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEAD), Sense::hover());
    let card_w = card_width(head.width());
    let left = head.left() + PAD + card_w + GAP;
    let lane = Rangef::new(left, (head.right() - PAD - 16.0).max(left + LANE));
    let x_of = |h: u32| lane.min + lane.span() * h as f32 / hours as f32;
    let id = ui.scope_id().with("order");
    label(
        ui,
        id.with("list"),
        pos2(head.left() + PAD, head.top() + 6.0),
        &t("order-list"),
        13.0,
        theme::MUTE,
    );
    label(
        ui,
        id.with("axis"),
        pos2(lane.min, head.top() + 6.0),
        &t("order-axis"),
        13.0,
        theme::MUTE,
    );
    for &h in &ticks {
        let text = if h == 0 {
            t("order-now")
        } else {
            t_with("order-tick", [("hours", h.into())])
        };
        let width = ui
            .painter()
            .layout_no_wrap(text.clone(), FontId::proportional(11.0), theme::MUTE)
            .size()
            .x;
        // 右の端の目盛りの字は、軸の中に収める。
        let x = (x_of(h) - width * 0.5).max(lane.min).min(lane.max - width);
        label(
            ui,
            id.with(("tick", h)),
            pos2(x, head.bottom() - 18.0),
            &text,
            11.0,
            theme::MUTE,
        );
    }

    let depths = board.depths(|issue| query.shows(issue));
    let mut pick = None;
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let height = ROW * shown.len() as f32 + PAD;
        let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let painter = ui.painter();
        // 目盛りの縦の線（今の線は明るく）。
        for &h in &ticks {
            let color = if h == 0 { theme::MUTE } else { theme::LINE };
            painter.line_segment(
                [pos2(x_of(h), area.top()), pos2(x_of(h), area.bottom())],
                Stroke::new(1.0, color),
            );
        }
        for (n, &i) in shown.iter().enumerate() {
            let issue = &board.issues[i];
            let top = area.top() + ROW * n as f32;
            let shift = indent(depths[i]);
            let rect = Rect::from_min_size(
                pos2(area.left() + PAD + shift, top + 4.0),
                vec2(card_w - shift, ROW - 8.0),
            );
            let chosen = selected == Some(issue.key.as_str());
            // 札の字は札の中で切る（窓が狭くて札を縮めた時に、長い上げた言葉が時の軸と帯に重ならない）。
            let clip = rect.intersect(ui.clip_rect());
            let pressed = ui
                .scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                    ui.set_clip_rect(clip);
                    card(ui, board, issue, n + 1, rect, chosen)
                })
                .inner;
            if pressed {
                pick = Some(Pick::Issue(issue.key.clone()));
            }
            if let Some(wait) = bar_wait(issue) {
                let span = bar(lane, hours, wait.minutes);
                let y = rect.center().y;
                let shape = Rect::from_x_y_ranges(span, Rangef::new(y - BAR * 0.5, y + BAR * 0.5));
                glow_bar(ui, shape, chosen);
                let name = t_with(
                    "order-bar",
                    [
                        ("key", issue.key.as_str().into()),
                        ("length", length(wait.minutes).into()),
                    ],
                );
                let response = ui.interact(shape, id.with(("bar", &issue.key)), Sense::hover());
                response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &name));
                response.on_hover_text(wait_text(wait.kind, wait.minutes));
            }
        }
    });
    pick
}

/// 札 1 枚を `rect` に描く。押されたら `true`。札の名は、並びの番号と名札（`1. local-4 見本の課題 D`）。
fn card(ui: &Ui, board: &Board, issue: &BoardIssue, n: usize, rect: Rect, chosen: bool) -> bool {
    let id = ui.scope_id().with(("card", &issue.key));
    let response = ui.interact(rect, id, Sense::click());
    let tag = format!("{n}. {}", name_tag(&issue.key, &issue.title));
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, &tag));
    // 外の課題を読めない対と、親が済んで開いた子（色だけに頼らず、2 行目に字も出す）。
    let warning = if issue.lost() {
        Some(t("detail-pair-lost"))
    } else if board.left_open(issue) {
        Some(t("detail-parent-done"))
    } else {
        None
    };
    let edge = if chosen {
        Stroke::new(2.0, theme::ACCENT)
    } else if warning.is_some() {
        Stroke::new(2.0, theme::WAITING)
    } else if response.hovered() {
        Stroke::new(1.0, theme::MUTE)
    } else {
        Stroke::new(1.0, theme::LINE)
    };
    let painter = ui.painter();
    painter.rect(rect, 6.0, theme::CARD, edge, StrokeKind::Inside);
    let ink = if issue.status == Status::Done {
        theme::MUTE
    } else {
        theme::FG
    };
    let right = rect.right() - 10.0;

    // 1 行目: 並びの番号・番号・題（札の名と同じなので、部品の名は付けない）。
    let line = rect.top() + 6.0;
    let number = paint(
        ui,
        pos2(rect.left() + 12.0, line),
        &n.to_string(),
        15.0,
        theme::MUTE,
    );
    if issue.raised.is_some() {
        // 上げた印: 並びの番号のまわりの白い環（外に淡い環を重ねて、光って見えるように）。
        let center = number.center();
        painter.circle_stroke(
            center,
            13.0,
            Stroke::new(3.0, theme::RAISED.gamma_multiply(0.15)),
        );
        painter.circle_stroke(center, 11.0, Stroke::new(1.5, theme::RAISED));
    }
    let x = rect.left() + 36.0;
    let key = paint(ui, pos2(x, line), &issue.key, 14.0, theme::ACCENT);
    let mut at = key.right() + 8.0;
    if let Some(pair) = &issue.counterpart {
        at = pair_chip(ui, id.with("pair"), pos2(at, line), pair).right() + 8.0;
    }
    let title = short(&issue.title, 22);
    paint(ui, pos2(at, line), &title, 14.0, ink);

    // 2 行目: 状態・知らせ・上げた言葉。
    let line = rect.top() + 27.0;
    let mut status = label(
        ui,
        id.with("status"),
        pos2(x, line),
        &status_name(issue.status),
        12.0,
        status_color(issue.status),
    );
    if let Some(warning) = &warning {
        status = label(
            ui,
            id.with("warning"),
            pos2(status.right() + 10.0, line),
            warning,
            12.0,
            theme::WAITING,
        );
    }
    if let Some(raised) = &issue.raised {
        let words = t_with(
            "order-raised",
            [("words", short(&raised.words, WORDS).into())],
        );
        label(
            ui,
            id.with("raised"),
            pos2(status.right() + 10.0, line),
            &words,
            12.0,
            theme::RAISED,
        );
    }

    // 3 行目: 待ち・結ぶ外の課題と t- の課題。
    let line = rect.top() + 46.0;
    let mut at = x;
    if let Some(wait) = issue.expected_wait {
        let text = wait_text(wait.kind, wait.minutes);
        at = label(
            ui,
            id.with("wait"),
            pos2(at, line),
            &text,
            12.0,
            theme::WAITING,
        )
        .right()
            + 10.0;
    }
    let mut seen: Vec<&str> = Vec::new();
    for link in &issue.links {
        if link.peer == PeerKind::Local || seen.contains(&link.target.as_str()) {
            continue;
        }
        seen.push(&link.target);
        let color = board
            .peers
            .iter()
            .find(|peer| peer.target == link.target)
            .map_or(theme::EXTERNAL, |peer| PeerLook::of(peer).color());
        let galley = painter.layout_no_wrap(link.target.clone(), FontId::proportional(11.0), color);
        let frame = Rect::from_min_size(pos2(at, line - 1.0), galley.size() + vec2(10.0, 4.0));
        if frame.right() > right {
            // 入りきらない札は、… で止める。
            paint(ui, pos2(at, line), "…", 12.0, theme::MUTE);
            break;
        }
        painter.rect(
            frame,
            4.0,
            color.gamma_multiply(0.12),
            Stroke::new(1.0, color.gamma_multiply(0.7)),
            StrokeKind::Inside,
        );
        painter.galley(frame.min + vec2(5.0, 2.0), galley, color);
        let response = ui.interact(frame, id.with(("peer", &link.target)), Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &link.target));
        at = frame.right() + 6.0;
    }
    let clicked = response.clicked();
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
    clicked
}

/// 対の札（`Jira EXAMPLE-1`）を `at`（左上）に描く。写しの URL が在れば、押すと正本を新しいタブで開く（札の名は link）。
/// 描いた枠を返す。
fn pair_chip(ui: &Ui, id: Id, at: Pos2, pair: &Counterpart) -> Rect {
    let tag = pair_tag(pair);
    let color = PeerLook::tool(pair.tool.as_deref()).color();
    let painter = ui.painter();
    let galley = painter.layout_no_wrap(tag.clone(), FontId::proportional(11.0), color);
    let frame = Rect::from_min_size(at + vec2(0.0, 1.0), galley.size() + vec2(10.0, 4.0));
    painter.rect(
        frame,
        4.0,
        color.gamma_multiply(0.12),
        Stroke::new(1.0, color.gamma_multiply(0.7)),
        StrokeKind::Inside,
    );
    painter.galley(frame.min + vec2(5.0, 2.0), galley, color);
    match &pair.url {
        Some(url) => {
            let response = ui.interact(frame, id, Sense::click());
            response.widget_info(|| WidgetInfo::labeled(Role::Link, true, &tag));
            if response.clicked() {
                // 正本は、新しいタブで開く（Start order を開いたままにする）。
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
            response
                .on_hover_text(url)
                .on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        None => {
            let response = ui.interact(frame, id, Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &tag));
        }
    }
    frame
}

/// 光って見える帯: 外に広げた薄い四角を重ね、真ん中に明るい芯を引く。選んだ課題の帯は、少し明るく。
fn glow_bar(ui: &Ui, rect: Rect, chosen: bool) {
    let painter = ui.painter();
    let color = theme::WAITING;
    let lift = if chosen { 1.6 } else { 1.0 };
    for (grow, alpha) in [(9.0, 0.04), (6.0, 0.07), (3.0, 0.12)] {
        painter.rect_filled(
            rect.expand(grow),
            4.0 + grow,
            color.gamma_multiply(alpha * lift),
        );
    }
    painter.rect_filled(rect, 4.0, color.gamma_multiply(0.75));
    let core = Rect::from_center_size(rect.center(), vec2(rect.width() - 4.0, 2.0));
    painter.rect_filled(core, 1.0, color.lerp_to_gamma(Color32::WHITE, 0.55));
}

/// 字を `at`（左上）に描く。描いた枠を返す。
fn paint(ui: &Ui, at: Pos2, text: &str, size: f32, color: Color32) -> Rect {
    let painter = ui.painter();
    let galley = painter.layout_no_wrap(text.to_owned(), FontId::proportional(size), color);
    let rect = Rect::from_min_size(at, galley.size());
    painter.galley(at, galley, color);
    rect
}

/// 字を描き、試験と読み上げが名で引けるように、部品の名も付ける（`id` は、ほかの札の字と重ならない物）。
fn label(ui: &Ui, id: Id, at: Pos2, text: &str, size: f32, color: Color32) -> Rect {
    let rect = paint(ui, at, text, size, color);
    let response = ui.interact(rect, id, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    rect
}

/// 凡例（下の帯）: 状態の色・待ちの帯・白い環。
pub fn legend(ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        for status in [
            Status::InProgress,
            Status::Waiting,
            Status::Todo,
            Status::Done,
        ] {
            swatch(ui, status_color(status), Mark::Dot);
            ui.label(status_name(status));
        }
        ui.separator();
        swatch(ui, theme::WAITING, Mark::Line);
        ui.label(t("order-legend-bar"));
        ui.label(t("legend-raised"));
        ui.separator();
        ui.label(t("order-legend-child"));
        ui.label(t("legend-warn"));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{self, Lang};

    #[test]
    fn 札は窓が狭いと縮めて時の軸の幅を残し_広くても_400_点まで() {
        assert_eq!(card_width(1040.0), CARD);
        // 窓 760 から右の板を除いた真ん中 520: 札を縮め、軸に LANE を残す。
        let card = card_width(520.0);
        assert!((CARD_MIN..CARD).contains(&card), "{card}");
        assert!(520.0 - PAD * 2.0 - card - GAP - 16.0 >= LANE);
        assert_eq!(card_width(300.0), CARD_MIN);
    }

    #[test]
    fn 子の札は段ごとに字下げし_深くても上限で止める() {
        assert_eq!(indent(0), 0.0);
        assert_eq!(indent(1), INDENT);
        assert_eq!(indent(2), INDENT * 2.0);
        assert_eq!(indent(9), INDENT * MAX_DEPTH as f32);
        // 字下げしても、札の幅はいちばん狭い幅の半分より広い。
        assert!(CARD_MIN - indent(9) > CARD_MIN / 2.0);
    }

    #[test]
    fn 待ちの長さは_分と時間で書く() {
        i18n::set(Lang::Ja);
        assert_eq!(length(20), "20 分");
        assert_eq!(length(60), "1 時間");
        assert_eq!(length(135), "2 時間 15 分");
        i18n::set(Lang::En);
        assert_eq!(length(45), "45 min");
        assert_eq!(length(120), "2 h");
        assert_eq!(length(90), "1 h 30 min");
        i18n::set(Lang::Ja);
    }

    #[test]
    fn 時の軸は_いちばん長い待ちが入る時間で_少なくとも_1_時間() {
        assert_eq!(axis_hours(std::iter::empty()), 1);
        assert_eq!(axis_hours([0]), 1);
        assert_eq!(axis_hours([20, 45]), 1);
        assert_eq!(axis_hours([60]), 1);
        assert_eq!(axis_hours([61, 10]), 2);
        assert_eq!(axis_hours([600]), 10);
        // 目盛りは 8 つほどまで。
        assert_eq!(tick_step(1), 1);
        assert_eq!(tick_step(8), 1);
        assert_eq!(tick_step(9), 2);
        assert_eq!(tick_step(24), 3);
    }

    #[test]
    fn 帯は今から待ちが明けるまでで_軸の外へ出ず_短くても見える() {
        let lane = Rangef::new(100.0, 700.0);
        assert_eq!(bar(lane, 2, 60), Rangef::new(100.0, 400.0));
        assert_eq!(bar(lane, 2, 120), Rangef::new(100.0, 700.0));
        // 軸より長い待ちは、右の端で止める。
        assert_eq!(bar(lane, 2, 300), Rangef::new(100.0, 700.0));
        // 0 分でも、いちばん短い幅は取る。
        assert_eq!(bar(lane, 1, 0), Rangef::new(100.0, 100.0 + MIN_BAR));
    }
}
