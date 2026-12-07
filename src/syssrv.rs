//! Módulo `SysSrv` migrado do DelphiProcessaERP:
//! Ordens de Serviço (`ORDENS_SERVICOS` / `TServiceOrder`) e Insumos (`INSUMOS` / `TInsumo`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusOrdemServico {
    Aberta,
    Aprovada,
    EmExecucao,
    Concluida,
    Faturada,
    Cancelada,
}

impl StatusOrdemServico {
    pub fn as_str(&self) -> &'static str {
        match self {
            StatusOrdemServico::Aberta => "Aberta",
            StatusOrdemServico::Aprovada => "Aprovada",
            StatusOrdemServico::EmExecucao => "EmExecucao",
            StatusOrdemServico::Concluida => "Concluida",
            StatusOrdemServico::Faturada => "Faturada",
            StatusOrdemServico::Cancelada => "Cancelada",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Aprovada" => StatusOrdemServico::Aprovada,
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

/// Linha de histórico auditado de mudança de status da OS (`OS_HISTORICOS` — RN-SRV-36).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoricoOS {
    pub descricao: String,
    pub operador: String,
}

/// Calcula quantidade dimensional (`ALT × LARG × COMP`), normalizando dimensões <= 0 para 1.0 (RN-SRV-11 / RN-SRV-12).
pub fn calcular_quantidade_dimensional(altura: f64, largura: f64, comprimento: f64) -> f64 {
    let a = if altura <= 0.0 { 1.0 } else { altura };
    let l = if largura <= 0.0 { 1.0 } else { largura };
    let c = if comprimento <= 0.0 { 1.0 } else { comprimento };
    a * l * c
}

fn parse_data_chave(s: &str) -> Option<(i32, u32, u32)> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    if let Some((d, resto)) = t.split_once('/') {
        let (m, a) = resto.split_once('/')?;
        let dia: u32 = d.parse().ok()?;
        let mes: u32 = m.parse().ok()?;
        let ano: i32 = a.parse().ok()?;
        if (1..=12).contains(&mes) && (1..=31).contains(&dia) {
            return Some((ano, mes, dia));
        }
        return None;
    }
    if let Some((a, resto)) = t.split_once('-') {
        let (m, d) = resto.split_once('-')?;
        let ano: i32 = a.parse().ok()?;
        let mes: u32 = m.parse().ok()?;
        let dia: u32 = d.parse().ok()?;
        if (1..=12).contains(&mes) && (1..=31).contains(&dia) {
            return Some((ano, mes, dia));
        }
    }
    None
}

