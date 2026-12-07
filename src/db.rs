//! Camada de persistência PostgreSQL para o RustProcessaERP.

use crate::auth::{Role, Usuario};
use crate::pdv::{CaixaPdv, FormaPagamento, ItemPdv, VendaPdv};
use crate::syscad::{CadastroUnificado, Empresa, PapelCadastro, PermissoesPrograma};
use crate::syscrm::{EstagioFunil, InteracaoCrm, OportunidadeCrm};
use crate::sysctb::{CenarioFinanceiro, ClassificacaoConta};
use crate::sysestq::{Almoxarifado, ProdutoEstq, SaldoAlmoxarifado, SaldoGeralProduto};
use crate::sysfin::{
    Duplicata, LancamentoConta, NaturezaLancamento, StatusDuplicata, TipoLancamento,
    TransferenciaContas,
};
use crate::sysped::{
    HistoricoPedido, ItemPedidoComercial, ParcelaPedido, PedidoComercial, StatusPedido, TipoPedido,
};
use crate::syssrv::{HistoricoOS, InsumoOS, OrdemServico, StatusOrdemServico, TipoInsumo};
use crate::sysext::{
    Acabamento, CotacaoCompra, Evento, ItemFichaTecnica, OcorrenciaRodoviaria, OrdemProducao,
};
use crate::systrans::{ConhecimentoTransporte, Manifesto, StatusManifesto, TipoManifesto};
use postgres::{Client, NoTls};
use std::collections::{HashMap, HashSet};
use std::env;

