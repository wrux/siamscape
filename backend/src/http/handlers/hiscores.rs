use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::actions::{access, hiscores};

#[laravel::input]
#[validate(anyone)]
pub struct HiscoreQuery {
    /// A skill ID, or `overall` for total level.
    #[validate(max_length(40))]
    pub skill: Option<String>,
}

/// The public hiscores for one skill or overall.
pub async fn show(Valid(query): Valid<HiscoreQuery>) -> laravel::Result<Response> {
    let skill = query.skill.unwrap_or_else(|| hiscores::OVERALL.to_owned());
    if !hiscores::is_known(&skill)? {
        invalid!(skill => "Choose one of the listed skills.");
    }

    Ok(access::reply(json!(hiscores::board(&skill).await?)))
}
