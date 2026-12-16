#[path = "chart/search.rs"]
pub mod search;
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

    pub fn focus(&mut self, bounds: Rect, point: Vec2, level: u8) {
        self.level = level.clamp(1, 5);
        self.center = point;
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
    fn search_focus_keeps_edge_destinations_in_view() {
        let mut view = View::default();
        let b = bounds();
        for goal in [Vec2::ZERO, b.min, b.max, Vec2::new(-512., -628.)] {
            view.focus(b, goal, 3);
            let rect = view.rect(b);
            assert!(rect.contains(goal) && b.contains(rect.min) && b.contains(rect.max));
            assert_eq!(view.level, 3);
        }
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

/// Logical pixels around the player's centre. The same projection drives clicks,
/// terrain sampling, and all local markers regardless of the HUD scale.
pub mod local {
    use bevy_math::{Rot2, Vec2};
    pub const DIAMETER: f32 = 200.;
    pub const WORLD_SPAN: f32 = 100.;

    pub fn unproject(uv: Vec2, here: Vec2, yaw: f32) -> Option<Vec2> {
        (uv.length_squared() <= 0.25).then(|| here + Rot2::radians(-yaw) * (uv * WORLD_SPAN))
    }

    pub fn project(point: Vec2, here: Vec2, yaw: f32) -> Option<Vec2> {
        let delta = Rot2::radians(yaw) * (point - here) * (DIAMETER / WORLD_SPAN);
        let radius = DIAMETER / 2.;
        (delta.length_squared() <= radius * radius).then(|| delta + Vec2::splat(radius))
    }

    pub fn on_rim(point: Vec2, here: Vec2, inset: f32) -> Vec2 {
        let reach = (0.5 - inset / DIAMETER) * WORLD_SPAN;
        here + (point - here).clamp_length_max(reach)
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum PlayerRole {
        Visitor,
        Friend,
        Member,
        Leader,
    }

    impl PlayerRole {
        pub fn diameter(self) -> f32 {
            if self == Self::Visitor { 8. } else { 14. }
        }

        pub fn label(self) -> &'static str {
            match self {
                Self::Leader => "Leader",
                Self::Member => "Group",
                Self::Friend => "Friend",
                Self::Visitor => "Player",
            }
        }

        pub fn resolve(
            id: u64,
            group: &[(u64, String)],
            online: &std::collections::HashMap<u8, u64>,
        ) -> Self {
            match group.iter().position(|m| m.0 == id) {
                Some(0) => Self::Leader,
                Some(_) => Self::Member,
                None if online.values().any(|peer| *peer == id) => Self::Friend,
                None => Self::Visitor,
            }
        }

        // Only party membership grants an off-map bearing.
        pub fn point(self, position: Vec2, here: Vec2) -> Vec2 {
            match self {
                Self::Member | Self::Leader => on_rim(position, here, 9.),
                Self::Visitor | Self::Friend => position,
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn friends_follow_session_identity_and_only_parties_get_rim_markers() {
            use PlayerRole::*;
            let group = [(5, "Dao".into()), (6, "Lek".into())];
            let mut online = std::collections::HashMap::from([(1, 5), (2, 6), (3, 7)]);
            assert_eq!(PlayerRole::resolve(5, &group, &online), Leader);
            assert_eq!(PlayerRole::resolve(6, &group, &online), Member);
            assert_eq!(PlayerRole::resolve(7, &group, &online), Friend);
            assert_eq!(PlayerRole::resolve(5, &[], &online), Friend);
            online.insert(3, 8);
            assert_eq!(PlayerRole::resolve(7, &group, &online), Visitor);
            assert_eq!(PlayerRole::resolve(8, &group, &online), Friend);
            online.clear();
            assert_eq!(PlayerRole::resolve(8, &group, &online), Visitor);
            let here = Vec2::new(-15., 22.);
            let far = here + Vec2::X * 72.;
            for yaw in [0., 1.7, -2.3] {
                for role in [Visitor, Friend, Member, Leader] {
                    let near = here + Vec2::Y * 16.;
                    assert_eq!(role.point(near, here), near);
                    assert_eq!(
                        project(role.point(far, here), here, yaw).is_some(),
                        matches!(role, Member | Leader)
                    );
                }
            }
        }

        #[test]
        fn rotated_clicks_land_under_the_marker_and_ignore_corners() {
            let here = Vec2::new(-230., 413.);
            for yaw in [0., 0.37, std::f32::consts::FRAC_PI_2, -2.7] {
                for uv in [Vec2::ZERO, Vec2::new(-0.29, 0.4), Vec2::new(0.48, -0.1)] {
                    let point = unproject(uv, here, yaw).unwrap();
                    let marker = project(point, here, yaw).unwrap();
                    assert!(marker.distance((uv + Vec2::splat(0.5)) * DIAMETER) < 0.001);
                }
                assert!(unproject(Vec2::splat(0.38), here, yaw).is_none());
                assert!(project(here + Vec2::splat(38.), here, yaw).is_none());
            }
        }

        #[test]
        fn distant_flag_keeps_its_bearing_and_nearby_targets_stay_exact() {
            let here = Vec2::new(14., 23.);
            let far = here + Vec2::new(-300., 400.);
            let near = here + Vec2::Y * 8.;
            assert_eq!(on_rim(near, here, 19.), near);
            assert_eq!(on_rim(here, here, 19.), here);
            let pin = on_rim(far, here, 19.);
            let offset = project(pin, here, 1.4).unwrap() - Vec2::splat(DIAMETER / 2.);
            assert!((offset.length() - 81.).abs() < 0.001);
            assert!(
                offset
                    .normalize()
                    .distance(Rot2::radians(1.4) * (far - here).normalize())
                    < 0.001
            );
        }
    }
}
