//! 원본 갤러리의 시스템 칸들: CPU 그래프, CPU 링, 저장 공간 링, 배터리 링, 네트워크 그래프.
//! 값은 모두 이 PC에서만 읽는다(GetSystemTimes, GetIfTable2, GetDiskFreeSpaceExW, GetSystemPowerStatus).
use super::system::{cpu_times, cpu_usage};
use super::{Widget, dock_tile, ring_arc, tabular};
use crate::theme;
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, pos2, vec2};
use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// 그래프 칸은 2초마다 잰다(대기 CPU를 거의 안 쓰게), 링 칸은 5초마다.
const GRAPH_PERIOD: Duration = Duration::from_secs(2);
const RING_PERIOD: Duration = Duration::from_secs(5);
/// 그래프에 남기는 표본 수(2초 × 40 = 80초).
const HISTORY: usize = 40;

const CPU_BLUE: Color32 = Color32::from_rgb(78, 170, 222);
const RING_BLUE: Color32 = Color32::from_rgb(52, 140, 230);
const STORAGE_ORANGE: Color32 = Color32::from_rgb(226, 140, 52);
const UP_PURPLE: Color32 = Color32::from_rgb(120, 110, 230);

fn at(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.min.x + x * r.height(), r.min.y + y * r.height())
}

fn due(last: Option<Instant>, period: Duration) -> bool {
    last.is_none_or(|t| t.elapsed() >= period)
}

fn wake(last: Option<Instant>, period: Duration) -> Duration {
    last.map_or(Duration::ZERO, |t| period.saturating_sub(t.elapsed()))
}

fn push(h: &mut VecDeque<f32>, v: f32) {
    if h.len() == HISTORY {
        h.pop_front();
    }
    h.push_back(v);
}

/// 선 + 아래로 옅어지는 채움(원본 그래프). `values`는 0~1.
fn area_chart(p: &egui::Painter, rect: Rect, values: &VecDeque<f32>, color: Color32, fill: bool) {
    if values.len() < 2 {
        return;
    }
    let step = rect.width() / (HISTORY - 1) as f32;
    let x0 = rect.max.x - step * (values.len() - 1) as f32;
    let pts: Vec<Pos2> = values.iter().enumerate().map(|(i, v)| pos2(x0 + step * i as f32, rect.max.y - rect.height() * v.clamp(0.0, 1.0))).collect();
    if fill {
        let mut mesh = egui::Mesh::default();
        let top = color.gamma_multiply(0.35);
        for (i, pt) in pts.iter().enumerate() {
            mesh.colored_vertex(*pt, top);
            mesh.colored_vertex(pos2(pt.x, rect.max.y), Color32::TRANSPARENT);
            if i > 0 {
                let k = (i * 2) as u32;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k, k + 1);
            }
        }
        p.add(mesh);
    }
    p.add(egui::Shape::line(pts, Stroke::new(1.6, color)));
}

/// 작은 칩 모양(CPU): 둥근 사각 테두리 + 사방 핀.
fn chip_icon(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let body = Rect::from_center_size(c, vec2(s, s));
    p.rect_stroke(body, s * 0.2, Stroke::new(1.2, color), egui::StrokeKind::Inside);
    p.rect_filled(body.shrink(s * 0.32), 1.0, color);
    for k in [-0.22, 0.22] {
        let o = k * s;
        let pin = s * 0.18;
        p.line_segment([pos2(c.x + o, body.min.y - pin), pos2(c.x + o, body.min.y)], Stroke::new(1.0, color));
        p.line_segment([pos2(c.x + o, body.max.y), pos2(c.x + o, body.max.y + pin)], Stroke::new(1.0, color));
        p.line_segment([pos2(body.min.x - pin, c.y + o), pos2(body.min.x, c.y + o)], Stroke::new(1.0, color));
        p.line_segment([pos2(body.max.x, c.y + o), pos2(body.max.x + pin, c.y + o)], Stroke::new(1.0, color));
    }
}

/// 작은 저장 장치 모양: 납작한 상자 + 가운데 줄.
fn drive_icon(p: &egui::Painter, c: Pos2, s: f32, color: Color32) {
    let body = Rect::from_center_size(c, vec2(s * 1.3, s * 0.8));
    p.rect_filled(body, s * 0.18, color);
    p.hline(body.x_range().shrink(s * 0.15), c.y, Stroke::new(1.0, Color32::from_black_alpha(150)));
}

