//! Camada de persistência PostgreSQL para o RustProcessaERP.

use crate::syscad::{CadastroUnificado, Empresa, PapelCadastro};
use postgres::{Client, NoTls};
use std::collections::HashSet;
use std::env;

/// Schema inicial em PostgreSQL equivalente às entidades centrais migradas do DelphiProcessaERP.
pub const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS empresas (
    id BIGSERIAL PRIMARY KEY,
    razao_social TEXT NOT NULL,
    nome_fantasia TEXT NOT NULL DEFAULT '',
    cnpj TEXT NOT NULL UNIQUE,
    inscricao_estadual TEXT NOT NULL DEFAULT '',
    uf TEXT NOT NULL DEFAULT '',
    endereco TEXT NOT NULL DEFAULT '',
    numero TEXT NOT NULL DEFAULT '',
    complemento TEXT NOT NULL DEFAULT '',
    cep TEXT NOT NULL DEFAULT '',
    codigo_atividade TEXT NOT NULL DEFAULT '',
    telefone_comercial TEXT NOT NULL DEFAULT '',
    tipo_empresa SMALLINT NOT NULL DEFAULT 0,
    ativa BOOLEAN NOT NULL DEFAULT TRUE
);
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS nome_fantasia TEXT NOT NULL DEFAULT '';
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS tipo_empresa SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS inscricao_estadual TEXT NOT NULL DEFAULT '';
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS uf TEXT NOT NULL DEFAULT '';
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS endereco TEXT NOT NULL DEFAULT '';
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS numero TEXT NOT NULL DEFAULT '';
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS complemento TEXT NOT NULL DEFAULT '';
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS cep TEXT NOT NULL DEFAULT '';
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS codigo_atividade TEXT NOT NULL DEFAULT '';
ALTER TABLE empresas ADD COLUMN IF NOT EXISTS telefone_comercial TEXT NOT NULL DEFAULT '';

CREATE TABLE IF NOT EXISTS cadastros (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    tipo_cadastro SMALLINT NOT NULL DEFAULT 0,
    nome_razao TEXT NOT NULL,
    documento TEXT NOT NULL,
    documento_secundario TEXT NOT NULL DEFAULT '',
    uf TEXT NOT NULL DEFAULT '',
    endereco TEXT NOT NULL DEFAULT '',
    numero TEXT NOT NULL DEFAULT '',
    complemento TEXT NOT NULL DEFAULT '',
    cep TEXT NOT NULL DEFAULT '',
    area_atuacao TEXT NOT NULL DEFAULT '',
    ativo BOOLEAN NOT NULL DEFAULT TRUE,
    UNIQUE (empresa_id, documento)
);
ALTER TABLE cadastros ADD COLUMN IF NOT EXISTS tipo_cadastro SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE cadastros ADD COLUMN IF NOT EXISTS documento_secundario TEXT NOT NULL DEFAULT '';
ALTER TABLE cadastros ADD COLUMN IF NOT EXISTS uf TEXT NOT NULL DEFAULT '';
ALTER TABLE cadastros ADD COLUMN IF NOT EXISTS endereco TEXT NOT NULL DEFAULT '';
ALTER TABLE cadastros ADD COLUMN IF NOT EXISTS numero TEXT NOT NULL DEFAULT '';
ALTER TABLE cadastros ADD COLUMN IF NOT EXISTS complemento TEXT NOT NULL DEFAULT '';
ALTER TABLE cadastros ADD COLUMN IF NOT EXISTS cep TEXT NOT NULL DEFAULT '';
ALTER TABLE cadastros ADD COLUMN IF NOT EXISTS area_atuacao TEXT NOT NULL DEFAULT '';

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