/// Schema inicial em PostgreSQL equivalente às entidades centrais migradas do DelphiProcessaERP.
pub const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS operadores (
    login TEXT PRIMARY KEY,
    senha_hash BIGINT NOT NULL,
    role TEXT NOT NULL,
    email TEXT NOT NULL DEFAULT '',
    empresa_padrao_id BIGINT NOT NULL DEFAULT 1,
    limite_desconto DOUBLE PRECISION NOT NULL DEFAULT 0,
    ativo BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS acessos (
    operador_login TEXT NOT NULL REFERENCES operadores(login),
    modulo TEXT NOT NULL,
    flag_vis BOOLEAN NOT NULL DEFAULT TRUE,
    flag_brw BOOLEAN NOT NULL DEFAULT TRUE,
    flag_fnd BOOLEAN NOT NULL DEFAULT TRUE,
    flag_ins BOOLEAN NOT NULL DEFAULT TRUE,
    flag_upd BOOLEAN NOT NULL DEFAULT TRUE,
    flag_del BOOLEAN NOT NULL DEFAULT TRUE,
    PRIMARY KEY (operador_login, modulo)
);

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

CREATE TABLE IF NOT EXISTS cadastros_papeis (
    cadastro_id BIGINT NOT NULL REFERENCES cadastros(id) ON DELETE CASCADE,
    papel TEXT NOT NULL,
    PRIMARY KEY (cadastro_id, papel)
);

CREATE TABLE IF NOT EXISTS almoxarifados (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    nome TEXT NOT NULL,
    ativo BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS produtos (
    id BIGSERIAL PRIMARY KEY,
    referencia TEXT NOT NULL DEFAULT '',
    descricao TEXT NOT NULL,
    descricao_reduzida TEXT NOT NULL DEFAULT '',
    unidade TEXT NOT NULL DEFAULT 'UN',
    permite_negativo BOOLEAN NOT NULL DEFAULT FALSE,
    fator_conversao DOUBLE PRECISION NOT NULL DEFAULT 1.0,
    ativo BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS produtos_estoques (
    produto_id BIGINT NOT NULL,
    almoxarifado_id BIGINT NOT NULL,
    fisico DOUBLE PRECISION NOT NULL DEFAULT 0,
    reserva DOUBLE PRECISION NOT NULL DEFAULT 0,
    garantia DOUBLE PRECISION NOT NULL DEFAULT 0,
    quarentena DOUBLE PRECISION NOT NULL DEFAULT 0,
    PRIMARY KEY (produto_id, almoxarifado_id)
);

CREATE TABLE IF NOT EXISTS produtos_custos (
    produto_id BIGINT PRIMARY KEY,
    fisico DOUBLE PRECISION NOT NULL DEFAULT 0,
    reserva DOUBLE PRECISION NOT NULL DEFAULT 0,
    garantia DOUBLE PRECISION NOT NULL DEFAULT 0,
    quarentena DOUBLE PRECISION NOT NULL DEFAULT 0,
    pedido_aberto DOUBLE PRECISION NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS pedidos (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    cadastro_id BIGINT NOT NULL REFERENCES cadastros(id),
    tipo TEXT NOT NULL,
    status TEXT NOT NULL,
    total DOUBLE PRECISION NOT NULL DEFAULT 0,
    numero_externo TEXT NOT NULL DEFAULT '',
    prazos TEXT NOT NULL DEFAULT '',
    entrega_parcial BOOLEAN NOT NULL DEFAULT FALSE
);
ALTER TABLE pedidos ADD COLUMN IF NOT EXISTS numero_externo TEXT NOT NULL DEFAULT '';
ALTER TABLE pedidos ADD COLUMN IF NOT EXISTS prazos TEXT NOT NULL DEFAULT '';
ALTER TABLE pedidos ADD COLUMN IF NOT EXISTS entrega_parcial BOOLEAN NOT NULL DEFAULT FALSE;

CREATE TABLE IF NOT EXISTS pedidos_itens (
    id BIGSERIAL PRIMARY KEY,
    pedido_id BIGINT NOT NULL REFERENCES pedidos(id) ON DELETE CASCADE,
    produto_id BIGINT NOT NULL,
    quantidade DOUBLE PRECISION NOT NULL,
    valor_unitario DOUBLE PRECISION NOT NULL,
    desconto DOUBLE PRECISION NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS pedidos_parcelas (
    id BIGSERIAL PRIMARY KEY,
    pedido_id BIGINT NOT NULL REFERENCES pedidos(id) ON DELETE CASCADE,
    numero INT NOT NULL,
    valor DOUBLE PRECISION NOT NULL,
    dias_vencimento INT NOT NULL
);

CREATE TABLE IF NOT EXISTS pedidos_historicos (
    id BIGSERIAL PRIMARY KEY,
    pedido_id BIGINT NOT NULL REFERENCES pedidos(id) ON DELETE CASCADE,
    evento TEXT NOT NULL,
    operador TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS duplicatas (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    pedido_id BIGINT NOT NULL REFERENCES pedidos(id),
    cadastro_id BIGINT NOT NULL REFERENCES cadastros(id),
    numero_parcela INT NOT NULL,
    valor DOUBLE PRECISION NOT NULL,
    valor_pago DOUBLE PRECISION NOT NULL DEFAULT 0,
    flag_parcial BOOLEAN NOT NULL DEFAULT FALSE,
    numero_boleto TEXT NOT NULL DEFAULT '',
    data_vencimento TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL
);
ALTER TABLE duplicatas ADD COLUMN IF NOT EXISTS numero_boleto TEXT NOT NULL DEFAULT '';
ALTER TABLE duplicatas ADD COLUMN IF NOT EXISTS data_vencimento TEXT NOT NULL DEFAULT '';
ALTER TABLE duplicatas ADD COLUMN IF NOT EXISTS valor_pago DOUBLE PRECISION NOT NULL DEFAULT 0;
ALTER TABLE duplicatas ADD COLUMN IF NOT EXISTS flag_parcial BOOLEAN NOT NULL DEFAULT FALSE;

CREATE TABLE IF NOT EXISTS contas_lancamentos (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL,
    conta_id BIGINT NOT NULL,
    pedido_id BIGINT,
    os_id BIGINT,
    tipo TEXT NOT NULL,
    natureza TEXT NOT NULL,
    valor DOUBLE PRECISION NOT NULL,
    historico TEXT NOT NULL
);
ALTER TABLE contas_lancamentos ADD COLUMN IF NOT EXISTS os_id BIGINT;

CREATE TABLE IF NOT EXISTS contas_lancamentos_trf (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL,
    conta_origem_id BIGINT NOT NULL,
    conta_destino_id BIGINT NOT NULL,
    lancamento_debito_id BIGINT NOT NULL REFERENCES contas_lancamentos(id) ON DELETE CASCADE,
    lancamento_credito_id BIGINT NOT NULL REFERENCES contas_lancamentos(id) ON DELETE CASCADE,
    valor DOUBLE PRECISION NOT NULL,
    historico TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ordens_servico (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    cadastro_id BIGINT NOT NULL REFERENCES cadastros(id),
    descricao_problema TEXT NOT NULL,
    data_inicio TEXT NOT NULL DEFAULT '',
    data_fim TEXT NOT NULL DEFAULT '',
    prazos TEXT NOT NULL DEFAULT '',
    aprovada BOOLEAN NOT NULL DEFAULT FALSE,
    status TEXT NOT NULL
);
ALTER TABLE ordens_servico ADD COLUMN IF NOT EXISTS data_inicio TEXT NOT NULL DEFAULT '';
ALTER TABLE ordens_servico ADD COLUMN IF NOT EXISTS data_fim TEXT NOT NULL DEFAULT '';
ALTER TABLE ordens_servico ADD COLUMN IF NOT EXISTS prazos TEXT NOT NULL DEFAULT '';
ALTER TABLE ordens_servico ADD COLUMN IF NOT EXISTS aprovada BOOLEAN NOT NULL DEFAULT FALSE;

CREATE TABLE IF NOT EXISTS os_historicos (
    id BIGSERIAL PRIMARY KEY,
    os_id BIGINT NOT NULL REFERENCES ordens_servico(id) ON DELETE CASCADE,
    descricao TEXT NOT NULL,
    operador TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS ordens_servico_insumos (
    id BIGSERIAL PRIMARY KEY,
    os_id BIGINT NOT NULL REFERENCES ordens_servico(id) ON DELETE CASCADE,
    descricao TEXT NOT NULL,
    tipo TEXT NOT NULL,
    quantidade DOUBLE PRECISION NOT NULL,
    custo_unitario DOUBLE PRECISION NOT NULL
);

CREATE TABLE IF NOT EXISTS contas_classificacao (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    pai_id BIGINT,
    codigo TEXT NOT NULL,
    descricao TEXT NOT NULL,
    saldo DOUBLE PRECISION NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS cenarios_financeiros (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    nome TEXT NOT NULL,
    base BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE IF NOT EXISTS manifestos (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    tipo TEXT NOT NULL,
    placa_veiculo TEXT NOT NULL,
    motorista TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS manifestos_conhecimentos (
    id BIGSERIAL PRIMARY KEY,
    manifesto_id BIGINT NOT NULL REFERENCES manifestos(id) ON DELETE CASCADE,
    numero BIGINT NOT NULL,
    pedido_id BIGINT NOT NULL,
    destinatario_id BIGINT NOT NULL,
    valor_frete DOUBLE PRECISION NOT NULL,
    peso_kg DOUBLE PRECISION NOT NULL
);

CREATE TABLE IF NOT EXISTS oportunidades_crm (
    id BIGSERIAL PRIMARY KEY,
    empresa_id BIGINT NOT NULL REFERENCES empresas(id),
    cadastro_id BIGINT NOT NULL REFERENCES cadastros(id),
    titulo TEXT NOT NULL,
    valor_estimado DOUBLE PRECISION NOT NULL DEFAULT 0,
    estagio TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS oportunidades_crm_interacoes (
    id BIGSERIAL PRIMARY KEY,
    oportunidade_id BIGINT NOT NULL REFERENCES oportunidades_crm(id) ON DELETE CASCADE,
    operador TEXT NOT NULL,
    resumo TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS caixas_pdv (
    id BIGSERIAL PRIMARY KEY,
    operador TEXT NOT NULL,
    saldo_inicial DOUBLE PRECISION NOT NULL DEFAULT 0,
    total_vendas DOUBLE PRECISION NOT NULL DEFAULT 0,
    aberto BOOLEAN NOT NULL DEFAULT TRUE
);

CREATE TABLE IF NOT EXISTS vendas_pdv (
    id BIGSERIAL PRIMARY KEY,
    caixa_id BIGINT NOT NULL REFERENCES caixas_pdv(id),
    forma_pagamento TEXT NOT NULL,
    total DOUBLE PRECISION NOT NULL,
    valor_pago DOUBLE PRECISION NOT NULL,
    troco DOUBLE PRECISION NOT NULL
);

CREATE TABLE IF NOT EXISTS vendas_pdv_itens (
    id BIGSERIAL PRIMARY KEY,
    venda_id BIGINT NOT NULL REFERENCES vendas_pdv(id) ON DELETE CASCADE,
    produto_id BIGINT NOT NULL,
    descricao TEXT NOT NULL,
    quantidade DOUBLE PRECISION NOT NULL,
    preco_unitario DOUBLE PRECISION NOT NULL
);

CREATE TABLE IF NOT EXISTS acabamentos (
    id BIGSERIAL PRIMARY KEY,
    descricao TEXT NOT NULL,
    cor TEXT NOT NULL DEFAULT '',
    material TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS ocorrencias_rodoviarias (
    id BIGSERIAL PRIMARY KEY,
    praca TEXT NOT NULL,
    pista TEXT NOT NULL DEFAULT '',
    descricao TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS cotacoes_compra (
    id BIGSERIAL PRIMARY KEY,
    fornecedor_id BIGINT NOT NULL,
    produto_id BIGINT NOT NULL,
    quantidade DOUBLE PRECISION NOT NULL,
    valor_unitario DOUBLE PRECISION NOT NULL,
    aprovada BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE IF NOT EXISTS ordens_producao (
    id BIGSERIAL PRIMARY KEY,
    produto_id BIGINT NOT NULL,
    quantidade_planejada DOUBLE PRECISION NOT NULL,
    concluida BOOLEAN NOT NULL DEFAULT FALSE
);

CREATE TABLE IF NOT EXISTS fichas_tecnicas (
    id BIGSERIAL PRIMARY KEY,
    produto_pai_id BIGINT NOT NULL,
    peca_id BIGINT NOT NULL,
    quantidade DOUBLE PRECISION NOT NULL
);

CREATE TABLE IF NOT EXISTS eventos (
    id BIGSERIAL PRIMARY KEY,
    nome TEXT NOT NULL,
    inscritos_json TEXT NOT NULL DEFAULT '[]'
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

/// Insere um pedido comercial no PostgreSQL (campos alinhados a `PEDIDOS` do `SysPed.sql`) e retorna o ID gerado.
pub fn inserir_pedido(
    client: &mut Client,
    empresa_id: i64,
    cadastro_id: i64,
    tipo: &str,
    status: &str,
    total: f64,
    numero_externo: &str,
    prazos: &str,
    entrega_parcial: bool,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO pedidos (empresa_id, cadastro_id, tipo, status, total, numero_externo, prazos, entrega_parcial) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
        &[&empresa_id, &cadastro_id, &tipo, &status, &total, &numero_externo, &prazos, &entrega_parcial],
    )?;
    Ok(row.get(0))
}

/// Insere uma duplicata financeira no PostgreSQL (campos alinhados a `DUPLICATAS` do `Sysfat.sql`) e retorna o ID gerado.
pub fn inserir_duplicata(
    client: &mut Client,
    empresa_id: i64,
    pedido_id: i64,
    cadastro_id: i64,
    numero_parcela: i32,
    valor: f64,
    numero_boleto: &str,
    data_vencimento: &str,
    status: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO duplicatas (empresa_id, pedido_id, cadastro_id, numero_parcela, valor, numero_boleto, data_vencimento, status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
        &[&empresa_id, &pedido_id, &cadastro_id, &numero_parcela, &valor, &numero_boleto, &data_vencimento, &status],
    )?;
    Ok(row.get(0))
}

/// Insere uma ordem de serviço no PostgreSQL (campos alinhados a `ORDENS_SERVICOS` do `SysSrv.sql`) e retorna o ID gerado.
pub fn inserir_ordem_servico(
    client: &mut Client,
    empresa_id: i64,
    cadastro_id: i64,
    descricao_problema: &str,
    data_inicio: &str,
    data_fim: &str,
    prazos: &str,
    status: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO ordens_servico (empresa_id, cadastro_id, descricao_problema, data_inicio, data_fim, prazos, status) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
        &[&empresa_id, &cadastro_id, &descricao_problema, &data_inicio, &data_fim, &prazos, &status],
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

/// Lista cadastros unificados no PostgreSQL com todos os campos e papéis hidratados.
pub fn listar_cadastros(client: &mut Client) -> Result<Vec<CadastroUnificado>, postgres::Error> {
    let mut papeis_map = listar_papeis_cadastros(client)?;
    let rows = client.query(
        "SELECT id, empresa_id, nome_razao, documento, documento_secundario, uf, endereco, numero, complemento, cep, area_atuacao, ativo FROM cadastros ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let id = r.get::<_, i64>(0) as u64;
            let papeis = papeis_map
                .remove(&id)
                .filter(|s| !s.is_empty())
                .unwrap_or_default();
            CadastroUnificado {
                id,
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

/// Atualiza valor pago, `flag_parcial` (`FLAG_PARC` — RN-24) e status de uma duplicata no PostgreSQL.
pub fn atualizar_pagamento_duplicata(
    client: &mut Client,
    duplicata_id: i64,
    valor_pago: f64,
    flag_parcial: bool,
    status: &str,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE duplicatas SET valor_pago = $1, flag_parcial = $2, status = $3 WHERE id = $4",
        &[&valor_pago, &flag_parcial, &status, &duplicata_id],
    )?;
    Ok(())
}

/// Atualiza o status e flag de aprovação (`DTA_APR` — RN-55) de uma ordem de serviço no PostgreSQL.
pub fn atualizar_status_ordem_servico(
    client: &mut Client,
    os_id: i64,
    status: &str,
    aprovada: bool,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE ordens_servico SET status = $1, aprovada = $2 WHERE id = $3",
        &[&status, &aprovada, &os_id],
    )?;
    Ok(())
}

/// Insere um produto no PostgreSQL (campos alinhados a `PRODUTOS` do `SysEstq.sql`).
pub fn inserir_produto(
    client: &mut Client,
    referencia: &str,
    descricao: &str,
    descricao_reduzida: &str,
    unidade: &str,
    permite_negativo: bool,
    fator_conversao: f64,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO produtos (referencia, descricao, descricao_reduzida, unidade, permite_negativo, fator_conversao) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
        &[&referencia, &descricao, &descricao_reduzida, &unidade, &permite_negativo, &fator_conversao],
    )?;
    Ok(row.get(0))
}

/// Atualiza os dados de um produto no PostgreSQL.
pub fn atualizar_produto(
    client: &mut Client,
    produto_id: i64,
    referencia: &str,
    descricao: &str,
    descricao_reduzida: &str,
    unidade: &str,
    permite_negativo: bool,
    fator_conversao: f64,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE produtos SET referencia = $1, descricao = $2, descricao_reduzida = $3, unidade = $4, permite_negativo = $5, fator_conversao = $6 WHERE id = $7",
        &[&referencia, &descricao, &descricao_reduzida, &unidade, &permite_negativo, &fator_conversao, &produto_id],
    )?;
    Ok(())
}

/// Atualiza o estado ativo/inativo de um produto no PostgreSQL.
pub fn atualizar_ativo_produto(
    client: &mut Client,
    produto_id: i64,
    ativo: bool,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE produtos SET ativo = $1 WHERE id = $2",
        &[&ativo, &produto_id],
    )?;
    Ok(())
}

/// Lista produtos cadastrados no PostgreSQL com todos os campos.
pub fn listar_produtos(client: &mut Client) -> Result<Vec<ProdutoEstq>, postgres::Error> {
    let rows = client.query(
        "SELECT id, referencia, descricao, descricao_reduzida, unidade, permite_negativo, fator_conversao, ativo FROM produtos ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| ProdutoEstq {
            id: r.get::<_, i64>(0) as u64,
            referencia: r.get(1),
            descricao: r.get(2),
            descricao_reduzida: r.get(3),
            unidade: r.get(4),
            permite_negativo: r.get(5),
            fator_conversao: r.get(6),
            ativo: r.get(7),
        })
        .collect())
}

/// Lista almoxarifados cadastrados no PostgreSQL.
pub fn listar_almoxarifados(client: &mut Client) -> Result<Vec<Almoxarifado>, postgres::Error> {
    let rows = client.query(
        "SELECT id, empresa_id, nome, ativo FROM almoxarifados ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| Almoxarifado {
            id: r.get::<_, i64>(0) as u64,
            empresa_id: r.get::<_, i64>(1) as u64,
            nome: r.get(2),
            ativo: r.get(3),
        })
        .collect())
}

/// Lista pedidos comerciais cadastrados no PostgreSQL com itens, parcelas e histórico hidratados.
pub fn listar_pedidos(client: &mut Client) -> Result<Vec<PedidoComercial>, postgres::Error> {
    let mut itens_map = listar_itens_pedidos(client)?;
    let mut parcelas_map = listar_parcelas_pedidos(client)?;
    let mut historicos_map = listar_historicos_pedidos(client)?;
    let rows = client.query(
        "SELECT id, empresa_id, cadastro_id, tipo, status, total, numero_externo, prazos, entrega_parcial FROM pedidos ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let id = r.get::<_, i64>(0) as u64;
            let tipo_str: String = r.get(3);
            let status_str: String = r.get(4);
            let total: f64 = r.get(5);
            PedidoComercial {
                id,
                empresa_id: r.get::<_, i64>(1) as u64,
                cadastro_id: r.get::<_, i64>(2) as u64,
                tipo: TipoPedido::from_str_db(&tipo_str),
                status: StatusPedido::from_str_db(&status_str),
                numero_externo: r.get(6),
                prazos: r.get(7),
                entrega_parcial: r.get(8),
                total_db: Some(total),
                itens: itens_map.remove(&id).unwrap_or_default(),
                parcelas: parcelas_map.remove(&id).unwrap_or_default(),
                historico: historicos_map.remove(&id).unwrap_or_default(),
            }
        })
        .collect())
}

/// Lista duplicatas financeiras cadastradas no PostgreSQL.
pub fn listar_duplicatas(client: &mut Client) -> Result<Vec<Duplicata>, postgres::Error> {
    let rows = client.query(
        "SELECT id, empresa_id, pedido_id, cadastro_id, numero_parcela, valor, valor_pago, flag_parcial, numero_boleto, data_vencimento, status FROM duplicatas ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let valor: f64 = r.get(5);
            let valor_pago_db: f64 = r.get(6);
            let status_str: String = r.get(10);
            let status = StatusDuplicata::from_str_db(&status_str);
            let valor_pago = if status == StatusDuplicata::Paga && valor_pago_db <= 0.0 {
                valor
            } else {
                valor_pago_db
            };
            Duplicata {
                id: r.get::<_, i64>(0) as u64,
                empresa_id: r.get::<_, i64>(1) as u64,
                pedido_id: r.get::<_, i64>(2) as u64,
                cadastro_id: r.get::<_, i64>(3) as u64,
                numero_parcela: r.get::<_, i32>(4) as u32,
                valor,
                valor_pago,
                flag_parcial: r.get(7),
                numero_boleto: r.get(8),
                data_vencimento: r.get(9),
                status,
            }
        })
        .collect())
}

/// Lista ordens de serviço cadastradas no PostgreSQL com insumos e históricos hidratados.
pub fn listar_ordens_servico(client: &mut Client) -> Result<Vec<OrdemServico>, postgres::Error> {
    let mut insumos_map = listar_insumos_os(client)?;
    let mut historicos_map = listar_historicos_os(client)?;
    let rows = client.query(
        "SELECT id, empresa_id, cadastro_id, descricao_problema, data_inicio, data_fim, prazos, aprovada, status FROM ordens_servico ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let id = r.get::<_, i64>(0) as u64;
            let aprovada: bool = r.get(7);
            let status_str: String = r.get(8);
            let status = StatusOrdemServico::from_str_db(&status_str);
            OrdemServico {
                id,
                empresa_id: r.get::<_, i64>(1) as u64,
                cadastro_id: r.get::<_, i64>(2) as u64,
                descricao_problema: r.get(3),
                data_inicio: r.get(4),
                data_fim: r.get(5),
                prazos: r.get(6),
                aprovada: aprovada
                    || matches!(
                        status,
                        StatusOrdemServico::Aprovada
                            | StatusOrdemServico::Concluida
                            | StatusOrdemServico::Faturada
                    ),
                status,
                insumos: insumos_map.remove(&id).unwrap_or_default(),
                historico_status: vec![status],
                historicos: historicos_map.remove(&id).unwrap_or_default(),
            }
        })
        .collect())
}

/// Insere uma conta de classificação contábil no PostgreSQL e retorna o ID gerado.
pub fn inserir_conta_classificacao(
    client: &mut Client,
    empresa_id: i64,
    pai_id: Option<i64>,
    codigo: &str,
    descricao: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO contas_classificacao (empresa_id, pai_id, codigo, descricao) VALUES ($1, $2, $3, $4) RETURNING id",
        &[&empresa_id, &pai_id, &codigo, &descricao],
    )?;
    Ok(row.get(0))
}

/// Atualiza o saldo de uma conta de classificação no PostgreSQL.
pub fn atualizar_saldo_conta(
    client: &mut Client,
    conta_id: i64,
    saldo: f64,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE contas_classificacao SET saldo = $1 WHERE id = $2",
        &[&saldo, &conta_id],
    )?;
    Ok(())
}

/// Lista contas de classificação cadastradas no PostgreSQL.
pub fn listar_contas_classificacao(client: &mut Client) -> Result<Vec<ClassificacaoConta>, postgres::Error> {
    let rows = client.query(
        "SELECT id, empresa_id, pai_id, codigo, descricao, saldo FROM contas_classificacao ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| ClassificacaoConta {
            id: r.get::<_, i64>(0) as u64,
            empresa_id: r.get::<_, i64>(1) as u64,
            pai_id: r.get::<_, Option<i64>>(2).map(|v| v as u64),
            codigo: r.get(3),
            descricao: r.get(4),
            saldo: r.get(5),
        })
        .collect())
}

/// Insere um cenário financeiro no PostgreSQL e retorna o ID gerado.
pub fn inserir_cenario_financeiro(
    client: &mut Client,
    empresa_id: i64,
    nome: &str,
    base: bool,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO cenarios_financeiros (empresa_id, nome, base) VALUES ($1, $2, $3) RETURNING id",
        &[&empresa_id, &nome, &base],
    )?;
    Ok(row.get(0))
}

