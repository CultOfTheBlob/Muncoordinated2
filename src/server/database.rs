//! Functionality for manipulating the servers database

use color_eyre::eyre::Result;
use leptos::reactive::owner::expect_context;
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use thiserror::Error;

#[derive(Debug, Error)]
enum Error {
    #[error("failed to get system data dir")]
    GetDataDir,

    #[error("failed to get committee: {0}")]
    GetCommittee(String),
}

/// Connect to the servers database.
pub async fn connect() -> Result<SqlitePool> {
    let dir = dirs::data_dir()
        .ok_or_else(|| Error::GetDataDir)?
        .join("muncoordinated2");

    tokio::fs::create_dir_all(&dir).await?;

    let options = SqliteConnectOptions::new()
        .filename(dir.join("muncoordinated.db"))
        .create_if_missing(true);

    let pool = SqlitePool::connect_with(options).await?;

    sqlx::query!(
        "CREATE TABLE IF NOT EXISTS committees (
            route         TEXT PRIMARY KEY,
            name          TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

pub(super) async fn add_committee(name: &str, route: &str) -> Result<()> {
    let db = expect_context::<sqlx::SqlitePool>();

    sqlx::query!(
        "INSERT INTO committees (route, name)
         VALUES (?, ?)",
        route,
        name
    )
    .execute(&db)
    .await?;

    Ok(())
}

pub(super) async fn get_committee(route: String) -> Result<String> {
    let db = expect_context::<sqlx::SqlitePool>();

    let row = sqlx::query!("SELECT name FROM committees WHERE route = ?", route)
        .fetch_optional(&db)
        .await?;

    Ok(row
        .map(|r| r.name)
        .ok_or_else(|| Error::GetCommittee(route))?)
}