/// Insere uma empresa no PostgreSQL (campos alinhados a `EMPRESAS` do `SysMan.sql`).
pub fn inserir_empresa(
    client: &mut Client,
    razao_social: &str,
    nome_fantasia: &str,
    cnpj: &str,
    inscricao_estadual: &str,
    uf: &str,
    endereco: &str,
    numero: &str,
    complemento: &str,
    cep: &str,
    telefone_comercial: &str,
    tipo_empresa: i16,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO empresas (razao_social, nome_fantasia, cnpj, inscricao_estadual, uf, endereco, numero, complemento, cep, telefone_comercial, tipo_empresa) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING id",
        &[&razao_social, &nome_fantasia, &cnpj, &inscricao_estadual, &uf, &endereco, &numero, &complemento, &cep, &telefone_comercial, &tipo_empresa],
    )?;
    Ok(row.get(0))
}

/// Insere um cadastro unificado no PostgreSQL (campos alinhados a `CADASTROS` do `SysCad.sql`).
pub fn inserir_cadastro(
    client: &mut Client,
    empresa_id: i64,
    tipo_cadastro: i16,
    nome_razao: &str,
    documento: &str,
    documento_secundario: &str,
    uf: &str,
    endereco: &str,
    numero: &str,
    complemento: &str,
    cep: &str,
    area_atuacao: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO cadastros (empresa_id, tipo_cadastro, nome_razao, documento, documento_secundario, uf, endereco, numero, complemento, cep, area_atuacao) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING id",
        &[&empresa_id, &tipo_cadastro, &nome_razao, &documento, &documento_secundario, &uf, &endereco, &numero, &complemento, &cep, &area_atuacao],
    )?;
    Ok(row.get(0))
}

/// Insere um almoxarifado no PostgreSQL e retorna o ID gerado.
pub fn inserir_almoxarifado(
    client: &mut Client,
    empresa_id: i64,
    nome: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO almoxarifados (empresa_id, nome) VALUES ($1, $2) RETURNING id",
        &[&empresa_id, &nome],
    )?;
    Ok(row.get(0))
}

/// Insere um pedido comercial no PostgreSQL e retorna o ID gerado.
pub fn inserir_pedido(
    client: &mut Client,
    empresa_id: i64,
    cadastro_id: i64,
    tipo: &str,
    status: &str,
    total: f64,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO pedidos (empresa_id, cadastro_id, tipo, status, total) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        &[&empresa_id, &cadastro_id, &tipo, &status, &total],
    )?;
    Ok(row.get(0))
}

/// Insere uma duplicata financeira no PostgreSQL e retorna o ID gerado.
pub fn inserir_duplicata(
    client: &mut Client,
    empresa_id: i64,
    pedido_id: i64,
    cadastro_id: i64,
    numero_parcela: i32,
    valor: f64,
    status: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO duplicatas (empresa_id, pedido_id, cadastro_id, numero_parcela, valor, status) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
        &[&empresa_id, &pedido_id, &cadastro_id, &numero_parcela, &valor, &status],
    )?;
    Ok(row.get(0))
}

/// Insere uma ordem de serviço no PostgreSQL e retorna o ID gerado.
pub fn inserir_ordem_servico(
    client: &mut Client,
    empresa_id: i64,
    cadastro_id: i64,
    descricao_problema: &str,
    status: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO ordens_servico (empresa_id, cadastro_id, descricao_problema, status) VALUES ($1, $2, $3, $4) RETURNING id",
        &[&empresa_id, &cadastro_id, &descricao_problema, &status],
    )?;
    Ok(row.get(0))
}

/// Lista empresas cadastradas no PostgreSQL com todos os campos.
pub fn listar_empresas(client: &mut Client) -> Result<Vec<Empresa>, postgres::Error> {
    let rows = client.query(
        "SELECT id, razao_social, nome_fantasia, cnpj, inscricao_estadual, uf, endereco, numero, complemento, cep, telefone_comercial, ativa FROM empresas ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| Empresa {
            id: r.get::<_, i64>(0) as u64,
            razao_social: r.get(1),
            nome_fantasia: r.get(2),
            cnpj: r.get(3),
            inscricao_estadual: r.get(4),
            uf: r.get(5),
            endereco: r.get(6),
            numero: r.get(7),
            complemento: r.get(8),
            cep: r.get(9),
            telefone_comercial: r.get(10),
            ativa: r.get(11),
        })
        .collect())
}