/// Lista cenários financeiros cadastrados no PostgreSQL.
pub fn listar_cenarios_financeiros(client: &mut Client) -> Result<Vec<CenarioFinanceiro>, postgres::Error> {
    let rows = client.query(
        "SELECT id, empresa_id, nome, base FROM cenarios_financeiros ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| CenarioFinanceiro {
            id: r.get::<_, i64>(0) as u64,
            empresa_id: r.get::<_, i64>(1) as u64,
            nome: r.get(2),
            base: r.get(3),
        })
        .collect())
}

/// Insere um manifesto de transporte no PostgreSQL e retorna o ID gerado.
pub fn inserir_manifesto(
    client: &mut Client,
    empresa_id: i64,
    tipo: &str,
    placa_veiculo: &str,
    motorista: &str,
    status: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO manifestos (empresa_id, tipo, placa_veiculo, motorista, status) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        &[&empresa_id, &tipo, &placa_veiculo, &motorista, &status],
    )?;
    Ok(row.get(0))
}

/// Atualiza o status de um manifesto no PostgreSQL.
pub fn atualizar_status_manifesto(
    client: &mut Client,
    manifesto_id: i64,
    status: &str,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE manifestos SET status = $1 WHERE id = $2",
        &[&status, &manifesto_id],
    )?;
    Ok(())
}

