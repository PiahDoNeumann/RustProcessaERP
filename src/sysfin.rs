//! Módulo `SysFat` + `SysBcCx` migrado do DelphiProcessaERP:
//! Duplicatas (`DUPLICATAS`) e Lançamentos Financeiros / Previsões (`CONTAS_LANCAMENTOS`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusDuplicata {
    Aberta,
    Paga,
    Cancelada,
}

impl StatusDuplicata {
    pub fn as_str(&self) -> &'static str {
        match self {
            StatusDuplicata::Aberta => "Aberta",
            StatusDuplicata::Paga => "Paga",
            StatusDuplicata::Cancelada => "Cancelada",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Paga" => StatusDuplicata::Paga,
            "Cancelada" => StatusDuplicata::Cancelada,
            _ => StatusDuplicata::Aberta,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoLancamento {
    Efetivo,
    Previsao, // atPrevision: apagado e recriado a cada mudança no pedido/OS
}

impl TipoLancamento {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoLancamento::Efetivo => "Efetivo",
            TipoLancamento::Previsao => "Previsao",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Previsao" => TipoLancamento::Previsao,
            _ => TipoLancamento::Efetivo,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NaturezaLancamento {
    Credito,
    Debito,
}

impl NaturezaLancamento {
    pub fn as_str(&self) -> &'static str {
        match self {
            NaturezaLancamento::Credito => "Credito",
            NaturezaLancamento::Debito => "Debito",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Debito" => NaturezaLancamento::Debito,
            _ => NaturezaLancamento::Credito,
        }
    }
}

/// Título a receber gerado no faturamento (`DUPLICATAS`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Duplicata {
    pub id: u64,
    pub empresa_id: u64,
    pub pedido_id: u64,
    pub cadastro_id: u64,
    pub numero_parcela: u32,
    pub valor: f64,
    #[serde(default)]
    pub valor_pago: f64,
    #[serde(default)]
    pub flag_parcial: bool, // FLAG_PARC = 1 (RN-24)
    #[serde(default)]
    pub numero_boleto: String, // NUM_BOL
    #[serde(default)]
    pub data_vencimento: String, // DTA_VENC
    pub status: StatusDuplicata,
}

impl Duplicata {
    pub fn saldo_aberto(&self) -> f64 {
        if self.status == StatusDuplicata::Paga {
            0.0
        } else {
            (self.valor - self.valor_pago).max(0.0)
        }
    }
}

/// Movimento financeiro em conta (`CONTAS_LANCAMENTOS` / `TAccount`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LancamentoConta {
    pub id: u64,
    pub empresa_id: u64,
    pub conta_id: u64,
    pub pedido_id: Option<u64>,
    #[serde(default)]
    pub os_id: Option<u64>,
    pub tipo: TipoLancamento,
    pub natureza: NaturezaLancamento,
    pub valor: f64,
    pub historico: String,
}

/// Par amarrado de transferência entre contas (`CONTAS_LANCAMENTOS_TRF` — RN-53).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransferenciaContas {
    pub id: u64,
    pub empresa_id: u64,
    pub conta_origem_id: u64,
    pub conta_destino_id: u64,
    pub lancamento_debito_id: u64,
    pub lancamento_credito_id: u64,
    pub valor: f64,
    pub historico: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SysFinError {
    DuplicataNaoEncontrada,
    DuplicataJaLiquidada,
    ValorInvalido,
    ContasIguais,
}

/// Serviço `SysFat` + `SysBcCx` em memória (serializável).
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SysFinService {
    next_dup_id: u64,
    next_lanc_id: u64,
    #[serde(default)]
    next_trf_id: u64,
    pub duplicatas: HashMap<u64, Duplicata>,
    pub lancamentos: Vec<LancamentoConta>,
    #[serde(default)]
    pub transferencias: Vec<TransferenciaContas>,
}

impl SysFinService {
    pub fn new() -> Self {
        Self {
            next_dup_id: 1,
            next_lanc_id: 1,
            next_trf_id: 1,
            ..Default::default()
        }
    }

