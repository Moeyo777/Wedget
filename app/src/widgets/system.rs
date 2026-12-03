//! 시스템 상태: CPU·메모리·배터리를 애플워치 활동 링처럼 겹친 링으로. 패널이 펼쳐진 동안만 1초마다 잰다.
use super::{Widget, ring, tile};
use crate::theme;
use eframe::egui::{self, Align2, Color32, Stroke, pos2};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::FILETIME,
    System::{
        Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS},
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::GetSystemTimes,
    },
};

/// Dock은 늘 보이므로 5초마다만 잰다(대기 CPU를 거의 안 쓰게).
const PERIOD: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct System {
    prev_times: Option<(u64, u64)>,
    sampled: Option<Instant>,
    cpu: f32,
    mem: f32,
    battery: Option<f32>,
}

fn ticks(f: FILETIME) -> u64 {
    (f.dwHighDateTime as u64) << 32 | f.dwLowDateTime as u64
}

/// (유휴, 전체) 누적 시간. 전체 = 커널(유휴 포함) + 사용자.
pub(super) fn cpu_times() -> Option<(u64, u64)> {
    let z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut idle, mut kernel, mut user) = (z, z, z);
    (unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0).then(|| (ticks(idle), ticks(kernel) + ticks(user)))
}

pub(super) fn cpu_usage(prev: (u64, u64), now: (u64, u64)) -> f32 {
    let total = now.1.saturating_sub(prev.1);
    if total == 0 {
        return 0.0;
    }
    1.0 - now.0.saturating_sub(prev.0) as f32 / total as f32
}

impl System {
    fn sample(&mut self) {
        if let Some(now) = cpu_times() {
            if let Some(prev) = self.prev_times {
                self.cpu = cpu_usage(prev, now).clamp(0.0, 1.0);
            }
            self.prev_times = Some(now);
        }
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
        if unsafe { GlobalMemoryStatusEx(&mut m) } != 0 {
            self.mem = m.dwMemoryLoad as f32 / 100.0;
        }
        let mut ps: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
        // BatteryFlag 128 = 배터리 없음, 255 = 알 수 없음, 퍼센트 255 = 알 수 없음 → 데스크톱이면 배터리 링을 뺀다.
        let ok = unsafe { GetSystemPowerStatus(&mut ps) } != 0;
        self.battery = (ok && ps.BatteryFlag & 128 == 0 && ps.BatteryFlag != 255 && ps.BatteryLifePercent <= 100)
            .then(|| ps.BatteryLifePercent as f32 / 100.0);
        self.sampled = Some(Instant::now());
    }
}

impl Widget for System {
    fn ui(&mut self, ui: &mut egui::Ui) {
        if self.sampled.is_none_or(|t| t.elapsed() >= PERIOD) {
            self.sample();
        }
        let r = tile(ui, theme::TILE);
        let p = ui.painter();
        let mut rows: Vec<(&str, f32, Color32)> = vec![("CPU", self.cpu, theme::RING_MOVE), (theme::tr("메모리", "MEM"), self.mem, theme::RING_EXERCISE)];
        if let Some(b) = self.battery {
            rows.push((theme::tr("배터리", "BAT"), b, theme::RING_STAND));
        }
        let center = pos2(r.center().x, r.min.y + 56.0);
        for (i, &(_, v, c)) in rows.iter().enumerate() {
            ring(p, center, 40.0 - i as f32 * 12.0, 10.0, v, c);
        }
        let col_w = (r.width() - 16.0) / rows.len() as f32;
        for (i, &(label, v, c)) in rows.iter().enumerate() {
            let x = r.min.x + 8.0 + col_w * (i as f32 + 0.5);
            p.text(pos2(x, r.max.y - 30.0), Align2::CENTER_CENTER, format!("{:.0}%", v * 100.0), theme::bold(13.0), c);
            p.text(pos2(x, r.max.y - 15.0), Align2::CENTER_CENTER, label, theme::text(10.0), theme::SECONDARY);
        }
    }

    fn dock_width(&self) -> f32 {
        1.0
    }

    /// 원본 Dock 5번째 칸: 초록 배터리 링 + 숫자. 배터리가 없는 PC는 CPU 사용률.
    fn dock_ui(&mut self, ui: &mut egui::Ui) {
        if self.sampled.is_none_or(|t| t.elapsed() >= PERIOD) {
            self.sample();
        }
        let r = super::dock_tile(ui);
        let (v, number) = battery_reading(self.battery);
        let p = ui.painter();
        // 원본 실측: 바깥 지름 = 칸 높이 75%, 굵기 6%, 회색 바탕 위 초록 호, 가운데 숫자만.
        let width = r.height() * 0.0625;
        let radius = r.height() * 0.375 - width / 2.0;
        p.circle_stroke(r.center(), radius, Stroke::new(width, theme::DOCK_CONTROL));
        super::ring_arc(p, r.center(), radius, width, v, theme::DOCK_GREEN);
        super::tabular(p, r.center(), Align2::CENTER_CENTER, &number, theme::bold(13.0), theme::LABEL);
    }

    fn next_wake(&self, expanded: bool) -> Option<Duration> {
        expanded.then(|| self.sampled.map_or(Duration::ZERO, |t| PERIOD.saturating_sub(t.elapsed())))
    }
}

/// 배터리 칸의 (고리 비율, 숫자). 배터리가 없으면(데스크톱) 빈 고리와 "—": CPU 값으로 대신 채우면 배터리처럼 보였다.
fn battery_reading(battery: Option<f32>) -> (f32, String) {
    battery.map_or((0.0, "—".into()), |b| (b, format!("{:.0}", b * 100.0)))
}

#[cfg(test)]
mod tests {
    use super::{battery_reading, cpu_usage};

    #[test]
    fn battery_tile_shows_a_dash_not_cpu_without_a_battery() {
        assert_eq!(battery_reading(None), (0.0, "—".to_string()));
        assert_eq!(battery_reading(Some(0.42)), (0.42, "42".to_string()));
    }

    #[test]
    fn cpu_usage_is_busy_share_of_elapsed_time() {
        assert_eq!(cpu_usage((100, 1000), (150, 1200)), 0.75);
        assert_eq!(cpu_usage((100, 1000), (100, 1000)), 0.0, "시간이 안 흘렀으면 0");
    }
}
