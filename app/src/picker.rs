//! 위젯 고르기 패널(원본 CoolDock 갤러리: research/cooldock-video/t0006·t0010 프레임).
//! 왼쪽: 검색 + 분류(고른 분류는 파란 알약). 오른쪽: "모든 위젯 N" 제목·개수 배지·닫기(X), 분류별 머리글과 실제 위젯 미리보기 격자
//! (이름은 아래, 마우스를 올리면 파란 테두리). 누르면 Dock에 켜고 끈다(Dock::toggle이 저장·화면 폭 검사).
//! 원본과 다른 점: 위젯 수(우리 33개), 분류(우리 위젯에 있는 것만), 뒤 흐림(짙은 반투명으로).
//! 움직임: 줄 쪽(왼쪽)에서 살짝 오른쪽으로 밀려 나오며 98%→100%, 투명도(OPEN). 닫힐 때 같은 길로 더 짧게(VANISH).
use crate::dock::H;
use crate::layout::{self, Anim};
use crate::menu::glass;
use crate::theme;
use crate::widgets::{self, CATALOG, CATEGORIES, Widget};
use eframe::egui::{self, Color32, Id, Order, Rect, Sense, Stroke, UiBuilder, Vec2, emath::TSTransform, pos2, vec2};
use std::time::Duration;

pub const SIZE: Vec2 = vec2(860.0, 450.0);
const SIDEBAR: f32 = 200.0;
const RADIUS: f32 = 22.0;
/// 미리보기 사이(가로·세로)와 이름 줄 높이.
const CELL_GAP: Vec2 = vec2(22.0, 16.0);
const LABEL_H: f32 = 22.0;
/// Dock 쪽에서 밀려 나오는 거리(점).
const SLIDE: f32 = 18.0;

pub enum Event {
    Toggle(&'static str),
    Close,
}

pub struct Picker {
    open: bool,
    p: Anim,
    rect: Rect,
    search: String,
    pub category: usize,
    /// (id, 미리보기). 처음 열 때 한 번 만들고 둔다(날씨·소리 등은 Dock과 같은 일꾼을 함께 쓴다).
    previews: Vec<(&'static str, Box<dyn Widget>)>,
}

impl Default for Picker {
    fn default() -> Self {
        Self { open: false, p: Anim::unit(0.0), rect: Rect::NOTHING, search: String::new(), category: 0, previews: Vec::new() }
    }
}

/// 검색어가 이름(한국어·영어)이나 id에 들어 있는지. 대소문자는 가리지 않는다.
fn matches(query: &str, id: &str, ko: &str, en: &str) -> bool {
    let q = query.trim().to_lowercase();
    q.is_empty() || [id, ko, en].iter().any(|s| s.to_lowercase().contains(&q))
}

impl Picker {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn visible(&self, now: f64) -> bool {
        self.open || !self.p.settled(now) || self.p.get(now) > 0.01
    }

    pub fn animating(&self, now: f64) -> bool {
        !self.p.settled(now)
    }

    /// 다 열린 패널 사각형.
    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// 열림 정도 0..1(Dock 칸의 빼기 배지가 함께 나타난다).
    pub fn progress(&self, now: f64) -> f32 {
        self.p.get(now).clamp(0.0, 1.0)
    }

    /// 창 크기가 바뀌어도 따라가게 매 프레임 자리를 다시 잡는다.
    pub fn place(&mut self, rect: Rect) {
        self.rect = rect;
    }

    pub fn open(&mut self, now: f64, rect: Rect) {
        if self.previews.is_empty() {
            let cfg = crate::config::load();
            self.previews = CATALOG.iter().filter_map(|(id, ..)| Some((*id, widgets::make(id, &cfg)?))).collect();
        }
        self.open = true;
        self.rect = rect;
        self.p.to(now, 1.0, layout::OPEN, true); // 애니메이션 효과를 꺼도 흐려지기는 한다
    }

    pub fn close(&mut self, now: f64) {
        self.open = false;
        self.p.to(now, 0.0, layout::VANISH, true);
    }

    /// 보이는 동안만 미리보기를 돌린다.
    pub fn update(&mut self, ctx: &egui::Context) {
        for (_, w) in &mut self.previews {
            w.update(ctx);
        }
    }

    pub fn next_wake(&self) -> Option<Duration> {
        self.previews.iter().filter_map(|(_, w)| w.next_wake(true)).min()
    }

