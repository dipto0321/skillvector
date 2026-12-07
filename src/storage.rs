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
