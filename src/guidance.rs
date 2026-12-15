// Only guided journeys opt in. Direct object clicks keep the original target.
use crate::{
    actions::blocking_job,
    content::{GameDefinitions, WorldDefinition},
    navigation::{MoveTarget, Stop},
    protocol::Work,
};

impl MoveTarget {
    pub fn refresh_station(
        &mut self,
        world: &WorldDefinition,
        game: &GameDefinitions,
        work: &[Work],
        actor: u64,
        here: bevy_math::Vec2,
    ) {
        let Some(stop) = self.station else { return };
        let next = stop.resolve(world, game, work, actor);
        if next.chosen != stop.chosen {
            let obj = &world.objects[next.chosen];
            let [x, _, z] = obj.position;
            if let Some(arrival) =
                world.beside(here, bevy_math::Vec2::new(x, z), obj.collision_radius)
            {
                self.set(Some(arrival));
                self.station = Some(next);
            }
        }
    }
}

impl Stop {
    pub fn resolve(
        mut self,
        world: &WorldDefinition,
        game: &GameDefinitions,
        work: &[Work],
        actor: u64,
    ) -> Self {
        let substitutes = world.alternatives_for(self.primary);
        if substitutes.is_empty() {
            return self;
        }
        let action = &game.interactions[self.action];
        let free = |i: usize| {
            let obj = &world.objects[i];
            blocking_job(game, work, actor, &obj.id, action)
                .is_none_or(|job| job.owner == Some(actor) || job.gathering_for(actor))
        };
        // Keep a usable substitute even after the first station recovers.
        // If all are busy, wait at the current stop instead of oscillating.
        if !free(self.chosen)
            && let Some(i) = std::iter::once(self.primary)
                .chain(substitutes.iter().copied())
                .find(|&i| free(i))
        {
            self.chosen = i;
        }
        self
    }
}

// Share the exact style split with the global skill guide and station lookup.
pub(crate) fn training_reward<'a>(
    game: &'a GameDefinitions,
    state: &crate::protocol::PlayerGameState,
    action: &crate::content::GameAction,
    bout: bool,
    skill: &str,
) -> Option<(u64, Option<&'a str>)> {
    use crate::content::GameAction::*;
    match action {
        GrantExperience { skill_id, amount } if skill_id == skill => Some((*amount, None)),
        GrantStyleExperience { amount } if bout && skill == "sak_yant" => Some((*amount, None)),
        GrantStyleExperience { amount } => {
            let (kit, active) = state.combat(game)?;
            std::iter::once(active)
                .chain(kit.styles.iter())
                .find_map(|style| {
                    style
                        .rewards(*amount)
                        .find(|(id, _)| *id == skill)
                        .map(|(_, xp)| (xp, Some(style.name.as_str())))
                })
        }
        _ => None,
    }
}

