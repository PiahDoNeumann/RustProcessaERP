//! Camada de persistência PostgreSQL para o RustProcessaERP.

use postgres::{Client, NoTls};
use std::env;

/// Schema inicial em PostgreSQL equivalente às entidades centrais migradas do DelphiProcessaERP.
pub const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS empresas (
    id BIGSERIAL PRIMARY KEY,
    razao_social TEXT NOT NULL,
    cnpj TEXT NOT NULL UNIQUE,
    ativa BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS cadastros (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    nome_razao TEXT NOT NULL,
    documento TEXT NOT NULL,
    ativo BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (empresa_id, documento)
);

CREATE TABLE IF NOT EXISTS almoxarifados (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    nome TEXT NOT NULL,
    ativo BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS pedidos (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    cadastro_id BIGINT NOT NULL REFERENCES cadastros(id),
    tipo TEXT NOT NULL,
    status TEXT NOT NULL,
    total DOUBLE PRECISION NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS duplicatas (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    pedido_id BIGINT NOT NULL REFERENCES pedidos(id),
    cadastro_id BIGINT NOT NULL REFERENCES cadastros(id),
    numero_parcela INT NOT NULL,
    valor DOUBLE PRECISION NOT NULL,
    status TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ordens_servico (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    cadastro_id BIGINT NOT NULL REFERENCES cadastros(id),
    descricao_problema TEXT NOT NULL,
    status TEXT NOT NULL
);
"#;

/// Configuração de conexão PostgreSQL via `DATABASE_URL`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DbConfig {
    pub url: String,
}

impl DbConfig {
    pub fn from_env() -> Option<Self> {
        env::var("DATABASE_URL").ok().map(|url| Self { url })
    }
}

/// Conecta ao PostgreSQL e aplica o schema inicial idempotente.
pub fn conectar_e_migrar(url: &str) -> Result<Client, postgres::Error> {
    let mut client = Client::connect(url, NoTls)?;
    client.batch_execute(SCHEMA_SQL)?;
    Ok(client)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_sql_contem_tabelas_principais() {
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS empresas"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS cadastros"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS pedidos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS duplicatas"));
    }
}
