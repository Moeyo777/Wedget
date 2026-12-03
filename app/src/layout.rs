//! 패널 격자와 모양 보간. 순수 계산만 둔다(시험 대상).
use eframe::egui::{Rect, Vec2, pos2, vec2};

/// iOS 작은 위젯처럼 정사각 칸. 중간 위젯은 가로 2칸.
pub const TILE: f32 = 140.0;
pub const GAP: f32 = 10.0;
pub const PAD: f32 = 14.0;
pub const COLS: usize = 4;
pub const PANEL_RADIUS: f32 = 30.0;

/// 위젯 칸(span 1 또는 2)을 왼쪽부터 채우고, 남은 칸에 안 맞으면 다음 줄로. 패널 왼쪽 위 기준 좌표.
pub fn place(spans: &[usize]) -> Vec<Rect> {
    let (mut col, mut row) = (0, 0);
    spans
        .iter()
        .map(|&span| {
            let span = span.clamp(1, COLS);
            if col + span > COLS {
                (col, row) = (0, row + 1);
            }
            let min = pos2(PAD + col as f32 * (TILE + GAP), PAD + row as f32 * (TILE + GAP));
            col += span;
            Rect::from_min_size(min, vec2(span as f32 * TILE + (span - 1) as f32 * GAP, TILE))
        })
        .collect()
}

pub fn panel_size(spans: &[usize]) -> Vec2 {
    let rows = place(spans).last().map_or(1.0, |r| ((r.min.y - PAD) / (TILE + GAP)).round() + 1.0);
    vec2(COLS as f32 * TILE + (COLS - 1) as f32 * GAP + 2.0 * PAD, rows * TILE + (rows - 1.0) * GAP + 2.0 * PAD)
}

/// 알약·라이브 표시·패널은 모두 위쪽 가운데에 붙은 둥근 사각형 하나로 그린다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub size: Vec2,
    pub radius: f32,
}

impl Shape {
    /// 창(폭 `window_w`) 안에서 위쪽 가운데에 놓인 사각형.
    pub fn rect(self, window_w: f32) -> Rect {
        Rect::from_min_size(pos2((window_w - self.size.x) / 2.0, 0.0), self.size)
    }
}

/// 감쇠 스프링 하나. 시작 시각 기준 닫힌 식이라 프레임 간격(대기 뒤 긴 첫 프레임)에 흔들리지 않는다.
#[derive(Clone, Copy, Debug)]
pub struct Spring {
    target: f32,
    /// 시작 순간의 (값 - 목표)와 속도.
    d0: f32,
    v0: f32,
    zeta: f32,
    omega: f32,
}

/// 움직임의 느낌: 감쇠비(1 = 튕김 없음)와 응답 시간(초).
#[derive(Clone, Copy, Debug)]
pub struct Feel {
    pub damping: f32,
    pub response: f32,
}

/// 패널로 펼칠 때: 튕기지 않는다(창 크기가 패널 크기라 넘치면 잘린다). 애플 기본값(감쇠 1.0, 응답 0.3~0.4초).
pub const OPEN: Feel = Feel { damping: 1.0, response: 0.4 };
/// 전체 화면에서 사라질 때: 짧고 튕기지 않는다(전체 화면 앱 위에 오래 남지 않게).
pub const VANISH: Feel = Feel { damping: 1.0, response: 0.2 };
/// 알약·라이브로 돌아올 때: 거의 튕기지 않게(넘침 약 0.2%). 클릭은 던지는 동작이 아니라서 큰 튕김은 과했다(사용자 피드백).
pub const SETTLE: Feel = Feel { damping: 0.9, response: 0.42 };
/// 우클릭 메뉴·완료 버튼처럼 작은 팝오버: 튕김 없이 짧게(작은 팝오버 125~250ms).
pub const POP: Feel = Feel { damping: 1.0, response: 0.25 };

impl Spring {
    pub fn rest(x: f32) -> Self {
        Self { target: x, d0: 0.0, v0: 0.0, zeta: 1.0, omega: 1.0 }
    }

