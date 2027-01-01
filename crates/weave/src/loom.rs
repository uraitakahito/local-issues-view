//! Issue link table の並べ方（[`Loom`]）: 横の糸・縦の糸・結び目・右の弧の位置。HTML の字の置き場所も、GPU で描く物も、ここの数を使う。
//!
//! - 横の糸（[`Row`]）: 出す課題（済みと絞りを掛けた後）を、`/api/board` の並びのまま上から（子の課題は親の直後）。並べ替えない。
//!   子の課題の名は、親を出している時だけ字下げする（[`Row::depth`]）。
//! - 縦の糸（[`Column`]）: ローカルでない相手（外の課題と t- の課題）のうち、出す課題のどれかが結ぶ物を、`peers` の並びで左から。
//!   糸の下に、その相手に結ぶ出す課題の数（[`Column::count`]）。
//! - 結び目（[`Knot`]）: 出す課題から、ローカルでない相手への結び 1 つに 1 つ（同じ相手への結びが 2 つ在れば、横に少しずらして 2 つ）。
//! - 右の弧（[`Arc`]）: 出す課題どうしの結び 1 つに 1 本。横の糸の右の端を括る。短い弧ほど内に、重なる弧は外へ逃がす。
//!
//! 位置は CSS の px（左上が原点、下へ y が増える）。
use std::collections::HashMap;

use local_issues_view_core::board::{Board, LinkKind, PeerKind, Status};
use local_issues_view_core::query::{Only, Query};

/// 横の糸の名（HTML の字）の幅。
pub const LABEL: f32 = 280.0;
/// 縦の糸の名（斜めの字）を置く上の帯の高さ。
pub const HEAD: f32 = 120.0;
/// 横の糸の間。
pub const ROW: f32 = 34.0;
/// 縦の糸の間。
pub const COL: f32 = 56.0;
/// 名と縦の糸の間・縦の糸と右の弧の間の空き。
pub const GAP: f32 = 28.0;
/// 右の弧の 1 段の張り出し。
pub const ARC: f32 = 16.0;
/// 下の数（縦の糸ごとの課題の数）を置く帯の高さ。
pub const FOOT: f32 = 44.0;
/// 同じ相手への 2 つ目からの結び目を、横にずらす長さ。
pub const SPREAD: f32 = 10.0;
/// 結び目を押した、とみなす半径。
pub const KNOT_HIT: f32 = 12.0;
/// 横の幅の下限（課題が少なくても、上の帯の絞りなどと釣り合う）。
pub const MIN_WIDTH: f32 = 640.0;

/// 横の糸 1 本（出す課題 1 つ）。
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// `board.issues` の番号。
    pub issue: usize,
    /// 糸の高さ（真ん中）。
    pub y: f32,
    pub status: Status,
    /// 上げた印が在る（白く太い糸）。
    pub raised: bool,
    /// 待ち（状態が待ちか、待ちの長さと種類が在る。絞りの「待ち」と同じ）。糸がゆっくり明滅する。
    pub waiting: bool,
    /// 名の字下げの段（親を出している子は、親の 1 つ下）。
    pub depth: usize,
}

/// 縦の糸 1 本（ローカルでない相手 1 つ）。
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    /// `board.peers` の番号。
    pub peer: usize,
    /// 糸の横の位置。
    pub x: f32,
    /// この相手に結ぶ、出す課題の数。
    pub count: usize,
}

/// 結び目 1 つ。
#[derive(Clone, Debug, PartialEq)]
pub struct Knot {
    /// [`Loom::rows`] の番号。
    pub row: usize,
    /// [`Loom::columns`] の番号。
    pub column: usize,
    pub kind: LinkKind,
    pub x: f32,
    pub y: f32,
}

/// 右の弧 1 本（ローカルの課題どうしの結び）。
#[derive(Clone, Debug, PartialEq)]
pub struct Arc {
    /// 結んだ課題の行（[`Loom::rows`] の番号）。
    pub from: usize,
    /// 結ばれた課題の行。
    pub to: usize,
    pub kind: LinkKind,
    /// 内から数えた段（0 が横の糸の端にいちばん近い）。
    pub depth: usize,
}

