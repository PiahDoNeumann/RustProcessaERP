//! Módulo de cadastros essenciais: Clientes, Produtos e Fornecedores.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CadastroError {
    Duplicado(String),
    NaoEncontrado,
    ValorInvalido(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cliente {
    pub id: u64,
    pub nome: String,
    pub documento: String,
    pub ativo: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Produto {
    pub id: u64,
    pub sku: String,
    pub descricao: String,
    pub preco_unitario: f64,
    pub estoque: u32,
    pub ativo: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fornecedor {
    pub id: u64,
    pub razao_social: String,
    pub documento: String,
    pub ativo: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CadastroService {
    next_id: u64,
    pub clientes: HashMap<u64, Cliente>,
    pub produtos: HashMap<u64, Produto>,
    pub fornecedores: HashMap<u64, Fornecedor>,
}

impl CadastroService {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Default::default()
        }
    }

    fn gerar_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn criar_cliente(&mut self, nome: &str, documento: &str) -> Result<Cliente, CadastroError> {
        if self.clientes.values().any(|c| c.documento == documento) {
            return Err(CadastroError::Duplicado(documento.to_string()));
        }
        let id = self.gerar_id();
        let cliente = Cliente {
            id,
            nome: nome.to_string(),
            documento: documento.to_string(),
            ativo: true,
        };
        self.clientes.insert(id, cliente.clone());
        Ok(cliente)
    }

    pub fn inativar_cliente(&mut self, id: u64) -> Result<(), CadastroError> {
        let c = self.clientes.get_mut(&id).ok_or(CadastroError::NaoEncontrado)?;
        c.ativo = false;
        Ok(())
    }

    pub fn criar_produto(
        &mut self,
        sku: &str,
        descricao: &str,
        preco_unitario: f64,
        estoque: u32,
    ) -> Result<Produto, CadastroError> {
        if preco_unitario < 0.0 {
            return Err(CadastroError::ValorInvalido("preço negativo".to_string()));
        }
        if self.produtos.values().any(|p| p.sku == sku) {
            return Err(CadastroError::Duplicado(sku.to_string()));
        }
        let id = self.gerar_id();
        let produto = Produto {
            id,
            sku: sku.to_string(),
            descricao: descricao.to_string(),
            preco_unitario,
            estoque,
            ativo: true,
        };
        self.produtos.insert(id, produto.clone());
        Ok(produto)
    }

    pub fn criar_fornecedor(
        &mut self,
        razao_social: &str,
        documento: &str,
    ) -> Result<Fornecedor, CadastroError> {
        if self.fornecedores.values().any(|f| f.documento == documento) {
            return Err(CadastroError::Duplicado(documento.to_string()));
        }
        let id = self.gerar_id();
        let fornecedor = Fornecedor {
            id,
            razao_social: razao_social.to_string(),
            documento: documento.to_string(),
            ativo: true,
        };
        self.fornecedores.insert(id, fornecedor.clone());
        Ok(fornecedor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cria_e_valida_unicidade_de_cadastros() {
        let mut cad = CadastroService::new();
        let c1 = cad.criar_cliente("Empresa A", "111").unwrap();
        assert!(c1.ativo);
        assert_eq!(
            cad.criar_cliente("Empresa B", "111"),
            Err(CadastroError::Duplicado("111".to_string()))
        );

        let p1 = cad.criar_produto("SKU-1", "Teclado", 150.0, 10).unwrap();
        assert_eq!(p1.estoque, 10);
        assert!(cad.criar_produto("SKU-2", "Mouse", -5.0, 1).is_err());
    }
}
