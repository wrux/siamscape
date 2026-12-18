use std::collections::HashMap;
use std::sync::OnceLock;

use laravel::db;
use serde::Serialize;
use world::SkillInfo;

pub const OVERALL: &str = "overall";

const PAGE: i64 = 100;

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
struct Line {
    name: String,
    level: u32,
    xp: u64,
}

/// One of an account's characters with its place on the overall board.
#[derive(Serialize)]
pub struct Standing {
    pub name: String,
    pub updated_at: Option<String>,
    pub started: bool,
    /// When the world last rolled this character up. `None` until its first sign-out.
    pub recorded_at: Option<i64>,
    pub total_level: u32,
    pub total_xp: u64,
    pub rank: Option<i64>,
    pub skills: Vec<SkillLine>,
}

#[derive(Serialize)]
pub struct SkillLine {
    pub id: String,
    pub level: u32,
    pub xp: u64,
}

#[derive(db::FromRow)]
struct Owned {
    id: i64,
    name: String,
    updated_at: Option<String>,
    started: bool,
}

#[derive(db::FromRow)]
struct OwnedLine {
    character_id: i64,
    skill: String,
    level: u32,
    xp: u64,
    recorded_at: i64,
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

/// The top of one board, read from the rollup the world writes as each character signs out.
pub async fn board(skill: &str) -> laravel::Result<Board> {
    let lines = db::query!(
        "SELECT c.name, h.level, h.xp FROM hiscores h JOIN characters c ON c.id = h.character_id
         WHERE h.skill = {skill} AND h.xp > 0
         ORDER BY h.level DESC, h.xp DESC, c.name LIMIT {PAGE}"
    )
    .select_as::<Line>()
    .await?;
    let ranked = db::query!("SELECT COUNT(*) FROM hiscores WHERE skill = {skill} AND xp > 0")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    Ok(Board {
        skill: skill.to_owned(),
        skills: listed()?,
        ranked: ranked as usize,
        rows: lines
            .into_iter()
            .enumerate()
            .map(|(index, line)| Row { rank: index + 1, name: line.name, level: line.level, xp: line.xp })
            .collect(),
    })
}

pub fn listed() -> laravel::Result<Vec<Skill>> {
    Ok(skills()?
        .iter()
        .map(|known| Skill { id: known.id.clone(), name: known.name.clone(), icon: known.icon.clone() })
        .collect())
}

/// An account's characters, most recently played first, with their rolled-up skills.
pub async fn standings(owner_hash: &str) -> laravel::Result<Vec<Standing>> {
    let owned = db::query!(
        "SELECT id, name, updated_at, last_x IS NOT NULL AS started FROM characters
         WHERE owner_hash = {owner_hash} ORDER BY updated_at DESC"
    )
    .select_as::<Owned>()
    .await?;
    let mut lines: HashMap<i64, Vec<OwnedLine>> = HashMap::new();
    for line in db::query!(
        "SELECT h.character_id, h.skill, h.level, h.xp, h.recorded_at FROM hiscores h
         JOIN characters c ON c.id = h.character_id WHERE c.owner_hash = {owner_hash}"
    )
    .select_as::<OwnedLine>()
    .await?
    {
        lines.entry(line.character_id).or_default().push(line);
    }

    let mut standings = Vec::with_capacity(owned.len());
    for character in owned {
        let lines = lines.remove(&character.id).unwrap_or_default();
        let overall = lines.iter().find(|line| line.skill == OVERALL);
        let (total_level, total_xp) = overall.map_or((0, 0), |line| (line.level, line.xp));
        let rank = if total_xp > 0 {
            db::query!(
                "SELECT COUNT(*) + 1 FROM hiscores WHERE skill = {OVERALL}
                 AND (level > {total_level} OR (level = {total_level} AND xp > {total_xp}))"
            )
            .scalar::<i64>()
            .await?
        } else {
            None
        };

        standings.push(Standing {
            name: character.name,
            updated_at: character.updated_at,
            started: character.started,
            recorded_at: overall.map(|line| line.recorded_at),
            total_level,
            total_xp,
            rank,
            skills: lines
                .into_iter()
                .filter(|line| line.skill != OVERALL)
                .map(|line| SkillLine { id: line.skill, level: line.level, xp: line.xp })
                .collect(),
        });
    }

    Ok(standings)
}
