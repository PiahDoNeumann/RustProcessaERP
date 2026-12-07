//! Módulo `SysEstq` migrado do DelphiProcessaERP:
//! Almoxarifados e os 5 saldos de produto (`PRODUTOS_ESTOQUES` e `PRODUTOS_CUSTOS`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Operação de movimentação (`FLAG_OPERACAO` / `TTypeOper`: 0=nenhuma, 1=soma, 2=subtrai).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoOperacaoEstoque {
    Nenhuma,
    Soma,
    Subtrai,
}

/// Matriz de flags de um tipo de movimentação (`TIPO_MOVIM_ESTQ` — RN-43).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TipoMovimentacaoEstoque {
    pub codigo: String,
    pub descricao: String,
    pub op_fisico: TipoOperacaoEstoque,
    pub op_reserva: TipoOperacaoEstoque,
    pub op_garantia: TipoOperacaoEstoque,
    pub op_quarentena: TipoOperacaoEstoque,
    pub op_pedido_aberto: TipoOperacaoEstoque,
}

impl TipoMovimentacaoEstoque {
    /// Catálogo padrão de matrizes de transição dos 5 saldos do legado Delphi (`TIPO_MOVIM_ESTQ` — RN-43).
    pub fn catalogo_padrao() -> Vec<Self> {
        use TipoOperacaoEstoque::{Nenhuma, Soma, Subtrai};
        vec![
            Self {
                codigo: "ENT".into(),
                descricao: "Entrada Física (+Físico)".into(),
                op_fisico: Soma,
                op_reserva: Nenhuma,
                op_garantia: Nenhuma,
                op_quarentena: Nenhuma,
                op_pedido_aberto: Nenhuma,
            },
            Self {
                codigo: "SAI".into(),
                descricao: "Saída Física (-Físico)".into(),
                op_fisico: Subtrai,
                op_reserva: Nenhuma,
                op_garantia: Nenhuma,
                op_quarentena: Nenhuma,
                op_pedido_aberto: Nenhuma,
            },
            Self {
                codigo: "RES".into(),
                descricao: "Reserva Comercial (-Físico / +Reserva)".into(),
                op_fisico: Subtrai,
                op_reserva: Soma,
                op_garantia: Nenhuma,
                op_quarentena: Nenhuma,
                op_pedido_aberto: Nenhuma,
            },
            Self {
                codigo: "LIB_RES".into(),
                descricao: "Liberação Reserva (+Físico / -Reserva)".into(),
                op_fisico: Soma,
                op_reserva: Subtrai,
                op_garantia: Nenhuma,
                op_quarentena: Nenhuma,
                op_pedido_aberto: Nenhuma,
            },
            Self {
                codigo: "QRN_ENT".into(),
                descricao: "Entrada Quarentena (+Quarentena)".into(),
                op_fisico: Nenhuma,
                op_reserva: Nenhuma,
                op_garantia: Nenhuma,
                op_quarentena: Soma,
                op_pedido_aberto: Nenhuma,
            },
            Self {
                codigo: "QRN_APR".into(),
                descricao: "Aprovação Quarentena (-Quarentena / +Físico)".into(),
                op_fisico: Soma,
                op_reserva: Nenhuma,
                op_garantia: Nenhuma,
                op_quarentena: Subtrai,
                op_pedido_aberto: Nenhuma,
            },
            Self {
                codigo: "GRT_REM".into(),
                descricao: "Remessa Garantia (-Físico / +Garantia)".into(),
                op_fisico: Subtrai,
                op_reserva: Nenhuma,
                op_garantia: Soma,
                op_quarentena: Nenhuma,
                op_pedido_aberto: Nenhuma,
            },
            Self {
                codigo: "CMP_PED".into(),
                descricao: "Pedido Compra Emitido (+Ped. Aberto)".into(),
                op_fisico: Nenhuma,
                op_reserva: Nenhuma,
                op_garantia: Nenhuma,
                op_quarentena: Nenhuma,
                op_pedido_aberto: Soma,
            },
            Self {
                codigo: "CMP_REC".into(),
                descricao: "Recebimento Compra (-Ped. Aberto / +Físico)".into(),
                op_fisico: Soma,
                op_reserva: Nenhuma,
                op_garantia: Nenhuma,
                op_quarentena: Nenhuma,
                op_pedido_aberto: Subtrai,
            },
        ]
    }
}

/// Produto (`PRODUTOS` do `SysEstq.sql`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProdutoEstq {
    pub id: u64,
    pub referencia: String,
    pub descricao: String,
    #[serde(default)]
    pub descricao_reduzida: String,
    #[serde(default)]
    pub unidade: String,
    #[serde(default)]
    pub permite_negativo: bool,
    #[serde(default)]
    pub fator_conversao: f64,
    pub ativo: bool,
}

/// Almoxarifado (`ALMOXARIFADOS`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Almoxarifado {
    pub id: u64,
    pub empresa_id: u64,
    pub nome: String,
    pub ativo: bool,
}

