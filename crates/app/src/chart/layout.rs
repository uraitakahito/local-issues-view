//! Issue links の並べ方（画面にも GPU にも触れない計算）。
//!
//! - 床は、斜めから見た円（横に長い楕円）。大きさの元は [`Floor::unit`]（内の楕円の横の半径）。
//! - ローカルの課題は、内の楕円（[`INNER`]）の上に、課題の並び（`/api/board` の並びのまま）で、手前（真下から少し左）から右回りに置く。
//!   上げた課題は並びの頭なので、いちばん見やすい手前に来て、札を床の外の空いた所へ出せる。
//! - ローカルでない相手（外の課題と t- の課題）は、外の楕円（[`OUTER`]）の上に、`peers` の並びで置く。出すのは、出す課題の
//!   どれかが結んでいる相手だけ。
//! - 結びは、2 次のベジェの線。ローカルでない相手へは、上に持ち上げた弧（[`arc_control`]）、ローカルの課題どうしは、内の
//!   楕円の中を通る弦（[`chord_control`]）。親から子へも、弦と同じ形の線（[`Tie::Parent`]。親と子の両方を出す時だけ）。
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

use egui::{Pos2, Rect, Vec2, pos2, vec2};
use local_issues_view_core::board::{Board, LinkKind, PeerKind};

use crate::query::Query;

/// 内の楕円（課題を置く所）の形。横の半径を 1 とし、縦は床の傾き（[`Floor::tilt`]）を掛ける前の物。
pub const INNER: Vec2 = vec2(1.0, 1.0);
/// 外の楕円（ローカルでない相手を置く所）の形。
pub const OUTER: Vec2 = vec2(1.925, 2.0);
/// 床の円（内の楕円の何倍か）。いちばん外の円に目盛りを付ける。
pub const RINGS: [f32; 4] = [0.55, 1.0, 1.55, EDGE];
/// 床のいちばん外の円。
pub const EDGE: f32 = 2.12;
/// 名札のために、床の外に空ける幅（点）。横と縦。
const MARGIN: Vec2 = vec2(70.0, 56.0);
/// 床の傾き（縦の半径 ÷ 横の半径）の幅。小さいほど寝た床に見える。枠が縦に空いていれば、上の端まで起こす。
pub const TILT: [f32; 2] = [0.4, 0.6];

/// 床の中心と大きさ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub center: Pos2,
    /// 内の楕円の横の半径（点）。
    pub unit: f32,
    /// 縦の半径 ÷ 横の半径（[`TILT`] の幅の中）。
    pub tilt: f32,
}

impl Floor {
    /// 枠 `rect` に、床のいちばん外の円と名札が入る大きさと傾き。横いっぱいに広げ、縦に空きが在れば床を起こし（[`TILT`]
    /// の上の端まで）、縦が足りなければ、寝かせた床のまま小さくする。
    pub fn fit(rect: Rect) -> Self {
        let across = ((rect.width() * 0.5 - MARGIN.x) / EDGE).max(10.0);
        let down = (rect.height() * 0.5 - MARGIN.y).max(10.0) / EDGE;
        let [flat, upright] = TILT;
        let (unit, tilt) = if down >= across * flat {
            (across, (down / across).min(upright))
        } else {
            ((down / flat).max(10.0), flat)
        };
        Self {
            center: rect.center() + vec2(0.0, 12.0),
            unit,
            tilt,
        }
    }

    /// 形 `shape`（[`INNER`] など）の楕円の、横と縦の半径（点）。
    pub fn radii(&self, shape: Vec2) -> Vec2 {
        vec2(shape.x * self.unit, shape.y * self.unit * self.tilt)
    }

    /// 形 `shape` の楕円の上の、角 `angle`（右が 0、下回り）の所。
    pub fn at(&self, shape: Vec2, angle: f32) -> Pos2 {
        self.center + self.radii(shape) * vec2(angle.cos(), angle.sin())
    }
}

/// `n` 個のうち `i` 番目の課題の角。手前（真下から少し左）から右回り。
pub fn local_angle(i: usize, n: usize) -> f32 {
    i as f32 / n.max(1) as f32 * TAU + FRAC_PI_2 + 0.2
}

