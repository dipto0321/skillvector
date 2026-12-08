use std::{io, path::Path, time::Duration};

use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use crate::domain::load_catalog;

pub async fn open(path: &Path) -> io::Result<SqlitePool> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(options)
        .await
        .map_err(io::Error::other)?;
    sqlx::migrate!()
        .run(&pool)
        .await
        .map_err(io::Error::other)?;
    let catalog = load_catalog(include_str!("../data/skills.json"))?;
    let mut tx = pool.begin().await.map_err(io::Error::other)?;
    for skill in catalog.values() {
        sqlx::query("INSERT INTO skills(id,name,parent_id) VALUES (?,?,?) ON CONFLICT(id) DO UPDATE SET name=excluded.name,parent_id=excluded.parent_id")
            .bind(i64::from(skill.id)).bind(&skill.name).bind(skill.parent_id.map(i64::from))
            .execute(&mut *tx).await.map_err(io::Error::other)?;
    }
    tx.commit().await.map_err(io::Error::other)?;
    Ok(pool)
}

#[derive(sqlx::FromRow)]
pub(crate) struct Profile {
    pub id: i64,
    pub name: String,
    pub years: i64,
    pub summary: String,
    pub goal_title: String,
    pub goal_type: String,
}

#[derive(serde::Deserialize)]
pub(crate) struct Details {
    pub name: String,
    pub years: i64,
    #[serde(default)]
    pub summary: String,
    pub goal_title: String,
    pub goal_type: String,
}
impl Details {
    pub fn valid(&self) -> bool {
        valid_name(&self.name, 80)
            && (0..=80).contains(&self.years)
            && self.summary.chars().count() <= 500
            && !self.summary.contains('\0')
            && valid_name(&self.goal_title, 120)
            && matches!(self.goal_type.as_str(), "role" | "project" | "stack")
    }
}
pub(crate) fn valid_name(value: &str, max: usize) -> bool {
    (1..=max).contains(&value.trim().chars().count()) && !value.chars().any(char::is_control)
}
pub(crate) async fn profiles(pool: &SqlitePool) -> sqlx::Result<Vec<Profile>> {
    sqlx::query_as("SELECT * FROM profiles ORDER BY name COLLATE NOCASE,id")
        .fetch_all(pool)
        .await
}
pub(crate) async fn save(pool: &SqlitePool, id: Option<i64>, data: &Details) -> sqlx::Result<i64> {
    let query = match id {
        None => {
            "INSERT INTO profiles(id,name,years,summary,goal_title,goal_type)
             SELECT max(coalesce((SELECT max(id) FROM profiles), 0), retired_through) + 1,
                    ?,?,?,?,? FROM profile_id_floor WHERE singleton=1 RETURNING id"
        }
        Some(_) => {
            "UPDATE profiles SET name=?,years=?,summary=?,goal_title=?,goal_type=? WHERE id=? RETURNING id"
        }
    };
    let mut stmt = sqlx::query_scalar(query)
        .bind(data.name.trim())
        .bind(data.years)
        .bind(data.summary.trim())
        .bind(data.goal_title.trim())
        .bind(&data.goal_type);
    if let Some(id) = id {
        stmt = stmt.bind(id);
    }
    stmt.fetch_one(pool).await
}
pub(crate) async fn workspace(
    pool: &SqlitePool,
    id: i64,
) -> sqlx::Result<(Profile, Vec<crate::analysis::Entry>)> {
    let mut tx = pool.begin().await?;
    let profile = sqlx::query_as("SELECT * FROM profiles WHERE id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let entries = entries(&mut tx, id).await?;
    tx.commit().await?;
    Ok((profile, entries))
}

pub(crate) enum DeleteError {
    Database(sqlx::Error),
    Stale,
}
impl From<sqlx::Error> for DeleteError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}
pub(crate) async fn delete_workspace(
    pool: &SqlitePool,
    id: i64,
    expected_stamp: &str,
    stamp: fn(&Profile, &[crate::analysis::Entry]) -> String,
) -> Result<(), DeleteError> {
    // Hold the write lock while checking freshness and deleting so an edit
    // cannot slip between the two steps.
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let profile = sqlx::query_as("SELECT * FROM profiles WHERE id=?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    let rows = entries(&mut tx, id).await?;
    if stamp(&profile, &rows) != expected_stamp {
        return Err(DeleteError::Stale);
    }
    sqlx::query("DELETE FROM profiles WHERE id=?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

async fn entries(
    connection: &mut sqlx::SqliteConnection,
    id: i64,
) -> sqlx::Result<Vec<crate::analysis::Entry>> {
    sqlx::query_as("SELECT s.id,s.name,s.parent_id,k.level AS known,r.level AS required,d.skill_id IS NOT NULL AS dismissed,
        (SELECT max(c.level) FROM study_completions c WHERE c.profile_id=?1 AND c.skill_id=s.id) AS studied
        FROM skills s LEFT JOIN memberships k ON k.profile_id=?1 AND k.skill_id=s.id AND k.kind='known'
        LEFT JOIN memberships r ON r.profile_id=?1 AND r.skill_id=s.id AND r.kind='required'
        LEFT JOIN dismissals d ON d.profile_id=?1 AND d.skill_id=s.id ORDER BY s.name COLLATE NOCASE,s.id")
        .bind(id).fetch_all(connection).await
}

pub(crate) enum CompletionError {
    Database(sqlx::Error),
    InvalidPlan(&'static str),
    Stale,
}
impl From<sqlx::Error> for CompletionError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}
pub(crate) async fn complete(
    pool: &SqlitePool,
    profile: i64,
    skill: i64,
    target: crate::analysis::Level,
) -> Result<(), CompletionError> {
    use crate::planning::{RULES, plan};
    // Reserve the write lock before reading the state used to authorize this completion.
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let rows = entries(&mut tx, profile).await?;
    let path = plan(&rows, RULES).map_err(CompletionError::InvalidPlan)?;
    let step = path
        .steps
        .iter()
        .find(|step| step.entry.id == skill && step.target == target)
        .ok_or(CompletionError::Stale)?;
    if step.entry.studied < Some(target) {
        if !step.ready {
            return Err(CompletionError::Stale);
        }
        sqlx::query("INSERT INTO study_completions(profile_id,skill_id,level) VALUES(?,?,?) ON CONFLICT DO NOTHING")
            .bind(profile).bind(skill).bind(target).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}

pub(crate) async fn edit_skill(
    pool: &SqlitePool,
    profile: i64,
    skill: i64,
    action: &str,
    level: crate::analysis::Level,
) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    match action {
        "known" | "required" => {
            sqlx::query("INSERT INTO memberships VALUES(?,?,?,?) ON CONFLICT(profile_id,skill_id,kind) DO UPDATE SET level=excluded.level")
                .bind(profile).bind(skill).bind(action).bind(level).execute(&mut *tx).await?;
            if action == "required" {
                sqlx::query("DELETE FROM dismissals WHERE profile_id=? AND skill_id=?")
                    .bind(profile)
                    .bind(skill)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        "dismiss" => {
            sqlx::query("INSERT INTO dismissals VALUES(?,?) ON CONFLICT DO NOTHING")
                .bind(profile)
                .bind(skill)
                .execute(&mut *tx)
                .await?;
        }
        "remove-known" | "remove-required" => {
            let result =
                sqlx::query("DELETE FROM memberships WHERE profile_id=? AND skill_id=? AND kind=?")
                    .bind(profile)
                    .bind(skill)
                    .bind(if action == "remove-known" {
                        "known"
                    } else {
                        "required"
                    })
                    .execute(&mut *tx)
                    .await?;
            if result.rows_affected() == 0 {
                return Err(sqlx::Error::RowNotFound);
            }
        }
        _ => return Err(sqlx::Error::Protocol("unknown action".into())),
    }
    tx.commit().await
}
pub(crate) async fn custom(
    pool: &SqlitePool,
    profile: i64,
    name: &str,
    kind: &str,
    level: crate::analysis::Level,
) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    let id:i64=sqlx::query_scalar("INSERT INTO skills(id,name) SELECT min(coalesce(min(id),0),0)-1,? FROM skills RETURNING id")
        .bind(name.trim()).fetch_one(&mut *tx).await?;
    sqlx::query("INSERT INTO memberships VALUES(?,?,?,?)")
        .bind(profile)
        .bind(id)
        .bind(kind)
        .bind(level)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn reopening_keeps_taxonomy_and_custom_rows_and_enforces_foreign_keys() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.db");
        let pool = open(&path).await.unwrap();
        sqlx::query("INSERT INTO skills(id,name) VALUES(-1,'Synthetic skill')")
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;
        let pool = open(&path).await.unwrap();
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM skills")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 101);
        assert!(
            sqlx::query("INSERT INTO memberships VALUES(999,75,'known',1)")
                .execute(&pool)
                .await
                .is_err()
        );
        pool.close().await;
    }
}
