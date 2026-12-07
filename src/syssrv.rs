//! Módulo `SysSrv` migrado do DelphiProcessaERP:
//! Ordens de Serviço (`ORDENS_SERVICOS` / `TServiceOrder`) e Insumos (`INSUMOS` / `TInsumo`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusOrdemServico {
    Aberta,
    EmExecucao,
    Concluida,
    Faturada,
    Cancelada,
}

impl StatusOrdemServico {
    pub fn as_str(&self) -> &'static str {
        match self {
            StatusOrdemServico::Aberta => "Aberta",
            StatusOrdemServico::EmExecucao => "EmExecucao",
            StatusOrdemServico::Concluida => "Concluida",
            StatusOrdemServico::Faturada => "Faturada",
            StatusOrdemServico::Cancelada => "Cancelada",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "EmExecucao" => StatusOrdemServico::EmExecucao,
            "Concluida" => StatusOrdemServico::Concluida,
            "Faturada" => StatusOrdemServico::Faturada,
            "Cancelada" => StatusOrdemServico::Cancelada,
            _ => StatusOrdemServico::Aberta,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoInsumo {
    Material,
    MaoDeObra,
    Servico,
}

impl TipoInsumo {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoInsumo::Material => "Material",
            TipoInsumo::MaoDeObra => "MaoDeObra",
            TipoInsumo::Servico => "Servico",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Material" => TipoInsumo::Material,
            "MaoDeObra" => TipoInsumo::MaoDeObra,
            _ => TipoInsumo::Servico,
        }
    }
}

/// Insumo consumido por um item de OS (`INSUMOS` / `TInsumo`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsumoOS {
    pub descricao: String,
    pub tipo: TipoInsumo,
    pub quantidade: f64,
    pub custo_unitario: f64,
}

impl InsumoOS {
    pub fn total(&self) -> f64 {
        self.quantidade * self.custo_unitario
    }
}

/// Ordem de Serviço (`ORDENS_SERVICOS` / `TServiceOrder`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrdemServico {
    pub id: u64,
    pub empresa_id: u64,
    pub cadastro_id: u64,
    pub descricao_problema: String,
    #[serde(default)]
    pub data_inicio: String, // DTA_INI
    #[serde(default)]
    pub data_fim: String, // DTA_FIN
    #[serde(default)]
    pub prazos: String, // LST_PRZ
    pub status: StatusOrdemServico,
    pub insumos: Vec<InsumoOS>,
    pub historico_status: Vec<StatusOrdemServico>,
}

impl OrdemServico {
    pub fn custo_total(&self) -> f64 {
        self.insumos.iter().map(|i| i.total()).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SysSrvError {
    OsNaoEncontrada,
    TransicaoInvalida,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SysSrvService {
    next_id: u64,
    pub ordens: HashMap<u64, OrdemServico>,
}

impl SysSrvService {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Default::default()
        }
    }

    pub fn abrir_os(
        &mut self,
        empresa_id: u64,
        cadastro_id: u64,
        descricao_problema: &str,
    ) -> OrdemServico {
        if self.next_id == 0 {
            self.next_id = 1;
        }
        let id = self.next_id;
        self.next_id += 1;
        let os = OrdemServico {
            id,
            empresa_id,
            cadastro_id,
            descricao_problema: descricao_problema.to_string(),
            data_inicio: String::new(),
            data_fim: String::new(),
            prazos: String::new(),
            status: StatusOrdemServico::Aberta,
            insumos: Vec::new(),
            historico_status: vec![StatusOrdemServico::Aberta],
        };
        self.ordens.insert(id, os.clone());
        os
    }

    pub fn adicionar_insumo(&mut self, os_id: u64, insumo: InsumoOS) -> Result<(), SysSrvError> {
        let os = self.ordens.get_mut(&os_id).ok_or(SysSrvError::OsNaoEncontrada)?;
        os.insumos.push(insumo);
        Ok(())
    }

    pub fn avancar_status(&mut self, os_id: u64, novo: StatusOrdemServico) -> Result<(), SysSrvError> {
        let os = self.ordens.get_mut(&os_id).ok_or(SysSrvError::OsNaoEncontrada)?;
        let valido = matches!(
            (os.status, novo),
            (StatusOrdemServico::Aberta, StatusOrdemServico::EmExecucao)
                | (StatusOrdemServico::EmExecucao, StatusOrdemServico::Concluida)
                | (StatusOrdemServico::Concluida, StatusOrdemServico::Faturada)
                | (_, StatusOrdemServico::Cancelada)
        );
        if !valido {
            return Err(SysSrvError::TransicaoInvalida);
        }
        os.status = novo;
        os.historico_status.push(novo);
        Ok(())
    }

    pub fn sincronizar_ids(&mut self) {
        if let Some(&max_id) = self.ordens.keys().max() {
            self.next_id = self.next_id.max(max_id + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ciclo_ordem_servico_com_insumos() {
        let mut srv = SysSrvService::new();
        let os = srv.abrir_os(1, 20, "Manutenção preventiva");
        srv.adicionar_insumo(
            os.id,
            InsumoOS {
                descricao: "Hora técnica".into(),
                tipo: TipoInsumo::MaoDeObra,
                quantidade: 2.0,
                custo_unitario: 120.0,
            },
        )
        .unwrap();
        srv.avancar_status(os.id, StatusOrdemServico::EmExecucao).unwrap();
        srv.avancar_status(os.id, StatusOrdemServico::Concluida).unwrap();

        let salva = srv.ordens.get(&os.id).unwrap();
        assert_eq!(salva.custo_total(), 240.0);
        assert_eq!(salva.status, StatusOrdemServico::Concluida);
        assert_eq!(salva.historico_status.len(), 3);
    }

    #[test]
    fn converte_tipo_insumo_para_banco() {
        for tipo in [TipoInsumo::Material, TipoInsumo::MaoDeObra, TipoInsumo::Servico] {
            assert_eq!(TipoInsumo::from_str_db(tipo.as_str()), tipo);
        }
        assert_eq!(TipoInsumo::from_str_db("Outro"), TipoInsumo::Servico);
    }
}
