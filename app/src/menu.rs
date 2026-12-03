//! Dock 우클릭 메뉴(egui 팝오버). 항목 순서는 사용자 지시대로: 위젯 고르기, 위치 바꾸기, 위치 초기화, wedget 종료.
//! 움직임: 줄 쪽(메뉴 왼쪽 가운데, 누른 높이)에서 96%→100% 크기와 투명도로 나타나고(작은 팝오버, POP), 더 빨리 사라진다(VANISH).
use crate::layout::{self, Anim};
use crate::theme;
use eframe::egui::{self, Color32, Id, Order, Pos2, Rect, Sense, Stroke, emath::TSTransform, pos2, vec2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Choice {
    Pick,
    Reorder,
    Reset,
    Quit,
}

/// (항목, Segoe 아이콘 글자, 한국어, 영어)
const ITEMS: [(Choice, &str, &str, &str); 4] = [
    (Choice::Pick, "\u{F0E2}", "위젯 고르기", "Choose widgets"),
    (Choice::Reorder, "\u{E8AB}", "위치 바꾸기", "Rearrange"),
    (Choice::Reset, "\u{E7A7}", "위치 초기화", "Reset order"),
    (Choice::Quit, "\u{E7E8}", "Wedget 종료", "Quit Wedget"),
];
const W: f32 = 200.0;
const ROW: f32 = 32.0;
const PAD: f32 = 6.0;
const SEPARATOR: f32 = 9.0;
const RADIUS: f32 = 14.0;
/// 그림자까지 영역에 넣는 여백.
pub const SHADOW: f32 = 28.0;

/// 메뉴·패널 바탕: 그림자 + 짙은 유리 + 가는 밝은 테두리.
pub fn glass(p: &egui::Painter, r: Rect, radius: f32) {
    p.add(egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(110) }.as_shape(r, radius));
    p.rect(r, radius, theme::OVERLAY_GLASS, Stroke::new(1.0, Color32::from_white_alpha(22)), egui::StrokeKind::Inside);
}

pub struct Menu {
    open: bool,
    /// 열림 정도 0..1.
    p: Anim,
    /// 메뉴 왼쪽 가운데(줄 오른쪽, 누른 높이) = 나타나는 기준점.
    anchor: Pos2,
}

impl Default for Menu {
    fn default() -> Self {
        Self { open: false, p: Anim::unit(0.0), anchor: Pos2::ZERO }
    }
}

pub fn height() -> f32 {
    2.0 * PAD + ITEMS.len() as f32 * ROW + SEPARATOR
}

pub fn width() -> f32 {
    W
}

impl Menu {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// 그려야 하는지(닫히는 중 포함).
    pub fn visible(&self, now: f64) -> bool {
        self.open || !self.p.settled(now) || self.p.get(now) > 0.01
    }

    pub fn animating(&self, now: f64) -> bool {
        !self.p.settled(now)
    }

    /// `anchor`: 메뉴 왼쪽 가운데(줄 오른쪽). 호출하는 쪽이 메뉴가 창 안에 들어가게 잡아 준다.
    pub fn open(&mut self, now: f64, anchor: Pos2) {
        self.open = true;
        self.anchor = anchor;
        self.p.to(now, 1.0, layout::POP, true); // 애니메이션 효과를 꺼도 흐려지기는 한다
    }

    pub fn close(&mut self, now: f64) {
        self.open = false;
        self.p.to(now, 0.0, layout::VANISH, true);
    }

    /// 다 열린 크기의 메뉴 사각형.
    pub fn rect(&self) -> Rect {
        Rect::from_min_size(pos2(self.anchor.x, self.anchor.y - height() / 2.0), vec2(W, height()))
    }

    /// 그리고, 고른 항목을 돌려준다. 바깥을 누르면 닫는 것은 Dock이 한다.
    pub fn show(&mut self, ctx: &egui::Context, now: f64, motion: bool, can_reset: bool) -> Option<Choice> {
        if !self.visible(now) {
            return None;
        }
        let p = self.p.get(now).clamp(0.0, 1.0);
        let rect = self.rect();
        let mut picked = None;
        let shown = egui::Area::new(Id::unique("dock-menu"))
            .order(Order::Foreground)
            .fixed_pos(rect.min)
            .constrain(false)
            .interactable(self.open)
            .show(ctx, |ui| {
                ui.multiply_opacity(p);
                ui.set_min_size(rect.size());
                glass(ui.painter(), rect, RADIUS);
                let mut y = rect.min.y + PAD;
                for (choice, icon, ko, en) in ITEMS {
                    if choice == Choice::Quit {
                        let line = y + SEPARATOR / 2.0;
                        ui.painter().hline(rect.x_range().shrink(PAD + 8.0), line, Stroke::new(1.0, Color32::from_white_alpha(28)));
                        y += SEPARATOR;
                    }
                    let row = Rect::from_min_size(pos2(rect.min.x + PAD, y), vec2(W - 2.0 * PAD, ROW));
                    y += ROW;
                    let enabled = choice != Choice::Reset || can_reset;
                    let sense = if enabled && self.open { Sense::click() } else { Sense::hover() };
                    let resp = ui.interact(row, ui.scope_id().with(ko), sense);
                    let hot = enabled && resp.hovered();
                    if hot {
                        ui.painter().rect_filled(row, 8.0, theme::ACCENT);
                    }
                    let ink = if !enabled { Color32::from_white_alpha(70) } else if hot { Color32::WHITE } else { theme::LABEL };
                    let p = ui.painter();
                    p.text(pos2(row.min.x + 18.0, row.center().y), egui::Align2::CENTER_CENTER, icon, theme::icon(14.0), ink);
                    p.text(pos2(row.min.x + 36.0, row.center().y), egui::Align2::LEFT_CENTER, theme::tr(ko, en), theme::text(13.5), ink);
                    if resp.clicked() && enabled {
                        picked = Some(choice);
                    }
                }
            });
        // 줄 쪽(왼쪽 가운데)을 기준으로 커진다. Windows 애니메이션 효과를 끄면 크기는 그대로, 투명도만.
        let s = if motion { 0.96 + 0.04 * p } else { 1.0 };
        ctx.set_transform_layer(shown.response.layer_id, TSTransform::new((1.0 - s) * self.anchor.to_vec2(), s));
        picked
    }
}
