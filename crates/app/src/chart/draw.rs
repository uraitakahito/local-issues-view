//! Issue links を egui の枠に描く。光る物は GPU に頼み（ブラウザの時だけ。native の試験では描かない）、名札・上げた札・押す所・
//! 凡例は egui で描く。名札と札は、試験とブラウザの読み上げが名で引けるように、部品の名（accesskit の label）も付ける。
use egui::{
    Color32, FontId, Pos2, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use local_issues_view_core::board::{Board, BoardIssue, LinkKind, Status};

use super::layout::{Layout, place, short};
use super::{PeerLook, link_color, link_name, pair_tag, status_color, status_name};
use crate::i18n::{t, t_with};
use crate::query::Query;
use crate::theme;

/// 名札に出す題の長さ（字）。
const TITLE: usize = 12;
/// 上げた札に出す訳（言葉）の長さ（字）。
const WHY: usize = 18;

/// Issue links で押した物。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// 課題を選んだ（番号）。
    Issue(String),
    /// 地を押した（選びを外す）。
    Clear,
}

/// 課題の名札の字（番号と、短くした題）。
pub fn name_tag(key: &str, title: &str) -> String {
    format!("{key} {}", short(title, TITLE))
}

/// Issue links の課題の名札の字。対の課題は、番号の横に対の札（`local-12 Jira EXAMPLE-1 題`）。
pub fn issue_tag(issue: &BoardIssue) -> String {
    match &issue.counterpart {
        Some(pair) => format!(
            "{} {} {}",
            issue.key,
            pair_tag(pair),
            short(&issue.title, TITLE)
        ),
        None => name_tag(&issue.key, &issue.title),
    }
}

/// Issue links を、`ui` の残りの枠いっぱいに描く。押した物を返す。
///
/// 字の札は、重ならないように置く（[`place`]）: 先に点のまわりを取っておき、上げた札 → 課題の名札 → 相手の名札の順に、
/// それぞれ決まった順の候補から、空いている初めの所を選ぶ。
pub fn show(ui: &mut Ui, board: &Board, query: &Query) -> Option<Pick> {
    let selected = query.issue.as_deref();
    let rect = ui.available_rect_before_wrap();
    let ground = ui.allocate_rect(rect, Sense::click());
    let painter = ui.painter_at(rect);
    let layout = Layout::new(board, query, rect);
    let glows = super::glow::scene(&layout, board, selected, rect);
    // 光る物を先に（名札が上に来る）。
    #[cfg(target_arch = "wasm32")]
    painter.add(super::gpu::callback(rect, glows));
    #[cfg(not(target_arch = "wasm32"))]
    drop(glows);

    let mut pick = ground.clicked().then_some(Pick::Clear);
    let font = FontId::proportional(12.0);
    let center = layout.floor.center;
    let bounds = rect.shrink(4.0);
    // 点のまわりは、字で隠さない。
    let mut taken: Vec<Rect> = layout
        .issues
        .iter()
        .map(|spot| dot(spot.at, 10.0))
        .chain(layout.peers.iter().map(|spot| dot(spot.at, 7.0)))
        .collect();
    // 外へ向く向き（右なら 1、左なら -1。下なら 1、上なら -1）。
    let outward = |at: Pos2| {
        (
            if at.x >= center.x { 1.0 } else { -1.0 },
            if at.y >= center.y { 1.0 } else { -1.0 },
        )
    };

    // 上げた札（引き出し線を付けて、床の外へ向けて）。
    for spot in &layout.issues {
        let issue = &board.issues[spot.index];
        let Some(raised) = &issue.raised else {
            continue;
        };
        let why = raised.reason.as_deref().unwrap_or(&raised.words);
        let text = t_with(
            "raised-tag",
            [
                ("key", issue.key.as_str().into()),
                ("why", short(why, WHY).into()),
            ],
        );
        let galley =
            painter.layout_no_wrap(text.clone(), FontId::proportional(13.0), theme::RAISED);
        let size = galley.size() + vec2(16.0, 6.0);
        let (sx, sy) = outward(spot.at);
        let mut candidates = Vec::new();
        for (dy, dx) in [(sy, sx), (-sy, sx), (sy, -sx), (-sy, -sx)] {
            for drop in [44.0, 70.0, 96.0] {
                let y = spot.at.y + drop * dy - size.y * 0.5;
                let x = if dx > 0.0 {
                    spot.at.x + 56.0
                } else {
                    spot.at.x - 56.0 - size.x
                };
                candidates.push(pos2(x, y));
            }
        }
        let frame = place(size, &candidates, &mut taken, bounds);
        // 引き出し線: 点の縁から、札の近い側の真ん中へ。
        let near = if frame.center().x >= spot.at.x {
            frame.left_center()
        } else {
            frame.right_center()
        };
        let from = spot.at + (near - spot.at).normalized() * 16.0;
        painter.line_segment([from, near], Stroke::new(1.0, theme::RAISED));
        painter.rect(
            frame,
            6.0,
            Color32::from_rgba_unmultiplied(20, 30, 50, 220),
            Stroke::new(1.0, Color32::from_rgb(125, 143, 176)),
            StrokeKind::Inside,
        );
        painter.galley(frame.min + vec2(8.0, 3.0), galley, theme::RAISED);
        let id = ui.scope_id().with(("raised", &issue.key));
        let response = ui.interact(frame, id, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
    }

    for spot in &layout.issues {
        let issue = &board.issues[spot.index];
        let tag = issue_tag(issue);
        let chosen = selected == Some(issue.key.as_str());
        let ink = if issue.status == Status::Done {
            theme::MUTE
        } else if chosen {
            theme::ACCENT
        } else {
            theme::FG
        };
        let galley = painter.layout_no_wrap(tag.clone(), font.clone(), ink);
        let (sx, sy) = outward(spot.at);
        let label = place(
            galley.size(),
            &around(spot.at, galley.size(), sx, sy, 14.0, 18.0),
            &mut taken,
            bounds,
        );
        painter.galley(label.min, galley, ink);
        // 名札と点は、別々に押せる（名札が遠くに置かれても、間の課題の点を覆わない）。
        let id = ui.scope_id().with(("issue", &issue.key));
        let response = ui.interact(label, id, Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, &tag));
        if response.clicked() {
            pick = Some(Pick::Issue(issue.key.clone()));
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }

    for spot in &layout.peers {
        let peer = &board.peers[spot.index];
        let look = PeerLook::of(peer);
        let ink = look.color().lerp_to_gamma(theme::FG, 0.35);
        let galley = painter.layout_no_wrap(peer.target.clone(), font.clone(), ink);
        let (sx, sy) = outward(spot.at);
        // 相手は外の楕円の上なので、まず外（上の相手は上、下の相手は下）に出す。
        let label = place(
            galley.size(),
            &around(spot.at, galley.size(), sx, sy, 10.0, 14.0),
            &mut taken,
            bounds,
        );
        painter.galley(label.min, galley, ink);
        let id = ui.scope_id().with(("peer", &peer.target));
        let response = ui.interact(label, id, Sense::hover());
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &peer.target));
        let mut about = vec![look.name()];
        if let Some(title) = &peer.title {
            about.push(title.clone());
        }
        if let Some(state) = &peer.state {
            about.push(state.clone());
        }
        let about = about.join("\n");
        response.on_hover_text(&about);
        ui.interact(dot(spot.at, 8.0), id.with("dot"), Sense::hover())
            .on_hover_text(about);
    }

    // 課題の点は、名札より後に聞く（重なれば、点が勝つ）。名は番号だけ（名札と同じ名にしない）。
    for spot in &layout.issues {
        let issue = &board.issues[spot.index];
        let chosen = selected == Some(issue.key.as_str());
        let id = ui.scope_id().with(("issue", &issue.key)).with("dot");
        let response = ui.interact(dot(spot.at, 12.0), id, Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, chosen, &issue.key));
        if response.clicked() {
            pick = Some(Pick::Issue(issue.key.clone()));
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
    pick
}