/// 押した所。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// 横の糸か、その上の結び目（[`Loom::rows`] の番号）。
    Row(usize),
    /// 糸の無い所。
    Ground,
}

/// Issue link table の並び。
#[derive(Clone, Debug, PartialEq)]
pub struct Loom {
    pub rows: Vec<Row>,
    pub columns: Vec<Column>,
    pub knots: Vec<Knot>,
    pub arcs: Vec<Arc>,
    /// 横の糸の右の端（右の弧の付け根）。
    pub right: f32,
    pub width: f32,
    pub height: f32,
}

impl Loom {
    /// `board` を、URL の引数 `query`（済みと絞り）で並べる。
    pub fn new(board: &Board, query: &Query) -> Self {
        let depths = board.depths(|issue| query.shows(issue));
        let rows: Vec<Row> = board
            .issues
            .iter()
            .enumerate()
            .filter(|(_, issue)| query.shows(issue))
            .enumerate()
            .map(|(n, (i, issue))| Row {
                issue: i,
                y: HEAD + ROW * (n as f32 + 0.5),
                status: issue.status,
                raised: issue.raised.is_some(),
                waiting: Only::Waiting.keeps(issue),
                depth: depths[i],
            })
            .collect();
        let row_of: HashMap<&str, usize> = rows
            .iter()
            .enumerate()
            .map(|(n, row)| (board.issues[row.issue].key.as_str(), n))
            .collect();

        // 縦の糸: 出す課題のどれかが結ぶ相手だけ。数は、結ぶ出す課題の数。
        let mut columns = Vec::new();
        for (p, peer) in board.peers.iter().enumerate() {
            let count = peer
                .from
                .iter()
                .filter(|key| row_of.contains_key(key.as_str()))
                .count();
            if count > 0 {
                columns.push(Column {
                    peer: p,
                    x: LABEL + GAP + COL * (columns.len() as f32 + 0.5),
                    count,
                });
            }
        }
        let column_of: HashMap<&str, usize> = columns
            .iter()
            .enumerate()
            .map(|(n, column)| (board.peers[column.peer].target.as_str(), n))
            .collect();
        let right = LABEL + GAP + COL * columns.len() as f32 + GAP;

        let mut knots = Vec::new();
        let mut arcs = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            let issue = &board.issues[row.issue];
            // 同じ相手への結びの数（結び目を横にずらす）。
            let mut seen: HashMap<usize, usize> = HashMap::new();
            for link in &issue.links {
                if link.peer == PeerKind::Local {
                    if let Some(&to) = row_of.get(link.target.as_str())
                        && to != r
                    {
                        arcs.push(Arc {
                            from: r,
                            to,
                            kind: link.kind,
                            depth: 0,
                        });
                    }
                } else if let Some(&c) = column_of.get(link.target.as_str()) {
                    let nth = seen.entry(c).or_insert(0);
                    knots.push(Knot {
                        row: r,
                        column: c,
                        kind: link.kind,
                        x: columns[c].x + SPREAD * *nth as f32,
                        y: row.y,
                    });
                    *nth += 1;
                }
            }
        }
        stack(&mut arcs);
        let depth = arcs.iter().map(|arc| arc.depth + 1).max().unwrap_or(0);
        let width = (right + ARC * depth as f32 + GAP).max(MIN_WIDTH);
        let height = HEAD + ROW * rows.len() as f32 + FOOT;
        Self {
            rows,
            columns,
            knots,
            arcs,
            right,
            width,
            height,
        }
    }

    /// 弧の、内から外への張り出し（横の糸の右の端から）。
    pub fn reach(arc: &Arc) -> f32 {
        ARC * (arc.depth as f32 + 1.0)
    }

    /// 位置 `(x, y)` を押した物。名（HTML の字）の上は、字の側が受けるので、ここには来ない。
    pub fn hit(&self, x: f32, y: f32) -> Hit {
        if let Some(knot) = self
            .knots
            .iter()
            .find(|knot| (knot.x - x).hypot(knot.y - y) <= KNOT_HIT)
        {
            return Hit::Row(knot.row);
        }
        let band = HEAD..HEAD + ROW * self.rows.len() as f32;
        if band.contains(&y) && x <= self.right {
            let n = ((y - HEAD) / ROW) as usize;
            return Hit::Row(n.min(self.rows.len() - 1));
        }
        Hit::Ground
    }

    /// 行 `row` の課題と結ぶ、縦の糸と行（選んだ課題の糸と一緒に明るくする物）。
    pub fn linked(&self, row: usize) -> (Vec<usize>, Vec<usize>) {
        let mut columns: Vec<usize> = self
            .knots
            .iter()
            .filter(|knot| knot.row == row)
            .map(|knot| knot.column)
            .collect();
        columns.dedup();
        let mut rows: Vec<usize> = self
            .arcs
            .iter()
            .filter_map(|arc| {
                if arc.from == row {
                    Some(arc.to)
                } else if arc.to == row {
                    Some(arc.from)
                } else {
                    None
                }
            })
            .collect();
        rows.sort_unstable();
        rows.dedup();
        (columns, rows)
    }
}

