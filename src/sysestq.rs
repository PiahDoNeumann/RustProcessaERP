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

/// Matriz de flags de um tipo de movimentação (`TIPO_MOVIM_ESTQ`).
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
    pub almoxarifados: HashMap<u64, Almoxarifado>,
    /// Chave: (produto_id, almoxarifado_id)
    pub saldos_almox: HashMap<(u64, u64), SaldoAlmoxarifado>,
    /// Chave: produto_id
    pub saldos_gerais: HashMap<u64, SaldoGeralProduto>,
}

impl SysEstqService {
    pub fn new() -> Self {
        Self {
            next_almox_id: 1,
            ..Default::default()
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
}
