//! Export the same thresholds and activity data used by the game and the guide.
use crate::{
    actions::LEVEL_XP,
    content::{GameAction, GameDefinitions},
};
use std::fmt::Write;

pub fn render(game: &GameDefinitions) -> String {
    let mut out = String::from(
        "# Live skill ledger\n\nGenerated from the server and gameplay definitions. See [skill design](skills.md) for design targets and the regeneration command.\n\n## Level thresholds\n\nAll skills use these cumulative XP totals. The last column shows explicit gates in the skill guide. A dash means no new gated activity. Passive bonuses, quest conditions, required items and access to locations are separate.\n\n| Level | Total XP | XP from previous | New gates |\n|---:|---:|---:|---|\n",
    );
    let mut gates = vec![Vec::new(); LEVEL_XP.len()];
    for skill in &game.skills {
        for unlock in game.unlocks(&skill.id) {
            gates[usize::from(unlock.level()) - 1].push(format!(
                "{} · {}",
                skill.name,
                unlock.name()
            ));
        }
    }
    let mut last = 0;
    for (index, &xp) in LEVEL_XP.iter().enumerate() {
        let labels = gates[index].join("<br>");
        writeln!(
            out,
            "| {} | {xp} | {} | {} |",
            index + 1,
            xp - last,
            if labels.is_empty() { "—" } else { &labels }
        )
        .unwrap();
        last = xp;
    }
    out.push_str("\n## Direct rewards\n\nEach row is a single successful action. Times are base milliseconds for work and shared recovery. The guide applies [mastery and tool bonuses](skills.md#equipment-and-materials) to work time. Bouts use turns instead of a fixed duration. Style XP is distributed by the selected combat style. This table excludes conditional quest bonuses and scripted events.\n\n| Skill | Gate | Action | XP | Reusable | Consumes | Produces | Work / recovery |\n|---|---|---|---:|---|---|---|---|\n");
    let item = |id: &str| {
        game.items
            .iter()
            .find(|it| it.id == id)
            .map_or("?", |it| it.name.as_str())
    };
    let skill = |id: &str| {
        game.skills
            .iter()
            .find(|s| s.id == id)
            .map_or("?", |s| s.name.as_str())
    };
    let mut rows = Vec::new();
    for def in &game.interactions {
        let mut costs = Vec::new();
        let mut products = Vec::new();
        let mut rewards = Vec::new();
        for action in &def.actions {
            match action {
                GameAction::ConsumeItem { item_id, amount } => {
                    costs.push(format!("{amount} × {}", item(item_id)))
                }
                GameAction::GiveItem { item_id, amount } => {
                    products.push(format!("{amount} × {}", item(item_id)))
                }
                GameAction::GrantExperience { skill_id, amount } => {
                    rewards.push((skill(skill_id), amount))
                }
                GameAction::GrantStyleExperience { amount } => {
                    rewards.push(("Combat style", amount))
                }
                _ => {}
            }
        }
        for (name, xp) in rewards {
            let (level, gate) = def
                .requirement
                .as_ref()
                .map_or((1, "1".into()), |(s, n)| (*n, format!("{} {n}", skill(s))));
            let work = def.bout.as_ref().map_or_else(
                || def.duration_ms.to_string(),
                |b| format!("{} per turn", b.turn_ms),
            );
            rows.push((
                name,
                level,
                format!(
                    "| {name} | {gate} | {} | {xp} | {} | {} | {} | {work} / {} |",
                    def.prompt,
                    def.tool.as_deref().map_or("", item),
                    costs.join(", "),
                    products.join(", "),
                    def.recovery_ms
                ),
            ));
        }
    }
    rows.sort();
    for (_, _, row) in rows {
        writeln!(out, "{row}").unwrap();
    }
    out
}

#[test]
fn ledger_matches_shipped_content() {
    let game: GameDefinitions =
        ron::from_str(include_str!("../assets/definitions/gameplay.ron")).unwrap();
    assert!(
        render(&game) == include_str!("../docs/skill-ledger.md"),
        "Regenerate docs/skill-ledger.md per docs/skills.md"
    );
}