/// Valida encadeamento de datas da OS (`DTA_FIN >= DTA_INI` — RN-57).
pub fn validar_datas_os(data_inicio: &str, data_fim: &str) -> Result<(), SysSrvError> {
    let ini_trim = data_inicio.trim();
    let fim_trim = data_fim.trim();
    let ini = if ini_trim.is_empty() {
        None
    } else {
        Some(parse_data_chave(ini_trim).ok_or(SysSrvError::DatasEncadeadasInvalidas)?)
    };
    let fim = if fim_trim.is_empty() {
        None
    } else {
        Some(parse_data_chave(fim_trim).ok_or(SysSrvError::DatasEncadeadasInvalidas)?)
    };
    if let (Some(i), Some(f)) = (ini, fim) {
        if f < i {
            return Err(SysSrvError::DatasEncadeadasInvalidas);
        }
    }
    Ok(())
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
    #[serde(default)]
    pub aprovada: bool, // DTA_APR preenchida (RN-55)
    pub status: StatusOrdemServico,
    pub insumos: Vec<InsumoOS>,
    pub historico_status: Vec<StatusOrdemServico>,
    #[serde(default)]
    pub historicos: Vec<HistoricoOS>,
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
    ExigeAprovacaoPrevia,
    OsJaFaturada,
    DatasEncadeadasInvalidas,
    SemItensOuTotalZero,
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
            aprovada: false,
            status: StatusOrdemServico::Aberta,
            insumos: Vec::new(),
            historico_status: vec![StatusOrdemServico::Aberta],
            historicos: Vec::new(),
        };
        self.ordens.insert(id, os.clone());
        os
    }

    pub fn adicionar_insumo(&mut self, os_id: u64, insumo: InsumoOS) -> Result<(), SysSrvError> {
        let os = self.ordens.get_mut(&os_id).ok_or(SysSrvError::OsNaoEncontrada)?;
        if matches!(
            os.status,
            StatusOrdemServico::Faturada | StatusOrdemServico::Cancelada
        ) {
            return Err(SysSrvError::TransicaoInvalida);
        }
        os.insumos.push(insumo);
        Ok(())
    }

    pub fn avancar_status(&mut self, os_id: u64, novo: StatusOrdemServico) -> Result<(), SysSrvError> {
        self.avancar_status_com_operador(os_id, novo, "sistema")
    }

    pub fn avancar_status_com_operador(
        &mut self,
        os_id: u64,
        novo: StatusOrdemServico,
        operador: &str,
    ) -> Result<(), SysSrvError> {
        let os = self.ordens.get_mut(&os_id).ok_or(SysSrvError::OsNaoEncontrada)?;

        // RN-56: OS faturada não pode ser cancelada nem re-aprovada
        if os.status == StatusOrdemServico::Faturada
            && matches!(novo, StatusOrdemServico::Cancelada | StatusOrdemServico::Aprovada)
        {
            return Err(SysSrvError::OsJaFaturada);
        }
        if matches!(
            os.status,
            StatusOrdemServico::Faturada | StatusOrdemServico::Cancelada
        ) {
            return Err(SysSrvError::TransicaoInvalida);
        }

        // RN-57 & RN-58: Aprovar, concluir ou faturar exige datas encadeadas válidas e itens com total > 0
        if matches!(
            novo,
            StatusOrdemServico::Aprovada
                | StatusOrdemServico::Concluida
                | StatusOrdemServico::Faturada
        ) {
            validar_datas_os(&os.data_inicio, &os.data_fim)?;
            if os.insumos.is_empty() || os.custo_total() <= 0.0 {
                return Err(SysSrvError::SemItensOuTotalZero);
            }
        }

        // RN-55: Concluir exige aprovação prévia (corrigindo o BUG-03 do Delphi)
        if novo == StatusOrdemServico::Concluida && !os.aprovada {
            return Err(SysSrvError::ExigeAprovacaoPrevia);
        }

        let valido = matches!(
            (os.status, novo),
            (StatusOrdemServico::Aberta, StatusOrdemServico::Aprovada)
                | (StatusOrdemServico::Aberta, StatusOrdemServico::EmExecucao)
                | (StatusOrdemServico::EmExecucao, StatusOrdemServico::Aprovada)
                | (StatusOrdemServico::Aprovada, StatusOrdemServico::EmExecucao)
                | (StatusOrdemServico::Aprovada, StatusOrdemServico::Concluida)
                | (StatusOrdemServico::EmExecucao, StatusOrdemServico::Concluida)
                | (StatusOrdemServico::Concluida, StatusOrdemServico::Faturada)
                | (_, StatusOrdemServico::Cancelada)
        );
        if !valido {
            return Err(SysSrvError::TransicaoInvalida);
        }

        let anterior = os.status;
        if novo == StatusOrdemServico::Aprovada {
            os.aprovada = true;
        }
        os.status = novo;
        os.historico_status.push(novo);
        os.historicos.push(HistoricoOS {
            descricao: format!("de {} para {}", anterior.as_str(), novo.as_str()),
            operador: operador.to_string(),
        });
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
        // RN-55: tentar concluir sem aprovação prévia deve falhar
        srv.avancar_status_com_operador(os.id, StatusOrdemServico::EmExecucao, "admin")
            .unwrap();
        assert_eq!(
            srv.avancar_status_com_operador(os.id, StatusOrdemServico::Concluida, "admin"),
            Err(SysSrvError::ExigeAprovacaoPrevia)
        );

        // Após aprovar (corrigindo BUG-03 do Delphi), permite concluir e faturar
        srv.avancar_status_com_operador(os.id, StatusOrdemServico::Aprovada, "admin")
            .unwrap();
        srv.avancar_status_com_operador(os.id, StatusOrdemServico::Concluida, "admin")
            .unwrap();
        srv.avancar_status_com_operador(os.id, StatusOrdemServico::Faturada, "admin")
            .unwrap();

        // RN-56: OS faturada bloqueia cancelamento e nova aprovação
        assert_eq!(
            srv.avancar_status_com_operador(os.id, StatusOrdemServico::Cancelada, "admin"),
            Err(SysSrvError::OsJaFaturada)
        );

        let salva = srv.ordens.get(&os.id).unwrap();
        assert_eq!(salva.custo_total(), 240.0);
        assert!(salva.aprovada);
        assert_eq!(salva.status, StatusOrdemServico::Faturada);
        assert_eq!(salva.historicos.last().unwrap().descricao, "de Concluida para Faturada");
    }

    #[test]
    fn valida_rn57_datas_rn58_itens_e_quantidade_dimensional() {
        assert_eq!(calcular_quantidade_dimensional(2.0, 3.0, 4.0), 24.0);
        assert_eq!(calcular_quantidade_dimensional(0.0, 3.5, -1.0), 3.5);

        assert!(validar_datas_os("10/08/2026", "15/08/2026").is_ok());
        assert_eq!(
            validar_datas_os("20/08/2026", "15/08/2026"),
            Err(SysSrvError::DatasEncadeadasInvalidas)
        );

        let mut srv = SysSrvService::new();
        let os = srv.abrir_os(1, 10, "Serviço sem itens");
        assert_eq!(
            srv.avancar_status(os.id, StatusOrdemServico::Aprovada),
            Err(SysSrvError::SemItensOuTotalZero)
        );
    }

    #[test]
    fn converte_tipo_insumo_para_banco() {
        for tipo in [TipoInsumo::Material, TipoInsumo::MaoDeObra, TipoInsumo::Servico] {
            assert_eq!(TipoInsumo::from_str_db(tipo.as_str()), tipo);
        }
        assert_eq!(TipoInsumo::from_str_db("Outro"), TipoInsumo::Servico);
    }
}
