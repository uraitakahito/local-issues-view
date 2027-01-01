//! 光る物の一覧（GPU に渡す値。形は `glow.wgsl` の頭に書いた物）。
//!
//! 長さは、みな描く枠の左上を 0 とした点。色は足し算で重ねるので、強さ（`color[3]`）で明るさを決める。
//! 描く順（地 → 床 → 結び → 上げた環 → 点）は、足し算なので見た目には効かないが、並びを決めておく。
use egui::{Color32, Pos2, Rect, Vec2, vec2};
use local_issues_view_core::board::{Board, LinkKind, Status};

use super::layout::{EDGE, INNER, Layout, RINGS, Tie, bezier};
use super::{PeerLook, link_color, status_color};
use crate::theme;

/// 種類（`b[1]`）。
const LINE: f32 = 0.0;
const POINT: f32 = 1.0;
const RING: f32 = 2.0;
const GROUND: f32 = 3.0;

/// 弧と弦の線分の数。
const STEPS: usize = 24;
/// 床の円の目盛りの数（8 つごとに長い）。
const TICKS: usize = 96;

/// 光る物 1 つ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub color: [f32; 4],
}

fn rgba(color: Color32, power: f32) -> [f32; 4] {
    let [r, g, b, _] = color.to_array();
    let unit = |c: u8| f32::from(c) / 255.0;
    [unit(r), unit(g), unit(b), power]
}

/// 一覧を作る物（枠の左上と大きさを覚える）。
struct Scene {
    origin: Pos2,
    view: Vec2,
    glows: Vec<Glow>,
}

impl Scene {
    fn push(&mut self, a: [f32; 4], half: f32, kind: f32, color: [f32; 4]) {
        self.glows.push(Glow {
            a,
            b: [half, kind, self.view.x, self.view.y],
            color,
        });
    }

    fn local(&self, p: Pos2) -> Vec2 {
        p - self.origin
    }

    fn line(&mut self, from: Pos2, to: Pos2, half: f32, color: [f32; 4]) {
        let (p, q) = (self.local(from), self.local(to));
        self.push([p.x, p.y, q.x, q.y], half, LINE, color);
    }

    fn point(&mut self, at: Pos2, radius: f32, color: [f32; 4]) {
        let p = self.local(at);
        self.push([p.x, p.y, radius, radius], 0.0, POINT, color);
    }

    fn ring(&mut self, at: Pos2, radii: Vec2, half: f32, color: [f32; 4]) {
        let p = self.local(at);
        self.push([p.x, p.y, radii.x, radii.y], half, RING, color);
    }

    /// ベジェの線。`dashed` なら、線分を 1 つおきに抜く。
    fn curve(&mut self, points: &[Pos2], half: f32, color: [f32; 4], dashed: bool) {
        for (i, pair) in points.windows(2).enumerate() {
            if !(dashed && i % 2 == 1) {
                self.line(pair[0], pair[1], half, color);
            }
        }
    }
}