/// 배터리 모양(테두리 + 꼭지) 또는 충전 중 번개.
fn battery_icon(p: &egui::Painter, c: Pos2, s: f32, color: Color32, charging: bool) {
    if charging {
        let k = s * 0.55;
        let bolt = vec![pos2(c.x + 0.15 * k, c.y - k), pos2(c.x - 0.55 * k, c.y + 0.12 * k), pos2(c.x - 0.02 * k, c.y + 0.12 * k), pos2(c.x - 0.15 * k, c.y + k), pos2(c.x + 0.55 * k, c.y - 0.12 * k), pos2(c.x + 0.02 * k, c.y - 0.12 * k)];
        p.add(egui::Shape::convex_polygon(bolt[..3].to_vec(), color, Stroke::NONE));
        p.add(egui::Shape::closed_line(bolt, Stroke::new(1.4, color)));
        return;
    }
    let body = Rect::from_center_size(c, vec2(s * 1.2, s * 0.75));
    p.rect_stroke(body, s * 0.18, Stroke::new(1.3, color), egui::StrokeKind::Inside);
    p.rect_filled(Rect::from_center_size(pos2(body.max.x + 1.2, c.y), vec2(1.6, s * 0.3)), 0.6, color);
}

/// 원본의 아이콘 링: 어두운 바탕 원 + 색 호, 위에 작은 아이콘, 아래 굵은 숫자.
fn icon_ring(ui: &egui::Ui, r: Rect, frac: f32, color: Color32, number: &str, icon: impl FnOnce(&egui::Painter, Pos2, f32)) {
    let p = ui.painter();
    let width = r.height() * 0.0625;
    let radius = r.height() * 0.375 - width / 2.0;
    p.circle_stroke(r.center(), radius, Stroke::new(width, theme::DOCK_CONTROL));
    ring_arc(p, r.center(), radius, width, frac, color);
    icon(p, at(r, 0.5, 0.36), r.height() * 0.13);
    tabular(p, at(r, 0.5, 0.61), Align2::CENTER_CENTER, number, theme::bold(12.0), theme::LABEL);
}

#[derive(Default)]
struct Cpu {
    prev: Option<(u64, u64)>,
    last: Option<Instant>,
    value: f32,
    history: VecDeque<f32>,
}

impl Cpu {
    fn sample(&mut self) {
        self.last = Some(Instant::now());
        let Some(now) = cpu_times() else { return };
        if let Some(prev) = self.prev {
            self.value = cpu_usage(prev, now).clamp(0.0, 1.0);
            push(&mut self.history, self.value);
        }
        self.prev = Some(now);
    }
}

/// CPU 그래프: 왼쪽 위 칩 + "CPU", 오른쪽 위 퍼센트, 아래 선 그래프.
#[derive(Default)]
pub struct CpuGraph(Cpu);

impl Widget for CpuGraph {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        2.4
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        if due(self.0.last, GRAPH_PERIOD) {
            self.0.sample();
        }
        let r = dock_tile(ui);
        let p = ui.painter();
        chip_icon(p, at(r, 0.22, 0.22), r.height() * 0.13, CPU_BLUE);
        p.text(at(r, 0.36, 0.22), Align2::LEFT_CENTER, "CPU", theme::text(9.0), theme::DOCK_SECONDARY);
        tabular(p, pos2(r.max.x - 0.16 * r.height(), at(r, 0.0, 0.22).y), Align2::RIGHT_CENTER, &format!("{:.0}%", self.0.value * 100.0), theme::bold(11.0), theme::LABEL);
        let chart = Rect::from_min_max(at(r, 0.14, 0.4), pos2(r.max.x - 0.14 * r.height(), r.max.y - 0.1 * r.height()));
        area_chart(p, chart, &self.0.history, CPU_BLUE, true);
    }
    /// 아이콘: 퍼센트 + 아래 작은 그래프.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        if due(self.0.last, GRAPH_PERIOD) {
            self.0.sample();
        }
        let r = dock_tile(ui);
        let p = ui.painter();
        tabular(p, at(r, 0.5, 0.3), Align2::CENTER_CENTER, &format!("{:.0}%", self.0.value * 100.0), theme::bold(13.0), theme::LABEL);
        let chart = Rect::from_min_max(at(r, 0.14, 0.52), pos2(r.max.x - 0.14 * r.height(), r.max.y - 0.14 * r.height()));
        area_chart(p, chart, &self.0.history, CPU_BLUE, true);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(wake(self.0.last, GRAPH_PERIOD))
    }
}

/// CPU 링(파랑, 칩 아이콘).
#[derive(Default)]
pub struct CpuRing(Cpu);

impl Widget for CpuRing {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        1.0
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        if due(self.0.last, RING_PERIOD) {
            self.0.sample();
        }
        let r = dock_tile(ui);
        let v = self.0.value;
        icon_ring(ui, r, v, RING_BLUE, &format!("{:.0}", v * 100.0), |p, c, s| chip_icon(p, c, s, RING_BLUE));
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(wake(self.0.last, RING_PERIOD))
    }
}

