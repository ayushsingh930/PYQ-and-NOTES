use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

const INIT_SQL: &str = include_str!("../migrations/001_init.sql");

pub async fn init_db(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect(database_url)
        .await?;

    // Initialize empty relational schema with zero pre-filled/seed data
    sqlx::raw_sql(INIT_SQL).execute(&pool).await?;

    Ok(pool)
}