/// Lista manifestos de transporte cadastrados no PostgreSQL com conhecimentos hidratados.
pub fn listar_manifestos(client: &mut Client) -> Result<Vec<Manifesto>, postgres::Error> {
    let mut ctes_map = listar_conhecimentos_manifestos(client)?;
    let rows = client.query(
        "SELECT id, empresa_id, tipo, placa_veiculo, motorista, status FROM manifestos ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let id = r.get::<_, i64>(0) as u64;
            let tipo_str: String = r.get(2);
            let status_str: String = r.get(5);
            Manifesto {
                id,
                empresa_id: r.get::<_, i64>(1) as u64,
                tipo: TipoManifesto::from_str_db(&tipo_str),
                placa_veiculo: r.get(3),
                motorista: r.get(4),
                status: StatusManifesto::from_str_db(&status_str),
                conhecimentos: ctes_map.remove(&id).unwrap_or_default(),
            }
        })
        .collect())
}

/// Insere uma oportunidade CRM no PostgreSQL e retorna o ID gerado.
pub fn inserir_oportunidade_crm(
    client: &mut Client,
    empresa_id: i64,
    cadastro_id: i64,
    titulo: &str,
    valor_estimado: f64,
    estagio: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO oportunidades_crm (empresa_id, cadastro_id, titulo, valor_estimado, estagio) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        &[&empresa_id, &cadastro_id, &titulo, &valor_estimado, &estagio],
    )?;
    Ok(row.get(0))
}

/// Atualiza o estágio de uma oportunidade CRM no PostgreSQL.
pub fn atualizar_estagio_crm(
    client: &mut Client,
    oportunidade_id: i64,
    estagio: &str,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE oportunidades_crm SET estagio = $1 WHERE id = $2",
        &[&estagio, &oportunidade_id],
    )?;
    Ok(())
}

/// Lista oportunidades CRM cadastradas no PostgreSQL com interações hidratadas.
pub fn listar_oportunidades_crm(client: &mut Client) -> Result<Vec<OportunidadeCrm>, postgres::Error> {
    let mut interacoes_map = listar_interacoes_crm(client)?;
    let rows = client.query(
        "SELECT id, empresa_id, cadastro_id, titulo, valor_estimado, estagio FROM oportunidades_crm ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let id = r.get::<_, i64>(0) as u64;
            let est_str: String = r.get(5);
            OportunidadeCrm {
                id,
                empresa_id: r.get::<_, i64>(1) as u64,
                cadastro_id: r.get::<_, i64>(2) as u64,
                titulo: r.get(3),
                valor_estimado: r.get(4),
                estagio: EstagioFunil::from_str_db(&est_str),
                interacoes: interacoes_map.remove(&id).unwrap_or_default(),
            }
        })
        .collect())
}

/// Insere um caixa PDV no PostgreSQL e retorna o ID gerado.
pub fn inserir_caixa_pdv(
    client: &mut Client,
    operador: &str,
    saldo_inicial: f64,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO caixas_pdv (operador, saldo_inicial) VALUES ($1, $2) RETURNING id",
        &[&operador, &saldo_inicial],
    )?;
    Ok(row.get(0))
}

/// Atualiza o total de vendas e estado aberto/fechado de um caixa PDV no PostgreSQL.
pub fn atualizar_caixa_pdv(
    client: &mut Client,
    caixa_id: i64,
    total_vendas: f64,
    aberto: bool,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE caixas_pdv SET total_vendas = $1, aberto = $2 WHERE id = $3",
        &[&total_vendas, &aberto, &caixa_id],
    )?;
    Ok(())
}

/// Lista caixas PDV cadastrados no PostgreSQL.
pub fn listar_caixas_pdv(client: &mut Client) -> Result<Vec<CaixaPdv>, postgres::Error> {
    let rows = client.query(
        "SELECT id, operador, saldo_inicial, total_vendas, aberto FROM caixas_pdv ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| CaixaPdv {
            id: r.get::<_, i64>(0) as u64,
            operador: r.get(1),
            saldo_inicial: r.get(2),
            total_vendas: r.get(3),
            aberto: r.get(4),
        })
        .collect())
}

/// Insere uma venda PDV no PostgreSQL e retorna o ID gerado.
pub fn inserir_venda_pdv(
    client: &mut Client,
    caixa_id: i64,
    forma_pagamento: &str,
    total: f64,
    valor_pago: f64,
    troco: f64,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO vendas_pdv (caixa_id, forma_pagamento, total, valor_pago, troco) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        &[&caixa_id, &forma_pagamento, &total, &valor_pago, &troco],
    )?;
    Ok(row.get(0))
}

/// Lista vendas PDV cadastradas no PostgreSQL com itens hidratados.
pub fn listar_vendas_pdv(client: &mut Client) -> Result<Vec<VendaPdv>, postgres::Error> {
    let mut itens_map = listar_itens_vendas_pdv(client)?;
    let rows = client.query(
        "SELECT id, caixa_id, forma_pagamento, total, valor_pago, troco FROM vendas_pdv ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let id = r.get::<_, i64>(0) as u64;
            let fp_str: String = r.get(2);
            VendaPdv {
                id,
                caixa_id: r.get::<_, i64>(1) as u64,
                itens: itens_map.remove(&id).unwrap_or_default(),
                forma_pagamento: FormaPagamento::from_str_db(&fp_str),
                total: r.get(3),
                valor_pago: r.get(4),
                troco: r.get(5),
            }
        })
        .collect())
}

