use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

const SAMPLE_WINDOW: Duration = Duration::from_secs(1);
const MIN_SAMPLE_DURATION: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(super) struct FrameRateCounter {
    frame_times: VecDeque<Instant>,
}

impl FrameRateCounter {
    pub(super) fn tick(&mut self, now: Instant) -> Option<u32> {
        self.frame_times.push_back(now);

        let cutoff = now.checked_sub(SAMPLE_WINDOW).unwrap_or(now);
        while self
            .frame_times
            .front()
            .is_some_and(|frame| *frame < cutoff)
        {
            self.frame_times.pop_front();
        }

        if self.frame_times.len() < 2 {
            return Some(0);
        }

        let elapsed = now.duration_since(*self.frame_times.front()?);
        if elapsed < MIN_SAMPLE_DURATION {
            return None;
        }

        let frame_intervals = self.frame_times.len() - 1;
        Some((frame_intervals as f64 / elapsed.as_secs_f64()).round() as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::FrameRateCounter;
    use std::time::{Duration, Instant};

    #[test]
    fn measures_presented_frame_intervals() {
        let mut counter = FrameRateCounter::default();
        let start = Instant::now();
        let mut measured = None;

        for frame in 0..=90 {
            measured = counter.tick(start + Duration::from_secs_f64(frame as f64 / 60.0));
        }

        assert_eq!(measured, Some(60));
    }

    #[test]
    fn reports_zero_after_a_render_stall() {
        let mut counter = FrameRateCounter::default();
        let start = Instant::now();

        assert_eq!(counter.tick(start), Some(0));
        assert_eq!(counter.tick(start + Duration::from_millis(16)), None);
        assert_eq!(counter.tick(start + Duration::from_secs(2)), Some(0));
    }
}
