//! Módulo `PDV` migrado do DelphiProcessaERP (`Pdv.exe`):
//! Frente de caixa, vendas rápidas, formas de pagamento e fechamento de caixa.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FormaPagamento {
    Dinheiro,
    Cartao,
    Pix,
}

impl FormaPagamento {
    pub fn as_str(&self) -> &'static str {
        match self {
            FormaPagamento::Dinheiro => "Dinheiro",
            FormaPagamento::Cartao => "Cartao",
            FormaPagamento::Pix => "Pix",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Cartao" => FormaPagamento::Cartao,
            "Pix" => FormaPagamento::Pix,
            _ => FormaPagamento::Dinheiro,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemPdv {
    pub produto_id: u64,
    pub descricao: String,
    pub quantidade: f64,
    pub preco_unitario: f64,
}

impl ItemPdv {
    pub fn subtotal(&self) -> f64 {
        self.quantidade * self.preco_unitario
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VendaPdv {
    pub id: u64,
    pub caixa_id: u64,
    pub itens: Vec<ItemPdv>,
    pub forma_pagamento: FormaPagamento,
    pub total: f64,
    pub valor_pago: f64,
    pub troco: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaixaPdv {
    pub id: u64,
    pub operador: String,
    pub saldo_inicial: f64,
    pub total_vendas: f64,
    pub aberto: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PdvError {
    CaixaFechado,
    CaixaNaoEncontrado,
    VendaSemItens,
    PagamentoInsuficiente,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PdvService {
    next_caixa_id: u64,
    next_venda_id: u64,
    pub caixas: HashMap<u64, CaixaPdv>,
    pub vendas: Vec<VendaPdv>,
}

impl PdvService {
    pub fn new() -> Self {
        Self {
            next_caixa_id: 1,
            next_venda_id: 1,
            ..Default::default()
        }
    }

    pub fn abrir_caixa(&mut self, operador: &str, saldo_inicial: f64) -> CaixaPdv {
        if self.next_caixa_id == 0 {
            self.next_caixa_id = 1;
        }
        let id = self.next_caixa_id;
        self.next_caixa_id += 1;
        let caixa = CaixaPdv {
            id,
            operador: operador.to_string(),
            saldo_inicial,
            total_vendas: 0.0,
            aberto: true,
        };
        self.caixas.insert(id, caixa.clone());
        caixa
    }

    pub fn registrar_venda(
        &mut self,
        caixa_id: u64,
        itens: Vec<ItemPdv>,
        forma_pagamento: FormaPagamento,
        valor_pago: f64,
    ) -> Result<VendaPdv, PdvError> {
        if itens.is_empty() {
            return Err(PdvError::VendaSemItens);
        }
        let caixa = self
            .caixas
            .get_mut(&caixa_id)
            .ok_or(PdvError::CaixaNaoEncontrado)?;
        if !caixa.aberto {
            return Err(PdvError::CaixaFechado);
        }
        let total: f64 = itens.iter().map(|i| i.subtotal()).sum();
        if valor_pago < total {
            return Err(PdvError::PagamentoInsuficiente);
        }
        let troco = (valor_pago - total).max(0.0);
        caixa.total_vendas += total;

        if self.next_venda_id == 0 {
            self.next_venda_id = 1;
        }
        let id = self.next_venda_id;
        self.next_venda_id += 1;
        let venda = VendaPdv {
            id,
            caixa_id,
            itens,
            forma_pagamento,
            total,
            valor_pago,
            troco,
        };
        self.vendas.push(venda.clone());
        Ok(venda)
    }

    pub fn fechar_caixa(&mut self, caixa_id: u64) -> Result<CaixaPdv, PdvError> {
        let caixa = self
            .caixas
            .get_mut(&caixa_id)
            .ok_or(PdvError::CaixaNaoEncontrado)?;
        caixa.aberto = false;
        Ok(caixa.clone())
    }

    pub fn sincronizar_ids(&mut self) {
        if let Some(&max_c) = self.caixas.keys().max() {
            self.next_caixa_id = self.next_caixa_id.max(max_c + 1);
        }
        if let Some(max_v) = self.vendas.iter().map(|v| v.id).max() {
            self.next_venda_id = self.next_venda_id.max(max_v + 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abre_caixa_registra_venda_com_troco_e_fecha() {
        let mut pdv = PdvService::new();
        let caixa = pdv.abrir_caixa("operador1", 100.0);
        let venda = pdv
            .registrar_venda(
                caixa.id,
                vec![ItemPdv {
                    produto_id: 1,
                    descricao: "Café".into(),
                    quantidade: 2.0,
                    preco_unitario: 12.5,
                }],
                FormaPagamento::Dinheiro,
                50.0,
            )
            .unwrap();
        assert_eq!(venda.total, 25.0);
        assert_eq!(venda.troco, 25.0);

        let fechado = pdv.fechar_caixa(caixa.id).unwrap();
        assert!(!fechado.aberto);
        assert_eq!(fechado.total_vendas, 25.0);
    }
}
