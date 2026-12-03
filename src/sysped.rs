//! Módulo `SysPed` migrado do DelphiProcessaERP:
//! Pedidos comerciais multiempresa (`PEDIDOS` / `TOrder`), itens (`PEDIDOS_ITENS`),
//! parcelas (`PEDIDOS_PARCELAS`) e histórico de negócio (`PEDIDOS_HISTORICOS`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Tipo de pedido comercial (`PEDIDOS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TipoPedido {
    Orcamento,
    Venda,
    Compra,
    Exportacao,
    Filial,
    Internet,
    Assistencia,
}

/// Status do pedido (`PEDIDOS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusPedido {
    Aberto,
    Liberado,
    Faturado,
    Cancelado,
}

/// Item do pedido (`PEDIDOS_ITENS` / `TOrderItem`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemPedidoComercial {
    pub produto_id: u64,
    pub quantidade: f64,
    pub valor_unitario: f64,
    pub desconto: f64,
}

impl ItemPedidoComercial {
    pub fn subtotal(&self) -> f64 {
        (self.quantidade * self.valor_unitario - self.desconto).max(0.0)
    }
}

/// Parcela financeira do pedido (`PEDIDOS_PARCELAS`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParcelaPedido {
    pub numero: u32,
    pub valor: f64,
    pub dias_vencimento: u32,
}

/// Registro de histórico de negócio (`PEDIDOS_HISTORICOS`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoricoPedido {
    pub evento: String,
    pub operador: String,
}

/// Pedido comercial multiempresa (`PEDIDOS` / `TOrder`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedidoComercial {
    pub id: u64,
    pub empresa_id: u64,
    pub cadastro_id: u64,
    pub tipo: TipoPedido,
    pub status: StatusPedido,
    pub itens: Vec<ItemPedidoComercial>,
    pub parcelas: Vec<ParcelaPedido>,
    pub historico: Vec<HistoricoPedido>,
}

impl PedidoComercial {
    pub fn total(&self) -> f64 {
        self.itens.iter().map(|i| i.subtotal()).sum()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SysPedError {
    PedidoNaoEncontrado,
    PedidoSemItens,
    QuantidadeInvalida,
    TransicaoInvalida,
}

/// Serviço `SysPed` em memória (serializável).
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SysPedService {
    next_id: u64,
    pub pedidos: HashMap<u64, PedidoComercial>,
}

impl SysPedService {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Default::default()
        }
    }

    pub fn criar_pedido(
        &mut self,
        empresa_id: u64,
        cadastro_id: u64,
        tipo: TipoPedido,
        itens: Vec<ItemPedidoComercial>,
        operador: &str,
    ) -> Result<PedidoComercial, SysPedError> {
        if itens.is_empty() {
            return Err(SysPedError::PedidoSemItens);
        }
        if itens.iter().any(|i| i.quantidade <= 0.0) {
            return Err(SysPedError::QuantidadeInvalida);
        }
        let id = self.next_id;
        self.next_id += 1;
        let pedido = PedidoComercial {
            id,
            empresa_id,
            cadastro_id,
            tipo,
            status: StatusPedido::Aberto,
            itens,
            parcelas: Vec::new(),
            historico: vec![HistoricoPedido {
                evento: "Abertura do pedido".to_string(),
                operador: operador.to_string(),
            }],
        };
        self.pedidos.insert(id, pedido.clone());
        Ok(pedido)
    }

    pub fn liberar_pedido(&mut self, pedido_id: u64, operador: &str) -> Result<(), SysPedError> {
        let ped = self
            .pedidos
            .get_mut(&pedido_id)
            .ok_or(SysPedError::PedidoNaoEncontrado)?;
        if ped.status != StatusPedido::Aberto {
            return Err(SysPedError::TransicaoInvalida);
        }
        ped.status = StatusPedido::Liberado;
        ped.historico.push(HistoricoPedido {
            evento: "Liberação do pedido".to_string(),
            operador: operador.to_string(),
        });
        Ok(())
    }

    pub fn faturar_pedido(
        &mut self,
        pedido_id: u64,
        parcelas: Vec<ParcelaPedido>,
        operador: &str,
    ) -> Result<(), SysPedError> {
        let ped = self
            .pedidos
            .get_mut(&pedido_id)
            .ok_or(SysPedError::PedidoNaoEncontrado)?;
        if ped.status != StatusPedido::Liberado {
            return Err(SysPedError::TransicaoInvalida);
        }
        ped.status = StatusPedido::Faturado;
        ped.parcelas = parcelas;
        ped.historico.push(HistoricoPedido {
            evento: "Faturamento do pedido".to_string(),
            operador: operador.to_string(),
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ciclo_pedido_aberto_liberado_faturado() {
        let mut svc = SysPedService::new();
        let ped = svc
            .criar_pedido(
                1,
                10,
                TipoPedido::Venda,
                vec![ItemPedidoComercial {
                    produto_id: 5,
                    quantidade: 2.0,
                    valor_unitario: 100.0,
                    desconto: 10.0,
                }],
                "admin",
            )
            .unwrap();
        assert_eq!(ped.total(), 190.0);

        svc.liberar_pedido(ped.id, "admin").unwrap();
        svc.faturar_pedido(
            ped.id,
            vec![ParcelaPedido {
                numero: 1,
                valor: 190.0,
                dias_vencimento: 30,
            }],
            "admin",
        )
        .unwrap();

        let salvo = svc.pedidos.get(&ped.id).unwrap();
        assert_eq!(salvo.status, StatusPedido::Faturado);
        assert_eq!(salvo.historico.len(), 3);
    }
}