/// 点 `at` のまわりの名札の候補（左上）。外の向き（`sx`・`sy`）の横と縦を先に、次に縦を返し、次に横を返し、最後に真上と
/// 真下。`dx` は点から字の端までの横の間、`dy` は点から字の真ん中までの縦の間。
fn around(at: Pos2, size: Vec2, sx: f32, sy: f32, dx: f32, dy: f32) -> Vec<Pos2> {
    let side = |sx: f32| {
        if sx > 0.0 {
            at.x + dx
        } else {
            at.x - dx - size.x
        }
    };
    let row = |sy: f32, k: f32| at.y + dy * k * sy - size.y * 0.5;
    let mut candidates = Vec::new();
    for k in [1.0, 2.0] {
        for (x, y) in [(sx, sy), (sx, -sy), (-sx, sy), (-sx, -sy)] {
            candidates.push(pos2(side(x), row(y, k)));
        }
        for y in [sy, -sy] {
            candidates.push(pos2(at.x - size.x * 0.5, row(y, k + 0.4)));
        }
    }
    candidates
}

/// 点のまわりの、押せる四角。
fn dot(at: egui::Pos2, radius: f32) -> Rect {
    Rect::from_center_size(at, vec2(radius, radius) * 2.0)
}

/// 凡例（下の帯）: 状態の色・相手の色・結びの線の色と形。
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
        for look in PeerLook::ALL {
            swatch(ui, look.color(), Mark::Dot);
            ui.label(look.name());
        }
        ui.separator();
        for kind in [LinkKind::Related, LinkKind::PartOf, LinkKind::BlockedBy] {
            let mark = if kind == LinkKind::BlockedBy {
                Mark::Dashed
            } else {
                Mark::Line
            };
            swatch(ui, link_color(kind), mark);
            ui.label(link_name(kind));
        }
        swatch(ui, theme::FAMILY, Mark::Line);
        ui.label(t("legend-parent"));
        ui.separator();
        ui.label(t("legend-chord"));
        ui.label(t("legend-raised"));
    });
}

/// 凡例の見本の形（Start order の凡例も使う）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Dot,
    Line,
    Dashed,
}

/// 凡例の色の見本（点か、短い線か、破線）。
pub(crate) fn swatch(ui: &mut Ui, color: Color32, mark: Mark) {
    let width = if mark == Mark::Dot { 10.0 } else { 24.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(width, 10.0), Sense::hover());
    let painter = ui.painter();
    let y = rect.center().y;
    let stroke = Stroke::new(2.0, color);
    match mark {
        Mark::Dot => {
            painter.circle_filled(rect.center(), 5.0, color);
        }
        Mark::Line => {
            painter.line_segment([pos2(rect.left(), y), pos2(rect.right(), y)], stroke);
        }
        Mark::Dashed => {
            for i in 0..3 {
                let x = rect.left() + i as f32 * 9.0;
                painter.line_segment([pos2(x, y), pos2(x + 6.0, y)], stroke);
            }
        }
    }
}