    pub fn show(&mut self, ctx: &egui::Context, now: f64, motion: bool, in_dock: &[String]) -> Option<Event> {
        if !self.visible(now) {
            return None;
        }
        let p = self.p.get(now).clamp(0.0, 1.0);
        let rect = self.rect;
        let mut event = None;
        let shown = egui::Area::new(Id::unique("widget-picker"))
            .order(Order::Foreground)
            .fixed_pos(rect.min)
            .constrain(false)
            .interactable(self.open)
            .show(ctx, |ui| {
                ui.multiply_opacity(p);
                ui.set_min_size(rect.size());
                glass(ui.painter(), rect, RADIUS);
                let sidebar = Rect::from_min_max(rect.min, pos2(rect.min.x + SIDEBAR, rect.max.y));
                ui.painter().vline(sidebar.max.x, rect.y_range(), Stroke::new(1.0, Color32::from_white_alpha(18)));
                self.sidebar(ui, sidebar);
                let content = Rect::from_min_max(pos2(sidebar.max.x, rect.min.y), rect.max);
                event = self.content(ui, content, in_dock);
            });
        // 줄 쪽에서 밀려 나온다. 크기 변환은 넣지 않고 밀기는 화면 픽셀 단위로 끊는다: 소수 배율·소수 위치에서
        // 반투명 미리보기 칸 테두리와 채움이 픽셀에 어긋나 가장자리에 하얀 선이 보였다(캡처로 확인). 효과를 끄면 투명도만.
        let ppp = ctx.pixels_per_point();
        let slide = if motion { (-(1.0 - p) * SLIDE * ppp).round() / ppp } else { 0.0 };
        ctx.set_transform_layer(shown.response.layer_id, TSTransform::from_translation(vec2(slide, 0.0)));
        event
    }

    fn sidebar(&mut self, ui: &mut egui::Ui, r: Rect) {
        let search = Rect::from_min_size(r.min + vec2(12.0, 14.0), vec2(r.width() - 24.0, 30.0));
        ui.painter().rect_filled(search, 15.0, Color32::from_white_alpha(16));
        ui.painter().text(pos2(search.min.x + 16.0, search.center().y), egui::Align2::CENTER_CENTER, "\u{E721}", theme::icon(12.0), theme::SECONDARY);
        let field = Rect::from_min_max(pos2(search.min.x + 30.0, search.min.y + 6.0), pos2(search.max.x - 10.0, search.max.y - 4.0));
        ui.put(
            field,
            egui::TextEdit::singleline(&mut self.search)
                .frame(egui::Frame::NONE)
                .font(theme::text(13.0))
                .text_color(theme::LABEL)
                .hint_text(theme::tr("위젯 검색", "Search widgets")),
        );
        let mut y = search.max.y + 12.0;
        for (i, (icon, ko, en)) in CATEGORIES.iter().enumerate() {
            let row = Rect::from_min_size(pos2(r.min.x + 8.0, y), vec2(r.width() - 16.0, 30.0));
            y += 32.0;
            let resp = ui.interact(row, ui.scope_id().with(("category", i)), Sense::click());
            let selected = self.category == i;
            if selected {
                ui.painter().rect_filled(row, 8.0, theme::ACCENT);
            } else if resp.hovered() {
                ui.painter().rect_filled(row, 8.0, Color32::from_white_alpha(12));
            }
            let ink = if selected { Color32::WHITE } else { theme::LABEL };
            ui.painter().text(pos2(row.min.x + 16.0, row.center().y), egui::Align2::CENTER_CENTER, *icon, theme::icon(13.0), ink);
            ui.painter().text(pos2(row.min.x + 34.0, row.center().y), egui::Align2::LEFT_CENTER, theme::tr(ko, en), theme::text(13.0), ink);
            if resp.clicked() {
                self.category = i;
            }
        }
    }

    fn content(&mut self, ui: &mut egui::Ui, r: Rect, in_dock: &[String]) -> Option<Event> {
        let mut event = None;
        let shown: Vec<usize> = (0..CATALOG.len())
            .filter(|&i| {
                let (id, ko, en, c) = CATALOG[i];
                (self.category == 0 || self.category == c) && matches(&self.search, id, ko, en)
            })
            .collect();
        // 제목 + 개수 배지
        let (_, ko, en) = CATEGORIES[self.category];
        let title = ui.painter().layout_no_wrap(theme::tr(ko, en).to_owned(), theme::bold(17.0), theme::LABEL);
        let title_pos = pos2(r.min.x + 22.0, r.min.y + 26.0 - title.size().y / 2.0);
        let badge_x = title_pos.x + title.size().x + 10.0;
        ui.painter().galley(title_pos, title, theme::LABEL);
        let count = ui.painter().layout_no_wrap(shown.len().to_string(), theme::text(12.0), theme::SECONDARY);
        let badge = Rect::from_min_size(pos2(badge_x, r.min.y + 16.0), vec2(count.size().x + 16.0, 20.0));
        ui.painter().rect_filled(badge, 10.0, Color32::from_white_alpha(20));
        ui.painter().galley(badge.center() - count.size() / 2.0, count, theme::SECONDARY);
        // 닫기
        let x = pos2(r.max.x - 28.0, r.min.y + 26.0);
        let close = ui.interact(Rect::from_center_size(x, vec2(26.0, 26.0)), ui.scope_id().with("close"), Sense::click());
        ui.painter().circle_filled(x, 13.0, Color32::from_white_alpha(if close.hovered() { 34 } else { 18 }));
        let k = 4.0;
        for d in [vec2(k, k), vec2(k, -k)] {
            ui.painter().line_segment([x - d, x + d], Stroke::new(1.4, theme::LABEL));
        }
        if close.clicked() {
            event = Some(Event::Close);
        }
        // 분류별 미리보기 격자
        let grid = Rect::from_min_max(pos2(r.min.x + 4.0, r.min.y + 50.0), pos2(r.max.x - 4.0, r.max.y - 8.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(grid));
        egui::ScrollArea::vertical().id_salt(("picker-scroll", self.category)).auto_shrink(false).show(&mut child, |ui| {
            if shown.is_empty() {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| ui.label(egui::RichText::new(theme::tr("찾는 위젯이 없어요", "No matching widgets")).font(theme::text(13.0)).color(theme::SECONDARY)));
            }
            for c in 1..CATEGORIES.len() {
                let items: Vec<usize> = shown.iter().copied().filter(|&i| CATALOG[i].3 == c).collect();
                if !items.is_empty()
                    && let Some(e) = self.section(ui, c, &items, in_dock)
                {
                    event = Some(e);
                }
            }
        });
        event
    }

