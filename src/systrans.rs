//! Módulo `SysTrans` migrado do DelphiProcessaERP:
//! Manifestos de transporte (`MANIFESTOS` / `TTypeManifest`) e conhecimentos.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoManifesto {
    Rodoviario,
    Aereo,
    Fluvial,
    Proprio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusManifesto {
    Aberto,
    EmTransito,
    Entregue,
    Cancelado,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConhecimentoTransporte {
    pub numero: u64,
    pub pedido_id: u64,
    pub destinatario_id: u64,
    pub valor_frete: f64,
    pub peso_kg: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifesto {
    pub id: u64,
    pub empresa_id: u64,
    pub tipo: TipoManifesto,
    pub placa_veiculo: String,
    pub status: StatusManifesto,
    pub conhecimentos: Vec<ConhecimentoTransporte>,
}

impl Manifesto {
    pub fn total_frete(&self) -> f64 {
        self.conhecimentos.iter().map(|c| c.valor_frete).sum()
    }

    pub fn peso_total_kg(&self) -> f64 {
        self.conhecimentos.iter().map(|c| c.peso_kg).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SysTransError {
    ManifestoNaoEncontrado,
    ManifestoVazio,
    TransicaoInvalida,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SysTransService {
    next_id: u64,
    pub manifestos: HashMap<u64, Manifesto>,
}

impl SysTransService {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Default::default()
        }
    }

    pub fn criar_manifesto(
        &mut self,
        empresa_id: u64,
        tipo: TipoManifesto,
        placa_veiculo: &str,
    ) -> Manifesto {
        let id = self.next_id;
        self.next_id += 1;
        let m = Manifesto {
            id,
            empresa_id,
            tipo,
            placa_veiculo: placa_veiculo.to_string(),
            status: StatusManifesto::Aberto,
            conhecimentos: Vec::new(),
        };
        self.manifestos.insert(id, m.clone());
        m
    }

    pub fn adicionar_conhecimento(
        &mut self,
        manifesto_id: u64,
        conhecimento: ConhecimentoTransporte,
    ) -> Result<(), SysTransError> {
        let m = self
            .manifestos
            .get_mut(&manifesto_id)
            .ok_or(SysTransError::ManifestoNaoEncontrado)?;
        if m.status != StatusManifesto::Aberto {
            return Err(SysTransError::TransicaoInvalida);
        }
        m.conhecimentos.push(conhecimento);
        Ok(())
    }

    pub fn despachar(&mut self, manifesto_id: u64) -> Result<(), SysTransError> {
        let m = self
            .manifestos
            .get_mut(&manifesto_id)
            .ok_or(SysTransError::ManifestoNaoEncontrado)?;
        if m.status != StatusManifesto::Aberto {
            return Err(SysTransError::TransicaoInvalida);
        }
        if m.conhecimentos.is_empty() {
            return Err(SysTransError::ManifestoVazio);
        }
        m.status = StatusManifesto::EmTransito;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cria_manifesto_adiciona_conhecimento_e_despacha() {
        let mut trans = SysTransService::new();
        let m = trans.criar_manifesto(1, TipoManifesto::Rodoviario, "ABC-1234");
        assert_eq!(trans.despachar(m.id), Err(SysTransError::ManifestoVazio));

        trans
            .adicionar_conhecimento(
                m.id,
                ConhecimentoTransporte {
                    numero: 1001,
                    pedido_id: 5,
                    destinatario_id: 12,
                    valor_frete: 180.0,
                    peso_kg: 45.5,
                },
            )
            .unwrap();
        trans.despachar(m.id).unwrap();

        let salvo = trans.manifestos.get(&m.id).unwrap();
        assert_eq!(salvo.status, StatusManifesto::EmTransito);
        assert_eq!(salvo.total_frete(), 180.0);
        assert_eq!(salvo.peso_total_kg(), 45.5);
    }
}