/// C: 드라이브: (남은 GB, 쓴 비율).
fn storage() -> Option<(f64, f32)> {
    let path: Vec<u16> = "C:\\".encode_utf16().chain([0]).collect();
    let (mut free, mut total) = (0u64, 0u64);
    let ok = unsafe { windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(path.as_ptr(), &mut free, &mut total, std::ptr::null_mut()) };
    (ok != 0 && total > 0).then(|| (free as f64 / 1e9, 1.0 - free as f32 / total as f32))
}

/// 저장 공간 링(주황, 드라이브 아이콘): 숫자 = 남은 GB, 링 = 쓴 비율.
#[derive(Default)]
pub struct StorageRing {
    last: Option<Instant>,
    value: Option<(f64, f32)>,
}

impl Widget for StorageRing {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        1.0
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        if due(self.last, Duration::from_secs(60)) {
            (self.last, self.value) = (Some(Instant::now()), storage());
        }
        let r = dock_tile(ui);
        let (gb, used) = self.value.unwrap_or((0.0, 0.0));
        let resp = ui.interact(r, ui.scope_id().with("storage"), egui::Sense::hover());
        resp.on_hover_text(theme::tr("C: 남은 공간(GB)", "Free space on C: (GB)"));
        icon_ring(ui, r, used, STORAGE_ORANGE, &format!("{gb:.0}"), |p, c, s| drive_icon(p, c, s, STORAGE_ORANGE));
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(wake(self.last, Duration::from_secs(60)))
    }
}

/// (퍼센트 0~1, 충전 중). 배터리가 없으면 None.
fn battery() -> Option<(f32, bool)> {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut ps: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut ps) } == 0 || ps.BatteryFlag & 128 != 0 || ps.BatteryLifePercent > 100 {
        return None;
    }
    Some((ps.BatteryLifePercent as f32 / 100.0, ps.BatteryFlag & 8 != 0))
}

/// 배터리 링: 평소 파랑 + 배터리 모양, 충전 중 초록 + 번개(원본 갤러리의 두 모습). 배터리가 없으면 "—".
#[derive(Default)]
pub struct BatteryRing {
    last: Option<Instant>,
    value: Option<(f32, bool)>,
}

impl Widget for BatteryRing {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        1.0
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        if due(self.last, RING_PERIOD) {
            (self.last, self.value) = (Some(Instant::now()), battery());
        }
        let r = dock_tile(ui);
        let (v, charging) = self.value.unwrap_or((0.0, false));
        let color = if charging { theme::DOCK_GREEN } else { RING_BLUE };
        let number = if self.value.is_some() { format!("{:.0}", v * 100.0) } else { "—".into() };
        icon_ring(ui, r, v, color, &number, |p, c, s| battery_icon(p, c, s, color, charging));
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(wake(self.last, RING_PERIOD))
    }
}

/// 실제 네트워크 장치(가상·필터·루프백 제외, 연결됨)의 받은·보낸 바이트 합.
fn net_octets() -> Option<(u64, u64)> {
    use windows_sys::Win32::NetworkManagement::{
        IpHelper::{FreeMibTable, GetIfTable2, IF_TYPE_SOFTWARE_LOOPBACK, MIB_IF_TABLE2},
        Ndis::IfOperStatusUp,
    };
    let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
    if unsafe { GetIfTable2(&mut table) } != 0 || table.is_null() {
        return None;
    }
    let rows = unsafe { std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize) };
    let (mut down, mut up) = (0u64, 0u64);
    for row in rows {
        let flags = row.InterfaceAndOperStatusFlags._bitfield;
        let (hardware, filter) = (flags & 1 != 0, flags & 2 != 0);
        if hardware && !filter && row.OperStatus == IfOperStatusUp && row.Type != IF_TYPE_SOFTWARE_LOOPBACK {
            down += row.InOctets;
            up += row.OutOctets;
        }
    }
    unsafe { FreeMibTable(table as *const _) };
    Some((down, up))
}

/// "4.2 MB/s", "312 KB/s".
pub fn rate(bytes_per_sec: f64) -> String {
    match bytes_per_sec {
        b if b >= 1e9 => format!("{:.1} GB/s", b / 1e9),
        b if b >= 1e6 => format!("{:.1} MB/s", b / 1e6),
        b => format!("{:.0} KB/s", b / 1e3),
    }
}

/// 네트워크 그래프: 왼쪽 위 ↓받기(파랑), 오른쪽 위 보내기↑(보라), 아래 두 선.
#[derive(Default)]
pub struct NetGraph {
    prev: Option<((u64, u64), Instant)>,
    last: Option<Instant>,
    rates: (f64, f64),
    down: VecDeque<f64>,
    up: VecDeque<f64>,
}

