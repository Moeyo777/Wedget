//! 스피커 출력 크기(Windows 볼륨 믹서의 초록 막대와 같은 값) 하나만 읽는다. 소리를 녹음하거나 저장하지 않는다.
use std::time::{Duration, Instant};
use windows::Win32::{
    Media::Audio::{Endpoints::IAudioMeterInformation, IMMDeviceEnumerator, MMDeviceEnumerator, eMultimedia, eRender},
    System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx},
};

/// 기본 출력 장치가 바뀌어도(이어폰 연결 등) 따라가도록, 소리가 끊긴 동안 이 간격마다 다시 연다.
const REOPEN: Duration = Duration::from_secs(3);

fn open() -> windows::core::Result<IAudioMeterInformation> {
    unsafe {
        // UI 스레드는 이미 COM이 초기화돼 있을 수 있다(S_FALSE·RPC_E_CHANGED_MODE도 쓸 수 있는 상태).
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)
    }
}

/// 소리 크기의 두 흐름: 느린 것(곡의 큰 흐름)과 빠른 것(비트·순간 변화). 둘 다 커질 땐 빨리, 작아질 땐 천천히.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Envelope {
    pub slow: f32,
    pub fast: f32,
    /// 최근 가장 큰 소리(천천히 줄어듦). 볼륨이 작아도 막대가 높이를 다 쓰도록 이것으로 나눈다.
    reference: f32,
}

fn follow(x: f32, target: f32, dt: f32, up: f32, down: f32) -> f32 {
    x + (target - x) * (dt * if target > x { up } else { down }).min(1.0)
}

impl Envelope {
    pub fn step(self, peak: f32, dt: f32) -> Self {
        let peak = peak.clamp(0.0, 1.0);
        // 자동 증폭: 기준은 약 4초에 걸쳐 줄고, 바닥(0.02)이 있어 무음 잡음까지 키우지는 않는다.
        let reference = peak.max(self.reference * (-dt * 0.25).exp()).max(0.02);
        let target = (peak / reference).powf(0.8);
        Self { slow: follow(self.slow, target, dt, 5.0, 1.8), fast: follow(self.fast, target, dt, 40.0, 9.0), reference }
    }
}

pub const BANDS: usize = 9;
const FLOOR: f32 = 0.12;

/// 스펙트럼 모양 막대 높이(0..1, 왼쪽 = 저음 자리). 실제 주파수 분석이 아니다:
/// 느린 흐름은 왼쪽(저음 자리), 빠른 변화·비트는 오른쪽(고음 자리)을 키우고, 막대마다 다른 박자로 일렁인다.
/// 그리는 쪽은 이 배열만 받으므로, 진짜 스펙트럼으로 바꿀 때는 이 함수 자리만 바꾸면 된다.
pub fn bands(env: Envelope, t: f32) -> [f32; BANDS] {
    let beat = (env.fast - env.slow).max(0.0) * 2.5;
    std::array::from_fn(|i| {
        let (fi, p) = (i as f32, i as f32 / (BANDS - 1) as f32);
        let wobble = 0.5 + 0.5 * ((t * (4.1 + 2.3 * fi) + fi * 1.9).sin() * (t * (1.7 + 0.9 * fi) + fi * 0.7).cos());
        let base = env.slow * (1.0 - 0.5 * p) + env.fast * (0.25 + 0.45 * p);
        (FLOOR + base * (0.45 + 0.55 * wobble) + beat * (0.2 + 0.8 * p) * wobble).clamp(FLOOR, 1.0)
    })
}

pub struct Level {
    meter: Option<IAudioMeterInformation>,
    /// 마지막으로 열기를 시도한 때. 실패해도 3초는 다시 시도하지 않는다(매 프레임 COM 호출 방지).
    opened: Option<Instant>,
    env: Envelope,
    last: Instant,
}

impl Default for Level {
    fn default() -> Self {
        Self { meter: None, opened: None, env: Envelope::default(), last: Instant::now() }
    }
}

impl Level {
    /// 장치가 없거나 읽기에 실패하면 0으로 내려가고, 다음에 다시 연다.
    pub fn read(&mut self) -> Envelope {
        let now = Instant::now();
        // 다시 열기는 UI 스레드에서 수십 ms 걸릴 수 있어서, 측정기가 없거나 소리가 끊겼을 때(장치가 바뀌었을 수 있음)만.
        let suspect = self.meter.is_none() || self.env.fast < 0.01;
        if suspect && self.opened.is_none_or(|at| now - at > REOPEN) {
            self.meter = open().ok();
            self.opened = Some(now);
        }
        let peak = match &self.meter {
            Some(m) => unsafe { m.GetPeakValue() }.ok(),
            None => Some(0.0),
        };
        let peak = peak.unwrap_or_else(|| {
            self.meter = None;
            0.0
        });
        let dt = (now - self.last).as_secs_f32().min(0.2);
        self.last = now;
        self.env = self.env.step(peak, dt);
        self.env
    }
}

#[cfg(test)]
mod tests {
    use super::{BANDS, Envelope, FLOOR, bands};

    /// 이 PC의 기본 출력 장치에서 크기를 읽을 수 있는지(소리 장치가 있어야 해서 평소엔 건너뛴다).
    #[test]
    #[ignore]
    fn opens_default_output_meter() {
        let meter = super::open().expect("기본 출력 장치 크기 측정기를 열 수 있어야 한다");
        let peak = unsafe { meter.GetPeakValue() }.expect("크기를 읽을 수 있어야 한다");
        assert!((0.0..=1.0).contains(&peak), "peak={peak}");
        println!("peak now = {peak}");
    }

    #[test]
    fn fast_follows_quickly_and_slow_lags() {
        let up = Envelope::default().step(1.0, 1.0 / 30.0);
        assert!(up.fast > 0.9 && up.slow < 0.3, "빠른 흐름만 바로 따라 올라간다: {up:?}");
        let down = Envelope { slow: 1.0, fast: 1.0, reference: 1.0 }.step(0.0, 1.0 / 30.0);
        assert!(down.fast < down.slow, "내려갈 때도 빠른 흐름이 먼저: {down:?}");
    }

    #[test]
    fn quiet_music_still_fills_the_bars_but_hiss_does_not() {
        let run = |peak: f32| (0..150).fold(Envelope::default(), |e, _| e.step(peak, 1.0 / 30.0));
        assert!(run(0.05).fast > 0.8, "작은 볼륨도 자동 증폭: {:?}", run(0.05));
        assert!(run(0.002).fast < 0.2, "무음 잡음은 키우지 않는다: {:?}", run(0.002));
    }

    #[test]
    fn bands_are_flat_when_silent_bounded_and_grow_with_sound() {
        assert_eq!(bands(Envelope::default(), 3.7), [FLOOR; BANDS], "소리가 없으면 납작");
        let e = |x: f32| Envelope { slow: x, fast: x, reference: 1.0 };
        let mean = |e: Envelope| (0..200).map(|k| bands(e, k as f32 * 0.05).iter().sum::<f32>()).sum::<f32>();
        for k in 0..200 {
            assert!(bands(e(1.0), k as f32 * 0.05).iter().all(|h| (FLOOR..=1.0).contains(h)));
        }
        assert!(mean(e(0.6)) > mean(e(0.2)), "소리가 크면 막대도 크다");
    }
}
