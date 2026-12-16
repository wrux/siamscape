// Guided journeys and explicit flexible actions opt in. Direct clicks stay exact.
use crate::{
    actions::blocking_job,
    content::{GameDefinitions, WorldDefinition},
    navigation::{MoveTarget, Stop},
    protocol::Work,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ActionStatus {
    Busy,
    Free,
    Active,
    Recovery,
    Requirement(bool),
    Partial(usize),
    Open,
    Missing(usize),
}

impl crate::content::ActiveRequirement {
    pub(crate) fn window_label(&self, work: &[Work]) -> String {
        let (count, left) = self.progress(work);
        match left {
            Some(_) => "Open".into(),
            None => format!("{count}/{} {}", self.objects.len(), self.label),
        }
    }
}

impl GameDefinitions {
    pub(crate) fn station_status(
        &self,
        state: &crate::protocol::PlayerGameState,
        work: &[Work],
        actor: u64,
        object: &str,
        def: &crate::content::InteractionDefinition,
        prerequisite_for: Option<&crate::content::ActiveRequirement>,
    ) -> ActionStatus {
        use ActionStatus::*;
        if prerequisite_for
            .and_then(|g| g.active(work, object))
            .is_some()
        {
            return Active;
        }
        if let Some(job) = blocking_job(self, work, actor, object, def) {
            return if job.owner.is_some() { Busy } else { Recovery };
        }
        if let Some(gate) = &def.requires_active {
            let (count, left) = gate.progress(work);
            return left.map_or(Partial(count), |_| Open);
        }
        if let Some(tool) = &def.tool
            && self.packed_tool(state, tool).is_none()
            && let Some(i) = self.items.iter().position(|it| it.id == *tool)
        {
            return Missing(i);
        }
        if let Some((id, required)) = &def.requirement {
            let xp = state.skill_xp.get(id).copied().unwrap_or_default();
            return Requirement(crate::actions::level_progress(xp).0 >= *required);
        }
        for action in &def.actions {
            if let crate::content::GameAction::ConsumeItem { item_id, .. } = action
                && u64::from(state.inventory.get(item_id).copied().unwrap_or_default())
                    < def.item_cost(item_id)
                && let Some(i) = self.items.iter().position(|it| it.id == *item_id)
            {
                return Missing(i);
            }
        }
        Free
    }
}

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

impl GameDefinitions {
    // Return the next producer and its exact action, including secondary actions.
    pub(crate) fn ingredient(
        &self,
        world: &WorldDefinition,
        state: &crate::protocol::PlayerGameState,
        object: usize,
        action: usize,
    ) -> Option<(usize, usize)> {
        let mut chain =
            self.recipe_chain(&world.objects[object].id, &self.interactions[action].id)?;
        let mut target = (object, action);
        while let Some((output, earlier)) = chain.split_last() {
            let method = &self.interactions[target.1];
            let Some(missing) = output.needs.iter().find(|id| {
                let needed = method.item_cost(id);
                u64::from(state.inventory.get(*id).copied().unwrap_or_default()) < needed.max(1)
            }) else {
                break;
            };
            let index = earlier.iter().position(|s| &s.item == missing)?;
            let station = world
                .objects
                .iter()
                .position(|o| o.id == earlier[index].at)?;
            let producer = self.producer(&world.objects[station], &earlier[index])?;
            target = (station, producer);
            chain = &earlier[..=index];
        }
        // Loans are secondary actions on the same station. A stored loan must
        // be withdrawn, and eligible upgrades already satisfy the requirement.
        let station = &world.objects[target.0];
        if let Some(tool) = &self.interactions[target.1].tool
            && self.packed_tool(state, tool).is_none()
            && !state.storage.contains_key(tool)
            && self.items.iter().any(|item| item.id == *tool && item.loan)
            && let Some(loan) = self
                .interactions
                .iter()
                .position(|a| station.alternatives.contains(&a.id) && a.produces(tool))
        {
            target.1 = loan;
        }
        Some(target)
    }

    // Keep the final training action pinned. Recompute only its immediate stop
    // as nearby players start or finish lighting the shared sites.
    pub(crate) fn training_step(
        &self,
        world: &WorldDefinition,
        work: &[Work],
        object: usize,
        action: usize,
    ) -> Option<(usize, usize)> {
        let goal = (object, action);
        let Some(gate) = &self.interactions.get(action)?.requires_active else {
            return Some(goal);
        };
        let missing = gate
            .objects
            .iter()
            .filter(|id| gate.active(work, id).is_none())
            .min_by_key(|id| {
                work.iter()
                    .any(|w| w.object_id == **id && w.owner.is_some())
            });
        let Some(id) = missing else { return Some(goal) };
        Some((
            world.objects.iter().position(|o| &o.id == id)?,
            self.interactions
                .iter()
                .position(|a| a.id == gate.interaction)?,
        ))
    }
}

impl Stop {
    // An explicit request to work needs a genuinely free spot, including
    // when the player already has a batch reserved on the original one.
    pub fn free_spot(
        mut self,
        world: &WorldDefinition,
        game: &GameDefinitions,
        work: &[Work],
        actor: u64,
    ) -> Option<Self> {
        let action = &game.interactions[self.action];
        self.chosen = [self.chosen, self.primary]
            .into_iter()
            .chain(world.alternatives_for(self.primary).iter().copied())
            .find(|&i| blocking_job(game, work, actor, &world.objects[i].id, action).is_none())?;
        Some(self)
    }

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
    fn workshop_routes_supply_tools_and_all_ingredients_from_an_empty_pack() {
        let (world, game) = definitions();
        let mut verified = 0;
        for (object, station) in world.objects.iter().enumerate() {
            for id in station.interaction.iter().chain(&station.alternatives) {
                let action = game.interactions.iter().position(|d| &d.id == id).unwrap();
                if !game.interactions[action].batch_recipe() {
                    continue;
                }
                let mut state = crate::protocol::PlayerGameState::default();
                for skill in &game.skills {
                    state.skill_xp.insert(skill.id.clone(), 13_034_431);
                }
                for step in 0..16 {
                    let (site, next) = game
                        .ingredient(&world, &state, object, action)
                        .unwrap_or_else(|| panic!("Missing route for {id}"));
                    let def = &game.interactions[next];
                    assert!(game.offers(&world.objects[site], &def.id, |_| true));
                    assert!(
                        crate::actions::apply_interaction(&mut state, &game, def),
                        "{id} failed at {}: {:?}",
                        def.id,
                        state.journal
                    );
                    if next == action {
                        assert_eq!(site, object);
                        verified += 1;
                        break;
                    }
                    assert!(step < 15, "Recipe loop for {id}");
                }
            }
        }
        assert!(verified >= 35, "Only verified {verified} recipes");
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
            work_ms: None,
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
    fn station_badges_distinguish_recovery_from_active_shared_requirements() {
        use ActionStatus::*;
        let (_, game) = definitions();
        let mut state = crate::protocol::PlayerGameState::default();
        let feed = game
            .interactions
            .iter()
            .find(|d| d.id == "feed_carp")
            .unwrap();
        let watch = game
            .interactions
            .iter()
            .find(|d| d.id == "spot_carp")
            .unwrap();
        let gate = watch.requires_active.as_ref().unwrap();
        let west = "carp_west";
        assert!(
            matches!(game.station_status(&state,&[],1,west,feed,Some(gate)), Missing(i) if game.items[i].id == "sticky_rice")
        );
        state.inventory.insert("sticky_rice".into(), 1);
        let status = |jobs: &[Work]| game.station_status(&state, jobs, 1, west, feed, Some(gate));
        assert_eq!(status(&[]), Free);
        let mut jobs = vec![job(west, "feed_carp", Some(2))];
        assert_eq!(status(&jobs), Busy);
        assert_eq!(gate.window_label(&jobs), "0/2 shoals");
        jobs[0].owner = None;
        assert_eq!(status(&jobs), Active);
        assert_eq!(
            game.station_status(&state, &jobs, 1, west, feed, None),
            Recovery
        );
        assert_eq!(gate.window_label(&jobs), "1/2 shoals");
        jobs.push(job("carp_east", "feed_carp", None));
        jobs[1].remaining = 1.1;
        assert_eq!(gate.window_label(&jobs), "Open");
        assert_eq!(
            game.station_status(&state, &jobs, 1, "carp_lookout", watch, None),
            Open
        );
        jobs[1].remaining = 0.;
        assert_eq!(
            game.station_status(&state, &jobs, 1, "carp_lookout", watch, None),
            Partial(1)
        );
    }

    #[test]
    fn cooperative_pins_follow_unlit_sites_and_reset_on_expiry() {
        let (world, game) = definitions();
        for (object, action, first, second, light) in [
            (
                "moon_moth",
                "calm_moth",
                "moon_west",
                "moon_east",
                "kindle_beacon",
            ),
            (
                "lotus-altar",
                "twin_blessing",
                "jade_yak",
                "indigo_yak",
                "light_guardian",
            ),
        ] {
            let goal = stop(&world, &game, object, action);
            let target = |work: &[Work]| {
                let (o, a) = game
                    .training_step(&world, work, goal.primary, goal.action)
                    .unwrap();
                (
                    world.objects[o].id.as_str(),
                    game.interactions[a].id.as_str(),
                )
            };
            assert_eq!(target(&[]), (first, light));
            let mut work = vec![job(first, light, Some(7))];
            assert_eq!(target(&work), (second, light));
            work.push(job(second, light, None));
            assert_eq!(target(&work), (first, light));
            work[0].owner = None;
            assert_eq!(target(&work), (object, action));
            work[1].remaining = 0.;
            assert_eq!(target(&work), (second, light));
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
    fn kitchen_guidance_redirects_to_ripe_rice_in_the_same_field() {
        let (world, game) = definitions();
        let kitchen = stop(&world, &game, "bend_fire", "roast_rice");
        let (primary, action) = game
            .ingredient(&world, &Default::default(), kitchen.primary, kitchen.action)
            .unwrap();
        let rice = Stop {
            primary,
            chosen: primary,
            action,
        };
        assert_eq!(game.interactions[action].id, "pick_rice");
        let work = [
            job("paddy_-231_-640_2", "pick_rice", None),
            job("paddy_-231_-640_0", "pick_rice", Some(2)),
            job("paddy_-231_-640_1", "pick_rice", None),
        ];
        let last = rice.resolve(&world, &game, &work, 1);
        assert_eq!(world.objects[last.chosen].id, "paddy_-231_-640_3");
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
