//! Módulo de operações de pedidos e relatórios operacionais.

use serde::{Deserialize, Serialize};
use crate::cadastros::CadastroService;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperacaoError {
    PedidoVazio,
    QuantidadeInvalida,
    ClienteInativoOuInexistente,
    ProdutoInativoOuInexistente,
    EstoqueInsuficiente(u64),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemPedido {
    pub produto_id: u64,
    pub quantidade: u32,
    pub preco_unitario: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pedido {
    pub id: u64,
    pub cliente_id: u64,
    pub itens: Vec<ItemPedido>,
    pub total: f64,
    pub confirmado: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RelatorioOperacional {
    pub total_pedidos_confirmados: usize,
    pub valor_total_vendido: f64,
    pub estoque_total_itens: u32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct OperacaoService {
    next_id: u64,
    pub pedidos: Vec<Pedido>,
}

impl OperacaoService {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            pedidos: Vec::new(),
        }
    }

    /// Cria e confirma um pedido de saída com baixa atômica de estoque.
    pub fn confirmar_pedido(
        &mut self,
        cadastros: &mut CadastroService,
        cliente_id: u64,
        itens_solicitados: Vec<(u64, u32)>,
    ) -> Result<Pedido, OperacaoError> {
        if itens_solicitados.is_empty() {
            return Err(OperacaoError::PedidoVazio);
        }
        let cliente = cadastros
            .clientes
            .get(&cliente_id)
            .ok_or(OperacaoError::ClienteInativoOuInexistente)?;
        if !cliente.ativo {
            return Err(OperacaoError::ClienteInativoOuInexistente);
        }

        let mut itens = Vec::with_capacity(itens_solicitados.len());
        let mut total = 0.0;

        // Fase 1: validação completa antes de qualquer mutação (atomicidade).
        for &(produto_id, quantidade) in &itens_solicitados {
            if quantidade == 0 {
                return Err(OperacaoError::QuantidadeInvalida);
            }
            let produto = cadastros
                .produtos
                .get(&produto_id)
                .ok_or(OperacaoError::ProdutoInativoOuInexistente)?;
            if !produto.ativo {
                return Err(OperacaoError::ProdutoInativoOuInexistente);
            }
            if produto.estoque < quantidade {
                return Err(OperacaoError::EstoqueInsuficiente(produto_id));
            }
            total += produto.preco_unitario * quantidade as f64;
            itens.push(ItemPedido {
                produto_id,
                quantidade,
                preco_unitario: produto.preco_unitario,
            });
        }

        // Fase 2: baixa efetiva de estoque.
        for item in &itens {
            if let Some(produto) = cadastros.produtos.get_mut(&item.produto_id) {
                produto.estoque -= item.quantidade;
            }
        }

        let id = self.next_id;
        self.next_id += 1;
        let pedido = Pedido {
            id,
            cliente_id,
            itens,
            total,
            confirmado: true,
        };
        self.pedidos.push(pedido.clone());
        Ok(pedido)
    }

    /// Gera o relatório operacional consolidado.
    pub fn gerar_relatorio(&self, cadastros: &CadastroService) -> RelatorioOperacional {
        let confirmados: Vec<&Pedido> = self.pedidos.iter().filter(|p| p.confirmado).collect();
        let valor_total_vendido = confirmados.iter().map(|p| p.total).sum();
        let estoque_total_itens = cadastros.produtos.values().map(|p| p.estoque).sum();

        RelatorioOperacional {
            total_pedidos_confirmados: confirmados.len(),
            valor_total_vendido,
            estoque_total_itens,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falha_atomica_quando_estoque_insuficiente() {
        let mut cad = CadastroService::new();
        let cli = cad.criar_cliente("Cliente 1", "999").unwrap();
        let p1 = cad.criar_produto("A1", "Item A", 10.0, 5).unwrap();
        let p2 = cad.criar_produto("B1", "Item B", 20.0, 1).unwrap();

        let mut ops = OperacaoService::new();
        let res = ops.confirmar_pedido(&mut cad, cli.id, vec![(p1.id, 2), (p2.id, 3)]);
        assert_eq!(res, Err(OperacaoError::EstoqueInsuficiente(p2.id)));
        // Estoque de p1 não deve ter sido alterado.
        assert_eq!(cad.produtos.get(&p1.id).unwrap().estoque, 5);
    }
}
