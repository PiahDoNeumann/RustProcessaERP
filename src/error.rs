use std::fmt;

/// Erros de domínio do núcleo ERP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErpError {
    Validacao(String),
    NaoEncontrado(String),
    EstoqueInsuficiente {
        produto_id: u64,
        disponivel: u32,
        solicitado: u32,
    },
}

impl fmt::Display for ErpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErpError::Validacao(msg) => write!(f, "Erro de validação: {msg}"),
            ErpError::NaoEncontrado(msg) => write!(f, "Registro não encontrado: {msg}"),
            ErpError::EstoqueInsuficiente {
                produto_id,
                disponivel,
                solicitado,
            } => write!(
                f,
                "Estoque insuficiente para produto {produto_id}: disponível {disponivel}, solicitado {solicitado}"
            ),
        }
    }
}

impl std::error::Error for ErpError {}