    /// x에서 속도 v로 움직이는 중(놓을 때 손가락 속도를 이어받는다). 바로 `retarget`해서 쓴다.
    pub fn moving(x: f32, v: f32) -> Self {
        Self { target: x, d0: 0.0, v0: v, zeta: 1.0, omega: 1.0 }
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    /// t초 뒤의 (값, 속도).
    pub fn sample(&self, t: f32) -> (f32, f32) {
        let z = self.zeta.min(0.999); // 임계 감쇠의 0으로 나눔을 피한다(차이는 눈에 안 보인다).
        let w0 = self.omega;
        let wd = w0 * (1.0 - z * z).sqrt();
        let (sin, cos) = (wd * t).sin_cos();
        let decay = (-z * w0 * t).exp();
        let d = decay * (self.d0 * cos + (self.v0 + z * w0 * self.d0) / wd * sin);
        let v = decay * (self.v0 * cos - (z * w0 * self.v0 + w0 * w0 * self.d0) / wd * sin);
        (self.target + d, v)
    }

    /// 지금(t) 값·속도를 이어받아 새 목표로.
    pub fn retarget(&self, t: f32, target: f32, feel: Feel) -> Self {
        let (x, v) = self.sample(t);
        Self { target, d0: x - target, v0: v, zeta: feel.damping, omega: std::f32::consts::TAU / feel.response }
    }

    pub fn settled(&self, t: f32) -> bool {
        let (x, v) = self.sample(t);
        // 반 픽셀·초당 8픽셀 안이면 눈에 안 보인다. 더 조이면 접힌 뒤에도 패널 크기 영역이 클릭을 오래 막는다.
        (x - self.target).abs() < 0.5 && v.abs() < 8.0
    }
}

/// 시작 시각(egui 시각, 초)을 함께 든 스프링 하나. Dock 칸 위치(점)·메뉴 열림 정도(0..1) 같은 값 하나에 쓴다.
#[derive(Clone, Copy, Debug)]
pub struct Anim {
    s: Spring,
    t0: f64,
    /// 값 → 스프링 단위 배율. 멈춤 판정(반 픽셀)이 점 단위라서 0..1 값은 100배로 굴린다(0.5% 안에서 멈춤).
    k: f32,
}

impl Anim {
    /// 점 단위 값(위치·폭).
    pub fn rest(x: f32) -> Self {
        Self { s: Spring::rest(x), t0: 0.0, k: 1.0 }
    }

    /// 0..1 값(열림 정도·들림 정도).
    pub fn unit(x: f32) -> Self {
        Self { s: Spring::rest(x * 100.0), t0: 0.0, k: 100.0 }
    }

    fn t(&self, now: f64) -> f32 {
        (now - self.t0).max(0.0) as f32
    }

    /// 멈췄으면 목표 그대로: 멈춤 판정 안의 작은 차이(예: 0.998)가 남으면 그 배율로 굳어 칸 테두리에 하얀 선이 남았다.
    pub fn get(&self, now: f64) -> f32 {
        let t = self.t(now);
        if self.s.settled(t) { self.s.target() / self.k } else { self.s.sample(t).0 / self.k }
    }

    pub fn target(&self) -> f32 {
        self.s.target() / self.k
    }

    /// 지금 값·속도를 이어받아 새 목표로. 같은 목표면 그대로(매 프레임 불러도 된다). `motion`이 꺼져 있으면 바로 간다.
    pub fn to(&mut self, now: f64, target: f32, feel: Feel, motion: bool) {
        let target = target * self.k;
        if !motion {
            *self = Self { s: Spring::rest(target), t0: 0.0, k: self.k };
        } else if target != self.s.target() {
            self.s = self.s.retarget(self.t(now), target, feel);
            self.t0 = now;
        }
    }

    /// 끌던 것을 놓을 때(점 단위): 지금 자리 x와 손가락 속도 v를 이어받아 목표로.
    pub fn throw(now: f64, x: f32, v: f32, target: f32, feel: Feel) -> Self {
        Self { s: Spring::moving(x, v).retarget(0.0, target, feel), t0: now, k: 1.0 }
    }

    pub fn settled(&self, now: f64) -> bool {
        self.s.settled(self.t(now))
    }

    /// 움직임은 그대로 두고 값 전체(지금 자리·목표)를 d만큼 옮긴다(창 자리가 바뀔 때 칸이 미끄러지지 않게).
    pub fn shift(&mut self, d: f32) {
        self.s.target += d * self.k;
    }
}

/// 모양 전체(폭·높이·모서리)를 스프링 셋으로.
#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub to: Shape,
    w: Spring,
    h: Spring,
    r: Spring,
}

impl Motion {
    pub fn rest(s: Shape) -> Self {
        Self { to: s, w: Spring::rest(s.size.x), h: Spring::rest(s.size.y), r: Spring::rest(s.radius) }
    }

    pub fn sample(&self, t: f32) -> Shape {
        let v = |s: &Spring| s.sample(t).0;
        Shape { size: vec2(v(&self.w).max(0.0), v(&self.h).max(0.0)), radius: v(&self.r).max(0.0) }
    }

    pub fn retarget(&self, t: f32, to: Shape, feel: Feel) -> Self {
        Self {
            to,
            w: self.w.retarget(t, to.size.x, feel),
            h: self.h.retarget(t, to.size.y, feel),
            r: self.r.retarget(t, to.radius, feel),
        }
    }

