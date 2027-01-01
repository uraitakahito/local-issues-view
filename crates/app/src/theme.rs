//! 画面の色と、egui の見た目の決まり（暗い地だけ）。入口の style の地の色（`crates/server/web-src/app.css`）も、同じ色。
use egui::{Color32, Context, FontId, Stroke, TextStyle, Theme, Vec2, vec2};

/// 地。入口の style（`crates/server/web-src/app.css` の `background`）と同じ色。
pub const BG: Color32 = Color32::from_rgb(13, 16, 22);
/// 盤（上の帯）。
pub const PANEL: Color32 = Color32::from_rgb(20, 24, 32);
/// 部品（押せる物の地）。
pub const CARD: Color32 = Color32::from_rgb(28, 33, 44);
/// 線。
pub const LINE: Color32 = Color32::from_rgb(48, 56, 72);
/// 字。
pub const FG: Color32 = Color32::from_rgb(226, 232, 242);
/// 控えめな字。
pub const MUTE: Color32 = Color32::from_rgb(138, 148, 166);
/// 押せる字。青は、押すと何かが起きる物だけに使う。
pub const ACCENT: Color32 = Color32::from_rgb(86, 168, 255);

/// Issue links の地（光る物を足し算で重ねるので、盤より暗くする）。
pub const NIGHT: Color32 = Color32::from_rgb(5, 7, 13);
/// 床の円と目盛り。
pub const FLOOR: Color32 = Color32::from_rgb(31, 51, 92);
/// 床の中ほどの淡い光。
pub const FLOOR_GLOW: Color32 = Color32::from_rgb(13, 23, 51);
/// 上げた印（白い光の環と名札）。
pub const RAISED: Color32 = Color32::from_rgb(235, 245, 255);

/// 課題の状態の色（未着手・進行中・待ち・済み）。
pub const TODO: Color32 = Color32::from_rgb(138, 147, 163);
pub const IN_PROGRESS: Color32 = Color32::from_rgb(134, 197, 255);
pub const WAITING: Color32 = Color32::from_rgb(245, 158, 60);
pub const DONE: Color32 = Color32::from_rgb(58, 70, 88);

/// 結びの種類の色（関わる・分けた一部・待たされる）。待たされるは破線でも分ける。
pub const RELATED: Color32 = Color32::from_rgb(77, 160, 240);
pub const PART_OF: Color32 = Color32::from_rgb(196, 206, 240);
pub const BLOCKED_BY: Color32 = Color32::from_rgb(235, 150, 64);

/// Issue links の、親から子への線。
pub const FAMILY: Color32 = Color32::from_rgb(150, 214, 140);

/// ローカルでない相手の色（Jira・GitHub の写し・t- の課題・ほかの外の課題）。
pub const JIRA: Color32 = Color32::from_rgb(76, 141, 255);
pub const GITHUB: Color32 = Color32::from_rgb(176, 140, 255);
pub const TASK: Color32 = Color32::from_rgb(104, 200, 184);
pub const EXTERNAL: Color32 = Color32::from_rgb(154, 164, 178);

/// 見た目を決める（起こす時に 1 度）。
pub fn apply(ctx: &Context) {
    ctx.set_theme(Theme::Dark);
    ctx.all_styles_mut(|style| {
        let visuals = &mut style.visuals;
        visuals.panel_fill = PANEL;
        visuals.window_fill = PANEL;
        visuals.extreme_bg_color = BG;
        visuals.override_text_color = Some(FG);
        visuals.hyperlink_color = ACCENT;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        visuals.widgets.inactive.weak_bg_fill = CARD;
        visuals.widgets.inactive.bg_fill = CARD;
        visuals.selection.bg_fill = ACCENT.gamma_multiply(0.35);
        // 既定は 9 px で、控えめな字（バージョン・注）が読みにくい。
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(11.0));
        style.spacing.item_spacing = Vec2::splat(8.0);
        style.spacing.button_padding = vec2(8.0, 4.0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 相対の輝度（WCAG）。
    fn luminance(color: Color32) -> f32 {
        let channel = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn 字の色は_どの地の上でも読める() {
        // WCAG AA の、ふつうの大きさの字の線。
        for ground in [BG, PANEL, CARD] {
            for (name, ink) in [("fg", FG), ("mute", MUTE), ("accent", ACCENT)] {
                let ratio = contrast(ink, ground);
                assert!(ratio >= 4.5, "{name} と {ground:?}: {ratio:.2}");
            }
        }
    }
}
