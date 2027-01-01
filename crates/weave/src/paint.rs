//! GPU で描く物の一覧（[`paint`]）: 糸・弧・結び目を、光る四角（三角 2 つ）の頂点の並びにする。描くのは `gl.rs`（wasm の時だけ）。
//!
//! 色の意味は Issue links（`crates/app/src/theme.rs`）と同じ: 課題の状態（進行中は水色・待ちは橙・未着手は灰・済みは暗い）・
//! 結びの種類（関わるは青・分けた一部は白っぽい青・待たされるは橙）・相手の種類（Jira の写しは青・GitHub の写しは紫・
//! t- の課題は青緑・ほかは灰）。地は Issue links と分けて、紫の夜にする（[`NIGHT`]）。上げた課題は白く太い糸。
//! 宝石・六芒星・散らばる粒・金・光の柱は描かない。
use local_issues_view_core::board::{Board, LinkKind, Peer, PeerKind, Status};

use crate::loom::{Arc, Loom};

/// 地（紫の夜）。`weave.css` の `--night` と同じ色。
pub const NIGHT: [f32; 3] = [0.071, 0.039, 0.122];

/// 頂点 1 つの数の並び: 位置（x, y。CSS の px）・四角の中の位置（u, v。-1〜1）・色（r, g, b, a）・形（0 は糸、1 は結び目）・
/// 明滅（0 か 1）。
pub const FLOATS: usize = 10;

/// 糸の形。
const THREAD: f32 = 0.0;
/// 結び目の形。
const KNOT: f32 = 1.0;

/// 色（0〜1）。
pub type Rgb = [f32; 3];

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

/// 上げた課題（白）。
const RAISED: Rgb = rgb(240, 240, 255);
const TODO: Rgb = rgb(160, 150, 190);
const IN_PROGRESS: Rgb = rgb(134, 197, 255);
const WAITING: Rgb = rgb(245, 158, 60);
const DONE: Rgb = rgb(84, 74, 110);
const RELATED: Rgb = rgb(77, 160, 240);
const PART_OF: Rgb = rgb(196, 206, 240);
const BLOCKED_BY: Rgb = rgb(235, 150, 64);
const JIRA: Rgb = rgb(76, 141, 255);
const GITHUB: Rgb = rgb(176, 140, 255);
const TASK: Rgb = rgb(104, 200, 184);
const EXTERNAL: Rgb = rgb(154, 164, 178);

/// 課題の状態の色。
pub fn status_color(status: Status) -> Rgb {
    match status {
        Status::Todo => TODO,
        Status::InProgress => IN_PROGRESS,
        Status::Waiting => WAITING,
        Status::Done => DONE,
    }
}

/// 結びの種類の色。
pub fn link_color(kind: LinkKind) -> Rgb {
    match kind {
        LinkKind::Related => RELATED,
        LinkKind::PartOf => PART_OF,
        LinkKind::BlockedBy => BLOCKED_BY,
    }
}

/// 相手の色（写しの道具か、t- の課題か、ほかの外の課題か）。
pub fn peer_color(peer: &Peer) -> Rgb {
    match peer.kind {
        PeerKind::Task => TASK,
        _ => tool_color(peer.tool.as_deref()),
    }
}

/// 外の課題の写しの道具の色（対の外の課題も使う）。
pub fn tool_color(tool: Option<&str>) -> Rgb {
    match tool {
        Some("jira") => JIRA,
        Some("github") => GITHUB,
        _ => EXTERNAL,
    }
}

/// CSS の色の字（`rgb(…)`）。HTML の字の色を、GPU の色と揃える。
pub fn css(color: Rgb) -> String {
    let [r, g, b] = color.map(|c| (c * 255.0).round() as u8);
    format!("rgb({r} {g} {b})")
}

/// 頂点の並び。
#[derive(Default)]
struct Paint {
    floats: Vec<f32>,
}