/// 弧の段を決める: 短い弧から順に、重なる弧の無いいちばん内の段に置く（端を分け合う弧も、重なりとみなす）。
fn stack(arcs: &mut [Arc]) {
    let span = |arc: &Arc| (arc.from.min(arc.to), arc.from.max(arc.to));
    let mut order: Vec<usize> = (0..arcs.len()).collect();
    order.sort_by_key(|&n| {
        let (low, high) = span(&arcs[n]);
        (high - low, low, n)
    });
    let mut placed: Vec<(usize, usize, usize)> = Vec::new();
    for n in order {
        let (low, high) = span(&arcs[n]);
        let depth = (0..)
            .find(|&depth| {
                !placed
                    .iter()
                    .any(|&(d, l, h)| d == depth && low <= h && l <= high)
            })
            .unwrap_or(0);
        arcs[n].depth = depth;
        placed.push((depth, low, high));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use local_issues_view_core::board::{BoardIssue, BoardLink, Peer, Raised, Wait, WaitKind};

    use super::*;

    fn link(target: &str, kind: LinkKind) -> BoardLink {
        BoardLink {
            target: target.into(),
            kind,
            peer: PeerKind::of(target),
        }
    }

    fn issue(n: u32, status: Status, links: Vec<BoardLink>) -> BoardIssue {
        BoardIssue {
            key: format!("local-{n}"),
            title: format!("見本の課題 {n}"),
            status,
            created_at: 1,
            raised: None,
            expected_wait: None,
            links,
            incoming: 0,
            counterpart: None,
            parent: None,
            children: 0,
            children_done: 0,
        }
    }

    fn peer(target: &str, from: &[&str]) -> Peer {
        Peer {
            target: target.into(),
            kind: PeerKind::of(target),
            tool: None,
            url: None,
            title: None,
            state: None,
            from: from.iter().map(|&key| key.to_owned()).collect(),
        }
    }

    /// 作り物の課題 5 つ（並びは一覧のまま: 上げた local-4 が頭）。local-5 は済み、local-2 は待ちの長さが在る。
    pub(crate) fn board() -> Board {
        let mut four = issue(
            4,
            Status::Todo,
            vec![
                link("EXAMPLE-2", LinkKind::Related),
                link("local-1", LinkKind::Related),
            ],
        );
        four.raised = Some(Raised {
            at: 2,
            by: "example-ceo".into(),
            words: "見本の言葉 4".into(),
            reason: None,
        });
        let mut two = issue(
            2,
            Status::Todo,
            vec![
                link("local-3", LinkKind::BlockedBy),
                link("t-ab12", LinkKind::Related),
                link("t-ab12", LinkKind::BlockedBy),
            ],
        );
        two.expected_wait = Some(Wait {
            kind: WaitKind::Build,
            minutes: 20,
        });
        Board {
            as_of: 1,
            issues: vec![
                four,
                two,
                issue(
                    1,
                    Status::InProgress,
                    vec![
                        link("EXAMPLE-1", LinkKind::PartOf),
                        link("local-2", LinkKind::Related),
                    ],
                ),
                issue(3, Status::Waiting, vec![]),
                issue(
                    5,
                    Status::Done,
                    vec![
                        link("local-1", LinkKind::PartOf),
                        link("EXAMPLE-3", LinkKind::Related),
                    ],
                ),
            ],
            peers: vec![
                peer("EXAMPLE-2", &["local-4"]),
                peer("t-ab12", &["local-2"]),
                peer("EXAMPLE-1", &["local-1"]),
                peer("EXAMPLE-3", &["local-5"]),
            ],
        }
    }

    fn keys(board: &Board, loom: &Loom) -> Vec<String> {
        loom.rows
            .iter()
            .map(|row| board.issues[row.issue].key.clone())
            .collect()
    }

    fn targets(board: &Board, loom: &Loom) -> Vec<String> {
        loom.columns
            .iter()
            .map(|column| board.peers[column.peer].target.clone())
            .collect()
    }

    #[test]
    fn 横の糸は_一覧の並びのまま済みを隠し_縦の糸は出す課題が結ぶ相手だけ() {
        let board = board();
        let loom = Loom::new(&board, &Query::default());
        assert_eq!(
            keys(&board, &loom),
            ["local-4", "local-2", "local-1", "local-3"]
        );
        // 済みの local-5 だけが結ぶ EXAMPLE-3 は出さない。
        assert_eq!(targets(&board, &loom), ["EXAMPLE-2", "t-ab12", "EXAMPLE-1"]);
        assert_eq!(
            loom.columns.iter().map(|c| c.count).collect::<Vec<_>>(),
            [1, 1, 1]
        );
        // 結び目はローカルでない結び 1 つに 1 つ（local-2 から t-ab12 へは 2 つ。横にずらす）。
        assert_eq!(loom.knots.len(), 4);
        let double: Vec<&Knot> = loom.knots.iter().filter(|k| k.row == 1).collect();
        assert_eq!(double.len(), 2);
        assert_eq!(double[1].x - double[0].x, SPREAD);
        assert_eq!(double[0].kind, LinkKind::Related);
        // 弧: local-4→local-1・local-2→local-3・local-1→local-2。済みの local-5 からの弧は無い。
        assert_eq!(loom.arcs.len(), 3);
        let rows = &loom.rows;
        assert!(rows[0].raised && !rows[0].waiting);
        // 待ちは、待ちの長さが在る local-2 と、状態が待ちの local-3。
        assert!(rows[1].waiting && rows[3].waiting && !rows[2].waiting);
        assert_eq!(rows[1].y - rows[0].y, ROW);
        assert!(loom.columns[0].x > LABEL && loom.right > loom.columns[2].x);
        assert!(loom.width >= MIN_WIDTH);
        assert_eq!(loom.height, HEAD + ROW * 4.0 + FOOT);
    }

    #[test]
    fn 済みも出すと_済みの課題と_それだけが結ぶ相手と弧も出す() {
        let board = board();
        let query = Query::parse("done=1");
        let loom = Loom::new(&board, &query);
        assert_eq!(loom.rows.len(), 5);
        assert_eq!(
            targets(&board, &loom),
            ["EXAMPLE-2", "t-ab12", "EXAMPLE-1", "EXAMPLE-3"]
        );
        assert_eq!(loom.knots.len(), 5);
        assert_eq!(loom.arcs.len(), 4);
    }

    #[test]
    fn 絞りは隠れた課題の結び目と弧と_それだけが結ぶ相手も隠す() {
        let board = board();
        let loom = Loom::new(&board, &Query::parse("only=waiting"));
        assert_eq!(keys(&board, &loom), ["local-2", "local-3"]);
        assert_eq!(targets(&board, &loom), ["t-ab12"]);
        assert_eq!(loom.knots.len(), 2);
        assert_eq!(loom.arcs.len(), 1);
        let loom = Loom::new(&board, &Query::parse("only=outside"));
        assert_eq!(keys(&board, &loom), ["local-4", "local-2", "local-1"]);
        let loom = Loom::new(&board, &Query::parse("only=raised"));
        assert_eq!(keys(&board, &loom), ["local-4"]);
        assert!(loom.arcs.is_empty());
    }

    #[test]
    fn 子の名は_親を出している時だけ字下げする() {
        let mut board = board();
        // local-3 の親は local-1（その前の行）、済みの local-5 の子として local-6 を足す。
        board.issues[3].parent = Some("local-1".into());
        let mut six = issue(6, Status::Todo, vec![]);
        six.parent = Some("local-5".into());
        board.issues.push(six);
        let depths = |loom: &Loom| loom.rows.iter().map(|row| row.depth).collect::<Vec<_>>();
        let loom = Loom::new(&board, &Query::default());
        assert_eq!(
            keys(&board, &loom).last().map(String::as_str),
            Some("local-6")
        );
        assert_eq!(depths(&loom), [0, 0, 0, 1, 0]);
        // 済みの local-5 も出すと、local-6 は local-5 の下に下がる。
        let loom = Loom::new(&board, &Query::parse("done=1"));
        assert_eq!(depths(&loom), [0, 0, 0, 1, 0, 1]);
        // 絞りで親が隠れると、字下げしない。
        let loom = Loom::new(&board, &Query::parse("only=waiting"));
        assert_eq!(keys(&board, &loom), ["local-2", "local-3"]);
        assert_eq!(depths(&loom), [0, 0]);
    }

    #[test]
    fn 重なる弧は外の段へ_短い弧ほど内() {
        let mut arcs: Vec<Arc> = [(0, 3), (0, 1), (1, 2), (4, 5)]
            .into_iter()
            .map(|(from, to)| Arc {
                from,
                to,
                kind: LinkKind::Related,
                depth: 9,
            })
            .collect();
        stack(&mut arcs);
        let depths: Vec<usize> = arcs.iter().map(|arc| arc.depth).collect();
        // 0-1 と 1-2 は端を分け合うので段を分ける。4-5 は重ならないので内。0-3 はその外。
        assert_eq!(depths, [2, 0, 1, 0]);
        assert_eq!(Loom::reach(&arcs[0]), ARC * 3.0);
    }

    #[test]
    fn 押した所は_結び目か横の糸なら課題_ほかは地() {
        let board = board();
        let loom = Loom::new(&board, &Query::default());
        let knot = &loom.knots[0];
        assert_eq!(loom.hit(knot.x + 3.0, knot.y - 3.0), Hit::Row(knot.row));
        assert_eq!(loom.hit(LABEL + 4.0, loom.rows[2].y + 5.0), Hit::Row(2));
        assert_eq!(loom.hit(LABEL + 4.0, 10.0), Hit::Ground);
        assert_eq!(loom.hit(LABEL + 4.0, loom.height - 2.0), Hit::Ground);
        assert_eq!(loom.hit(loom.right + 1.0, loom.rows[0].y), Hit::Ground);
    }

    #[test]
    fn 選んだ行と結ぶのは_結び目の縦の糸と_弧の向こうの行() {
        let board = board();
        let loom = Loom::new(&board, &Query::default());
        // local-2（行 1）: t-ab12（列 1）と、弧で local-3（行 3）・local-1（行 2）。
        assert_eq!(loom.linked(1), (vec![1], vec![2, 3]));
        assert_eq!(loom.linked(3), (vec![], vec![1]));
    }
}