    pub fn emitir_duplicata(
        &mut self,
        empresa_id: u64,
        pedido_id: u64,
        cadastro_id: u64,
        numero_parcela: u32,
        valor: f64,
    ) -> Result<Duplicata, SysFinError> {
        if valor <= 0.0 {
            return Err(SysFinError::ValorInvalido);
        }
        if self.next_dup_id == 0 {
            self.next_dup_id = 1;
        }
        let id = self.next_dup_id;
        self.next_dup_id += 1;
        let dup = Duplicata {
            id,
            empresa_id,
            pedido_id,
            cadastro_id,
            numero_parcela,
            valor,
            valor_pago: 0.0,
            flag_parcial: false,
            numero_boleto: String::new(),
            data_vencimento: String::new(),
            status: StatusDuplicata::Aberta,
        };
        self.duplicatas.insert(id, dup.clone());
        Ok(dup)
    }

    pub fn cancelar_duplicata(&mut self, duplicata_id: u64) -> Result<(), SysFinError> {
        let dup = self
            .duplicatas
            .get_mut(&duplicata_id)
            .ok_or(SysFinError::DuplicataNaoEncontrada)?;
        if dup.status != StatusDuplicata::Aberta || dup.valor_pago > 0.0 {
            return Err(SysFinError::DuplicataJaLiquidada);
        }
        dup.status = StatusDuplicata::Cancelada;
        Ok(())
    }

    /// Baixa integralmente o saldo remanescente de uma duplicata aberta e gera o lançamento efetivo.
    pub fn baixar_duplicata(
        &mut self,
        duplicata_id: u64,
        conta_id: u64,
    ) -> Result<LancamentoConta, SysFinError> {
        let restante = self
            .duplicatas
            .get(&duplicata_id)
            .ok_or(SysFinError::DuplicataNaoEncontrada)?
            .saldo_aberto();
        self.baixar_duplicata_parcial(duplicata_id, conta_id, restante)
    }

    /// Registra pagamento parcial ou total de uma duplicata (`FLAG_PARC = 1` — RN-24).
    pub fn baixar_duplicata_parcial(
        &mut self,
        duplicata_id: u64,
        conta_id: u64,
        valor_pagamento: f64,
    ) -> Result<LancamentoConta, SysFinError> {
        let dup = self
            .duplicatas
            .get_mut(&duplicata_id)
            .ok_or(SysFinError::DuplicataNaoEncontrada)?;
        if dup.status != StatusDuplicata::Aberta {
            return Err(SysFinError::DuplicataJaLiquidada);
        }
        let restante = (dup.valor - dup.valor_pago).max(0.0);
        if valor_pagamento <= 0.0 || valor_pagamento > restante + 1e-6 {
            return Err(SysFinError::ValorInvalido);
        }
        let (valor_lancado, hist) = if valor_pagamento + 1e-6 >= restante {
            dup.valor_pago = dup.valor;
            dup.status = StatusDuplicata::Paga;
            (
                restante,
                format!("Baixa duplicata #{} (Pedido #{})", dup.id, dup.pedido_id),
            )
        } else {
            dup.valor_pago += valor_pagamento;
            dup.flag_parcial = true;
            (
                valor_pagamento,
                format!(
                    "Baixa parcial duplicata #{} (Pedido #{})",
                    dup.id, dup.pedido_id
                ),
            )
        };

        if self.next_lanc_id == 0 {
            self.next_lanc_id = 1;
        }
        let lanc_id = self.next_lanc_id;
        self.next_lanc_id += 1;
        let lanc = LancamentoConta {
            id: lanc_id,
            empresa_id: dup.empresa_id,
            conta_id,
            pedido_id: Some(dup.pedido_id),
            os_id: None,
            tipo: TipoLancamento::Efetivo,
            natureza: NaturezaLancamento::Credito,
            valor: valor_lancado,
            historico: hist,
        };
        self.lancamentos.push(lanc.clone());
        Ok(lanc)
    }

