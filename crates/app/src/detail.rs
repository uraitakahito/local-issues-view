//! 右の板: 選んだ課題の中身（番号・題・状態・上げた印・待ち・対の外の課題・親と子・結び・結んでくる数）。選んでいなければ、
//! まとめ（状態ごとの数と、上げた課題）。読むだけで、課題を変える部品は持たない（対の状態は外の課題から写した物）。
use egui::{Button, Frame, Hyperlink, RichText, ScrollArea, Stroke, Ui};
use local_issues_view_core::board::{
    Board, BoardIssue, Counterpart, LinkKind, PeerKind, Status, WaitKind,
};

use crate::chart::draw::{Pick, name_tag};
use crate::chart::layout::short;
use crate::chart::{PeerLook, link_color, link_name, pair_tag, status_color, status_name};
use crate::i18n::{t, t_with};
use crate::order::length;
use crate::theme;

/// 板を描く。押した物（課題を選ぶ・選びを外す）を返す。
pub fn show(ui: &mut Ui, board: &Board, selected: Option<&str>) -> Option<Pick> {
    let mut pick = None;
    ScrollArea::vertical().show(ui, |ui| {
        let issue = selected.and_then(|key| board.issues.iter().find(|issue| issue.key == key));
        match issue {
            Some(issue) => issue_detail(ui, board, issue, &mut pick),
            None => summary(ui, board, &mut pick),
        }
        ui.add_space(12.0);
        ui.label(RichText::new(t("read-only")).small().color(theme::MUTE));
    });
    pick
}

fn issue_detail(ui: &mut Ui, board: &Board, issue: &BoardIssue, pick: &mut Option<Pick>) {
    // 番号と題を分けて出す（Issue links の名札と同じ名にしない）。
    ui.label(
        RichText::new(&issue.key)
            .strong()
            .size(15.0)
            .color(theme::ACCENT),
    );
    ui.label(RichText::new(&issue.title).strong().size(15.0));
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(status_name(issue.status)).color(status_color(issue.status)));
        if let Some(raised) = &issue.raised {
            let by = t_with("raised-by", [("by", raised.by.as_str().into())]);
            ui.label(RichText::new(by).color(theme::RAISED));
        }
    });
    if let Some(raised) = &issue.raised {
        let words = t_with("detail-words", [("words", raised.words.as_str().into())]);
        ui.label(words);
        if let Some(reason) = &raised.reason {
            let reason = t_with("detail-reason", [("reason", reason.as_str().into())]);
            ui.label(RichText::new(reason).color(theme::MUTE));
        }
    }
    if let Some(wait) = &issue.expected_wait {
        let minutes = wait.minutes;
        let text = match wait.kind {
            WaitKind::Build => t_with("wait-build", [("minutes", minutes.into())]),
            WaitKind::Deploy => t_with("wait-deploy", [("minutes", minutes.into())]),
            WaitKind::Other => t_with("wait-other", [("minutes", minutes.into())]),
        };
        ui.label(RichText::new(text).color(theme::WAITING));
    }
    if let Some(pair) = &issue.counterpart {
        ui.add_space(6.0);
        pair_box(ui, board, pair);
    }
    family(ui, board, issue, pick);
    ui.add_space(6.0);
    let count = issue.links.len();
    if count == 0 {
        ui.label(t("detail-no-links"));
    } else {
        ui.label(t_with("detail-links", [("count", count.into())]));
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
        ui.label(
            RichText::new(link_name(kind))
                .color(link_color(kind))
                .small(),
        );
        for link in links {
            if link.peer == PeerKind::Local {
                match board.issues.iter().find(|other| other.key == link.target) {
                    Some(other) => issue_button(ui, other, pick),
                    None => {
                        ui.label(t_with(
                            "detail-missing",
                            [("key", link.target.as_str().into())],
                        ));
                    }
                }
            } else {
                peer_line(ui, board, &link.target);
            }
        }
    }
    ui.add_space(6.0);
    ui.label(t_with(
        "detail-incoming",
        [("count", issue.incoming.into())],
    ));
    ui.add_space(6.0);
    if ui.button(t("detail-close")).clicked() {
        *pick = Some(Pick::Clear);
    }
}