/// Insere ou atualiza um operador no PostgreSQL (campos alinhados a `OPERADORES` do `SysMan.sql`).
pub fn inserir_operador(client: &mut Client, u: &Usuario) -> Result<(), postgres::Error> {
    let senha_hash = u.senha_hash() as i64;
    let empresa_padrao_id = u.empresa_padrao_id as i64;
    let role_str = u.role.as_str();
    client.execute(
        "INSERT INTO operadores (login, senha_hash, role, email, empresa_padrao_id, limite_desconto, ativo) VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (login) DO UPDATE SET senha_hash = EXCLUDED.senha_hash, role = EXCLUDED.role, email = EXCLUDED.email, empresa_padrao_id = EXCLUDED.empresa_padrao_id, limite_desconto = EXCLUDED.limite_desconto, ativo = EXCLUDED.ativo",
        &[
            &u.login,
            &senha_hash,
            &role_str,
            &u.email,
            &empresa_padrao_id,
            &u.limite_desconto,
            &u.ativo,
        ],
    )?;
    Ok(())
}

/// Atualiza o estado ativo/inativo de um operador no PostgreSQL.
pub fn atualizar_ativo_operador(
    client: &mut Client,
    login: &str,
    ativo: bool,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE operadores SET ativo = $1 WHERE login = $2",
        &[&ativo, &login],
    )?;
    Ok(())
}

/// Lista operadores cadastrados no PostgreSQL.
pub fn listar_operadores(client: &mut Client) -> Result<Vec<Usuario>, postgres::Error> {
    let rows = client.query(
        "SELECT login, senha_hash, role, email, empresa_padrao_id, limite_desconto, ativo FROM operadores ORDER BY login",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let role_str: String = r.get(2);
            Usuario::from_db(
                r.get(0),
                r.get::<_, i64>(1) as u64,
                Role::from_str_db(&role_str),
                r.get(3),
                r.get::<_, i64>(4) as u64,
                r.get(5),
                r.get(6),
            )
        })
        .collect())
}

/// Insere um acabamento (`SysConf`) no PostgreSQL e retorna o ID gerado.
pub fn inserir_acabamento(
    client: &mut Client,
    descricao: &str,
    cor: &str,
    material: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO acabamentos (descricao, cor, material) VALUES ($1, $2, $3) RETURNING id",
        &[&descricao, &cor, &material],
    )?;
    Ok(row.get(0))
}

/// Lista acabamentos (`SysConf`) cadastrados no PostgreSQL.
pub fn listar_acabamentos(client: &mut Client) -> Result<Vec<Acabamento>, postgres::Error> {
    let rows = client.query(
        "SELECT id, descricao, cor, material FROM acabamentos ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| Acabamento {
            id: r.get::<_, i64>(0) as u64,
            descricao: r.get(1),
            cor: r.get(2),
            material: r.get(3),
        })
        .collect())
}

/// Insere uma ocorrência rodoviária (`SysBr`) no PostgreSQL e retorna o ID gerado.
pub fn inserir_ocorrencia_rodoviaria(
    client: &mut Client,
    praca: &str,
    pista: &str,
    descricao: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO ocorrencias_rodoviarias (praca, pista, descricao) VALUES ($1, $2, $3) RETURNING id",
        &[&praca, &pista, &descricao],
    )?;
    Ok(row.get(0))
}

/// Lista ocorrências rodoviárias (`SysBr`) cadastradas no PostgreSQL.
pub fn listar_ocorrencias_rodoviarias(
    client: &mut Client,
) -> Result<Vec<OcorrenciaRodoviaria>, postgres::Error> {
    let rows = client.query(
        "SELECT id, praca, pista, descricao FROM ocorrencias_rodoviarias ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| OcorrenciaRodoviaria {
            id: r.get::<_, i64>(0) as u64,
            praca: r.get(1),
            pista: r.get(2),
            descricao: r.get(3),
        })
        .collect())
}

/// Insere uma cotação de compra (`SysBuy`) no PostgreSQL e retorna o ID gerado.
pub fn inserir_cotacao_compra(
    client: &mut Client,
    fornecedor_id: i64,
    produto_id: i64,
    quantidade: f64,
    valor_unitario: f64,
    aprovada: bool,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO cotacoes_compra (fornecedor_id, produto_id, quantidade, valor_unitario, aprovada) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        &[&fornecedor_id, &produto_id, &quantidade, &valor_unitario, &aprovada],
    )?;
    Ok(row.get(0))
}

/// Atualiza o status de aprovação de uma cotação (`SysBuy`) no PostgreSQL.
pub fn atualizar_cotacao_aprovada(
    client: &mut Client,
    cotacao_id: i64,
    aprovada: bool,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE cotacoes_compra SET aprovada = $1 WHERE id = $2",
        &[&aprovada, &cotacao_id],
    )?;
    Ok(())
}

/// Lista cotações de compra (`SysBuy`) cadastradas no PostgreSQL.
pub fn listar_cotacoes_compra(client: &mut Client) -> Result<Vec<CotacaoCompra>, postgres::Error> {
    let rows = client.query(
        "SELECT id, fornecedor_id, produto_id, quantidade, valor_unitario, aprovada FROM cotacoes_compra ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| CotacaoCompra {
            id: r.get::<_, i64>(0) as u64,
            fornecedor_id: r.get::<_, i64>(1) as u64,
            produto_id: r.get::<_, i64>(2) as u64,
            quantidade: r.get(3),
            valor_unitario: r.get(4),
            aprovada: r.get(5),
        })
        .collect())
}

/// Insere uma ordem de produção (`SysPCP`) no PostgreSQL e retorna o ID gerado.
pub fn inserir_ordem_producao(
    client: &mut Client,
    produto_id: i64,
    quantidade_planejada: f64,
    concluida: bool,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO ordens_producao (produto_id, quantidade_planejada, concluida) VALUES ($1, $2, $3) RETURNING id",
        &[&produto_id, &quantidade_planejada, &concluida],
    )?;
    Ok(row.get(0))
}

/// Atualiza o status de conclusão de uma ordem de produção (`SysPCP`) no PostgreSQL.
pub fn atualizar_ordem_producao_concluida(
    client: &mut Client,
    op_id: i64,
    concluida: bool,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE ordens_producao SET concluida = $1 WHERE id = $2",
        &[&concluida, &op_id],
    )?;
    Ok(())
}

/// Lista ordens de produção (`SysPCP`) cadastradas no PostgreSQL.
pub fn listar_ordens_producao(client: &mut Client) -> Result<Vec<OrdemProducao>, postgres::Error> {
    let rows = client.query(
        "SELECT id, produto_id, quantidade_planejada, concluida FROM ordens_producao ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| OrdemProducao {
            id: r.get::<_, i64>(0) as u64,
            produto_id: r.get::<_, i64>(1) as u64,
            quantidade_planejada: r.get(2),
            concluida: r.get(3),
        })
        .collect())
}

/// Insere um item de ficha técnica (`SysTec`) no PostgreSQL e retorna o ID gerado.
pub fn inserir_item_ficha_tecnica(
    client: &mut Client,
    produto_pai_id: i64,
    peca_id: i64,
    quantidade: f64,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO fichas_tecnicas (produto_pai_id, peca_id, quantidade) VALUES ($1, $2, $3) RETURNING id",
        &[&produto_pai_id, &peca_id, &quantidade],
    )?;
    Ok(row.get(0))
}

/// Lista itens de ficha técnica (`SysTec`) cadastrados no PostgreSQL.
pub fn listar_fichas_tecnicas(
    client: &mut Client,
) -> Result<Vec<ItemFichaTecnica>, postgres::Error> {
    let rows = client.query(
        "SELECT produto_pai_id, peca_id, quantidade FROM fichas_tecnicas ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| ItemFichaTecnica {
            produto_pai_id: r.get::<_, i64>(0) as u64,
            peca_id: r.get::<_, i64>(1) as u64,
            quantidade: r.get(2),
        })
        .collect())
}

/// Insere um evento (`SysEvt`) no PostgreSQL e retorna o ID gerado.
pub fn inserir_evento(
    client: &mut Client,
    nome: &str,
    inscritos: &[u64],
) -> Result<i64, postgres::Error> {
    let inscritos_json = serde_json::to_string(inscritos).unwrap_or_else(|_| "[]".to_string());
    let row = client.query_one(
        "INSERT INTO eventos (nome, inscritos_json) VALUES ($1, $2) RETURNING id",
        &[&nome, &inscritos_json],
    )?;
    Ok(row.get(0))
}