impl GameDefinitions {
    // Keep the default interaction first. A one-off quest payout belongs to
    // the quest guide, not the list of actions that can be trained here.
    pub(crate) fn station_skills(
        &self,
        object: &crate::content::WorldObjectDefinition,
        state: &crate::protocol::PlayerGameState,
    ) -> Vec<usize> {
        let mut skills = Vec::new();
        for id in object.interaction.iter().chain(&object.alternatives) {
            let Some(method) = self.interactions.iter().find(|d| d.id == *id) else {
                continue;
            };
            for action in &method.actions {
                for (index, skill) in self.skills.iter().enumerate() {
                    if !skills.contains(&index)
                        && training_reward(self, state, action, method.bout.is_some(), &skill.id)
                            .is_some()
                    {
                        skills.push(index);
                    }
                }
            }
        }
        skills
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_math::{Vec2, Vec3Swizzles};

    fn definitions() -> (WorldDefinition, GameDefinitions) {
        (
            ron::from_str(include_str!("../assets/definitions/world.ron")).unwrap(),
            ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap(),
        )
    }

    #[test]
    fn station_skills_follow_content_and_deduplicate_recipes() {
        let (world, game) = definitions();
        let list = |id: &str| {
            let station = world.objects.iter().find(|o| o.id == id).unwrap();
            game.station_skills(station, &Default::default())
                .into_iter()
                .map(|i| game.skills[i].name.as_str())
                .collect::<Vec<_>>()
        };
        assert_eq!(list("scriptorium"), ["Magic", "Runecraft", "Fletching"]);
        assert_eq!(list("lotus-altar"), ["Prayer"]);
        assert_eq!(list("clay_south"), ["Mining"]);
        assert!(list("chest_bagan").is_empty());
        let gym = list("kru_dao");
        for skill in ["Attack", "Strength", "Defence", "Magic", "Hitpoints"] {
            assert!(gym.contains(&skill), "{skill} missing from {gym:?}");
        }
    }

    fn job(object: &str, action: &str, owner: Option<u64>) -> Work {
        Work {
            object_id: object.into(),
            interaction_id: action.into(),
            owner,
            remaining: 3.,
            gathering: None,
            bout: None,
        }
    }

    fn stop(world: &WorldDefinition, game: &GameDefinitions, id: &str, action: &str) -> Stop {
        let primary = world.objects.iter().position(|o| o.id == id).unwrap();
        Stop {
            primary,
            chosen: primary,
            action: game
                .interactions
                .iter()
                .position(|a| a.id == action)
                .unwrap(),
        }
    }

    #[test]
    fn groups_reject_unknown_repeated_and_mismatched_objects() {
        let (mut world, _) = definitions();
        world.validate_stations().unwrap();
        for id in ["unknown", "west_post", "dara"] {
            world.station_groups = vec![vec!["west_post".into(), id.into()]];
            assert!(world.validate_stations().is_err());
        }
    }

    #[test]
    fn guided_visit_stays_on_an_open_stand_until_it_is_occupied() {
        let (world, game) = definitions();
        let west = stop(&world, &game, "west_post", "open_parasol");
        let mut work = vec![job("west_post", "open_parasol", Some(2))];
        assert_eq!(west.resolve(&world, &game, &work, 2), west);
        let east = west.resolve(&world, &game, &work, 1);
        assert_eq!(world.objects[east.chosen].id, "east_post");
        work[0].owner = None;
        assert_eq!(west.resolve(&world, &game, &work, 1), east);
        assert_eq!(east.resolve(&world, &game, &[], 1), east);
        work.push(job("east_post", "open_parasol", None));
        assert_eq!(east.resolve(&world, &game, &work, 1), east);
        assert_eq!(east.resolve(&world, &game, &work[1..], 1), west);
        let mut target = MoveTarget::default();
        target.station = Some(east);
        target.set(Some(bevy_math::Vec3::ZERO));
        assert!(target.station.is_none());
    }

    #[test]
    fn a_walk_redirects_once_and_manual_destination_wins() {
        let (world, game) = definitions();
        let west = stop(&world, &game, "west_post", "open_parasol");
        let east = stop(&world, &game, "east_post", "open_parasol");
        let here = Vec2::new(-256., -498.);
        let mut target = MoveTarget::default();
        target.visit(&world, here, Vec2::new(-259.8, -515.5), None);
        target.station = Some(west);
        let jobs = [job("west_post", "open_parasol", Some(2))];
        target.refresh_station(&world, &game, &jobs, 1, here);
        let arrival = target.point().unwrap();
        assert_eq!(target.station.unwrap().chosen, east.chosen);
        assert!(arrival.xz().distance(Vec2::new(-252.2, -515.5)) <= 1.8);
        assert!(crate::navigation::walkable(&world, arrival.xz().to_array()));
        target.refresh_station(&world, &game, &[], 1, here);
        assert_eq!(target.point(), Some(arrival));
        target.set(Some(bevy_math::Vec3::ZERO));
        target.refresh_station(&world, &game, &jobs, 1, here);
        assert_eq!(target.point(), Some(bevy_math::Vec3::ZERO));
    }

    #[test]
    fn substitutes_use_the_selected_method_and_stay_in_the_authored_group() {
        let (world, game) = definitions();
        let prawns = stop(&world, &game, "trap_1", "haul_prawns");
        let tracks = stop(&world, &game, "trap_1", "track");
        let mut work = vec![job("trap_1", "fish_prawns", None)];
        assert_eq!(tracks.resolve(&world, &game, &work, 1), tracks);
        assert_eq!(
            world.objects[prawns.resolve(&world, &game, &work, 1).chosen].id,
            "trap_0"
        );
        work.push(job("trap_0", "fish_prawns", None));
        assert_eq!(
            world.objects[prawns.resolve(&world, &game, &work, 1).chosen].id,
            "south_trap"
        );
        work.push(job("south_trap", "fish_prawns", None));
        assert_eq!(prawns.resolve(&world, &game, &work, 1), prawns);
        let bamboo = stop(&world, &game, "lane_culms", "cut_bamboo");
        assert_eq!(
            bamboo.resolve(&world, &game, &[job("lane_culms", "cut_bamboo", None)], 1),
            bamboo
        );
    }
}