/// 枠（橙なら知らせ。色だけに頼らず、中に字も出す）。
fn framed(ui: &mut Ui, warn: bool, add: impl FnOnce(&mut Ui)) {
    let stroke = if warn {
        Stroke::new(2.0, theme::WAITING)
    } else {
        Stroke::new(1.0, theme::LINE)
    };
    Frame::new()
        .stroke(stroke)
        .corner_radius(4.0)
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

/// 対の外の課題: 正本の link（新しいタブで開く）・外の状態の名・写した時刻。読めない対は橙の縁。
fn pair_box(ui: &mut Ui, board: &Board, pair: &Counterpart) {
    let lost = pair.lost_at.is_some();
    framed(ui, lost, |ui| {
        ui.label(RichText::new(t("detail-pair")).small().color(theme::MUTE));
        let tag = pair_tag(pair);
        let color = PeerLook::tool(pair.tool.as_deref()).color();
        match &pair.url {
            Some(url) => {
                ui.add(
                    Hyperlink::from_label_and_url(RichText::new(tag).color(color), url)
                        .open_in_new_tab(true),
                );
            }
            None => {
                ui.label(RichText::new(tag).color(color));
            }
        }
        if let Some(state) = &pair.state {
            ui.label(t_with(
                "detail-pair-state",
                [("state", state.as_str().into())],
            ));
        }
        if let Some(at) = pair.copied_at {
            let minutes = u32::try_from((board.as_of - at).max(0) / 60_000).unwrap_or(u32::MAX);
            let copied = t_with("detail-pair-copied", [("length", length(minutes).into())]);
            ui.label(RichText::new(copied).color(theme::MUTE));
        }
        if lost {
            ui.label(RichText::new(t("detail-pair-lost")).color(theme::WAITING));
        }
        ui.label(
            RichText::new(t("detail-pair-source"))
                .small()
                .color(theme::MUTE),
        );
    });
}

/// 親と子: 親（押すと移る。親が済んで、この課題が開いていれば橙の縁）・子の数と済みの数・子（押すと移る）・子がみな済んだ対の
/// 知らせ。
fn family(ui: &mut Ui, board: &Board, issue: &BoardIssue, pick: &mut Option<Pick>) {
    if let Some(key) = &issue.parent {
        ui.add_space(6.0);
        let open = board.left_open(issue);
        framed(ui, open, |ui| {
            ui.label(RichText::new(t("detail-parent")).small().color(theme::MUTE));
            match board.parent_of(issue) {
                Some(parent) => issue_button(ui, parent, pick),
                None => {
                    ui.label(t_with("detail-missing", [("key", key.as_str().into())]));
                }
            }
            if open {
                ui.label(RichText::new(t("detail-parent-done")).color(theme::WAITING));
            }
        });
    }
    if issue.children > 0 {
        ui.add_space(6.0);
        ui.label(t_with(
            "detail-children",
            [
                ("count", issue.children.into()),
                ("done", issue.children_done.into()),
            ],
        ));
        for child in board.children_of(issue) {
            issue_button(ui, child, pick);
        }
        if issue.children_finished() {
            ui.label(RichText::new(t("detail-children-done")).color(theme::RAISED));
        }
    }
}

/// ローカルの課題を押す釦（番号と題と状態。押すとその課題に移る）。
fn issue_button(ui: &mut Ui, issue: &BoardIssue, pick: &mut Option<Pick>) {
    let text = format!(
        "{}（{}）",
        name_tag(&issue.key, &issue.title),
        status_name(issue.status)
    );
    if ui.add(Button::new(text).small()).clicked() {
        *pick = Some(Pick::Issue(issue.key.clone()));
    }
}

/// ローカルでない相手 1 つ（外の課題の写しが在れば、題と状態も。URL は押せる link）。
fn peer_line(ui: &mut Ui, board: &Board, target: &str) {
    let peer = board.peers.iter().find(|peer| peer.target == target);
    ui.horizontal_wrapped(|ui| {
        let color = peer.map_or(theme::EXTERNAL, |peer| PeerLook::of(peer).color());
        match peer.and_then(|peer| peer.url.as_deref()) {
            Some(url) => {
                // 外の課題は、新しいタブで開く（Issue links を開いたままにする）。
                ui.add(
                    Hyperlink::from_label_and_url(RichText::new(target).color(color), url)
                        .open_in_new_tab(true),
                );
            }
            None => {
                ui.label(RichText::new(target).color(color));
            }
        }
        if let Some(peer) = peer {
            if let Some(title) = &peer.title {
                ui.label(title);
            }
            if let Some(state) = &peer.state {
                ui.label(RichText::new(format!("[{state}]")).color(theme::MUTE));
            }
        }
    });
}

fn summary(ui: &mut Ui, board: &Board, pick: &mut Option<Pick>) {
    let total = board.issues.len();
    ui.label(
        RichText::new(t_with("summary-issues", [("count", total.into())]))
            .strong()
            .size(15.0),
    );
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
        ui.label(
            RichText::new(format!("{} {count}", status_name(status))).color(status_color(status)),
        );
    }
    ui.add_space(6.0);
    let raised: Vec<_> = board
        .issues
        .iter()
        .filter(|issue| issue.raised.is_some())
        .collect();
    if raised.is_empty() {
        ui.label(RichText::new(t("summary-no-raised")).color(theme::MUTE));
    } else {
        ui.label(t_with("summary-raised", [("count", raised.len().into())]));
        for issue in raised {
            // Issue links の名札と同じ名にしない（名で引く試験とブラウザの読み上げが、1 つに決まるように）。上げた言葉を添える。
            let why = issue.raised.as_ref().map_or("", |raised| {
                raised.reason.as_deref().unwrap_or(&raised.words)
            });
            let text = format!("{}: {}", issue.key, short(why, 18));
            if ui.add(Button::new(text).small()).clicked() {
                *pick = Some(Pick::Issue(issue.key.clone()));
            }
        }
    }
    ui.add_space(6.0);
    ui.label(RichText::new(t("summary-hint")).small().color(theme::MUTE));
}