/// Atualiza a lista de inscritos de um evento (`SysEvt`) no PostgreSQL.
pub fn atualizar_evento_inscritos(
    client: &mut Client,
    evento_id: i64,
    inscritos: &[u64],
) -> Result<(), postgres::Error> {
    let inscritos_json = serde_json::to_string(inscritos).unwrap_or_else(|_| "[]".to_string());
    client.execute(
        "UPDATE eventos SET inscritos_json = $1 WHERE id = $2",
        &[&inscritos_json, &evento_id],
    )?;
    Ok(())
}

/// Lista eventos (`SysEvt`) cadastrados no PostgreSQL.
pub fn listar_eventos(client: &mut Client) -> Result<Vec<Evento>, postgres::Error> {
    let rows = client.query(
        "SELECT id, nome, inscritos_json FROM eventos ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let inscritos_json: String = r.get(2);
            let inscritos = serde_json::from_str::<Vec<u64>>(&inscritos_json).unwrap_or_default();
            Evento {
                id: r.get::<_, i64>(0) as u64,
                nome: r.get(1),
                inscritos,
            }
        })
        .collect())
}

/// Salva ou atualiza uma entrada da matriz `ACESSOS` (`SysMan`) no PostgreSQL.
pub fn salvar_acesso(
    client: &mut Client,
    operador_login: &str,
    modulo: &str,
    p: &PermissoesPrograma,
) -> Result<(), postgres::Error> {
    client.execute(
        "INSERT INTO acessos (operador_login, modulo, flag_vis, flag_brw, flag_fnd, flag_ins, flag_upd, flag_del) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) ON CONFLICT (operador_login, modulo) DO UPDATE SET flag_vis = EXCLUDED.flag_vis, flag_brw = EXCLUDED.flag_brw, flag_fnd = EXCLUDED.flag_fnd, flag_ins = EXCLUDED.flag_ins, flag_upd = EXCLUDED.flag_upd, flag_del = EXCLUDED.flag_del",
        &[
            &operador_login,
            &modulo,
            &p.flag_vis,
            &p.flag_brw,
            &p.flag_fnd,
            &p.flag_ins,
            &p.flag_upd,
            &p.flag_del,
        ],
    )?;
    Ok(())
}

/// Lista toda a matriz `ACESSOS` persistida no PostgreSQL.
pub fn listar_acessos(
    client: &mut Client,
) -> Result<Vec<(String, String, PermissoesPrograma)>, postgres::Error> {
    let rows = client.query(
        "SELECT operador_login, modulo, flag_vis, flag_brw, flag_fnd, flag_ins, flag_upd, flag_del FROM acessos ORDER BY operador_login, modulo",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            (
                r.get(0),
                r.get(1),
                PermissoesPrograma {
                    flag_vis: r.get(2),
                    flag_brw: r.get(3),
                    flag_fnd: r.get(4),
                    flag_ins: r.get(5),
                    flag_upd: r.get(6),
                    flag_del: r.get(7),
                },
            )
        })
        .collect())
}

/// Salva todos os papéis vinculados a um cadastro em `cadastros_papeis`.
pub fn salvar_papeis_cadastro(
    client: &mut Client,
    cadastro_id: i64,
    papeis: &HashSet<PapelCadastro>,
) -> Result<(), postgres::Error> {
    client.execute(
        "DELETE FROM cadastros_papeis WHERE cadastro_id = $1",
        &[&cadastro_id],
    )?;
    for papel in papeis {
        let p_str = papel.as_str();
        client.execute(
            "INSERT INTO cadastros_papeis (cadastro_id, papel) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            &[&cadastro_id, &p_str],
        )?;
    }
    Ok(())
}

/// Lista todos os papéis de cadastros agrupados por `cadastro_id`.
pub fn listar_papeis_cadastros(
    client: &mut Client,
) -> Result<HashMap<u64, HashSet<PapelCadastro>>, postgres::Error> {
    let rows = client.query("SELECT cadastro_id, papel FROM cadastros_papeis", &[])?;
    let mut mapa: HashMap<u64, HashSet<PapelCadastro>> = HashMap::new();
    for r in rows {
        let cid = r.get::<_, i64>(0) as u64;
        let papel_str: String = r.get(1);
        if let Some(papel) = PapelCadastro::from_str_db(&papel_str) {
            mapa.entry(cid).or_default().insert(papel);
        }
    }
    Ok(mapa)
}

/// Insere um item de pedido em `pedidos_itens` e retorna o ID gerado.
pub fn inserir_item_pedido(
    client: &mut Client,
    pedido_id: i64,
    item: &ItemPedidoComercial,
) -> Result<i64, postgres::Error> {
    let produto_id = item.produto_id as i64;
    let row = client.query_one(
        "INSERT INTO pedidos_itens (pedido_id, produto_id, quantidade, valor_unitario, desconto) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        &[
            &pedido_id,
            &produto_id,
            &item.quantidade,
            &item.valor_unitario,
            &item.desconto,
        ],
    )?;
    Ok(row.get(0))
}

/// Insere uma parcela de pedido em `pedidos_parcelas` e retorna o ID gerado.
pub fn inserir_parcela_pedido(
    client: &mut Client,
    pedido_id: i64,
    parcela: &ParcelaPedido,
) -> Result<i64, postgres::Error> {
    let numero = parcela.numero as i32;
    let dias_venc = parcela.dias_vencimento as i32;
    let row = client.query_one(
        "INSERT INTO pedidos_parcelas (pedido_id, numero, valor, dias_vencimento) VALUES ($1, $2, $3, $4) RETURNING id",
        &[&pedido_id, &numero, &parcela.valor, &dias_venc],
    )?;
    Ok(row.get(0))
}

/// Lista itens de pedidos agrupados por `pedido_id`.
pub fn listar_itens_pedidos(
    client: &mut Client,
) -> Result<HashMap<u64, Vec<ItemPedidoComercial>>, postgres::Error> {
    let rows = client.query(
        "SELECT pedido_id, produto_id, quantidade, valor_unitario, desconto FROM pedidos_itens ORDER BY id",
        &[],
    )?;
    let mut mapa: HashMap<u64, Vec<ItemPedidoComercial>> = HashMap::new();
    for r in rows {
        let pid = r.get::<_, i64>(0) as u64;
        mapa.entry(pid).or_default().push(ItemPedidoComercial {
            produto_id: r.get::<_, i64>(1) as u64,
            quantidade: r.get(2),
            valor_unitario: r.get(3),
            desconto: r.get(4),
        });
    }
    Ok(mapa)
}

/// Lista parcelas de pedidos agrupadas por `pedido_id`.
pub fn listar_parcelas_pedidos(
    client: &mut Client,
) -> Result<HashMap<u64, Vec<ParcelaPedido>>, postgres::Error> {
    let rows = client.query(
        "SELECT pedido_id, numero, valor, dias_vencimento FROM pedidos_parcelas ORDER BY id",
        &[],
    )?;
    let mut mapa: HashMap<u64, Vec<ParcelaPedido>> = HashMap::new();
    for r in rows {
        let pid = r.get::<_, i64>(0) as u64;
        mapa.entry(pid).or_default().push(ParcelaPedido {
            numero: r.get::<_, i32>(1) as u32,
            valor: r.get(2),
            dias_vencimento: r.get::<_, i32>(3) as u32,
        });
    }
    Ok(mapa)
}

/// Insere um insumo de ordem de serviço em `ordens_servico_insumos` e retorna o ID gerado.
pub fn inserir_insumo_os(
    client: &mut Client,
    os_id: i64,
    insumo: &InsumoOS,
) -> Result<i64, postgres::Error> {
    let tipo_str = insumo.tipo.as_str();
    let row = client.query_one(
        "INSERT INTO ordens_servico_insumos (os_id, descricao, tipo, quantidade, custo_unitario) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        &[
            &os_id,
            &insumo.descricao,
            &tipo_str,
            &insumo.quantidade,
            &insumo.custo_unitario,
        ],
    )?;
    Ok(row.get(0))
}

/// Lista insumos de ordens de serviço agrupados por `os_id`.
pub fn listar_insumos_os(
    client: &mut Client,
) -> Result<HashMap<u64, Vec<InsumoOS>>, postgres::Error> {
    let rows = client.query(
        "SELECT os_id, descricao, tipo, quantidade, custo_unitario FROM ordens_servico_insumos ORDER BY id",
        &[],
    )?;
    let mut mapa: HashMap<u64, Vec<InsumoOS>> = HashMap::new();
    for r in rows {
        let oid = r.get::<_, i64>(0) as u64;
        let tipo_str: String = r.get(2);
        mapa.entry(oid).or_default().push(InsumoOS {
            descricao: r.get(1),
            tipo: TipoInsumo::from_str_db(&tipo_str),
            quantidade: r.get(3),
            custo_unitario: r.get(4),
        });
    }
    Ok(mapa)
}