impl NetGraph {
    fn sample(&mut self) {
        let now = Instant::now();
        self.last = Some(now);
        let Some(o) = net_octets() else { return };
        if let Some((p, t)) = self.prev {
            let dt = now.duration_since(t).as_secs_f64().max(0.001);
            // 장치가 빠지면 합이 줄어든다: 그때는 0으로.
            self.rates = (o.0.saturating_sub(p.0) as f64 / dt, o.1.saturating_sub(p.1) as f64 / dt);
            for (h, v) in [(&mut self.down, self.rates.0), (&mut self.up, self.rates.1)] {
                if h.len() == HISTORY {
                    h.pop_front();
                }
                h.push_back(v);
            }
        }
        self.prev = Some((o, now));
    }
}

impl Widget for NetGraph {
    fn ui(&mut self, _ui: &mut egui::Ui) {}
    fn dock_width(&self) -> f32 {
        2.7
    }
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        if due(self.last, GRAPH_PERIOD) {
            self.sample();
        }
        let r = dock_tile(ui);
        let p = ui.painter();
        let y = at(r, 0.0, 0.22).y;
        let left = p.text(pos2(r.min.x + 0.16 * r.height(), y), Align2::LEFT_CENTER, "↓", theme::bold(10.0), CPU_BLUE);
        p.text(pos2(left.max.x + 3.0, y), Align2::LEFT_CENTER, rate(self.rates.0), theme::bold(10.0), theme::LABEL);
        let right = p.text(pos2(r.max.x - 0.16 * r.height(), y), Align2::RIGHT_CENTER, "↑", theme::bold(10.0), UP_PURPLE);
        p.text(pos2(right.min.x - 3.0, y), Align2::RIGHT_CENTER, rate(self.rates.1), theme::bold(10.0), theme::LABEL);
        // 두 선을 같은 눈금에: 지금까지의 최댓값(최소 64KB/s)을 꼭대기로.
        let top = self.down.iter().chain(&self.up).fold(64_000.0f64, |a, b| a.max(*b));
        let norm = |h: &VecDeque<f64>| h.iter().map(|v| (v / top) as f32).collect::<VecDeque<f32>>();
        let chart = Rect::from_min_max(at(r, 0.14, 0.42), pos2(r.max.x - 0.14 * r.height(), r.max.y - 0.12 * r.height()));
        area_chart(p, chart, &norm(&self.down), CPU_BLUE, true);
        area_chart(p, chart, &norm(&self.up), UP_PURPLE, false);
    }
    /// 아이콘: 받기·보내기 속도 두 줄 + 아래 작은 그래프.
    fn icon_ui(&mut self, ui: &mut egui::Ui) {
        if due(self.last, GRAPH_PERIOD) {
            self.sample();
        }
        let r = dock_tile(ui);
        let p = ui.painter();
        for (i, (arrow, color, v)) in [("↓", CPU_BLUE, self.rates.0), ("↑", UP_PURPLE, self.rates.1)].into_iter().enumerate() {
            let y = at(r, 0.0, 0.26 + 0.2 * i as f32).y;
            let a = p.text(pos2(r.min.x + 0.14 * r.height(), y), Align2::LEFT_CENTER, arrow, theme::bold(8.5), color);
            p.text(pos2(a.max.x + 2.0, y), Align2::LEFT_CENTER, rate(v).trim_end_matches("/s"), theme::bold(8.5), theme::LABEL);
        }
        let top = self.down.iter().chain(&self.up).fold(64_000.0f64, |a, b| a.max(*b));
        let norm = |h: &VecDeque<f64>| h.iter().map(|v| (v / top) as f32).collect::<VecDeque<f32>>();
        let chart = Rect::from_min_max(at(r, 0.14, 0.62), pos2(r.max.x - 0.14 * r.height(), r.max.y - 0.12 * r.height()));
        area_chart(p, chart, &norm(&self.down), CPU_BLUE, true);
        area_chart(p, chart, &norm(&self.up), UP_PURPLE, false);
    }
    fn next_wake(&self, _expanded: bool) -> Option<Duration> {
        Some(wake(self.last, GRAPH_PERIOD))
    }
}

#[cfg(test)]
mod tests {
    use super::rate;

    #[test]
    fn rate_picks_unit() {
        assert_eq!(rate(4_200_000.0), "4.2 MB/s");
        assert_eq!(rate(312_000.0), "312 KB/s");
        assert_eq!(rate(0.0), "0 KB/s");
        assert_eq!(rate(1.5e9), "1.5 GB/s");
    }
}