/// `n` 個のうち `i` 番目の相手の角。真上から右回り。
pub fn peer_angle(i: usize, n: usize) -> f32 {
    i as f32 / n.max(1) as f32 * TAU - FRAC_PI_2
}

/// 課題から外の相手への弧の、引く点（両端の間の上）。
pub fn arc_control(start: Pos2, end: Pos2, floor: &Floor) -> Pos2 {
    pos2(
        (start.x + end.x) * 0.5,
        start.y.min(end.y) - floor.unit * 0.3,
    )
}

/// ローカルの課題どうしの弦の、引く点（両端の間を、中心へ 3 割寄せ、少し沈める）。
pub fn chord_control(start: Pos2, end: Pos2, floor: &Floor) -> Pos2 {
    let middle = start.lerp(end, 0.5);
    middle.lerp(floor.center, 0.3) + vec2(0.0, floor.unit * 0.05)
}

/// 2 次のベジェの線を、`steps` 個の線分の端（`steps + 1` 個の点）にする。
pub fn bezier(start: Pos2, control: Pos2, end: Pos2, steps: usize) -> Vec<Pos2> {
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps.max(1) as f32;
            let u = 1.0 - t;
            let p = start.to_vec2() * (u * u)
                + control.to_vec2() * (2.0 * u * t)
                + end.to_vec2() * (t * t);
            p.to_pos2()
        })
        .collect()
}

/// 出す課題（`board.issues` の番号。並びのまま）。済みは `query.done` の時だけ、ほかは絞り（`query.only`）に合う物だけ。
pub fn visible(board: &Board, query: &Query) -> Vec<usize> {
    (0..board.issues.len())
        .filter(|&i| query.shows(&board.issues[i]))
        .collect()
}

/// 置いた物（`index` は、`board.issues` か `board.peers` の番号）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub index: usize,
    pub at: Pos2,
}

/// 線の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tie {
    /// 結び（種類つき）。
    Link(LinkKind),
    /// 親から子へ。
    Parent,
}

/// 結びの線 1 本。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    /// 結んだ課題（`board.issues` の番号。親から子への線では、親）。
    pub from: usize,
    pub kind: Tie,
    /// ローカルの課題どうしの弦か（親から子への線も弦）。
    pub chord: bool,
    pub start: Pos2,
    pub control: Pos2,
    pub end: Pos2,
}

/// Issue links の並び。
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub floor: Floor,
    pub issues: Vec<Spot>,
    pub peers: Vec<Spot>,
    pub edges: Vec<Edge>,
}

impl Layout {
    /// `board` を、枠 `rect` に並べる。出すのは [`visible`] の課題と、それが結ぶ相手だけ。
    pub fn new(board: &Board, query: &Query, rect: Rect) -> Self {
        let floor = Floor::fit(rect);
        let shown = visible(board, query);
        let issues: Vec<Spot> = shown
            .iter()
            .enumerate()
            .map(|(i, &index)| Spot {
                index,
                at: floor.at(INNER, local_angle(i, shown.len())),
            })
            .collect();
        let at_issue: HashMap<&str, Pos2> = issues
            .iter()
            .map(|spot| (board.issues[spot.index].key.as_str(), spot.at))
            .collect();
        let linked: Vec<usize> = (0..board.peers.len())
            .filter(|&p| {
                board.peers[p]
                    .from
                    .iter()
                    .any(|key| at_issue.contains_key(key.as_str()))
            })
            .collect();
        let peers: Vec<Spot> = linked
            .iter()
            .enumerate()
            .map(|(i, &index)| Spot {
                index,
                at: floor.at(OUTER, peer_angle(i, linked.len())),
            })
            .collect();
        let at_peer: HashMap<&str, Pos2> = peers
            .iter()
            .map(|spot| (board.peers[spot.index].target.as_str(), spot.at))
            .collect();
        let mut edges = Vec::new();
        for spot in &issues {
            let issue = &board.issues[spot.index];
            for link in &issue.links {
                let chord = link.peer == PeerKind::Local;
                let end = if chord {
                    at_issue
                        .get(link.target.as_str())
                        .filter(|_| link.target != issue.key)
                } else {
                    at_peer.get(link.target.as_str())
                };
                let Some(&end) = end else {
                    continue;
                };
                let control = if chord {
                    chord_control(spot.at, end, &floor)
                } else {
                    arc_control(spot.at, end, &floor)
                };
                edges.push(Edge {
                    from: spot.index,
                    kind: Tie::Link(link.kind),
                    chord,
                    start: spot.at,
                    control,
                    end,
                });
            }
        }
        // 親から子へ（どちらも出している時だけ）。
        let at_index: HashMap<&str, (usize, Pos2)> = issues
            .iter()
            .map(|spot| (board.issues[spot.index].key.as_str(), (spot.index, spot.at)))
            .collect();
        for spot in &issues {
            let issue = &board.issues[spot.index];
            let Some(&(parent, start)) = issue
                .parent
                .as_deref()
                .filter(|&parent| parent != issue.key)
                .and_then(|parent| at_index.get(parent))
            else {
                continue;
            };
            edges.push(Edge {
                from: parent,
                kind: Tie::Parent,
                chord: true,
                start,
                control: chord_control(start, spot.at, &floor),
                end: spot.at,
            });
        }
        Self {
            floor,
            issues,
            peers,
            edges,
        }
    }
}