/// Salva ou atualiza saldos por produto/almoxarifado (`PRODUTOS_ESTOQUES`) no PostgreSQL.
pub fn salvar_saldo_almoxarifado(
    client: &mut Client,
    produto_id: i64,
    almoxarifado_id: i64,
    s: &SaldoAlmoxarifado,
) -> Result<(), postgres::Error> {
    client.execute(
        "INSERT INTO produtos_estoques (produto_id, almoxarifado_id, fisico, reserva, garantia, quarentena) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (produto_id, almoxarifado_id) DO UPDATE SET fisico = EXCLUDED.fisico, reserva = EXCLUDED.reserva, garantia = EXCLUDED.garantia, quarentena = EXCLUDED.quarentena",
        &[
            &produto_id,
            &almoxarifado_id,
            &s.fisico,
            &s.reserva,
            &s.garantia,
            &s.quarentena,
        ],
    )?;
    Ok(())
}

/// Lista saldos por produto e almoxarifado (`PRODUTOS_ESTOQUES`).
pub fn listar_saldos_almoxarifado(
    client: &mut Client,
) -> Result<HashMap<(u64, u64), SaldoAlmoxarifado>, postgres::Error> {
    let rows = client.query(
        "SELECT produto_id, almoxarifado_id, fisico, reserva, garantia, quarentena FROM produtos_estoques",
        &[],
    )?;
    let mut mapa = HashMap::new();
    for r in rows {
        let key = (r.get::<_, i64>(0) as u64, r.get::<_, i64>(1) as u64);
        mapa.insert(
            key,
            SaldoAlmoxarifado {
                fisico: r.get(2),
                reserva: r.get(3),
                garantia: r.get(4),
                quarentena: r.get(5),
            },
        );
    }
    Ok(mapa)
}

/// Salva ou atualiza os 5 saldos gerais de produto (`PRODUTOS_CUSTOS`) no PostgreSQL.
pub fn salvar_saldo_geral_produto(
    client: &mut Client,
    produto_id: i64,
    s: &SaldoGeralProduto,
) -> Result<(), postgres::Error> {
    client.execute(
        "INSERT INTO produtos_custos (produto_id, fisico, reserva, garantia, quarentena, pedido_aberto) VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (produto_id) DO UPDATE SET fisico = EXCLUDED.fisico, reserva = EXCLUDED.reserva, garantia = EXCLUDED.garantia, quarentena = EXCLUDED.quarentena, pedido_aberto = EXCLUDED.pedido_aberto",
        &[
            &produto_id,
            &s.fisico,
            &s.reserva,
            &s.garantia,
            &s.quarentena,
            &s.pedido_aberto,
        ],
    )?;
    Ok(())
}

/// Lista os 5 saldos gerais por produto (`PRODUTOS_CUSTOS`).
pub fn listar_saldos_gerais_produto(
    client: &mut Client,
) -> Result<HashMap<u64, SaldoGeralProduto>, postgres::Error> {
    let rows = client.query(
        "SELECT produto_id, fisico, reserva, garantia, quarentena, pedido_aberto FROM produtos_custos",
        &[],
    )?;
    let mut mapa = HashMap::new();
    for r in rows {
        mapa.insert(
            r.get::<_, i64>(0) as u64,
            SaldoGeralProduto {
                fisico: r.get(1),
                reserva: r.get(2),
                garantia: r.get(3),
                quarentena: r.get(4),
                pedido_aberto: r.get(5),
            },
        );
    }
    Ok(mapa)
}

/// Insere um evento de histórico de pedido em `pedidos_historicos` e retorna o ID gerado.
pub fn inserir_historico_pedido(
    client: &mut Client,
    pedido_id: i64,
    evento: &str,
    operador: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO pedidos_historicos (pedido_id, evento, operador) VALUES ($1, $2, $3) RETURNING id",
        &[&pedido_id, &evento, &operador],
    )?;
    Ok(row.get(0))
}

/// Lista históricos de pedidos agrupados por `pedido_id`.
pub fn listar_historicos_pedidos(
    client: &mut Client,
) -> Result<HashMap<u64, Vec<HistoricoPedido>>, postgres::Error> {
    let rows = client.query(
        "SELECT pedido_id, evento, operador FROM pedidos_historicos ORDER BY id",
        &[],
    )?;
    let mut mapa: HashMap<u64, Vec<HistoricoPedido>> = HashMap::new();
    for r in rows {
        let pid = r.get::<_, i64>(0) as u64;
        mapa.entry(pid).or_default().push(HistoricoPedido {
            evento: r.get(1),
            operador: r.get(2),
        });
    }
    Ok(mapa)
}

/// Insere um conhecimento de transporte em `manifestos_conhecimentos` e retorna o ID gerado.
pub fn inserir_conhecimento_manifesto(
    client: &mut Client,
    manifesto_id: i64,
    cte: &ConhecimentoTransporte,
) -> Result<i64, postgres::Error> {
    let numero = cte.numero as i64;
    let pedido_id = cte.pedido_id as i64;
    let destinatario_id = cte.destinatario_id as i64;
    let row = client.query_one(
        "INSERT INTO manifestos_conhecimentos (manifesto_id, numero, pedido_id, destinatario_id, valor_frete, peso_kg) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
        &[
            &manifesto_id,
            &numero,
            &pedido_id,
            &destinatario_id,
            &cte.valor_frete,
            &cte.peso_kg,
        ],
    )?;
    Ok(row.get(0))
}

/// Lista conhecimentos de transporte agrupados por `manifesto_id`.
pub fn listar_conhecimentos_manifestos(
    client: &mut Client,
) -> Result<HashMap<u64, Vec<ConhecimentoTransporte>>, postgres::Error> {
    let rows = client.query(
        "SELECT manifesto_id, numero, pedido_id, destinatario_id, valor_frete, peso_kg FROM manifestos_conhecimentos ORDER BY id",
        &[],
    )?;
    let mut mapa: HashMap<u64, Vec<ConhecimentoTransporte>> = HashMap::new();
    for r in rows {
        let mid = r.get::<_, i64>(0) as u64;
        mapa.entry(mid).or_default().push(ConhecimentoTransporte {
            numero: r.get::<_, i64>(1) as u64,
            pedido_id: r.get::<_, i64>(2) as u64,
            destinatario_id: r.get::<_, i64>(3) as u64,
            valor_frete: r.get(4),
            peso_kg: r.get(5),
        });
    }
    Ok(mapa)
}

/// Insere uma interação CRM em `oportunidades_crm_interacoes` e retorna o ID gerado.
pub fn inserir_interacao_crm(
    client: &mut Client,
    oportunidade_id: i64,
    operador: &str,
    resumo: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO oportunidades_crm_interacoes (oportunidade_id, operador, resumo) VALUES ($1, $2, $3) RETURNING id",
        &[&oportunidade_id, &operador, &resumo],
    )?;
    Ok(row.get(0))
}

/// Lista interações CRM agrupadas por `oportunidade_id`.
pub fn listar_interacoes_crm(
    client: &mut Client,
) -> Result<HashMap<u64, Vec<InteracaoCrm>>, postgres::Error> {
    let rows = client.query(
        "SELECT oportunidade_id, operador, resumo FROM oportunidades_crm_interacoes ORDER BY id",
        &[],
    )?;
    let mut mapa: HashMap<u64, Vec<InteracaoCrm>> = HashMap::new();
    for r in rows {
        let oid = r.get::<_, i64>(0) as u64;
        mapa.entry(oid).or_default().push(InteracaoCrm {
            operador: r.get(1),
            resumo: r.get(2),
        });
    }
    Ok(mapa)
}

/// Insere um item de venda PDV em `vendas_pdv_itens` e retorna o ID gerado.
pub fn inserir_item_venda_pdv(
    client: &mut Client,
    venda_id: i64,
    item: &ItemPdv,
) -> Result<i64, postgres::Error> {
    let produto_id = item.produto_id as i64;
    let row = client.query_one(
        "INSERT INTO vendas_pdv_itens (venda_id, produto_id, descricao, quantidade, preco_unitario) VALUES ($1, $2, $3, $4, $5) RETURNING id",
        &[
            &venda_id,
            &produto_id,
            &item.descricao,
            &item.quantidade,
            &item.preco_unitario,
        ],
    )?;
    Ok(row.get(0))
}

