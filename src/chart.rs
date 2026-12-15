use bevy_math::{Rect, Vec2};

pub const PANEL: Vec2 = Vec2::new(600., 588.);

#[derive(Default, Clone, Copy)]
pub struct View {
    pub level: u8,
    center: Vec2,
}

impl View {
    pub fn rect(self, bounds: Rect) -> Rect {
        if self.level == 0 {
            return bounds;
        }
        let size = (PANEL * (0.8 / (1 << (self.level - 1)) as f32)).min(bounds.size());
        let half = size * 0.5;
        Rect::from_center_size(
            self.center.clamp(bounds.min + half, bounds.max - half),
            size,
        )
    }

    // RelativeCursorPosition is centred on zero with edges at +/- 0.5.
    pub fn point(self, bounds: Rect, cursor: Vec2) -> Vec2 {
        let rect = self.rect(bounds);
        rect.center() + cursor * rect.size()
    }

    pub fn zoom(&mut self, bounds: Rect, delta: i8, cursor: Option<Vec2>, here: Vec2) {
        let level = self.level.saturating_add_signed(delta).min(5);
        if level == self.level {
            return;
        }
        let anchor = cursor.map(|uv| self.point(bounds, uv)).unwrap_or_else(|| {
            if self.level == 0 {
                here
            } else {
                self.rect(bounds).center()
            }
        });
        self.level = level;
        self.center = anchor - cursor.unwrap_or_default() * self.rect(bounds).size();
        self.center = self.rect(bounds).center();
    }

    pub fn pan(&mut self, bounds: Rect, amount: Vec2) {
        self.center = self.rect(bounds).center() + amount * self.rect(bounds).size();
        self.center = self.rect(bounds).center();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bounds() -> Rect {
        Rect::new(-576., -832., 320., 576.)
    }

    #[test]
    fn terrain_zoom_preserves_cursor_and_world_scale() {
        let bounds = bounds();
        let mut view = View::default();
        let uv = Vec2::new(0.16, -0.22);
        let p = view.point(bounds, uv);
        for _ in 0..6 {
            view.zoom(bounds, 1, Some(uv), Vec2::ZERO);
            assert!(view.point(bounds, uv).distance(p) < 0.001);
            let scale = view.rect(bounds).size() / PANEL;
            assert!((scale.x - scale.y).abs() < 0.0001);
        }
        assert_eq!(view.level, 5);
        view.zoom(bounds, -5, None, p);
        assert_eq!(view.rect(bounds), bounds);
    }

    #[test]
    fn keyboard_zoom_centers_player_and_pan_stops_at_edges() {
        let b = bounds();
        let here = Vec2::new(-256., -466.);
        let mut view = View::default();
        view.zoom(b, 3, None, here);
        assert_eq!(view.point(b, Vec2::ZERO), here);
        for dir in [Vec2::ONE, Vec2::NEG_ONE] {
            view.pan(b, dir * 100.);
            assert!(
                view.point(b, dir * 0.5)
                    .distance(b.center() + dir * b.size() * 0.5)
                    < 0.001
            );
            view.pan(b, -dir * 0.1);
            assert!(b.contains(view.rect(b).min) && b.contains(view.rect(b).max));
        }
    }
}
