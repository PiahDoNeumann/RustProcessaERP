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

impl TipoPedido {
    pub fn as_str(&self) -> &'static str {
        match self {
            TipoPedido::Orcamento => "Orcamento",
            TipoPedido::Venda => "Venda",
            TipoPedido::Compra => "Compra",
            TipoPedido::Exportacao => "Exportacao",
            TipoPedido::Filial => "Filial",
            TipoPedido::Internet => "Internet",
            TipoPedido::Assistencia => "Assistencia",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Orcamento" => TipoPedido::Orcamento,
            "Compra" => TipoPedido::Compra,
            "Exportacao" => TipoPedido::Exportacao,
            "Filial" => TipoPedido::Filial,
            "Internet" => TipoPedido::Internet,
            "Assistencia" => TipoPedido::Assistencia,
            _ => TipoPedido::Venda,
        }
    }
}

/// Status do pedido (`PEDIDOS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StatusPedido {
    Aberto,
    Liberado,
    Faturado,
    Cancelado,
}

impl StatusPedido {
    pub fn as_str(&self) -> &'static str {
        match self {
            StatusPedido::Aberto => "Aberto",
            StatusPedido::Liberado => "Liberado",
            StatusPedido::Faturado => "Faturado",
            StatusPedido::Cancelado => "Cancelado",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "Liberado" => StatusPedido::Liberado,
            "Faturado" => StatusPedido::Faturado,
            "Cancelado" => StatusPedido::Cancelado,
            _ => StatusPedido::Aberto,
        }
    }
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
    #[serde(default)]
    pub numero_externo: String, // NUM_EXTR
    #[serde(default)]
    pub prazos: String, // LST_PRZ
    #[serde(default)]
    pub entrega_parcial: bool, // FLAG_ENTR_PARC
    #[serde(default)]
    pub total_db: Option<f64>,
    pub itens: Vec<ItemPedidoComercial>,
    pub parcelas: Vec<ParcelaPedido>,
    pub historico: Vec<HistoricoPedido>,
}

impl PedidoComercial {
    pub fn total(&self) -> f64 {
        if self.itens.is_empty() {
            self.total_db.unwrap_or(0.0)
        } else {
            self.itens.iter().map(|i| i.subtotal()).sum()
        }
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
        if self.next_id == 0 {
            self.next_id = 1;
        }
        let id = self.next_id;
        self.next_id += 1;
        let pedido = PedidoComercial {
            id,
            empresa_id,
            cadastro_id,
            tipo,
            status: StatusPedido::Aberto,
            numero_externo: String::new(),
            prazos: String::new(),
            entrega_parcial: false,
            total_db: None,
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

    pub fn cancelar_pedido(&mut self, pedido_id: u64, operador: &str) -> Result<(), SysPedError> {
        let ped = self
            .pedidos
            .get_mut(&pedido_id)
            .ok_or(SysPedError::PedidoNaoEncontrado)?;
        if !matches!(ped.status, StatusPedido::Aberto | StatusPedido::Liberado) {
            return Err(SysPedError::TransicaoInvalida);
        }
        ped.status = StatusPedido::Cancelado;
        ped.historico.push(HistoricoPedido {
            evento: "Cancelamento do pedido".to_string(),
            operador: operador.to_string(),
        });
        Ok(())
    }

    /// Promove um Orçamento em aberto para Pedido de Venda (`STP_PROMOVE_PEDIDO` — RN-50/RN-51).
    pub fn promover_orcamento(
        &mut self,
        pedido_id: u64,
        operador: &str,
    ) -> Result<(), SysPedError> {
        let ped = self
            .pedidos
            .get_mut(&pedido_id)
            .ok_or(SysPedError::PedidoNaoEncontrado)?;
        if ped.tipo != TipoPedido::Orcamento || ped.status != StatusPedido::Aberto {
            return Err(SysPedError::TransicaoInvalida);
        }
        ped.tipo = TipoPedido::Venda;
        ped.historico.push(HistoricoPedido {
            evento: "Promoção de orçamento para pedido".to_string(),
            operador: operador.to_string(),
        });
        Ok(())
    }

    pub fn sincronizar_ids(&mut self) {
        if let Some(&max_id) = self.pedidos.keys().max() {
            self.next_id = self.next_id.max(max_id + 1);
        }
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

    #[test]
    fn cancela_pedido_e_sincroniza_ids() {
        let mut svc = SysPedService::new();
        let p1 = svc
            .criar_pedido(
                1,
                10,
                TipoPedido::Orcamento,
                vec![ItemPedidoComercial {
                    produto_id: 1,
                    quantidade: 1.0,
                    valor_unitario: 50.0,
                    desconto: 0.0,
                }],
                "admin",
            )
            .unwrap();
        svc.cancelar_pedido(p1.id, "admin").unwrap();
        assert_eq!(svc.pedidos.get(&p1.id).unwrap().status, StatusPedido::Cancelado);
        assert_eq!(svc.cancelar_pedido(p1.id, "admin"), Err(SysPedError::TransicaoInvalida));

        let p2 = svc
            .criar_pedido(
                1,
                10,
                TipoPedido::Venda,
                vec![ItemPedidoComercial {
                    produto_id: 2,
                    quantidade: 2.0,
                    valor_unitario: 30.0,
                    desconto: 0.0,
                }],
                "admin",
            )
            .unwrap();
        svc.liberar_pedido(p2.id, "admin").unwrap();
        svc.faturar_pedido(p2.id, vec![], "admin").unwrap();
        assert_eq!(svc.cancelar_pedido(p2.id, "admin"), Err(SysPedError::TransicaoInvalida));

        svc.sincronizar_ids();
        let p3 = svc
            .criar_pedido(
                1,
                10,
                TipoPedido::Venda,
                vec![ItemPedidoComercial {
                    produto_id: 3,
                    quantidade: 1.0,
                    valor_unitario: 10.0,
                    desconto: 0.0,
                }],
                "admin",
            )
            .unwrap();
        assert_eq!(p3.id, p2.id + 1);
    }

    #[test]
    fn promove_orcamento_para_venda_e_bloqueia_outros_tipos() {
        let mut svc = SysPedService::new();
        let orc = svc
            .criar_pedido(
                1,
                10,
                TipoPedido::Orcamento,
                vec![ItemPedidoComercial {
                    produto_id: 1,
                    quantidade: 1.0,
                    valor_unitario: 150.0,
                    desconto: 0.0,
                }],
                "admin",
            )
            .unwrap();
        svc.promover_orcamento(orc.id, "admin").unwrap();
        let salvo = svc.pedidos.get(&orc.id).unwrap();
        assert_eq!(salvo.tipo, TipoPedido::Venda);
        assert_eq!(salvo.historico.len(), 2);

        // Já promovido para Venda: não pode promover novamente (RN-51)
        assert_eq!(
            svc.promover_orcamento(orc.id, "admin"),
            Err(SysPedError::TransicaoInvalida)
        );
    }
}
