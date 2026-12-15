//! Render server-driven walking from a short, fixed-size history. Never predict
//! past the latest position, even if the connection falls silent.
use crate::protocol::TICK_MS;
use bevy_math::Vec3;

#[derive(Clone, Copy)]
struct Sample {
    tick: u64,
    position: Vec3,
}

pub(crate) struct Motion {
    points: [Sample; 4],
    // Relative to the newest tick so long-running worlds retain sub-frame precision.
    behind: f32,
}

impl Motion {
    pub fn new(tick: u64, position: Vec3) -> Self {
        Self {
            points: [Sample { tick, position }; 4],
            behind: 1.5,
        }
    }

    pub fn push(&mut self, tick: u64, position: Vec3) {
        let last = self.points[0];
        if tick <= last.tick {
            return;
        }
        let gap = tick - last.tick;
        if gap > 3 || last.position.distance_squared(position) > 2.25 {
            *self = Self::new(tick, position);
            return;
        }
        if self.behind == 0. {
            // Rebuild a little slack after a stall. Forget rendered points so
            // waiting for the next sample can never make an avatar backtrack.
            self.points.fill(last);
            self.behind = 0.5;
        }
        self.points.rotate_right(1);
        self.points[0] = Sample { tick, position };
        self.behind += gap as f32;
    }

    pub fn advance(&mut self, seconds: f32) -> Vec3 {
        let newest = self.points[0];
        // Catch up after a slow frame without replaying a backlog. At steady
        // cadence the extra half tick absorbs small differences in arrival time.
        self.behind = (self.behind - seconds * 1000. / TICK_MS as f32).clamp(0., 2.);
        let mut end = newest;
        for start in &self.points[1..] {
            let age = (newest.tick - start.tick) as f32;
            if start.tick == end.tick {
                break;
            }
            if self.behind <= age {
                let t = (age - self.behind) / (end.tick - start.tick) as f32;
                return start.position.lerp(end.position, t);
            }
            end = *start;
        }
        end.position
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T: f32 = TICK_MS as f32 / 1000.;

    #[test]
    fn constant_speed_between_packets_even_with_arrival_jitter() {
        let origin = 1u64 << 42;
        let mut trail = Motion::new(origin, Vec3::ZERO);
        let mut last = Vec3::ZERO;
        for frame in 1..=120 {
            // Alternate one 10ms frame early and late around the 50ms tick.
            let tick = (frame + 1) / 5;
            if frame == tick * 5 + if tick % 2 == 0 { 1 } else { -1 } {
                trail.push(origin + tick as u64, Vec3::X * (0.21 * tick as f32));
            }
            let now = trail.advance(T / 5.);
            if frame > 15 {
                assert!((now.x - last.x - 0.042).abs() < 0.00001, "frame {frame}");
            }
            last = now;
        }
    }

    #[test]
    fn preserves_turns_and_stops_on_the_last_sample() {
        let mut trail = Motion::new(1, Vec3::ZERO);
        trail.push(2, Vec3::X);
        trail.push(3, Vec3::X + Vec3::Z);
        assert_eq!(trail.advance(1.5 * T), Vec3::ZERO);
        assert_eq!(trail.advance(T), Vec3::X);
        assert_eq!(trail.advance(T / 2.), Vec3::X + Vec3::Z * 0.5);
        assert_eq!(trail.advance(5.), Vec3::X + Vec3::Z);
        assert_eq!(trail.advance(T), Vec3::X + Vec3::Z);
    }

    #[test]
    fn resuming_after_a_stall_never_replays_the_old_step() {
        let mut trail = Motion::new(5, Vec3::ZERO);
        trail.push(6, Vec3::X);
        assert_eq!(trail.advance(2.), Vec3::X);
        trail.push(7, Vec3::X * 2.);
        assert_eq!(trail.advance(T / 4.), Vec3::X);
        assert_eq!(trail.advance(T / 2.), Vec3::X * 1.25);
        assert_eq!(trail.advance(T), Vec3::X * 2.);
    }

    #[test]
    fn coalesced_packets_use_tick_distance_and_jumps_reset_history() {
        let mut trail = Motion::new(4, Vec3::ZERO);
        trail.push(6, Vec3::X);
        trail.push(5, Vec3::Y);
        assert_eq!(trail.advance(2.5 * T), Vec3::X * 0.5);
        trail.push(7, Vec3::Z * 200.);
        assert_eq!(trail.advance(0.), Vec3::Z * 200.);
        trail.push(12, Vec3::Z * 201.);
        assert_eq!(trail.advance(0.), Vec3::Z * 201.);
    }
}
