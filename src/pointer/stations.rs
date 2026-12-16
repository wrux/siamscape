//! Explicit station shortcuts. Keep menu order fixed even as other players act.
use super::*;

// Snapshot the loaded targets and the requested method, never their timers.
// The server checks range, inventory and availability again on arrival.
pub(super) fn append<'a>(
    choices: &mut Vec<(String, Choice)>,
    db: &ContentDatabase,
    station: usize,
    loaded: impl Iterator<Item = (Vec3, &'a WorldInteractable)> + Clone,
) {
    let object = &db.world.objects[station];
    let Some((title, Choice::Use(origin, request))) = choices.first() else {
        return;
    };
    let mut menus = Vec::new();
    let nearby = db.world.alternatives_for(station);
    if !nearby.is_empty() {
        let mut links = Vec::new();
        for i in std::iter::once(station).chain(nearby.iter().copied()) {
            let other = &db.world.objects[i];
            let Some((pos, target)) = loaded.clone().find(|(_, t)| t.object_id == other.id) else {
                continue;
            };
            let label = if i == station {
                format!("> {}", object.name)
            } else if other.name == object.name {
                let d = pos.xz() - origin.xz();
                let direction = (d.x.atan2(-d.y) / std::f32::consts::FRAC_PI_4).round() as i32;
                let bearing =
                    ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][direction.rem_euclid(8) as usize];
                format!("{:.0} {bearing} of here", d.length())
            } else {
                other.name.clone()
            };
            let mut action = target.clone();
            action.interaction_id.clone_from(&request.interaction_id);
            action.repeat = request.repeat;
            links.push((label, Choice::Station(pos, action, None)));
        }
        if links.len() > 1 {
            // Only offer switching for shared methods allowed on every member.
            if (object.interaction.as_ref() == Some(&request.interaction_id)
                || object.alternatives.contains(&request.interaction_id))
                && let Some(action) = db
                    .game
                    .interactions
                    .iter()
                    .position(|d| d.id == request.interaction_id && d.recovery_ms > 0)
            {
                let stop = crate::navigation::Stop {
                    primary: station,
                    chosen: station,
                    action,
                };
                links.push((
                    "Use any free spot".into(),
                    Choice::AnyFree(stop, request.clone()),
                ));
            }
            menus.push((
                "Nearby stations...".into(),
                Choice::StationList(title.clone(), links),
            ));
        }
    }
    // Some shared activities (such as a shrine blessing) are secondary actions.
    for (_, choice) in choices.iter() {
        let Choice::Use(_, target) = choice else {
            continue;
        };
        let Some((index, gate)) = db
            .game
            .interactions
            .iter()
            .enumerate()
            .find(|(_, d)| d.id == target.interaction_id)
            .and_then(|(i, d)| d.requires_active.as_ref().map(|g| (i, g)))
        else {
            continue;
        };
        let Some(method) = db
            .game
            .interactions
            .iter()
            .find(|d| d.id == gate.interaction)
        else {
            continue;
        };
        let mut links = Vec::new();
        for id in &gate.objects {
            let Some((pos, target)) = loaded.clone().find(|(_, t)| &t.object_id == id) else {
                continue;
            };
            let mut action = target.clone();
            action.interaction_id.clone_from(&method.id);
            links.push((
                target.name.clone(),
                Choice::Station(pos, action, Some(index)),
            ));
        }
        if !links.is_empty() {
            menus.push((
                format!("{}...", method.prompt),
                Choice::StationList(method.prompt.clone(), links),
            ));
        }
    }
    choices.extend(menus);
}
