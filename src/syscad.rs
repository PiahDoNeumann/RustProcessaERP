//! Módulo `SysMan` + `SysCad` migrado do DelphiProcessaERP:
//! Empresas (multiempresa), Operadores/Permissões e Cadastro Unificado (`CADASTROS` / `TOwner`).

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Papéis (especializações) de um Cadastro Unificado (`CADASTROS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PapelCadastro {
    Cliente,
    Fornecedor,
    Funcionario,
    Representante,
}

/// Flags de permissão por programa/rotina (`PROGRAMAS` no SysMan).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissoesPrograma {
    pub flag_brw: bool, // Navegar/Listar
    pub flag_ins: bool, // Inserir
    pub flag_upd: bool, // Alterar
    pub flag_fnd: bool, // Pesquisar
    pub flag_del: bool, // Excluir
    pub flag_vis: bool, // Visualizar
}

impl PermissoesPrograma {
    pub fn total() -> Self {
        Self {
            flag_brw: true,
            flag_ins: true,
            flag_upd: true,
            flag_fnd: true,
            flag_del: true,
            flag_vis: true,
        }
    }
}

/// Unidade de isolamento multiempresa (`EMPRESAS` / `TCompany`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Empresa {
    pub id: u64,
    pub razao_social: String,
    pub cnpj: String,
    pub ativa: bool,
}

/// Cadastro único (`CADASTROS` / `TOwner`) com papéis vinculados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CadastroUnificado {
    pub id: u64,
    pub empresa_id: u64,
    pub nome_razao: String,
    pub documento: String,
    pub papeis: HashSet<PapelCadastro>,
    pub ativo: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SysCadError {
    EmpresaNaoEncontrada,
    DocumentoDuplicado(String),
    CadastroNaoEncontrado,
}

/// Serviço `SysMan` + `SysCad` em memória (serializável).
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SysCadService {
    next_empresa_id: u64,
    next_cadastro_id: u64,
    pub empresas: HashMap<u64, Empresa>,
    pub cadastros: HashMap<u64, CadastroUnificado>,
}

impl SysCadService {
    pub fn new() -> Self {
        Self {
            next_empresa_id: 1,
            next_cadastro_id: 1,
            ..Default::default()
        }
    }

    pub fn criar_empresa(&mut self, razao_social: &str, cnpj: &str) -> Result<Empresa, SysCadError> {
        if self.empresas.values().any(|e| e.cnpj == cnpj) {
            return Err(SysCadError::DocumentoDuplicado(cnpj.to_string()));
        }
        let id = self.next_empresa_id;
        self.next_empresa_id += 1;
        let emp = Empresa {
            id,
            razao_social: razao_social.to_string(),
            cnpj: cnpj.to_string(),
            ativa: true,
        };
        self.empresas.insert(id, emp.clone());
        Ok(emp)
    }

    pub fn criar_cadastro(
        &mut self,
        empresa_id: u64,
        nome_razao: &str,
        documento: &str,
        papeis: Vec<PapelCadastro>,
    ) -> Result<CadastroUnificado, SysCadError> {
        if !self.empresas.contains_key(&empresa_id) {
            return Err(SysCadError::EmpresaNaoEncontrada);
        }
        if self
            .cadastros
            .values()
            .any(|c| c.empresa_id == empresa_id && c.documento == documento)
        {
            return Err(SysCadError::DocumentoDuplicado(documento.to_string()));
        }
        let id = self.next_cadastro_id;
        self.next_cadastro_id += 1;
        let cad = CadastroUnificado {
            id,
            empresa_id,
            nome_razao: nome_razao.to_string(),
            documento: documento.to_string(),
            papeis: papeis.into_iter().collect(),
            ativo: true,
        };
        self.cadastros.insert(id, cad.clone());
        Ok(cad)
    }

    pub fn vincular_papel(&mut self, cadastro_id: u64, papel: PapelCadastro) -> Result<(), SysCadError> {
        let cad = self
            .cadastros
            .get_mut(&cadastro_id)
            .ok_or(SysCadError::CadastroNaoEncontrado)?;
        cad.papeis.insert(papel);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cadastro_unificado_suporta_multiplos_papeis_por_empresa() {
        let mut svc = SysCadService::new();
        let emp = svc.criar_empresa("Matriz Ltda", "00010001000100").unwrap();
        let cad = svc
            .criar_cadastro(emp.id, "Parceiro X", "12345678900", vec![PapelCadastro::Cliente])
            .unwrap();
        svc.vincular_papel(cad.id, PapelCadastro::Fornecedor).unwrap();

        let salvo = svc.cadastros.get(&cad.id).unwrap();
        assert!(salvo.papeis.contains(&PapelCadastro::Cliente));
        assert!(salvo.papeis.contains(&PapelCadastro::Fornecedor));
    }
}