    /// Registra um lançamento avulso (`CONTAS_LANCAMENTOS`) na conta.
    pub fn registrar_lancamento(
        &mut self,
        empresa_id: u64,
        conta_id: u64,
        pedido_id: Option<u64>,
        tipo: TipoLancamento,
        natureza: NaturezaLancamento,
        valor: f64,
        historico: &str,
    ) -> Result<LancamentoConta, SysFinError> {
        if valor <= 0.0 {
            return Err(SysFinError::ValorInvalido);
        }
        if self.next_lanc_id == 0 {
            self.next_lanc_id = 1;
        }
        let lanc_id = self.next_lanc_id;
        self.next_lanc_id += 1;
        let lanc = LancamentoConta {
            id: lanc_id,
            empresa_id,
            conta_id,
            pedido_id,
            os_id: None,
            tipo,
            natureza,
            valor,
            historico: historico.trim().to_string(),
        };
        self.lancamentos.push(lanc.clone());
        Ok(lanc)
    }

    /// Recria a previsão financeira (`atPrevision`) vinculada a um pedido.
    pub fn atualizar_previsao_pedido(
        &mut self,
        empresa_id: u64,
        conta_id: u64,
        pedido_id: u64,
        valor: f64,
    ) {
        self.lancamentos.retain(|l| {
            !(l.pedido_id == Some(pedido_id) && l.tipo == TipoLancamento::Previsao)
        });
        if valor > 0.0 {
            if self.next_lanc_id == 0 {
                self.next_lanc_id = 1;
            }
            let lanc_id = self.next_lanc_id;
            self.next_lanc_id += 1;
            self.lancamentos.push(LancamentoConta {
                id: lanc_id,
                empresa_id,
                conta_id,
                pedido_id: Some(pedido_id),
                os_id: None,
                tipo: TipoLancamento::Previsao,
                natureza: NaturezaLancamento::Credito,
                valor,
                historico: format!("Previsão Pedido #{}", pedido_id),
            });
        }
    }

    /// Recria ou apaga a previsão financeira (`STP_INSERT_PREVISION_FROM_OS` — RN-34 / RN-23) vinculada a uma OS.
    pub fn atualizar_previsao_os(
        &mut self,
        empresa_id: u64,
        conta_id: u64,
        os_id: u64,
        valor: f64,
    ) {
        self.lancamentos.retain(|l| {
            !(l.os_id == Some(os_id) && l.tipo == TipoLancamento::Previsao)
        });
        if valor > 0.0 {
            if self.next_lanc_id == 0 {
                self.next_lanc_id = 1;
            }
            let lanc_id = self.next_lanc_id;
            self.next_lanc_id += 1;
            self.lancamentos.push(LancamentoConta {
                id: lanc_id,
                empresa_id,
                conta_id,
                pedido_id: None,
                os_id: Some(os_id),
                tipo: TipoLancamento::Previsao,
                natureza: NaturezaLancamento::Credito,
                valor,
                historico: format!("Previsão OS #{}", os_id),
            });
        }
    }

    /// Liquida a previsão da OS e registra o lançamento efetivo de faturamento da OS (`CONTAS_LANCAMENTOS`).
    pub fn faturar_os_financeiro(
        &mut self,
        empresa_id: u64,
        conta_id: u64,
        os_id: u64,
        valor: f64,
    ) -> Result<LancamentoConta, SysFinError> {
        if valor <= 0.0 {
            return Err(SysFinError::ValorInvalido);
        }
        self.atualizar_previsao_os(empresa_id, conta_id, os_id, 0.0);
        if self.next_lanc_id == 0 {
            self.next_lanc_id = 1;
        }
        let lanc_id = self.next_lanc_id;
        self.next_lanc_id += 1;
        let lanc = LancamentoConta {
            id: lanc_id,
            empresa_id,
            conta_id,
            pedido_id: None,
            os_id: Some(os_id),
            tipo: TipoLancamento::Efetivo,
            natureza: NaturezaLancamento::Credito,
            valor,
            historico: format!("Faturamento OS #{}", os_id),
        };
        self.lancamentos.push(lanc.clone());
        Ok(lanc)
    }

