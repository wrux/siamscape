//! Convert continuous wheel input to bounded page turns for the hovered panel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Focus {
    #[default]
    Blocked,
    World,
    Targets,
    Chat,
    Guide,
    Journal,
    Pack,
    Spells,
}

#[derive(Default)]
pub(crate) struct Gesture {
    focus: Focus,
    last: f64,
    remainder: f32,
    turned: Option<f64>,
}

pub(crate) fn lines(y: f32, pixels: bool) -> f32 {
    if pixels { y / 72. } else { y }
}

impl Gesture {
    // Positive turns go forward (wheel down). Do not replay the tail of a
    // rapid trackpad gesture as additional pages after the input has stopped.
    pub fn turn(&mut self, focus: Focus, now: f64, amount: f32) -> isize {
        if focus != self.focus || now - self.last > 0.25 || self.remainder * amount < 0. {
            self.remainder = 0.;
            self.turned = None;
        }
        self.focus = focus;
        self.last = now;
        self.remainder += amount;
        if self.remainder.abs() < 1. {
            return 0;
        }
        let direction = -self.remainder.signum() as isize;
        self.remainder = self.remainder.fract();
        if self.turned.is_some_and(|t| now - t < 0.14) {
            return 0;
        }
        self.turned = Some(now);
        direction
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_accumulate_without_crossing_panels_or_pauses() {
        let mut input = Gesture::default();
        let half = lines(-36., true);
        assert_eq!(input.turn(Focus::Pack, 0., half), 0);
        assert_eq!(input.turn(Focus::Guide, 0.1, half), 0);
        assert_eq!(input.turn(Focus::Guide, 0.5, half), 0);
        assert_eq!(input.turn(Focus::Guide, 0.6, half), 1);
        assert_eq!(input.turn(Focus::Journal, 0.61, lines(1., false)), -1);
    }

    #[test]
    fn large_flicks_do_not_skip_pages_or_queue_turns() {
        let mut input = Gesture::default();
        assert_eq!(input.turn(Focus::Guide, 0., -9.), 1);
        assert_eq!(input.turn(Focus::Guide, 0.02, -8.), 0);
        assert_eq!(input.turn(Focus::Guide, 0.2, 0.), 0);
        assert_eq!(input.turn(Focus::Guide, 0.21, 1.), -1);
    }
}