    pub fn settled(&self, t: f32) -> bool {
        self.w.settled(t) && self.h.settled(t) && self.r.settled(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_settled_value_is_exactly_its_target() {
        let mut a = Anim::unit(0.0);
        a.to(0.0, 1.0, POP, true);
        let t = (0..400).map(|i| i as f64 * 0.01).find(|&t| a.settled(t)).expect("settles");
        assert_eq!(a.get(t), 1.0);
    }

    #[test]
    fn shift_moves_a_moving_value_and_its_target_together() {
        let mut a = Anim::rest(0.0);
        a.to(0.0, 100.0, OPEN, true);
        let (mid, target) = (a.get(0.1), a.target());
        a.shift(-30.0);
        assert!((a.get(0.1) - (mid - 30.0)).abs() < 1e-3);
        assert_eq!(a.target(), target - 30.0);
    }

    #[test]
    fn wraps_medium_tile_that_does_not_fit_the_row() {
        let r = place(&[1, 2, 2]);
        assert_eq!(r[1].min.x, PAD + TILE + GAP);
        assert_eq!(r[2].min, pos2(PAD, PAD + TILE + GAP), "세 칸째부터 2칸이 안 들어가 다음 줄");
        assert_eq!(r[2].width(), 2.0 * TILE + GAP);
    }

    #[test]
    fn panel_height_counts_rows() {
        let one = panel_size(&[1, 2, 1]);
        let two = panel_size(&[1, 2, 1, 2]);
        assert_eq!(one.y, TILE + 2.0 * PAD);
        assert_eq!(two.y, 2.0 * TILE + GAP + 2.0 * PAD);
        assert_eq!(one.x, two.x);
    }

    /// (멈추는 시각, 목표를 넘어선 최대 비율)
    fn run(feel: Feel, from: f32, to: f32) -> (f32, f32) {
        let s = Spring::rest(from).retarget(0.0, to, feel);
        let (mut t, mut peak) = (0.0f32, 0.0f32);
        while !s.settled(t) {
            peak = peak.max((s.sample(t).0 - to) / (to - from));
            t += 0.001;
            assert!(t < 3.0, "스프링이 멈추지 않는다");
        }
        (t, peak)
    }

    #[test]
    fn open_spring_settles_without_overshoot() {
        let (t, peak) = run(OPEN, 34.0, 318.0);
        assert!(t < 0.8, "펼치기 {t}초");
        assert!(peak <= 0.0005, "패널은 넘치면 창에 잘린다: {peak}");
    }

    #[test]
    fn settle_spring_barely_overshoots_and_stops() {
        let (t, peak) = run(SETTLE, 168.0, 280.0);
        assert!(t < 1.0, "돌아오기 {t}초");
        assert!(peak < 0.005, "튕김은 눈에 거의 안 띄게(0.5% 미만): {peak}");
    }

    #[test]
    fn collapsing_panel_to_pill_settles_quickly() {
        // 접는 동안은 패널 크기 영역이 클릭을 막으므로 멈춤 판정이 늦으면 안 된다(실제 이동 거리로 잰다).
        let (tw, _) = run(SETTLE, 618.0, 168.0);
        let (th, _) = run(SETTLE, 318.0, 34.0);
        assert!(tw.max(th) < 0.75, "접기 멈춤 {tw:.3}s / {th:.3}s");
    }

    #[test]
    fn vanish_drops_below_a_pixel_within_the_deadline() {
        // 알약·라이브 높이(34)에서 0까지: 1px 아래로 내려가는 시각이 250ms 상한보다 빨라야 한다.
        let s = Spring::rest(34.0).retarget(0.0, 0.0, VANISH);
        let t = (0..1000).map(|k| k as f32 * 0.001).find(|&t| s.sample(t).0 < 1.0).expect("내려가야 한다");
        assert!(t < 0.25, "사라짐 {t:.3}s");
    }

    #[test]
    fn thrown_anim_starts_at_release_point_with_finger_velocity() {
        let a = Anim::throw(10.0, 300.0, 900.0, 200.0, SETTLE);
        assert!((a.get(10.0) - 300.0).abs() < 1e-3, "놓은 자리에서 시작");
        assert!(a.get(10.02) > 300.0, "손가락 방향(오른쪽)으로 조금 더 가다가 돌아온다");
        assert!(a.settled(12.0) && (a.get(12.0) - 200.0).abs() < 0.5);
    }

    #[test]
    fn unit_anim_is_not_called_settled_before_it_arrives() {
        // 열림 정도(0..1)가 반쯤에서 "멈춤"으로 판정되면 다시 그리기가 끊겨 메뉴가 반투명하게 멈춘다.
        for feel in [POP, OPEN, VANISH] {
            for (from, to) in [(0.0, 1.0), (1.0, 0.0)] {
                let mut a = Anim::unit(from);
                a.to(0.0, to, feel, true);
                let t = (0..3000).map(|k| k as f64 * 0.001).find(|&t| a.settled(t)).expect("멈춰야 한다");
                assert!((a.get(t) - to).abs() < 0.01, "{feel:?} {from}->{to}: {t}s에 {}", a.get(t));
            }
        }
    }

    #[test]
    fn anim_without_motion_jumps_to_target() {
        let mut a = Anim::rest(0.0);
        a.to(5.0, 1.0, POP, false);
        assert_eq!(a.get(5.0), 1.0);
        assert!(a.settled(5.0));
    }

    #[test]
    fn retarget_keeps_position_and_velocity() {
        let s = Spring::rest(34.0).retarget(0.0, 318.0, OPEN);
        let (x, v) = s.sample(0.1);
        let r = s.retarget(0.1, 34.0, SETTLE);
        let (x2, v2) = r.sample(0.0);
        assert!((x - x2).abs() < 1e-3 && (v - v2).abs() < 1e-2, "중간에 방향을 바꿔도 튀지 않는다");
    }
}
