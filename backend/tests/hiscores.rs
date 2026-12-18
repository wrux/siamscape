use laravel::db;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;

async fn character(owner: &str, name: &str) -> laravel::Result<i64> {
    let (key, progress) = (name.to_lowercase(), "{}");

    Ok(db::query!(
        "INSERT INTO characters (owner_hash, name_key, name, progress, last_x, updated_at)
         VALUES ({owner}, {key}, {name}, {progress}, 1.0, datetime('now')) RETURNING id"
    )
    .insert_returning_id()
    .await?
    .expect("inserted character ID"))
}

async fn rolled_up(character_id: i64, skill: &str, level: u32, xp: i64) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO hiscores (character_id, skill, level, xp, recorded_at)
         VALUES ({character_id}, {skill}, {level}, {xp}, 1)"
    )
    .insert()
    .await?;

    Ok(())
}

fn from_gateway(request: TestRequest) -> TestRequest {
    request.header("x-siam-gateway", "1")
}

#[laravel::test]
async fn boards_rank_the_rollup_by_level_then_xp(app: Application) -> laravel::Result<()> {
    let (dao, mali, idle) = (character("a", "Dao").await?, character("b", "Mali").await?, character("c", "Idle").await?);
    rolled_up(dao, "overall", 30, 900).await?;
    rolled_up(mali, "overall", 30, 1200).await?;
    rolled_up(idle, "overall", 21, 0).await?;
    rolled_up(dao, "fishing", 9, 900).await?;

    from_gateway(app.post("/api/hiscores").json(json!({})))
        .await
        .assert_ok()
        .assert_json_path("ranked", 2)
        .assert_json_path("rows.0.name", "Mali")
        .assert_json_path("rows.0.rank", 1)
        .assert_json_path("rows.1.name", "Dao")
        .assert_json_path("rows.1.level", 30);

    from_gateway(app.post("/api/hiscores").json(json!({ "skill": "fishing" })))
        .await
        .assert_ok()
        .assert_json_path("ranked", 1)
        .assert_json_path("rows.0.xp", 900);

    from_gateway(app.post("/api/hiscores").json(json!({ "skill": "juggling" }))).await.assert_invalid(&["skill"]);

    Ok(())
}

#[laravel::test]
async fn an_account_sees_its_characters_standings(app: Application) -> laravel::Result<()> {
    from_gateway(app.post("/api/characters").json(json!({}))).await.assert_unauthorized();

    let registered = from_gateway(
        app.post("/api/register").json(json!({ "username": "ploy", "password": "a long river phrase" })),
    )
    .await;
    registered.assert_ok();
    let owner = db::query!("SELECT owner_hash FROM game_accounts WHERE username = 'ploy'")
        .scalar::<String>()
        .await?
        .expect("the new account");
    let (ploy, rival) = (character(&owner, "Ploy").await?, character("someone-else", "Rival").await?);
    character(&owner, "Fresh").await?;
    rolled_up(ploy, "overall", 25, 400).await?;
    rolled_up(ploy, "cooking", 5, 400).await?;
    rolled_up(rival, "overall", 40, 9000).await?;

    let response = from_gateway(app.post("/api/characters").json(json!({}))).with_cookies_from(&registered).await;
    response.assert_ok();
    let body = response.json();
    let characters = body["characters"].as_array().expect("characters");
    let ploy = characters.iter().find(|c| c["name"] == "Ploy").expect("Ploy");
    let fresh = characters.iter().find(|c| c["name"] == "Fresh").expect("Fresh");

    assert_eq!(characters.len(), 2);
    assert_eq!((ploy["rank"].as_i64(), ploy["total_level"].as_i64()), (Some(2), Some(25)));
    assert_eq!(ploy["skills"], json!([{ "id": "cooking", "level": 5, "xp": 400 }]));
    assert!(fresh["rank"].is_null() && fresh["recorded_at"].is_null());

    Ok(())
}
