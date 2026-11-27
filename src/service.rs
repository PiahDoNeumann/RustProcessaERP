use std::collections::HashMap;

use crate::error::ErpError;
use crate::models::{
    Cliente, ItemPedido, LancamentoFinanceiro, Pedido, Produto, TipoLancamento,
};

/// Serviço principal de domínio do RustProcessaERP (persistência em memória).
#[derive(Debug, Default)]
pub struct ErpService {
    produtos: HashMap<u64, Produto>,
    clientes: HashMap<u64, Cliente>,
    pedidos: HashMap<u64, Pedido>,
    lancamentos: HashMap<u64, LancamentoFinanceiro>,
    next_produto_id: u64,
    next_cliente_id: u64,
    next_pedido_id: u64,
    next_lancamento_id: u64,
}

impl ErpService {
    pub fn new() -> Self {
        Self {
            next_produto_id: 1,
            next_cliente_id: 1,
            next_pedido_id: 1,
            next_lancamento_id: 1,
            ..Default::default()
        }
    }

    /// Cadastra um novo produto após validar nome e preço.
    pub fn cadastrar_produto(
        &mut self,
        nome: impl Into<String>,
        preco_unitario: f64,
        estoque: u32,
    ) -> Result<Produto, ErpError> {
        let nome = nome.into();
        if nome.trim().is_empty() {
            return Err(ErpError::Validacao("Nome do produto não pode ser vazio".into()));
        }
        if preco_unitario < 0.0 {
            return Err(ErpError::Validacao("Preço unitário não pode ser negativo".into()));
        }

        let id = self.next_produto_id;
        self.next_produto_id += 1;

        let produto = Produto {
            id,
            nome,
            preco_unitario,
            estoque,
        };
        self.produtos.insert(id, produto.clone());
        Ok(produto)
    }

    pub fn obter_produto(&self, id: u64) -> Result<&Produto, ErpError> {
        self.produtos
            .get(&id)
            .ok_or_else(|| ErpError::NaoEncontrado(format!("Produto {id}")))
    }

    /// Cadastra um novo cliente após validar nome e documento.
    pub fn cadastrar_cliente(
        &mut self,
        nome: impl Into<String>,
        documento: impl Into<String>,
    ) -> Result<Cliente, ErpError> {
        let nome = nome.into();
        let documento = documento.into();
        if nome.trim().is_empty() {
            return Err(ErpError::Validacao("Nome do cliente não pode ser vazio".into()));
        }
        if documento.trim().is_empty() {
            return Err(ErpError::Validacao("Documento do cliente não pode ser vazio".into()));
        }

        let id = self.next_cliente_id;
        self.next_cliente_id += 1;

        let cliente = Cliente { id, nome, documento };
        self.clientes.insert(id, cliente.clone());
        Ok(cliente)
    }

    pub fn obter_cliente(&self, id: u64) -> Result<&Cliente, ErpError> {
        self.clientes
            .get(&id)
            .ok_or_else(|| ErpError::NaoEncontrado(format!("Cliente {id}")))
    }

    /// Registra um pedido de venda validando cliente e estoque antes de efetuar a baixa.
    pub fn registrar_pedido(
        &mut self,
        cliente_id: u64,
        itens_solicitados: &[(u64, u32)],
    ) -> Result<Pedido, ErpError> {
        if !self.clientes.contains_key(&cliente_id) {
            return Err(ErpError::NaoEncontrado(format!("Cliente {cliente_id}")));
        }
        if itens_solicitados.is_empty() {
            return Err(ErpError::Validacao("Pedido deve conter ao menos um item".into()));
        }

        // Valida todos os itens antes de mutar qualquer estoque (atomicidade).
        let mut itens_resolvidos = Vec::with_capacity(itens_solicitados.len());
        let mut total = 0.0;

        for &(produto_id, quantidade) in itens_solicitados {
            if quantidade == 0 {
                return Err(ErpError::Validacao("Quantidade do item deve ser maior que zero".into()));
            }
            let produto = self.obter_produto(produto_id)?;
            if produto.estoque < quantidade {
                return Err(ErpError::EstoqueInsuficiente {
                    produto_id,
                    disponivel: produto.estoque,
                    solicitado: quantidade,
                });
            }
            total += produto.preco_unitario * f64::from(quantidade);
            itens_resolvidos.push(ItemPedido {
                produto_id,
                quantidade,
                preco_unitario: produto.preco_unitario,
            });
        }

        for item in &itens_resolvidos {
            if let Some(produto) = self.produtos.get_mut(&item.produto_id) {
                produto.estoque -= item.quantidade;
            }
        }

        let id = self.next_pedido_id;
        self.next_pedido_id += 1;

        let pedido = Pedido {
            id,
            cliente_id,
            itens: itens_resolvidos,
            total,
        };
        self.pedidos.insert(id, pedido.clone());
        Ok(pedido)
    }