/// 字の札を 1 つ置く: 候補（札の左上）を並びの順に試し、`bounds` に収まり、置いた物（`taken`）と重ならない初めの物を選ぶ。
/// どれも重なるか外に出るなら、重なりの広さ（外に出た分を含む）がいちばん小さい物（同じなら先の物）。選んだ枠は `taken` に足す。
/// 同じ値からは、いつも同じ所を選ぶ。
pub fn place(size: Vec2, candidates: &[Pos2], taken: &mut Vec<Rect>, bounds: Rect) -> Rect {
    let area = |r: Rect| r.width().max(0.0) * r.height().max(0.0);
    let cost = |rect: Rect| {
        let outside = area(rect) - area(rect.intersect(bounds));
        let overlap: f32 = taken.iter().map(|t| area(rect.intersect(*t))).sum();
        outside + overlap
    };
    let mut best: Option<(f32, Rect)> = None;
    for &min in candidates {
        let rect = Rect::from_min_size(min, size);
        let c = cost(rect);
        if c <= 0.0 {
            best = Some((0.0, rect));
            break;
        }
        if best.is_none_or(|(b, _)| c < b) {
            best = Some((c, rect));
        }
    }
    let rect = best.map_or(Rect::from_min_size(Pos2::ZERO, size), |(_, rect)| rect);
    taken.push(rect);
    rect
}

