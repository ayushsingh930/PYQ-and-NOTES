use sqlx::{postgres::PgPoolOptions, PgPool};

const INIT_SQL: &str = include_str!("../migrations/001_init.sql");

pub async fn init_db(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;

    // Automatic startup migration with zero dummy/seed data
    sqlx::raw_sql(INIT_SQL).execute(&pool).await?;

    Ok(pool)
}
