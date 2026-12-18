use std::collections::HashMap;
use std::sync::OnceLock;

use laravel::db;
use serde::{Deserialize, Serialize};
use world::SkillInfo;

pub const OVERALL: &str = "overall";

const PAGE: usize = 100;

#[derive(Serialize)]
pub struct Skill {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
}

#[derive(Serialize)]
pub struct Row {
    pub rank: usize,
    pub name: String,
    pub level: u32,
    pub xp: u64,
}

#[derive(Serialize)]
pub struct Board {
    pub skill: String,
    pub skills: Vec<Skill>,
    pub ranked: usize,
    pub rows: Vec<Row>,
}

#[derive(db::FromRow)]
struct Saved {
    name: String,
    progress: String,
}

#[derive(Deserialize)]
struct Progress {
    #[serde(default)]
    skill_xp: HashMap<String, u64>,
}

pub fn skills() -> laravel::Result<&'static [SkillInfo]> {
    static SKILLS: OnceLock<Vec<SkillInfo>> = OnceLock::new();

    if let Some(skills) = SKILLS.get() {
        return Ok(skills);
    }
    let loaded = world::skills().map_err(|error| laravel::abort_with(500, error))?;

    Ok(SKILLS.get_or_init(|| loaded))
}

pub fn is_known(skill: &str) -> laravel::Result<bool> {
    Ok(skill == OVERALL || skills()?.iter().any(|known| known.id == skill))
}

/// Ranks saved characters by total level, or by one skill's XP. Test characters are left out...
pub async fn board(skill: &str) -> laravel::Result<Board> {
    let skills = skills()?;
    let saved = db::query!(
        "SELECT name, progress FROM characters
         WHERE progress IS NOT NULL AND owner_hash NOT LIKE 'demo:%' AND owner_hash <> 'local-native'"
    )
    .select_as::<Saved>()
    .await?;

    let mut rows: Vec<Row> = saved
        .into_iter()
        .filter_map(|character| {
            let progress: Progress = serde_json::from_str(&character.progress).ok()?;
            let (level, xp) = if skill == OVERALL {
                skills.iter().fold((0, 0), |(level, xp), known| {
                    let gained = progress.skill_xp.get(&known.id).copied().unwrap_or(0);
                    (level + u32::from(world::level(gained)), xp + gained)
                })
            } else {
                let gained = progress.skill_xp.get(skill).copied().unwrap_or(0);
                (u32::from(world::level(gained)), gained)
            };

            (xp > 0).then_some(Row { rank: 0, name: character.name, level, xp })
        })
        .collect();

    rows.sort_by(|a, b| b.level.cmp(&a.level).then(b.xp.cmp(&a.xp)).then(a.name.cmp(&b.name)));
    let ranked = rows.len();
    rows.truncate(PAGE);
    for (index, row) in rows.iter_mut().enumerate() {
        row.rank = index + 1;
    }

    Ok(Board {
        skill: skill.to_owned(),
        skills: skills
            .iter()
            .map(|known| Skill { id: known.id.clone(), name: known.name.clone(), icon: known.icon.clone() })
            .collect(),
        ranked,
        rows,
    })
}