    /// Transfere valor entre duas contas gerando par amarrado Débito + Crédito (`CONTAS_LANCAMENTOS_TRF` — RN-53).
    pub fn transferir_entre_contas(
        &mut self,
        empresa_id: u64,
        conta_origem_id: u64,
        conta_destino_id: u64,
        valor: f64,
        historico: &str,
    ) -> Result<(LancamentoConta, LancamentoConta, TransferenciaContas), SysFinError> {
        if valor <= 0.0 {
            return Err(SysFinError::ValorInvalido);
        }
        if conta_origem_id == conta_destino_id {
            return Err(SysFinError::ContasIguais);
        }
        let hist_limpo = if historico.trim().is_empty() {
            format!(
                "Transferência Conta #{} -> Conta #{}",
                conta_origem_id, conta_destino_id
            )
        } else {
            historico.trim().to_string()
        };
        let deb = self.registrar_lancamento(
            empresa_id,
            conta_origem_id,
            None,
            TipoLancamento::Efetivo,
            NaturezaLancamento::Debito,
            valor,
            &format!("{} [Saída -> Conta #{}]", hist_limpo, conta_destino_id),
        )?;
        let cred = self.registrar_lancamento(
            empresa_id,
            conta_destino_id,
            None,
            TipoLancamento::Efetivo,
            NaturezaLancamento::Credito,
            valor,
            &format!("{} [Entrada <- Conta #{}]", hist_limpo, conta_origem_id),
        )?;
        if self.next_trf_id == 0 {
            self.next_trf_id = 1;
        }
        let trf_id = self.next_trf_id;
        self.next_trf_id += 1;
        let trf = TransferenciaContas {
            id: trf_id,
            empresa_id,
            conta_origem_id,
            conta_destino_id,
            lancamento_debito_id: deb.id,
            lancamento_credito_id: cred.id,
            valor,
            historico: hist_limpo,
        };
        self.transferencias.push(trf.clone());
        Ok((deb, cred, trf))
    }

