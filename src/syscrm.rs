//! Módulo `SysCrm` migrado do DelphiProcessaERP:
//! Oportunidades comerciais, funil de vendas e interações de atendimento.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EstagioFunil {
    Prospeccao,
    Proposta,
    Negociacao,
    Ganho,
    Perdido,
}

impl EstagioFunil {
    pub fn as_str(&self) -> &'static str {
        match self {
            EstagioFunil::Prospeccao => "Prospeccao",
            EstagioFunil::Proposta => "Proposta",
            EstagioFunil::Negociacao => "Negociacao",
            EstagioFunil::Ganho => "Ganho",
            EstagioFunil::Perdido => "Perdido",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Proposta" => EstagioFunil::Proposta,
            "Negociacao" => EstagioFunil::Negociacao,
            "Ganho" => EstagioFunil::Ganho,
            "Perdido" => EstagioFunil::Perdido,
            _ => EstagioFunil::Prospeccao,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteracaoCrm {
    pub operador: String,
    pub resumo: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OportunidadeCrm {
    pub id: u64,
    pub empresa_id: u64,
    pub cadastro_id: u64,
    pub titulo: String,
    pub valor_estimado: f64,
    pub estagio: EstagioFunil,
    pub interacoes: Vec<InteracaoCrm>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SysCrmError {
    OportunidadeNaoEncontrada,
    ValorInvalido,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SysCrmService {
    next_id: u64,
    pub oportunidades: HashMap<u64, OportunidadeCrm>,
}

impl SysCrmService {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Default::default()
        }
    }

    pub fn criar_oportunidade(
        &mut self,
        empresa_id: u64,
        cadastro_id: u64,
        titulo: &str,
        valor_estimado: f64,
    ) -> Result<OportunidadeCrm, SysCrmError> {
        if valor_estimado < 0.0 {
            return Err(SysCrmError::ValorInvalido);
        }
        if self.next_id == 0 {
            self.next_id = 1;
        }
        let id = self.next_id;
        self.next_id += 1;
        let op = OportunidadeCrm {
            id,
            empresa_id,
            cadastro_id,
            titulo: titulo.to_string(),
            valor_estimado,
            estagio: EstagioFunil::Prospeccao,
            interacoes: Vec::new(),
        };
        self.oportunidades.insert(id, op.clone());
        Ok(op)
    }

    pub fn registrar_interacao(
        &mut self,
        oportunidade_id: u64,
        operador: &str,
        resumo: &str,
    ) -> Result<(), SysCrmError> {
        let op = self
            .oportunidades
            .get_mut(&oportunidade_id)
            .ok_or(SysCrmError::OportunidadeNaoEncontrada)?;
        op.interacoes.push(InteracaoCrm {
            operador: operador.to_string(),
            resumo: resumo.to_string(),
        });
        Ok(())
    }

    pub fn mover_estagio(
        &mut self,
        oportunidade_id: u64,
        estagio: EstagioFunil,
    ) -> Result<(), SysCrmError> {
        let op = self
            .oportunidades
            .get_mut(&oportunidade_id)
            .ok_or(SysCrmError::OportunidadeNaoEncontrada)?;
        op.estagio = estagio;
        Ok(())
    }

    pub fn sincronizar_ids(&mut self) {
        if let Some(&max_id) = self.oportunidades.keys().max() {
            self.next_id = self.next_id.max(max_id + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gerencia_funil_e_interacoes_crm() {
        let mut crm = SysCrmService::new();
        let op = crm
            .criar_oportunidade(1, 10, "Implantação ERP", 15000.0)
            .unwrap();
        crm.registrar_interacao(op.id, "admin", "Reunião inicial realizada")
            .unwrap();
        crm.mover_estagio(op.id, EstagioFunil::Proposta).unwrap();

        let salva = crm.oportunidades.get(&op.id).unwrap();
        assert_eq!(salva.estagio, EstagioFunil::Proposta);
        assert_eq!(salva.interacoes.len(), 1);
    }
}