/// Saldos por produto e almoxarifado (`PRODUTOS_ESTOQUES`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SaldoAlmoxarifado {
    pub fisico: f64,      // QTD_ESTQ
    pub reserva: f64,     // QTD_RSRV
    pub garantia: f64,    // QTD_GRNT
    pub quarentena: f64,  // QTD_ESTQ_QR
}

/// Saldos gerais do produto (`PRODUTOS_CUSTOS`), incluindo pedido em aberto (`QTD_PEDF`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SaldoGeralProduto {
    pub fisico: f64,
    pub reserva: f64,
    pub garantia: f64,
    pub quarentena: f64,
    pub pedido_aberto: f64, // QTD_PEDF (apenas no nível geral)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SysEstqError {
    AlmoxarifadoNaoEncontrado,
    QuantidadeInvalida,
    SaldoInsuficiente(&'static str),
}

/// Serviço `SysEstq` em memória (serializável).
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SysEstqService {
    next_almox_id: u64,
    #[serde(default)]
    next_produto_id: u64,
    pub almoxarifados: HashMap<u64, Almoxarifado>,
    #[serde(default)]
    pub produtos: HashMap<u64, ProdutoEstq>,
    /// Chave: (produto_id, almoxarifado_id)
    pub saldos_almox: HashMap<(u64, u64), SaldoAlmoxarifado>,
    /// Chave: produto_id
    pub saldos_gerais: HashMap<u64, SaldoGeralProduto>,
}

impl SysEstqService {
    pub fn new() -> Self {
        Self {
            next_almox_id: 1,
            next_produto_id: 1,
            ..Default::default()
        }
    }

    pub fn criar_produto(
        &mut self,
        referencia: &str,
        descricao: &str,
        descricao_reduzida: &str,
        unidade: &str,
        permite_negativo: bool,
        fator_conversao: f64,
    ) -> ProdutoEstq {
        if self.next_produto_id == 0 {
            self.next_produto_id = 1;
        }
        let id = self.next_produto_id;
        self.next_produto_id += 1;
        let prod = ProdutoEstq {
            id,
            referencia: referencia.to_string(),
            descricao: descricao.to_string(),
            descricao_reduzida: descricao_reduzida.to_string(),
            unidade: if unidade.is_empty() {
                "UN".to_string()
            } else {
                unidade.to_string()
            },
            permite_negativo,
            fator_conversao: if fator_conversao <= 0.0 {
                1.0
            } else {
                fator_conversao
            },
            ativo: true,
        };
        self.produtos.insert(id, prod.clone());
        prod
    }

    pub fn sincronizar_ids(&mut self) {
        if let Some(&max_a) = self.almoxarifados.keys().max() {
            self.next_almox_id = self.next_almox_id.max(max_a + 1);
        }
        if let Some(&max_p) = self.produtos.keys().max() {
            self.next_produto_id = self.next_produto_id.max(max_p + 1);
        }
    }

    pub fn criar_almoxarifado(&mut self, empresa_id: u64, nome: &str) -> Almoxarifado {
        let id = self.next_almox_id;
        self.next_almox_id += 1;
        let almox = Almoxarifado {
            id,
            empresa_id,
            nome: nome.to_string(),
            ativo: true,
        };
        self.almoxarifados.insert(id, almox.clone());
        almox
    }

    fn aplicar_op(atual: f64, qtd: f64, op: TipoOperacaoEstoque, nome: &'static str) -> Result<f64, SysEstqError> {
        match op {
            TipoOperacaoEstoque::Nenhuma => Ok(atual),
            TipoOperacaoEstoque::Soma => Ok(atual + qtd),
            TipoOperacaoEstoque::Subtrai => {
                if atual < qtd {
                    Err(SysEstqError::SaldoInsuficiente(nome))
                } else {
                    Ok(atual - qtd)
                }
            }
        }
    }

