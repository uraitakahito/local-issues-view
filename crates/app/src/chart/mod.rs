//! Issue links（`/`）: 課題を床の内の楕円に、ローカルでない相手を外の楕円に置き、結びを光る線で描く。
//!
//! - [`layout`]: 並べる計算（画面にも GPU にも触れない）。
//! - [`glow`]: 並びから、光る点・線・環・地の一覧を作る（GPU に渡す値）。
//! - [`draw`]: egui の枠に描く。光る物は GPU（`gpu`）に頼み、名札と押す所は egui で描く。
//! - `gpu`（wasm の時だけ）: 光る物を、egui-wgpu の paint callback と、自前の WGSL（`glow.wgsl`）で描く。
//!
//! 色と名は、ここの小さな関数で決める（凡例・右の板も使う）。
pub mod draw;
pub mod glow;
#[cfg(target_arch = "wasm32")]
pub mod gpu;
pub mod layout;

use egui::Color32;
use local_issues_view_core::board::{Counterpart, LinkKind, Peer, PeerKind, Status};

use crate::i18n::t;
use crate::theme;

/// 課題の状態の色。
pub fn status_color(status: Status) -> Color32 {
    match status {
        Status::Todo => theme::TODO,
        Status::InProgress => theme::IN_PROGRESS,
        Status::Waiting => theme::WAITING,
        Status::Done => theme::DONE,
    }
}

/// 課題の状態の名。
pub fn status_name(status: Status) -> String {
    match status {
        Status::Todo => t("status-todo"),
        Status::InProgress => t("status-in-progress"),
        Status::Waiting => t("status-waiting"),
        Status::Done => t("status-done"),
    }
}

/// 結びの種類の色。
pub fn link_color(kind: LinkKind) -> Color32 {
    match kind {
        LinkKind::Related => theme::RELATED,
        LinkKind::PartOf => theme::PART_OF,
        LinkKind::BlockedBy => theme::BLOCKED_BY,
    }
}

/// 結びの種類の名。
pub fn link_name(kind: LinkKind) -> String {
    match kind {
        LinkKind::Related => t("link-related"),
        LinkKind::PartOf => t("link-part-of"),
        LinkKind::BlockedBy => t("link-blocked-by"),
    }
}

/// ローカルでない相手の分け方（色と凡例の名）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeerLook {
    Jira,
    GitHub,
    Task,
    External,
}

impl PeerLook {
    pub const ALL: [Self; 4] = [Self::Jira, Self::GitHub, Self::Task, Self::External];

    /// 相手の種類と、外の課題の写しの道具（`jira`・`github`）から決める。
    pub fn of(peer: &Peer) -> Self {
        match peer.kind {
            PeerKind::Task => Self::Task,
            _ => Self::tool(peer.tool.as_deref()),
        }
    }

    /// 外の課題の写しの道具から決める（対の外の課題も使う）。
    pub fn tool(tool: Option<&str>) -> Self {
        match tool {
            Some("jira") => Self::Jira,
            Some("github") => Self::GitHub,
            _ => Self::External,
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            Self::Jira => theme::JIRA,
            Self::GitHub => theme::GITHUB,
            Self::Task => theme::TASK,
            Self::External => theme::EXTERNAL,
        }
    }

    pub fn name(self) -> String {
        match self {
            Self::Jira => t("peer-jira"),
            Self::GitHub => t("peer-github"),
            Self::Task => t("peer-task"),
            Self::External => t("peer-external"),
        }
    }
}

/// 対の札の字（`Jira EXAMPLE-1`・`GitHub example/repo#1`）。色だけに頼らず、道具の名を字で出す。知らない道具は写しの
/// 道具の字のまま、写しが無ければ Key だけ。
pub fn pair_tag(pair: &Counterpart) -> String {
    match (PeerLook::tool(pair.tool.as_deref()), pair.tool.as_deref()) {
        (look @ (PeerLook::Jira | PeerLook::GitHub), _) => format!("{} {}", look.name(), pair.key),
        (_, Some(tool)) => format!("{tool} {}", pair.key),
        (_, None) => pair.key.clone(),
    }
}