impl Paint {
    /// `a` から `b` への太さ `width` の光る糸（四角）。
    fn line(
        &mut self,
        a: (f32, f32),
        b: (f32, f32),
        width: f32,
        color: Rgb,
        alpha: f32,
        pulse: bool,
    ) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dy).max(0.001);
        // 糸の向きに直交する向き（太さの半分）。
        let (nx, ny) = (-dy / length * width / 2.0, dx / length * width / 2.0);
        let corners = [
            (a.0 + nx, a.1 + ny, -1.0),
            (a.0 - nx, a.1 - ny, 1.0),
            (b.0 + nx, b.1 + ny, -1.0),
            (b.0 - nx, b.1 - ny, 1.0),
        ];
        self.quad(
            corners.map(|(x, y, v)| (x, y, 0.0, v)),
            color,
            alpha,
            THREAD,
            pulse,
        );
    }

    /// `(x, y)` を真ん中にした半径 `r` の結び目。
    fn knot(&mut self, x: f32, y: f32, r: f32, color: Rgb, alpha: f32) {
        let corners = [
            (x - r, y - r, -1.0, -1.0),
            (x + r, y - r, 1.0, -1.0),
            (x - r, y + r, -1.0, 1.0),
            (x + r, y + r, 1.0, 1.0),
        ];
        self.quad(corners, color, alpha, KNOT, false);
    }

    /// 4 隅（左上・右上・左下・右下の順）を、三角 2 つにする。
    fn quad(
        &mut self,
        corners: [(f32, f32, f32, f32); 4],
        color: Rgb,
        alpha: f32,
        shape: f32,
        pulse: bool,
    ) {
        for n in [0, 1, 2, 1, 3, 2] {
            let (x, y, u, v) = corners[n];
            self.floats.extend_from_slice(&[
                x,
                y,
                u,
                v,
                color[0],
                color[1],
                color[2],
                alpha,
                shape,
                if pulse { 1.0 } else { 0.0 },
            ]);
        }
    }
}

/// 弧の折れ線の点（横の糸の右の端から張り出す、縦に長い半分の楕円）。
pub fn arc_points(loom: &Loom, arc: &Arc) -> Vec<(f32, f32)> {
    const STEPS: usize = 16;
    let (y0, y1) = (loom.rows[arc.from].y, loom.rows[arc.to].y);
    let (middle, half) = ((y0 + y1) / 2.0, (y1 - y0) / 2.0);
    let reach = Loom::reach(arc);
    (0..=STEPS)
        .map(|n| {
            let angle = std::f32::consts::PI * n as f32 / STEPS as f32;
            (
                loom.right + reach * angle.sin(),
                middle - half * angle.cos(),
            )
        })
        .collect()
}

/// Issue link table を描く頂点の並び（[`FLOATS`] ずつ）。`selected` は、選んだ課題の行（[`Loom::rows`] の番号）。
/// 選んでいれば、その糸と、結ぶ縦の糸・弧の向こうの糸・その結び目と弧を明るくし、ほかを少し沈める。
pub fn paint(board: &Board, loom: &Loom, selected: Option<usize>) -> Vec<f32> {
    let (near_columns, near_rows) = selected.map(|row| loom.linked(row)).unwrap_or_default();
    let lit_row = |row: usize| selected == Some(row) || near_rows.contains(&row);
    let lit_column = |column: usize| near_columns.contains(&column);
    // 選びが在る時の、明るくする物と沈める物の掛け目。
    let weight = |lit: bool| -> f32 {
        match (selected, lit) {
            (None, _) => 1.0,
            (Some(_), true) => 1.6,
            (Some(_), false) => 0.45,
        }
    };
    let top = crate::loom::HEAD - 12.0;
    let bottom = loom.height - crate::loom::FOOT + 12.0;
    let mut paint = Paint::default();

    // 縦の糸（相手の色。細く淡く）。
    for (c, column) in loom.columns.iter().enumerate() {
        let color = peer_color(&board.peers[column.peer]);
        let w = weight(lit_column(c));
        paint.line(
            (column.x, top),
            (column.x, bottom),
            3.0 * w.max(1.0),
            color,
            0.35 * w,
            false,
        );
    }
    // 横の糸（状態の色。上げた課題は白く太い。待ちは明滅）。
    for (r, row) in loom.rows.iter().enumerate() {
        let (color, width, alpha) = if row.raised {
            (RAISED, 7.0, 0.8)
        } else {
            (status_color(row.status), 4.0, 0.55)
        };
        let w = weight(lit_row(r));
        let wide = if selected == Some(r) {
            width + 3.0
        } else {
            width
        };
        paint.line(
            (crate::loom::LABEL, row.y),
            (loom.right, row.y),
            wide,
            color,
            alpha * w,
            row.waiting,
        );
    }
    // 右の弧（結びの種類の色）。
    for arc in &loom.arcs {
        let lit = selected.is_some_and(|row| arc.from == row || arc.to == row);
        let w = weight(lit);
        let color = link_color(arc.kind);
        let points = arc_points(loom, arc);
        for pair in points.windows(2) {
            paint.line(pair[0], pair[1], 3.0, color, 0.6 * w, false);
        }
    }
    // 結び目（結びの種類の色）。
    for knot in &loom.knots {
        let w = weight(selected == Some(knot.row));
        paint.knot(knot.x, knot.y, 9.0, link_color(knot.kind), 0.9 * w.min(1.2));
    }
    paint.floats
}

