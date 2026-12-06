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

impl TipoManifesto {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoManifesto::Rodoviario => "Rodoviario",
            TipoManifesto::Aereo => "Aereo",
            TipoManifesto::Fluvial => "Fluvial",
            TipoManifesto::Proprio => "Proprio",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Aereo" => TipoManifesto::Aereo,
            "Fluvial" => TipoManifesto::Fluvial,
            "Proprio" => TipoManifesto::Proprio,
            _ => TipoManifesto::Rodoviario,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusManifesto {
    Aberto,
    EmTransito,
    Entregue,
    Cancelado,
}

impl StatusManifesto {
    pub fn as_str(&self) -> &'static str {
        match self {
            StatusManifesto::Aberto => "Aberto",
            StatusManifesto::EmTransito => "EmTransito",
            StatusManifesto::Entregue => "Entregue",
            StatusManifesto::Cancelado => "Cancelado",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "EmTransito" => StatusManifesto::EmTransito,
            "Entregue" => StatusManifesto::Entregue,
            "Cancelado" => StatusManifesto::Cancelado,
            _ => StatusManifesto::Aberto,
        }
    }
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
    #[serde(default)]
    pub motorista: String,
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
        if self.next_id == 0 {
            self.next_id = 1;
        }
        let id = self.next_id;
        self.next_id += 1;
        let m = Manifesto {
            id,
            empresa_id,
            tipo,
            placa_veiculo: placa_veiculo.to_string(),
            motorista: String::new(),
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

    pub fn marcar_entregue(&mut self, manifesto_id: u64) -> Result<(), SysTransError> {
        let m = self
            .manifestos
            .get_mut(&manifesto_id)
            .ok_or(SysTransError::ManifestoNaoEncontrado)?;
        if m.status != StatusManifesto::EmTransito {
            return Err(SysTransError::TransicaoInvalida);
        }
        m.status = StatusManifesto::Entregue;
        Ok(())
    }

    pub fn cancelar(&mut self, manifesto_id: u64) -> Result<(), SysTransError> {
        let m = self
            .manifestos
            .get_mut(&manifesto_id)
            .ok_or(SysTransError::ManifestoNaoEncontrado)?;
        if !matches!(m.status, StatusManifesto::Aberto | StatusManifesto::EmTransito) {
            return Err(SysTransError::TransicaoInvalida);
        }
        m.status = StatusManifesto::Cancelado;
        Ok(())
    }

    pub fn sincronizar_ids(&mut self) {
        if let Some(&max_id) = self.manifestos.keys().max() {
            self.next_id = self.next_id.max(max_id + 1);
        }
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

    #[test]
    fn entrega_e_cancela_manifesto() {
        let mut trans = SysTransService::new();
        let m1 = trans.criar_manifesto(1, TipoManifesto::Rodoviario, "XYZ-9999");
        trans
            .adicionar_conhecimento(
                m1.id,
                ConhecimentoTransporte {
                    numero: 1,
                    pedido_id: 1,
                    destinatario_id: 1,
                    valor_frete: 100.0,
                    peso_kg: 10.0,
                },
            )
            .unwrap();
        assert_eq!(trans.marcar_entregue(m1.id), Err(SysTransError::TransicaoInvalida));
        trans.despachar(m1.id).unwrap();
        trans.marcar_entregue(m1.id).unwrap();
        assert_eq!(trans.manifestos.get(&m1.id).unwrap().status, StatusManifesto::Entregue);
        assert_eq!(trans.cancelar(m1.id), Err(SysTransError::TransicaoInvalida));

        let m2 = trans.criar_manifesto(1, TipoManifesto::Proprio, "AAA-0001");
        trans.cancelar(m2.id).unwrap();
        assert_eq!(trans.manifestos.get(&m2.id).unwrap().status, StatusManifesto::Cancelado);

        trans.sincronizar_ids();
        let m3 = trans.criar_manifesto(1, TipoManifesto::Aereo, "AER-123");
        assert_eq!(m3.id, m2.id + 1);
    }
}