    pub fn sincronizar_ids(&mut self) {
        if let Some(&max_id) = self.duplicatas.keys().max() {
            self.next_dup_id = self.next_dup_id.max(max_id + 1);
        }
        if let Some(max_lanc) = self.lancamentos.iter().map(|l| l.id).max() {
            self.next_lanc_id = self.next_lanc_id.max(max_lanc + 1);
        }
        if let Some(max_trf) = self.transferencias.iter().map(|t| t.id).max() {
            self.next_trf_id = self.next_trf_id.max(max_trf + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emite_e_baixa_duplicata_gerando_lancamento_efetivo() {
        let mut fin = SysFinService::new();
        fin.atualizar_previsao_pedido(1, 1, 99, 250.0);
        assert_eq!(fin.lancamentos.len(), 1);

        let dup = fin.emitir_duplicata(1, 99, 10, 1, 250.0).unwrap();
        let lanc = fin.baixar_duplicata(dup.id, 1).unwrap();
        assert_eq!(lanc.tipo, TipoLancamento::Efetivo);
        assert_eq!(fin.duplicatas.get(&dup.id).unwrap().status, StatusDuplicata::Paga);
    }

    #[test]
    fn registra_lancamento_avulso_e_sincroniza_ids() {
        let mut fin = SysFinService::new();
        assert_eq!(
            fin.registrar_lancamento(1, 1, None, TipoLancamento::Efetivo, NaturezaLancamento::Debito, 0.0, "Zero"),
            Err(SysFinError::ValorInvalido)
        );
        let l1 = fin
            .registrar_lancamento(1, 2, None, TipoLancamento::Efetivo, NaturezaLancamento::Debito, 80.0, "Energia")
            .unwrap();
        assert_eq!(l1.natureza, NaturezaLancamento::Debito);
        assert_eq!(NaturezaLancamento::from_str_db(l1.natureza.as_str()), NaturezaLancamento::Debito);
        assert_eq!(TipoLancamento::from_str_db(l1.tipo.as_str()), TipoLancamento::Efetivo);

        fin.lancamentos[0].id = 50;
        fin.sincronizar_ids();
        let l2 = fin
            .registrar_lancamento(1, 2, None, TipoLancamento::Previsao, NaturezaLancamento::Credito, 120.0, "Prev")
            .unwrap();
        assert_eq!(l2.id, 51);
    }

    #[test]
    fn transferencia_entre_contas_gera_par_amarrado_e_rejeita_mesma_conta() {
        let mut fin = SysFinService::new();
        assert_eq!(
            fin.transferir_entre_contas(1, 1, 1, 100.0, "Inválida"),
            Err(SysFinError::ContasIguais)
        );
        let (deb, cred, trf) = fin
            .transferir_entre_contas(1, 1, 2, 350.0, "Aplicação CDB")
            .unwrap();
        assert_eq!(deb.natureza, NaturezaLancamento::Debito);
        assert_eq!(cred.natureza, NaturezaLancamento::Credito);
        assert_eq!(trf.lancamento_debito_id, deb.id);
        assert_eq!(trf.lancamento_credito_id, cred.id);
        assert_eq!(fin.lancamentos.len(), 2);
        assert_eq!(fin.transferencias.len(), 1);
    }

    #[test]
    fn previsao_os_recria_e_limpa_sem_afetar_previsao_pedido() {
        let mut fin = SysFinService::new();
        fin.atualizar_previsao_pedido(1, 1, 10, 500.0);
        fin.atualizar_previsao_os(1, 1, 7, 300.0);
        assert_eq!(fin.lancamentos.len(), 2);

        fin.atualizar_previsao_os(1, 1, 7, 450.0);
        assert_eq!(fin.lancamentos.len(), 2);
        let prev_os = fin.lancamentos.iter().find(|l| l.os_id == Some(7)).unwrap();
        assert_eq!(prev_os.valor, 450.0);

        let efetivo = fin.faturar_os_financeiro(1, 1, 7, 450.0).unwrap();
        assert_eq!(efetivo.tipo, TipoLancamento::Efetivo);
        assert_eq!(efetivo.os_id, Some(7));
        assert_eq!(
            fin.lancamentos
                .iter()
                .filter(|l| l.os_id == Some(7) && l.tipo == TipoLancamento::Previsao)
                .count(),
            0
        );
    }

    #[test]
    fn pagamento_parcial_marca_flag_parc_rn24_e_quita_saldo_restante() {
        let mut fin = SysFinService::new();
        let dup = fin.emitir_duplicata(1, 55, 10, 1, 300.0).unwrap();

        // Pagamento parcial de R$ 120,00 marca FLAG_PARC = true e mantém Aberta
        let l1 = fin.baixar_duplicata_parcial(dup.id, 1, 120.0).unwrap();
        assert_eq!(l1.valor, 120.0);
        let d_parc = fin.duplicatas.get(&dup.id).unwrap();
        assert!(d_parc.flag_parcial);
        assert_eq!(d_parc.status, StatusDuplicata::Aberta);
        assert_eq!(d_parc.saldo_aberto(), 180.0);
        // Não permite cancelar duplicata parcialmente paga nem pagar acima do saldo
        assert_eq!(
            fin.cancelar_duplicata(dup.id),
            Err(SysFinError::DuplicataJaLiquidada)
        );
        assert_eq!(
            fin.baixar_duplicata_parcial(dup.id, 1, 200.0),
            Err(SysFinError::ValorInvalido)
        );

        // Quita o saldo restante de R$ 180,00
        let l2 = fin.baixar_duplicata(dup.id, 1).unwrap();
        assert_eq!(l2.valor, 180.0);
        let d_fim = fin.duplicatas.get(&dup.id).unwrap();
        assert!(d_fim.flag_parcial);
        assert_eq!(d_fim.status, StatusDuplicata::Paga);
        assert_eq!(d_fim.saldo_aberto(), 0.0);
    }
}