    /// 머리글(아이콘 + 이름)과 미리보기 줄들. 줄에 안 들어가면 다음 줄로.
    fn section(&mut self, ui: &mut egui::Ui, c: usize, items: &[usize], in_dock: &[String]) -> Option<Event> {
        let (icon, ko, en) = CATEGORIES[c];
        let top = ui.cursor().min;
        let head = pos2(top.x + 18.0, top.y + 14.0);
        ui.painter().text(head, egui::Align2::LEFT_CENTER, icon, theme::icon(12.0), theme::SECONDARY);
        ui.painter().text(head + vec2(20.0, 0.0), egui::Align2::LEFT_CENTER, theme::tr(ko, en), theme::text(13.0), theme::SECONDARY);
        // 칸 자리 계산: 칸 폭 = max(미리보기 폭, 이름 폭).
        let width = ui.available_width();
        let (mut x, mut y, mut cells) = (18.0f32, 34.0f32, Vec::new());
        for &i in items {
            let (id, ko, en, _) = CATALOG[i];
            // 미리보기 = 줄에 놓일 아이콘(정사각형).
            let Some(w) = self.previews.iter().find(|(p, _)| *p == id).map(|_| H) else { continue };
            let label = ui.painter().layout_no_wrap(theme::tr(ko, en).to_owned(), theme::text(12.0), theme::LABEL);
            let cell_w = w.max(label.size().x);
            if x + cell_w > width - 18.0 && x > 18.0 {
                (x, y) = (18.0, y + H + LABEL_H + CELL_GAP.y);
            }
            cells.push((id, Rect::from_min_size(top + vec2(x + (cell_w - w) / 2.0, y), vec2(w, H)), label));
            x += cell_w + CELL_GAP.x;
        }
        ui.allocate_exact_size(vec2(width, y + H + LABEL_H + CELL_GAP.y), Sense::hover());
        let mut event = None;
        for (id, tile, label) in cells {
            let Some((_, w)) = self.previews.iter_mut().find(|(p, _)| *p == id) else { continue };
            let mut child = ui.new_child(UiBuilder::new().id_salt(("preview", id)).max_rect(tile));
            widgets::inert(&mut child);
            w.icon_ui(&mut child);
            let resp = ui.interact(tile.expand(4.0), ui.scope_id().with(("pick", id)), Sense::click());
            let p = ui.painter();
            if resp.hovered() {
                p.rect_stroke(tile.expand(3.0), widgets::DOCK_TILE_RADIUS + 3.0, Stroke::new(2.0, theme::ACCENT), egui::StrokeKind::Middle);
            }
            if in_dock.iter().any(|d| d == id) {
                let c = pos2(tile.max.x - 2.0, tile.min.y + 2.0);
                p.circle_filled(c, 9.0, theme::ACCENT);
                p.text(c, egui::Align2::CENTER_CENTER, theme::glyph::CHECK, theme::icon(9.0), Color32::WHITE);
            }
            p.galley(pos2(tile.center().x - label.size().x / 2.0, tile.max.y + 5.0), label, theme::LABEL);
            if resp.clicked() {
                event = Some(Event::Toggle(id));
            }
        }
        event
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn search_matches_korean_english_or_id_ignoring_case() {
        assert!(super::matches("날씨", "wind", "바람", "Wind") == false);
        assert!(super::matches("WIND", "wind", "바람", "Wind"));
        assert!(super::matches("바람", "wind", "바람", "Wind"));
        assert!(super::matches("  ", "wind", "바람", "Wind"), "빈 검색어는 모두");
    }
}
