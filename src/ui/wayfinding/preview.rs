use super::*;
use crate::content::WorldDefinition;

#[derive(Component)]
pub(in crate::ui) struct Sample(usize);
#[derive(Component)]
pub(in crate::ui) struct Estimate;

const PINK: Color = Color::srgb(1., 0.56, 0.89);

pub(super) fn setup(chart: &mut ChildSpawnerCommands, assets: &AssetServer) {
    for i in 0..DOTS {
        chart.spawn((
            Sample(i),
            Node {
                display: Display::None,
                width: px(6),
                height: px(6),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(3)),
                ..chart_node(Vec2::ZERO)
            },
            UiTransform::from_translation(Val2::percent(-50., -50.)),
            BackgroundColor(PINK),
            BorderColor::all(INK),
            ZIndex(1),
        ));
    }
    chart.spawn((
        Estimate,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            left: px(8),
            bottom: px(8),
            padding: UiRect::axes(px(9), px(3)),
            border: UiRect::left(px(3)),
            ..default()
        },
        BorderColor::all(PINK),
        BackgroundColor(INK),
        ZIndex(6),
        lettering(assets, "", 16., CREAM, true),
    ));
}

// A preview never takes ownership of the character's current walk.
#[derive(Default)]
pub(in crate::ui) struct Preview {
    key: Option<(Option<usize>, Vec2, Vec2)>,
    route: Route,
    distance: Option<f32>,
}

impl Preview {
    fn plan(&mut self, world: &WorldDefinition, here: Vec2, goal: Option<Vec2>) {
        self.distance = None;
        if let Some(goal) = goal {
            self.route.plan(world, here, goal);
            // A bounded search can return a partial path to the closest tile.
            if self.route.points.first() == Some(&goal) {
                self.distance = Some(self.route.remaining_distance(here));
            }
        }
    }
}

pub(in crate::ui) fn draw(
    mut preview: Local<Preview>,
    atlas: Single<&Node, With<Atlas>>,
    state: Res<ChartState>,
    search: Res<search::Search>,
    db: Res<ContentDatabase>,
    network: Res<NetworkClient>,
    player: Single<&Transform, With<Player>>,
    estimate: Single<(&mut Node, &mut Text), (With<Estimate>, Without<Atlas>)>,
    mut samples: Query<(&Sample, &mut Node), (Without<Atlas>, Without<Estimate>)>,
) {
    let (mut badge, mut text) = estimate.into_inner();
    let world = &db.world;
    let area = state.view.rect(map_rect(world));
    let selected = search
        .target(&db, &network)
        .filter(|(_, p)| atlas.display != Display::None && !search.open && area.contains(*p));
    let Some((place, p)) = selected else {
        if preview.key.take().is_some() {
            badge.display = Display::None;
            for (_, mut node) in &mut samples {
                node.display = Display::None;
            }
        }
        return;
    };
    let here = player.translation.xz();
    // Reproject on zoom or pan, but only run A* again after meaningful movement.
    if !preview.key.is_some_and(|(i, start, end)| {
        i == place.object
            && start.distance(here) < 3.
            && (end == p || (i.is_some() && end.distance(p) < 0.65))
    }) {
        let goal = match place.object {
            Some(i) => {
                let obj = &world.objects[i];
                world.beside(here, p, obj.collision_radius).map(|landing| {
                    if obj.patrol.is_some() {
                        crate::navigation::approach(world, here, p)
                    } else {
                        landing.xz()
                    }
                })
            }
            None => world.chart_landing(world.clamp_point(p)).map(|v| v.xz()),
        };
        preview.plan(world, here, goal);
        preview.key = Some((place.object, here, p));
    }
    let mut dots = [None; DOTS];
    let caption = if let Some(distance) = preview.distance {
        dots = preview.route.trail(preview.key.unwrap().1, true);
        let seconds = network.run.travel_seconds(distance).ceil() as u32;
        format!(
            "On foot   /   {:.0} units   /   ~{}:{:02}",
            distance.ceil(),
            seconds / 60,
            seconds % 60
        )
    } else {
        "No complete walking route found".into()
    };
    let caption = format!("{}   /   {}\n{caption}", place.name, place.area);
    if text.0 != caption {
        text.0 = caption;
    }
    if badge.display != Display::Flex {
        badge.display = Display::Flex;
    }
    for (sample, mut node) in &mut samples {
        if let Some(point) = dots[sample.0].filter(|p| area.contains(*p)) {
            let at = chart_node((point - area.min) / area.size());
            if node.display != Display::Flex || node.left != at.left || node.top != at.top {
                node.display = Display::Flex;
                node.left = at.left;
                node.top = at.top;
            }
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimate_counts_detours_and_clears_stale_paths() {
        let mut world: WorldDefinition =
            ron::from_str(include_str!("../../../assets/definitions/world.ron")).unwrap();
        world.objects.clear();
        world.blocked = vec![[4., -5., 6., 5.]];
        let mut preview = Preview::default();
        preview.plan(&world, Vec2::ZERO, Some(Vec2::new(10., 0.)));
        assert!(preview.distance.unwrap() > 14.);
        preview.plan(&world, Vec2::ZERO, Some(Vec2::new(5., 0.)));
        assert!(preview.distance.is_none());
        preview.plan(&world, Vec2::ZERO, None);
        assert!(preview.distance.is_none());
    }
}