/// Lista cadastros unificados no PostgreSQL com todos os campos.
pub fn listar_cadastros(client: &mut Client) -> Result<Vec<CadastroUnificado>, postgres::Error> {
    let rows = client.query(
        "SELECT id, empresa_id, nome_razao, documento, documento_secundario, uf, endereco, numero, complemento, cep, area_atuacao, ativo FROM cadastros ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let mut papeis = HashSet::new();
            papeis.insert(PapelCadastro::Cliente);
            CadastroUnificado {
                id: r.get::<_, i64>(0) as u64,
                empresa_id: r.get::<_, i64>(1) as u64,
                nome_razao: r.get(2),
                documento: r.get(3),
                documento_secundario: r.get(4),
                uf: r.get(5),
                endereco: r.get(6),
                numero: r.get(7),
                complemento: r.get(8),
                cep: r.get(9),
                area_atuacao: r.get(10),
                papeis,
                ativo: r.get(11),
            }
        })
        .collect())
}

/// Atualiza os dados completos de uma empresa no PostgreSQL.
pub fn atualizar_empresa(
    client: &mut Client,
    empresa_id: i64,
    razao_social: &str,
    nome_fantasia: &str,
    cnpj: &str,
    inscricao_estadual: &str,
    uf: &str,
    endereco: &str,
    numero: &str,
    complemento: &str,
    cep: &str,
    telefone_comercial: &str,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE empresas SET razao_social = $1, nome_fantasia = $2, cnpj = $3, inscricao_estadual = $4, uf = $5, endereco = $6, numero = $7, complemento = $8, cep = $9, telefone_comercial = $10 WHERE id = $11",
        &[&razao_social, &nome_fantasia, &cnpj, &inscricao_estadual, &uf, &endereco, &numero, &complemento, &cep, &telefone_comercial, &empresa_id],
    )?;
    Ok(())
}

/// Atualiza os dados completos de um cadastro no PostgreSQL.
pub fn atualizar_cadastro(
    client: &mut Client,
    cadastro_id: i64,
    tipo_cadastro: i16,
    nome_razao: &str,
    documento: &str,
    documento_secundario: &str,
    uf: &str,
    endereco: &str,
    numero: &str,
    complemento: &str,
    cep: &str,
    area_atuacao: &str,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE cadastros SET tipo_cadastro = $1, nome_razao = $2, documento = $3, documento_secundario = $4, uf = $5, endereco = $6, numero = $7, complemento = $8, cep = $9, area_atuacao = $10 WHERE id = $11",
        &[&tipo_cadastro, &nome_razao, &documento, &documento_secundario, &uf, &endereco, &numero, &complemento, &cep, &area_atuacao, &cadastro_id],
    )?;
    Ok(())
}

/// Atualiza o estado ativo/inativo de um cadastro (inativação lógica do Delphi).
pub fn atualizar_ativo_cadastro(
    client: &mut Client,
    cadastro_id: i64,
    ativo: bool,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE cadastros SET ativo = $1 WHERE id = $2",
        &[&ativo, &cadastro_id],
    )?;
    Ok(())
}

/// Atualiza o status de um pedido no PostgreSQL.
pub fn atualizar_status_pedido(
    client: &mut Client,
    pedido_id: i64,
    status: &str,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE pedidos SET status = $1 WHERE id = $2",
        &[&status, &pedido_id],
    )?;
    Ok(())
}

/// Atualiza o status de uma duplicata no PostgreSQL.
pub fn atualizar_status_duplicata(
    client: &mut Client,
    duplicata_id: i64,
    status: &str,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE duplicatas SET status = $1 WHERE id = $2",
        &[&status, &duplicata_id],
    )?;
    Ok(())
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