#[cfg(test)]
mod tests {
    use local_issues_view_core::query::Query;

    use super::*;
    use crate::loom::tests::board;

    /// 頂点の並びの、四角 1 つの数。
    const QUAD: usize = 6 * FLOATS;

    #[test]
    fn 糸と弧と結び目を四角にし_待ちの糸だけ明滅する() {
        let board = board();
        let loom = Loom::new(&board, &Query::default());
        let floats = paint(&board, &loom, None);
        // 縦の糸 3・横の糸 4・弧 3 本（16 の折れ線ずつ）・結び目 4。
        let quads = 3 + 4 + 3 * 16 + 4;
        assert_eq!(floats.len(), quads * QUAD);
        let pulsing: Vec<bool> = floats
            .chunks(QUAD)
            .skip(3)
            .take(4)
            .map(|quad| quad[FLOATS - 1] == 1.0)
            .collect();
        // 横の糸の並び: local-4・local-2（待ちの長さ）・local-1・local-3（待ち）。
        assert_eq!(pulsing, [false, true, false, true]);
        // 上げた local-4 の糸は白。
        let raised = &floats[3 * QUAD..4 * QUAD];
        assert_eq!(&raised[4..7], &RAISED);
        // 結び目は形 1。
        let last = &floats[floats.len() - QUAD..];
        assert_eq!(last[8], KNOT);
    }

    #[test]
    fn 選ぶと_その糸と結ぶ物を明るくし_ほかを沈める() {
        let board = board();
        let loom = Loom::new(&board, &Query::default());
        let plain = paint(&board, &loom, None);
        let picked = paint(&board, &loom, Some(1));
        let alpha = |floats: &[f32], quad: usize| floats[quad * QUAD + 7];
        // 縦の糸 1（t-ab12）は明るく、縦の糸 0 は沈む。
        assert!(alpha(&picked, 1) > alpha(&plain, 1));
        assert!(alpha(&picked, 0) < alpha(&plain, 0));
        // 横の糸: 選んだ行 1 と、弧の向こうの行 2・3 は明るく、行 0 は沈む。
        for row in [1, 2, 3] {
            assert!(alpha(&picked, 3 + row) > alpha(&plain, 3 + row), "{row}");
        }
        assert!(alpha(&picked, 3) < alpha(&plain, 3));
    }

    #[test]
    fn 弧は右の端から張り出し_両端は糸の高さ() {
        let board = board();
        let loom = Loom::new(&board, &Query::default());
        for arc in &loom.arcs {
            let points = arc_points(&loom, arc);
            let (first, last) = (points[0], points[points.len() - 1]);
            assert!((first.0 - loom.right).abs() < 0.01);
            assert!((first.1 - loom.rows[arc.from].y).abs() < 0.01);
            assert!((last.1 - loom.rows[arc.to].y).abs() < 0.01);
            let far = points.iter().map(|p| p.0).fold(0.0, f32::max);
            assert!((far - (loom.right + Loom::reach(arc))).abs() < 0.01);
        }
        assert_eq!(css(RAISED), "rgb(240 240 255)");
    }
}