    /// Registra um lançamento financeiro (Receita ou Despesa).
    pub fn registrar_lancamento(
        &mut self,
        descricao: impl Into<String>,
        tipo: TipoLancamento,
        valor: f64,
    ) -> Result<LancamentoFinanceiro, ErpError> {
        let descricao = descricao.into();
        if descricao.trim().is_empty() {
            return Err(ErpError::Validacao("Descrição do lançamento não pode ser vazia".into()));
        }
        if valor <= 0.0 {
            return Err(ErpError::Validacao("Valor do lançamento deve ser positivo".into()));
        }

        let id = self.next_lancamento_id;
        self.next_lancamento_id += 1;

        let lancamento = LancamentoFinanceiro {
            id,
            descricao,
            tipo,
            valor,
        };
        self.lancamentos.insert(id, lancamento.clone());
        Ok(lancamento)
    }

    /// Calcula o saldo financeiro consolidado (Receitas - Despesas).
    pub fn saldo_financeiro(&self) -> f64 {
        self.lancamentos.values().fold(0.0, |acc, l| match l.tipo {
            TipoLancamento::Receita => acc + l.valor,
            TipoLancamento::Despesa => acc - l.valor,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cadastro_e_consulta_produto_e_cliente() {
        let mut erp = ErpService::new();
        let prod = erp.cadastrar_produto("Teclado Mecânico", 250.0, 10).unwrap();
        let cli = erp.cadastrar_cliente("Empresa Alpha", "12.345.678/0001-90").unwrap();

        assert_eq!(erp.obter_produto(prod.id).unwrap().estoque, 10);
        assert_eq!(erp.obter_cliente(cli.id).unwrap().nome, "Empresa Alpha");
    }

    #[test]
    fn pedido_baixa_estoque_e_bloqueia_estoque_insuficiente() {
        let mut erp = ErpService::new();
        let prod = erp.cadastrar_produto("Mouse", 100.0, 5).unwrap();
        let cli = erp.cadastrar_cliente("João", "111.222.333-44").unwrap();

        let err = erp.registrar_pedido(cli.id, &[(prod.id, 6)]).unwrap_err();
        assert_eq!(
            err,
            ErpError::EstoqueInsuficiente {
                produto_id: prod.id,
                disponivel: 5,
                solicitado: 6
            }
        );
        // Estoque permanece intacto após erro
        assert_eq!(erp.obter_produto(prod.id).unwrap().estoque, 5);

        let pedido = erp.registrar_pedido(cli.id, &[(prod.id, 3)]).unwrap();
        assert_eq!(pedido.total, 300.0);
        assert_eq!(erp.obter_produto(prod.id).unwrap().estoque, 2);
    }

    #[test]
    fn validacoes_e_saldo_financeiro() {
        let mut erp = ErpService::new();
        assert!(erp.cadastrar_produto("Item", -1.0, 1).is_err());
        assert!(erp.cadastrar_cliente("Ana", "").is_err());
        assert!(erp.obter_produto(999).is_err());

        erp.registrar_lancamento("Venda #1", TipoLancamento::Receita, 500.0).unwrap();
        erp.registrar_lancamento("Energia", TipoLancamento::Despesa, 120.0).unwrap();
        assert_eq!(erp.saldo_financeiro(), 380.0);
    }
}
