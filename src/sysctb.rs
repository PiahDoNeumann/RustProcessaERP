//! Módulo `SysCtb` migrado do DelphiProcessaERP:
//! Classificação de documentos (`CLASSIFICACAO_DOCUMENTOS`), árvore de saldos
//! (`CLASSIFICACAO_SALDOS`) e Cenários Financeiros (`FINANCEIRO_CENARIOS`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Nó da árvore de classificação / centro de resultado (`CLASSIFICACAO_SALDOS`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassificacaoConta {
    pub id: u64,
    pub empresa_id: u64,
    pub pai_id: Option<u64>,
    pub codigo: String,
    pub descricao: String,
    pub saldo: f64,
}

/// Cenário financeiro (`FINANCEIRO_CENARIOS` — um único cenário base por empresa).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CenarioFinanceiro {
    pub id: u64,
    pub empresa_id: u64,
    pub nome: String,
    pub base: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SysCtbError {
    ContaNaoEncontrada,
    CenarioBaseJaExiste,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SysCtbService {
    next_conta_id: u64,
    next_cenario_id: u64,
    pub contas: HashMap<u64, ClassificacaoConta>,
    pub cenarios: HashMap<u64, CenarioFinanceiro>,
}

impl SysCtbService {
    pub fn new() -> Self {
        Self {
            next_conta_id: 1,
            next_cenario_id: 1,
            ..Default::default()
        }
    }

    pub fn criar_conta(
        &mut self,
        empresa_id: u64,
        pai_id: Option<u64>,
        codigo: &str,
        descricao: &str,
    ) -> ClassificacaoConta {
        if self.next_conta_id == 0 {
            self.next_conta_id = 1;
        }
        let id = self.next_conta_id;
        self.next_conta_id += 1;
        let conta = ClassificacaoConta {
            id,
            empresa_id,
            pai_id,
            codigo: codigo.to_string(),
            descricao: descricao.to_string(),
            saldo: 0.0,
        };
        self.contas.insert(id, conta.clone());
        conta
    }

    /// Propaga o valor lançado por toda a árvore de classificação até a raiz.
    pub fn propagar_saldo(&mut self, conta_id: u64, valor: f64) -> Result<(), SysCtbError> {
        if !self.contas.contains_key(&conta_id) {
            return Err(SysCtbError::ContaNaoEncontrada);
        }
        let mut atual = Some(conta_id);
        while let Some(id) = atual {
            if let Some(conta) = self.contas.get_mut(&id) {
                conta.saldo += valor;
                atual = conta.pai_id;
            } else {
                break;
            }
        }
        Ok(())
    }

    pub fn criar_cenario(
        &mut self,
        empresa_id: u64,
        nome: &str,
        base: bool,
    ) -> Result<CenarioFinanceiro, SysCtbError> {
        if base
            && self
                .cenarios
                .values()
                .any(|c| c.empresa_id == empresa_id && c.base)
        {
            return Err(SysCtbError::CenarioBaseJaExiste);
        }
        if self.next_cenario_id == 0 {
            self.next_cenario_id = 1;
        }
        let id = self.next_cenario_id;
        self.next_cenario_id += 1;
        let cenario = CenarioFinanceiro {
            id,
            empresa_id,
            nome: nome.to_string(),
            base,
        };
        self.cenarios.insert(id, cenario.clone());
        Ok(cenario)
    }

    pub fn sincronizar_ids(&mut self) {
        if let Some(&max_conta) = self.contas.keys().max() {
            self.next_conta_id = self.next_conta_id.max(max_conta + 1);
        }
        if let Some(&max_cen) = self.cenarios.keys().max() {
            self.next_cenario_id = self.next_cenario_id.max(max_cen + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn propaga_saldo_na_arvore_e_garante_cenario_base_unico() {
        let mut ctb = SysCtbService::new();
        let raiz = ctb.criar_conta(1, None, "1", "Receitas");
        let filha = ctb.criar_conta(1, Some(raiz.id), "1.1", "Vendas");

        ctb.propagar_saldo(filha.id, 500.0).unwrap();
        assert_eq!(ctb.contas.get(&filha.id).unwrap().saldo, 500.0);
        assert_eq!(ctb.contas.get(&raiz.id).unwrap().saldo, 500.0);

        ctb.criar_cenario(1, "Principal", true).unwrap();
        assert_eq!(
            ctb.criar_cenario(1, "Outro Base", true),
            Err(SysCtbError::CenarioBaseJaExiste)
        );
    }
}
