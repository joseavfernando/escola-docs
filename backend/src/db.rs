use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use anyhow::Result;

pub async fn create_pool(database_url: &str) -> Result<SqlitePool> {
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await?;

    // Criar a tabela se não existir
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS registos (
            id TEXT PRIMARY KEY,
            nome TEXT NOT NULL,
            data_nascimento TEXT NOT NULL,
            idade INTEGER NOT NULL,
            numero_documento TEXT,
            tipo_documento TEXT,
            atividade TEXT,
            criado_em TEXT NOT NULL
        )
        "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}