/// Issue links の光る物。`selected` は選んだ課題の番号（その課題の結びを太く明るくし、点に輪を付ける）。
pub fn scene(layout: &Layout, board: &Board, selected: Option<&str>, rect: Rect) -> Vec<Glow> {
    let mut scene = Scene {
        origin: rect.min,
        view: rect.size(),
        glows: Vec::new(),
    };
    let floor = &layout.floor;
    let center = scene.local(floor.center);
    let reach = floor.radii(INNER * EDGE) * 1.2;
    scene.push(
        [center.x, center.y, reach.x, reach.y * 2.0],
        0.0,
        GROUND,
        rgba(theme::FLOOR_GLOW, 1.0),
    );

    // 床の円と目盛り。
    let floor_ink = rgba(theme::FLOOR, 1.0);
    for k in RINGS {
        scene.ring(floor.center, floor.radii(INNER * k), 1.6, floor_ink);
    }
    for i in 0..TICKS {
        let angle = i as f32 / TICKS as f32 * std::f32::consts::TAU;
        let long = if i % 8 == 0 { 0.1 } else { 0.04 };
        let from = floor.at(INNER * EDGE, angle);
        let to = floor.at(INNER * (EDGE + long), angle);
        scene.line(from, to, 1.3, rgba(theme::FLOOR, 1.2));
    }

    // 結びと、親から子への線。
    let is_selected = |index: usize| selected == Some(board.issues[index].key.as_str());
    for edge in &layout.edges {
        let (color, power, dashed) = match edge.kind {
            Tie::Link(kind) => {
                let power = match kind {
                    LinkKind::Related => 0.38,
                    LinkKind::PartOf => 0.55,
                    LinkKind::BlockedBy => 0.75,
                };
                (link_color(kind), power, kind == LinkKind::BlockedBy)
            }
            Tie::Parent => (theme::FAMILY, 0.5, false),
        };
        let (half, power) = if is_selected(edge.from) {
            (4.5, (power * 1.8_f32).min(1.0))
        } else {
            (3.0, power)
        };
        let points = bezier(edge.start, edge.control, edge.end, STEPS);
        scene.curve(&points, half, rgba(color, power), dashed);
    }

    // 上げた印: 白い光の環 2 重。選んだ課題: 青い輪。
    for spot in &layout.issues {
        let issue = &board.issues[spot.index];
        if issue.raised.is_some() {
            for (k, power) in [(1.0, 0.9), (1.6, 0.45)] {
                scene.ring(
                    spot.at,
                    vec2(26.0, 11.0) * k,
                    2.4,
                    rgba(theme::RAISED, power),
                );
            }
        }
        if is_selected(spot.index) {
            scene.ring(spot.at, vec2(16.0, 16.0), 2.0, rgba(theme::ACCENT, 0.9));
        }
    }

    // 点。
    for spot in &layout.issues {
        let issue = &board.issues[spot.index];
        let radius = if issue.raised.is_some() { 26.0 } else { 20.0 };
        let power = if issue.status == Status::Done {
            0.7
        } else {
            1.0
        };
        scene.point(spot.at, radius, rgba(status_color(issue.status), power));
    }
    for spot in &layout.peers {
        let look = PeerLook::of(&board.peers[spot.index]);
        scene.point(spot.at, 15.0, rgba(look.color(), 1.0));
    }
    scene.glows
}

#[cfg(test)]
mod tests {
    use egui::pos2;

    use super::*;
    use crate::chart::layout::tests::board;

    #[test]
    fn 地と床と結びと点を並べ_待たされるは破線で_上げた課題に環を付ける() {
        let rect = Rect::from_min_max(pos2(100.0, 50.0), pos2(1100.0, 750.0));
        let board = board();
        let layout = Layout::new(&board, &crate::query::Query::default(), rect);
        let glows = scene(&layout, &board, None, rect);
        let count = |kind: f32| glows.iter().filter(|g| g.b[1] == kind).count();
        assert_eq!(count(GROUND), 1);
        // 床の円 4 つと、上げた local-2 の環 2 つ。
        assert_eq!(count(RING), 4 + 2);
        // 課題 2 つと相手 1 つ。
        assert_eq!(count(POINT), 3);
        // 目盛りと、弦（待たされる。破線で半分）と弧（関わる）。
        assert_eq!(count(LINE), TICKS + STEPS / 2 + STEPS);
        // 枠の大きさを添え、点は枠の左上からの長さ。
        assert!(glows.iter().all(|g| g.b[2] == 1000.0 && g.b[3] == 700.0));
        let first = layout.issues[0].at - rect.min;
        assert!(
            glows
                .iter()
                .any(|g| g.b[1] == POINT && g.a[0] == first.x && g.a[1] == first.y)
        );

        let picked = scene(&layout, &board, Some("local-2"), rect);
        assert_eq!(picked.iter().filter(|g| g.b[1] == RING).count(), 4 + 2 + 1);
        assert!(picked.iter().any(|g| g.b[1] == LINE && g.b[0] == 4.5));

        // 親から子への線は、破線にしない（local-1 の親を local-2 にすると、線分が STEPS 本増える）。
        let mut board = board;
        board.issues[1].parent = Some("local-2".into());
        let layout = Layout::new(&board, &crate::query::Query::default(), rect);
        let glows = scene(&layout, &board, None, rect);
        let lines = glows.iter().filter(|g| g.b[1] == LINE).count();
        assert_eq!(lines, TICKS + STEPS / 2 + STEPS + STEPS);
    }
}
