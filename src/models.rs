/// Produto cadastrado no catálogo do ERP.
#[derive(Debug, Clone, PartialEq)]
pub struct Produto {
    pub id: u64,
    pub nome: String,
    pub preco_unitario: f64,
    pub estoque: u32,
}

/// Cliente cadastrado no ERP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cliente {
    pub id: u64,
    pub nome: String,
    pub documento: String,
}

/// Item de um pedido de venda.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemPedido {
    pub produto_id: u64,
    pub quantidade: u32,
    pub preco_unitario: f64,
}

/// Pedido de venda vinculado a um cliente.
#[derive(Debug, Clone, PartialEq)]
pub struct Pedido {
    pub id: u64,
    pub cliente_id: u64,
    pub itens: Vec<ItemPedido>,
    pub total: f64,
}

/// Tipo de lançamento financeiro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoLancamento {
    Receita,
    Despesa,
}

/// Lançamento financeiro (receita ou despesa).
#[derive(Debug, Clone, PartialEq)]
pub struct LancamentoFinanceiro {
    pub id: u64,
    pub descricao: String,
    pub tipo: TipoLancamento,
    pub valor: f64,
}