/// 字を `max` 字までにする（超えたら、`max - 1` 字と「…」）。
pub fn short(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_owned()
    } else {
        let mut cut: String = text.chars().take(max.saturating_sub(1)).collect();
        cut.push('…');
        cut
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use local_issues_view_core::board::{
        BoardIssue, BoardLink, Peer, Raised, Status, Wait, WaitKind,
    };

    use crate::query::Only;

    use super::*;

    fn issue(n: u32, status: Status, links: &[(&str, LinkKind)]) -> BoardIssue {
        BoardIssue {
            key: format!("local-{n}"),
            title: format!("見本の課題 {n}"),
            status,
            created_at: 1,
            raised: (n == 2).then(|| Raised {
                at: 2,
                by: "example-ceo".into(),
                words: "見本の言葉".into(),
                reason: None,
            }),
            expected_wait: None,
            links: links
                .iter()
                .map(|&(target, kind)| BoardLink {
                    target: target.into(),
                    kind,
                    peer: PeerKind::of(target),
                })
                .collect(),
            incoming: 0,
            counterpart: None,
            parent: None,
            children: 0,
            children_done: 0,
        }
    }

    /// 課題 3 つ（local-3 は済み）と、相手 2 つ（EXAMPLE-1 は local-3 だけが結ぶ）。
    pub(crate) fn board() -> Board {
        let peer = |target: &str, from: &[&str]| Peer {
            target: target.into(),
            kind: PeerKind::of(target),
            tool: None,
            url: None,
            title: None,
            state: None,
            from: from.iter().map(|&k| k.into()).collect(),
        };
        Board {
            as_of: 1,
            issues: vec![
                issue(
                    2,
                    Status::Todo,
                    &[
                        ("local-1", LinkKind::BlockedBy),
                        ("t-ab12", LinkKind::Related),
                    ],
                ),
                issue(1, Status::InProgress, &[("local-3", LinkKind::PartOf)]),
                issue(3, Status::Done, &[("EXAMPLE-1", LinkKind::Related)]),
            ],
            peers: vec![
                peer("t-ab12", &["local-2"]),
                peer("EXAMPLE-1", &["local-3"]),
            ],
        }
    }

    const RECT: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 700.0));
    const DONE: Query = Query {
        issue: None,
        done: true,
        only: Only::All,
    };

    #[test]
    fn 床は枠に入り_課題は内の楕円に_相手は外の楕円に置く() {
        let floor = Floor::fit(RECT);
        let edge = floor.radii(INNER * EDGE);
        assert!(floor.center.x - edge.x >= 0.0 && floor.center.x + edge.x <= 1000.0);
        assert!(floor.center.y - edge.y >= 0.0 && floor.center.y + edge.y <= 700.0);
        let layout = Layout::new(&board(), &DONE, RECT);
        for spot in &layout.issues {
            let d = (spot.at - floor.center) / floor.radii(INNER);
            assert!((d.length() - 1.0).abs() < 1e-4, "{spot:?}");
        }
        for spot in &layout.peers {
            let d = (spot.at - floor.center) / floor.radii(OUTER);
            assert!((d.length() - 1.0).abs() < 1e-4, "{spot:?}");
        }
        // 初めの相手は真上。
        let top = layout.peers[0].at;
        assert!((top.x - floor.center.x).abs() < 1e-3 && top.y < floor.center.y);
    }

    #[test]
    fn 縦に空いた枠では床を起こし_縦が足りなければ寝かせて小さくする() {
        let tall = Floor::fit(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 900.0)));
        assert_eq!(tall.tilt, TILT[1]);
        let flat = Floor::fit(Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 300.0)));
        assert_eq!(flat.tilt, TILT[0]);
        assert!(flat.unit < tall.unit);
        let between = Floor::fit(RECT);
        assert!(
            between.tilt > TILT[0] && between.tilt <= TILT[1],
            "{between:?}"
        );
    }

    #[test]
    fn 済みは出す時だけ_済みだけが結ぶ相手と_済みへの弦も隠す() {
        let board = board();
        let hidden = Layout::new(&board, &Query::default(), RECT);
        assert_eq!(visible(&board, &Query::default()), [0, 1]);
        assert_eq!(hidden.issues.len(), 2);
        assert_eq!(
            hidden.peers.iter().map(|s| s.index).collect::<Vec<_>>(),
            [0]
        );
        // local-2 → local-1（弦）と local-2 → t-ab12（弧）。local-1 → local-3 は、local-3 が隠れているので無い。
        let kinds: Vec<_> = hidden
            .edges
            .iter()
            .map(|e| (e.from, e.chord, e.kind))
            .collect();
        assert_eq!(
            kinds,
            [
                (0, true, Tie::Link(LinkKind::BlockedBy)),
                (0, false, Tie::Link(LinkKind::Related))
            ]
        );
        let shown = Layout::new(&board, &DONE, RECT);
        assert_eq!(shown.issues.len(), 3);
        assert_eq!(shown.peers.len(), 2);
        assert_eq!(shown.edges.len(), 4);
    }

    #[test]
    fn 絞りは上げた_待ち_外の課題に結ぶ課題だけを出し_隠れた課題の結びと相手も隠す() {
        let mut board = board();
        // local-1 は待ちの長さだけを持つ（状態は進行中）。
        board.issues[1].expected_wait = Some(Wait {
            kind: WaitKind::Build,
            minutes: 5,
        });
        let only = |only, done| Query {
            only,
            done,
            ..Query::default()
        };
        assert_eq!(visible(&board, &only(Only::Raised, true)), [0]);
        assert_eq!(visible(&board, &only(Only::Waiting, true)), [1]);
        // 外の課題: local-2（t-ab12）と local-3（EXAMPLE-1）。済みの local-3 は、済みを出す時だけ。
        assert_eq!(visible(&board, &only(Only::Outside, false)), [0]);
        assert_eq!(visible(&board, &only(Only::Outside, true)), [0, 2]);
        board.issues[2].status = Status::Waiting;
        assert_eq!(visible(&board, &only(Only::Waiting, false)), [1, 2]);
        // 上げた local-2 だけ: local-1 への弦は隠れ、t-ab12 への弧だけ。
        let raised = Layout::new(&board, &only(Only::Raised, true), RECT);
        assert_eq!(raised.peers.len(), 1);
        assert_eq!(raised.edges.len(), 1);
        assert!(!raised.edges[0].chord);
    }

    #[test]
    fn 親から子へは_どちらも出す時だけ弦の形の線を引く() {
        let mut board = board();
        // local-1 の親は local-2、済みの local-3 の親は local-1。
        board.issues[1].parent = Some("local-2".into());
        board.issues[2].parent = Some("local-1".into());
        let parents = |layout: &Layout| -> Vec<(usize, bool)> {
            layout
                .edges
                .iter()
                .filter(|e| e.kind == Tie::Parent)
                .map(|e| (e.from, e.chord))
                .collect()
        };
        let hidden = Layout::new(&board, &Query::default(), RECT);
        assert_eq!(parents(&hidden), [(0, true)]);
        let edge = hidden.edges.iter().find(|e| e.kind == Tie::Parent).unwrap();
        // 親（local-2）から子（local-1）へ。
        assert_eq!(
            (edge.start, edge.end),
            (hidden.issues[0].at, hidden.issues[1].at)
        );
        let shown = Layout::new(&board, &DONE, RECT);
        assert_eq!(parents(&shown), [(0, true), (1, true)]);
    }

    #[test]
    fn 弧は両端より上を通り_弦は中心へ寄る() {
        let floor = Floor::fit(RECT);
        let (a, b) = (pos2(300.0, 400.0), pos2(700.0, 350.0));
        let arc = arc_control(a, b, &floor);
        assert_eq!(arc.x, 500.0);
        assert!(arc.y < 350.0);
        // 弦は、内の楕円の上の 2 点（隣り合う課題）の間を、中心へ寄せる。
        let (p, q) = (floor.at(INNER, 0.0), floor.at(INNER, 1.0));
        let chord = chord_control(p, q, &floor);
        assert!((chord - floor.center).length() < (p.lerp(q, 0.5) - floor.center).length());
        let points = bezier(a, arc, b, 8);
        assert_eq!(points.len(), 9);
        assert_eq!((points[0], points[8]), (a, b));
        assert!(points[4].y < 350.0);
    }

    #[test]
    fn 札は重ならない初めの候補に置き_どれも重なれば重なりの小さい物() {
        let bounds = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
        let size = vec2(20.0, 10.0);
        let mut taken = vec![Rect::from_min_size(pos2(10.0, 10.0), vec2(20.0, 10.0))];
        let candidates = [
            pos2(15.0, 12.0),
            pos2(90.0, 50.0),
            pos2(40.0, 10.0),
            pos2(60.0, 60.0),
        ];
        // 初めは置いた物と重なり、次は外に出るので、3 つ目。
        let first = place(size, &candidates, &mut taken, bounds);
        assert_eq!(first.min, pos2(40.0, 10.0));
        assert_eq!(taken.len(), 2);
        // 同じ候補をもう 1 度: 3 つ目は今置いた物と重なるので、4 つ目。
        let second = place(size, &candidates, &mut taken, bounds);
        assert_eq!(second.min, pos2(60.0, 60.0));
        // どれも重なる: 重なりのいちばん小さい物。
        let third = place(
            size,
            &[pos2(10.0, 10.0), pos2(25.0, 15.0)],
            &mut taken,
            bounds,
        );
        assert_eq!(third.min, pos2(25.0, 15.0));
    }

    #[test]
    fn 長い字は切る() {
        assert_eq!(short("見本の課題", 5), "見本の課題");
        assert_eq!(short("見本の課題 A", 5), "見本の課…");
    }
}