/// Lista itens de vendas PDV agrupados por `venda_id`.
pub fn listar_itens_vendas_pdv(
    client: &mut Client,
) -> Result<HashMap<u64, Vec<ItemPdv>>, postgres::Error> {
    let rows = client.query(
        "SELECT venda_id, produto_id, descricao, quantidade, preco_unitario FROM vendas_pdv_itens ORDER BY id",
        &[],
    )?;
    let mut mapa: HashMap<u64, Vec<ItemPdv>> = HashMap::new();
    for r in rows {
        let vid = r.get::<_, i64>(0) as u64;
        mapa.entry(vid).or_default().push(ItemPdv {
            produto_id: r.get::<_, i64>(1) as u64,
            descricao: r.get(2),
            quantidade: r.get(3),
            preco_unitario: r.get(4),
        });
    }
    Ok(mapa)
}

/// Insere um lançamento financeiro (`CONTAS_LANCAMENTOS` / `SysBcCx`) no PostgreSQL e retorna o ID gerado.
pub fn inserir_lancamento_conta(
    client: &mut Client,
    l: &LancamentoConta,
) -> Result<i64, postgres::Error> {
    let empresa_id = l.empresa_id as i64;
    let conta_id = l.conta_id as i64;
    let pedido_id = l.pedido_id.map(|p| p as i64);
    let os_id = l.os_id.map(|o| o as i64);
    let tipo_str = l.tipo.as_str();
    let nat_str = l.natureza.as_str();
    let row = client.query_one(
        "INSERT INTO contas_lancamentos (empresa_id, conta_id, pedido_id, os_id, tipo, natureza, valor, historico) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
        &[
            &empresa_id,
            &conta_id,
            &pedido_id,
            &os_id,
            &tipo_str,
            &nat_str,
            &l.valor,
            &l.historico,
        ],
    )?;
    Ok(row.get(0))
}

/// Remove previsões financeiras (`atPrevision`) vinculadas a um pedido antes de recriar ou liquidar.
pub fn remover_previsoes_pedido(
    client: &mut Client,
    pedido_id: i64,
) -> Result<(), postgres::Error> {
    client.execute(
        "DELETE FROM contas_lancamentos WHERE pedido_id = $1 AND tipo = 'Previsao'",
        &[&pedido_id],
    )?;
    Ok(())
}

/// Remove previsões financeiras (`STP_INSERT_PREVISION_FROM_OS` — RN-34) vinculadas a uma OS.
pub fn remover_previsoes_os(
    client: &mut Client,
    os_id: i64,
) -> Result<(), postgres::Error> {
    client.execute(
        "DELETE FROM contas_lancamentos WHERE os_id = $1 AND tipo = 'Previsao'",
        &[&os_id],
    )?;
    Ok(())
}

/// Insere uma linha de histórico de mudança de status da OS (`OS_HISTORICOS` — RN-SRV-36).
pub fn inserir_historico_os(
    client: &mut Client,
    os_id: i64,
    descricao: &str,
    operador: &str,
) -> Result<i64, postgres::Error> {
    let row = client.query_one(
        "INSERT INTO os_historicos (os_id, descricao, operador) VALUES ($1, $2, $3) RETURNING id",
        &[&os_id, &descricao, &operador],
    )?;
    Ok(row.get(0))
}

/// Lista históricos de OS agrupados por `os_id`.
pub fn listar_historicos_os(
    client: &mut Client,
) -> Result<HashMap<u64, Vec<HistoricoOS>>, postgres::Error> {
    let rows = client.query(
        "SELECT os_id, descricao, operador FROM os_historicos ORDER BY id",
        &[],
    )?;
    let mut mapa: HashMap<u64, Vec<HistoricoOS>> = HashMap::new();
    for r in rows {
        let oid = r.get::<_, i64>(0) as u64;
        mapa.entry(oid).or_default().push(HistoricoOS {
            descricao: r.get(1),
            operador: r.get(2),
        });
    }
    Ok(mapa)
}

/// Lista todos os lançamentos financeiros (`CONTAS_LANCAMENTOS`) ordenados por ID.
pub fn listar_lancamentos_conta(
    client: &mut Client,
) -> Result<Vec<LancamentoConta>, postgres::Error> {
    let rows = client.query(
        "SELECT id, empresa_id, conta_id, pedido_id, os_id, tipo, natureza, valor, historico FROM contas_lancamentos ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| {
            let tipo_str: String = r.get(5);
            let nat_str: String = r.get(6);
            LancamentoConta {
                id: r.get::<_, i64>(0) as u64,
                empresa_id: r.get::<_, i64>(1) as u64,
                conta_id: r.get::<_, i64>(2) as u64,
                pedido_id: r.get::<_, Option<i64>>(3).map(|p| p as u64),
                os_id: r.get::<_, Option<i64>>(4).map(|o| o as u64),
                tipo: TipoLancamento::from_str_db(&tipo_str),
                natureza: NaturezaLancamento::from_str_db(&nat_str),
                valor: r.get(7),
                historico: r.get(8),
            }
        })
        .collect())
}

/// Atualiza o tipo de um pedido comercial no PostgreSQL (ex.: promoção `Orcamento` -> `Venda`, RN-50).
pub fn atualizar_tipo_pedido(
    client: &mut Client,
    pedido_id: i64,
    tipo: &str,
) -> Result<(), postgres::Error> {
    client.execute(
        "UPDATE pedidos SET tipo = $1 WHERE id = $2",
        &[&tipo, &pedido_id],
    )?;
    Ok(())
}

/// Insere uma transferência amarrada entre contas (`CONTAS_LANCAMENTOS_TRF` — RN-53) e retorna o ID gerado.
pub fn inserir_transferencia_contas(
    client: &mut Client,
    t: &TransferenciaContas,
) -> Result<i64, postgres::Error> {
    let empresa_id = t.empresa_id as i64;
    let conta_origem_id = t.conta_origem_id as i64;
    let conta_destino_id = t.conta_destino_id as i64;
    let lancamento_debito_id = t.lancamento_debito_id as i64;
    let lancamento_credito_id = t.lancamento_credito_id as i64;
    let row = client.query_one(
        "INSERT INTO contas_lancamentos_trf (empresa_id, conta_origem_id, conta_destino_id, lancamento_debito_id, lancamento_credito_id, valor, historico) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
        &[
            &empresa_id,
            &conta_origem_id,
            &conta_destino_id,
            &lancamento_debito_id,
            &lancamento_credito_id,
            &t.valor,
            &t.historico,
        ],
    )?;
    Ok(row.get(0))
}

/// Lista todas as transferências amarradas entre contas (`CONTAS_LANCAMENTOS_TRF`) ordenadas por ID.
pub fn listar_transferencias_contas(
    client: &mut Client,
) -> Result<Vec<TransferenciaContas>, postgres::Error> {
    let rows = client.query(
        "SELECT id, empresa_id, conta_origem_id, conta_destino_id, lancamento_debito_id, lancamento_credito_id, valor, historico FROM contas_lancamentos_trf ORDER BY id",
        &[],
    )?;
    Ok(rows
        .into_iter()
        .map(|r| TransferenciaContas {
            id: r.get::<_, i64>(0) as u64,
            empresa_id: r.get::<_, i64>(1) as u64,
            conta_origem_id: r.get::<_, i64>(2) as u64,
            conta_destino_id: r.get::<_, i64>(3) as u64,
            lancamento_debito_id: r.get::<_, i64>(4) as u64,
            lancamento_credito_id: r.get::<_, i64>(5) as u64,
            valor: r.get(6),
            historico: r.get(7),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_sql_contem_tabelas_principais() {
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS operadores"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS acessos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS empresas"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS cadastros"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS cadastros_papeis"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS produtos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS produtos_estoques"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS produtos_custos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS pedidos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS pedidos_itens"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS pedidos_parcelas"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS pedidos_historicos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS duplicatas"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS contas_lancamentos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS contas_lancamentos_trf"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS ordens_servico_insumos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS os_historicos"));
        assert!(!SCHEMA_SQL.contains("REFERENCES operadores(login) ON DELETE CASCADE"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS manifestos_conhecimentos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS oportunidades_crm_interacoes"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS vendas_pdv_itens"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS acabamentos"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS cotacoes_compra"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS ordens_producao"));
        assert!(SCHEMA_SQL.contains("CREATE TABLE IF NOT EXISTS eventos"));
    }
}
