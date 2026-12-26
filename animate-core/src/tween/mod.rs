mod repeat;
mod spec;

pub use repeat::Repeat;
pub use spec::TweenSpec;

use crate::easing::Easing;
use crate::interpolate::Interpolate;
use crate::{Activity, Animation, Time};
use core::fmt;
use core::ops::Deref;
use core::time::Duration;

#[derive(Debug, Clone)]
pub struct Tween<T> {
    pub spec: TweenSpec,
    current: T,
    from: T,
    target: T,
    start: Option<Duration>,
    pending: bool,
    running: bool,
}

impl<T> Tween<T>
where
    T: Interpolate + Clone + PartialEq,
{
    pub fn new(initial: T) -> Self {
        Self::from_spec(TweenSpec::default(), initial)
    }

    pub fn from_spec(spec: TweenSpec, initial: T) -> Self {
        Self {
            spec,
            from: initial.clone(),
            target: initial.clone(),
            current: initial,
            start: None,
            pending: false,
            running: false,
        }
    }

    pub fn spec(mut self, spec: TweenSpec) -> Self {
        self.spec = spec;
        self
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.spec.duration = duration;
        self
    }

    pub fn delay(mut self, delay: Duration) -> Self {
        self.spec.delay = delay;
        self
    }

    pub fn easing(mut self, easing: Easing) -> Self {
        self.spec.easing = easing;
        self
    }

    pub fn repeat(mut self, repeat: Repeat) -> Self {
        self.spec.repeat = repeat;
        self
    }

    pub fn alternate(mut self, alternate: bool) -> Self {
        self.spec.alternate = alternate;
        self
    }

    pub fn to(&mut self, target: T) {
        if self.running || self.pending {
            if target == self.target {
                return;
            }
        } else if target == self.current {
            self.target = target;
            return;
        }
        self.target = target;
        self.pending = true;
    }

    pub fn is_running(&self) -> bool {
        self.running || self.pending
    }

    pub fn finish(&mut self) {
        self.current = self.target.clone();
        self.halt();
    }

    pub fn stop(&mut self) {
        self.halt();
    }

    fn halt(&mut self) {
        self.start = None;
        self.pending = false;
        self.running = false;
    }

    pub fn advance(&mut self, time: Time) -> Activity {
        if self.pending {
            self.from = self.current.clone();
            self.start = Some(time.elapsed);
            self.pending = false;
            self.running = true;
        }

        let Some(start) = self.start else {
            return Activity::NONE;
        };

        let active = time
            .elapsed
            .saturating_sub(start)
            .saturating_sub(self.spec.delay);

        if self.spec.duration.is_zero() {
            let changed = self.target != self.current;
            self.current = self.target.clone();
            self.halt();
            return Activity {
                changed,
                running: false,
                finished: true,
            };
        }

        let total_cycles = self.spec.repeat.cycles();
        let active_nanos = active.as_nanos();
        let duration_nanos = self.spec.duration.as_nanos();
        let (cycle, frac) = if active_nanos < duration_nanos {
            let frac = if duration_nanos <= u64::MAX as u128 {
                (active_nanos as u64) as f32 / (duration_nanos as u64) as f32
            } else {
                active_nanos as f32 / duration_nanos as f32
            };
            (0u64, frac)
        } else if active_nanos <= u64::MAX as u128 {
            let a = active_nanos as u64;
            let d = duration_nanos as u64;
            (a / d, (a % d) as f32 / d as f32)
        } else {
            let q = active_nanos / duration_nanos;
            let rem = active_nanos - q * duration_nanos;
            (q as u64, rem as f32 / duration_nanos as f32)
        };

        if cycle >= total_cycles {
            let end = self.cycle_end(total_cycles - 1);
            let changed = end != self.current;
            self.current = end;
            self.halt();
            return Activity {
                changed,
                running: false,
                finished: true,
            };
        }
        let t = if self.spec.alternate && cycle % 2 == 1 {
            1.0 - frac
        } else {
            frac
        };
        let value = T::lerp(&self.from, &self.target, (self.spec.easing)(t));
        let changed = value != self.current;
        self.current = value;
        Activity {
            changed,
            running: true,
            finished: false,
        }
    }

    fn cycle_end(&self, cycle: u64) -> T {
        if self.spec.alternate && cycle % 2 == 1 {
            self.from.clone()
        } else {
            self.target.clone()
        }
    }
}

impl<T: Default> Default for Tween<T>
where
    T: Interpolate + Clone + PartialEq,
{
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T> Deref for Tween<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.current
    }
}

impl<T> fmt::Display for Tween<T>
where
    T: Interpolate + Clone + PartialEq + fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.current.fmt(f)
    }
}

impl<T> Animation for Tween<T>
where
    T: Interpolate + Clone + PartialEq,
{
    type Value = T;

    #[inline]
    fn advance(&mut self, time: Time) -> Activity {
        Tween::advance(self, time)
    }

    #[inline]
    fn value(&self) -> &T {
        &self.current
    }

    #[inline]
    fn target(&self) -> &T {
        &self.target
    }

    #[inline]
    fn to(&mut self, target: T) {
        Tween::to(self, target);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Clock;

    #[test]
    fn tween_advance_cycles_and_large_durations() {
        let mut clock = Clock::new();
        let mut tween = Tween::new(0.0f32)
            .duration(Duration::from_millis(500))
            .repeat(Repeat::Times(3))
            .alternate(true);
        tween.to(100.0);

        let mut samples = [0.0f32; 6];
        for slot in &mut samples {
            let t = clock.advance(Duration::from_millis(250));
            tween.advance(t);
            *slot = *tween;
        }
        assert_eq!(samples, [0.0, 50.0, 100.0, 50.0, 0.0, 50.0]);
        let t = clock.advance(Duration::from_millis(250));
        let act = tween.advance(t);
        assert!(act.finished);
        assert_eq!(*tween, 100.0);

        // Exercise the > u64::MAX nanoseconds fallback path (> 584 years).
        let huge = Duration::from_secs(20_000_000_000);
        let mut long_tween = Tween::new(0.0f32).duration(Duration::from_secs(10_000_000_000));
        long_tween.to(100.0);
        long_tween.advance(Time::new(Duration::ZERO, Duration::ZERO));
        let act = long_tween.advance(Time::new(huge, huge));
        assert!(act.finished);
        assert_eq!(*long_tween, 100.0);
    }
}