    /// Aplica uma movimentação atômica nos 4 saldos do almoxarifado e nos 5 saldos gerais.
    pub fn movimentar(
        &mut self,
        produto_id: u64,
        almoxarifado_id: u64,
        quantidade: f64,
        tipo: &TipoMovimentacaoEstoque,
    ) -> Result<(), SysEstqError> {
        if quantidade <= 0.0 {
            return Err(SysEstqError::QuantidadeInvalida);
        }
        if !self.almoxarifados.contains_key(&almoxarifado_id) {
            return Err(SysEstqError::AlmoxarifadoNaoEncontrado);
        }

        let sa = self.saldos_almox.get(&(produto_id, almoxarifado_id)).cloned().unwrap_or_default();
        let sg = self.saldos_gerais.get(&produto_id).cloned().unwrap_or_default();

        // Valida e calcula tudo antes de gravar (atomicidade).
        let novo_sa = SaldoAlmoxarifado {
            fisico: Self::aplicar_op(sa.fisico, quantidade, tipo.op_fisico, "fisico")?,
            reserva: Self::aplicar_op(sa.reserva, quantidade, tipo.op_reserva, "reserva")?,
            garantia: Self::aplicar_op(sa.garantia, quantidade, tipo.op_garantia, "garantia")?,
            quarentena: Self::aplicar_op(sa.quarentena, quantidade, tipo.op_quarentena, "quarentena")?,
        };
        let novo_sg = SaldoGeralProduto {
            fisico: Self::aplicar_op(sg.fisico, quantidade, tipo.op_fisico, "fisico_geral")?,
            reserva: Self::aplicar_op(sg.reserva, quantidade, tipo.op_reserva, "reserva_geral")?,
            garantia: Self::aplicar_op(sg.garantia, quantidade, tipo.op_garantia, "garantia_geral")?,
            quarentena: Self::aplicar_op(sg.quarentena, quantidade, tipo.op_quarentena, "quarentena_geral")?,
            pedido_aberto: Self::aplicar_op(sg.pedido_aberto, quantidade, tipo.op_pedido_aberto, "pedido_aberto")?,
        };

        self.saldos_almox.insert((produto_id, almoxarifado_id), novo_sa);
        self.saldos_gerais.insert(produto_id, novo_sg);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn movimenta_cinco_saldos_atomicamente() {
        let mut estq = SysEstqService::new();
        let almox = estq.criar_almoxarifado(1, "Central");

        let entrada = TipoMovimentacaoEstoque {
            codigo: "ENT".into(),
            descricao: "Entrada".into(),
            op_fisico: TipoOperacaoEstoque::Soma,
            op_reserva: TipoOperacaoEstoque::Nenhuma,
            op_garantia: TipoOperacaoEstoque::Nenhuma,
            op_quarentena: TipoOperacaoEstoque::Nenhuma,
            op_pedido_aberto: TipoOperacaoEstoque::Nenhuma,
        };
        estq.movimentar(10, almox.id, 15.0, &entrada).unwrap();

        let reserva = TipoMovimentacaoEstoque {
            codigo: "RES".into(),
            descricao: "Reserva".into(),
            op_fisico: TipoOperacaoEstoque::Subtrai,
            op_reserva: TipoOperacaoEstoque::Soma,
            op_garantia: TipoOperacaoEstoque::Nenhuma,
            op_quarentena: TipoOperacaoEstoque::Nenhuma,
            op_pedido_aberto: TipoOperacaoEstoque::Nenhuma,
        };
        estq.movimentar(10, almox.id, 5.0, &reserva).unwrap();

        let saldo = estq.saldos_almox.get(&(10, almox.id)).unwrap();
        assert_eq!(saldo.fisico, 10.0);
        assert_eq!(saldo.reserva, 5.0);
    }

    #[test]
    fn cria_produto_com_campos_delphi() {
        let mut estq = SysEstqService::new();
        let prod = estq.criar_produto("01-001", "Parafuso Sextavado", "Paraf. Sext.", "UN", false, 1.0);
        assert_eq!(prod.id, 1);
        assert_eq!(prod.unidade, "UN");
        assert!(prod.ativo);
        estq.sincronizar_ids();
        let prod2 = estq.criar_produto("01-002", "Porca M8", "Porca M8", "", true, 0.0);
        assert_eq!(prod2.id, 2);
        assert_eq!(prod2.unidade, "UN");
        assert_eq!(prod2.fator_conversao, 1.0);
    }

    #[test]
    fn catalogo_padrao_rn43_cobre_todos_os_cinco_saldos() {
        let mut estq = SysEstqService::new();
        let almox = estq.criar_almoxarifado(1, "Geral");
        let cat = TipoMovimentacaoEstoque::catalogo_padrao();
        let cmp_ped = cat.iter().find(|t| t.codigo == "CMP_PED").unwrap();
        let cmp_rec = cat.iter().find(|t| t.codigo == "CMP_REC").unwrap();
        let qrn_ent = cat.iter().find(|t| t.codigo == "QRN_ENT").unwrap();
        let qrn_apr = cat.iter().find(|t| t.codigo == "QRN_APR").unwrap();

        estq.movimentar(5, almox.id, 20.0, cmp_ped).unwrap();
        assert_eq!(estq.saldos_gerais.get(&5).unwrap().pedido_aberto, 20.0);
        estq.movimentar(5, almox.id, 12.0, cmp_rec).unwrap();
        assert_eq!(estq.saldos_gerais.get(&5).unwrap().pedido_aberto, 8.0);
        assert_eq!(estq.saldos_almox.get(&(5, almox.id)).unwrap().fisico, 12.0);

        estq.movimentar(5, almox.id, 4.0, qrn_ent).unwrap();
        estq.movimentar(5, almox.id, 4.0, qrn_apr).unwrap();
        assert_eq!(estq.saldos_almox.get(&(5, almox.id)).unwrap().fisico, 16.0);
        assert_eq!(estq.saldos_almox.get(&(5, almox.id)).unwrap().quarentena, 0.0);
    }
}
