use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::db;
use serde_json::Value;

use crate::actions::tickets;
use crate::config::siamscape::Siamscape;

/// Print a world ticket for a local native client profile.
#[command("world:ticket")]
pub async fn ticket(
    /// The character's display name.
    name: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let name = name.trim();
    let valid = (1..=24).contains(&name.chars().count())
        && name.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '_' | '-') || is_mark(c));
    if !valid {
        console.error("Choose a name with 1 to 24 letters, numbers, spaces, underscores or hyphens.");
        return Ok(1);
    }

    // Local native profiles have their own namespace, separate from all guest cookies...
    let ticket = tickets::issue("local-native", name, None).await?;
    console.line(ticket.ticket);

    Ok(0)
}

#[derive(db::FromRow)]
struct CharacterRow {
    id: i64,
    name: String,
    created_at: Option<String>,
    has_progress: bool,
}

/// List characters with their IDs, newest first.
#[command("world:characters")]
pub async fn characters(console: &mut Console) -> laravel::Result<()> {
    let rows = db::query!(
        "SELECT id, name, created_at, progress IS NOT NULL AS has_progress FROM characters ORDER BY id DESC"
    )
    .select_as::<CharacterRow>()
    .await?;

    console.line(format!("{:>6}  {:<24}  {:<19}  Has progress", "ID", "Name", "Created"));
    for row in rows {
        let progress = if row.has_progress { "yes" } else { "no" };
        console.line(format!("{:>6}  {:<24}  {:<19}  {progress}", row.id, row.name, row.created_at.unwrap_or_default()));
    }

    Ok(())
}

/// Copy a pre-accounts save into a character that has no progress yet.
#[command("world:import")]
pub async fn import(
    /// The character ID from world:characters.
    id: i64,
    /// The name the save used in the old JSON file.
    legacy_name: String,
    /// The JSON file to read.
    #[arg(long)]
    file: Option<PathBuf>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let file = file.unwrap_or_else(|| PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/browser-players.json")));
    let states: Value = serde_json::from_slice(&tokio::fs::read(file).await?)?;
    let state = &states[legacy_name.as_str()];
    let complete = ["inventory", "skill_xp", "journal", "quests", "quest_steps", "flags"]
        .iter()
        .all(|field| state.get(field).is_some_and(|value| !value.is_null()));
    if !complete {
        console.error("No complete character found for that legacy name.");
        return Ok(1);
    }

    let progress = state.to_string();
    let changed = db::query!(
        "UPDATE characters SET progress = {progress}, updated_at = datetime('now') WHERE id = {id} AND progress IS NULL"
    )
    .update()
    .await?;
    if changed == 0 {
        console.error("Character missing or already has progress. No changes made.");
        return Ok(1);
    }

    console.success("Copied legacy progress. Reconnect to load it.");

    Ok(0)
}

/// Recount every saved character's hiscores from its progress.
#[command("world:hiscores")]
pub async fn hiscores(console: &mut Console) -> laravel::Result<()> {
    let database = laravel::config().section::<Siamscape>().database_path();
    let counted = laravel::task::spawn_blocking(move || world::rebuild_hiscores(database))
        .await?
        .map_err(|error| laravel::abort_with(500, error))?;
    console.success(format!("Rolled up {counted} character(s)."));

    Ok(())
}

/// Print the skill ledger published as docs/skill-ledger.md.
#[command("world:skill-book")]
pub async fn skill_book(console: &mut Console) -> laravel::Result<()> {
    let ledger = world::skill_book().map_err(|error| laravel::abort_with(500, error))?;
    console.line(ledger.trim_end());

    Ok(())
}

fn is_mark(c: char) -> bool {
    // Combining marks, such as Thai vowel signs, follow a base letter...
    matches!(c as u32, 0x0300..=0x036F | 0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E | 0x1AB0..=0x1AFF | 0x20D0..=0x20FF)
}
