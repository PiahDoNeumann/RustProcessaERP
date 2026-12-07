//! Módulo `SysMan` + `SysCad` migrado do DelphiProcessaERP:
//! Empresas (multiempresa), Operadores/Permissões e Cadastro Unificado (`CADASTROS` / `TOwner`).

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Remove máscara de CPF (apenas dígitos, máx 11) ou CNPJ alfanumérico (A-Z/0-9 em maiúsculas, máx 14).
pub fn limpar_documento(raw: &str, eh_pf: bool) -> String {
    if eh_pf {
        raw.chars().filter(|c| c.is_ascii_digit()).take(11).collect()
    } else {
        raw.chars()
            .filter(|c| c.is_ascii_alphanumeric())
            .map(|c| c.to_ascii_uppercase())
            .take(14)
            .collect()
    }
}

/// Formata CPF (`000.000.000-00`) ou CNPJ alfanumérico (`AA.AAA.AAA/AAAA-00`) apenas para exibição.
pub fn formatar_documento(raw: &str, eh_pf: bool) -> String {
    let clean = limpar_documento(raw, eh_pf);
    let chars: Vec<char> = clean.chars().collect();
    let mut out = String::new();
    if eh_pf {
        for (i, ch) in chars.iter().enumerate() {
            if i == 3 || i == 6 {
                out.push('.');
            } else if i == 9 {
                out.push('-');
            }
            out.push(*ch);
        }
    } else {
        for (i, ch) in chars.iter().enumerate() {
            if i == 2 || i == 5 {
                out.push('.');
            } else if i == 8 {
                out.push('/');
            } else if i == 12 {
                out.push('-');
            }
            out.push(*ch);
        }
    }
    out
}

/// Papéis (especializações) de um Cadastro Unificado (`CADASTROS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PapelCadastro {
    Cliente,
    Fornecedor,
    Funcionario,
    Representante,
}

impl PapelCadastro {
    pub fn as_str(&self) -> &'static str {
        match self {
            PapelCadastro::Cliente => "Cliente",
            PapelCadastro::Fornecedor => "Fornecedor",
            PapelCadastro::Funcionario => "Funcionario",
            PapelCadastro::Representante => "Representante",
        }
    }

    pub fn from_str_db(s: &str) -> Option<Self> {
        match s {
            "Cliente" => Some(PapelCadastro::Cliente),
            "Fornecedor" => Some(PapelCadastro::Fornecedor),
            "Funcionario" => Some(PapelCadastro::Funcionario),
            "Representante" => Some(PapelCadastro::Representante),
            _ => None,
        }
    }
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
    #[serde(default)]
    pub nome_fantasia: String,
    pub cnpj: String,
    #[serde(default)]
    pub inscricao_estadual: String,
    #[serde(default)]
    pub uf: String,
    #[serde(default)]
    pub endereco: String,
    #[serde(default)]
    pub numero: String,
    #[serde(default)]
    pub complemento: String,
    #[serde(default)]
    pub cep: String,
    #[serde(default)]
    pub telefone_comercial: String,
    pub ativa: bool,
}

/// Cadastro único (`CADASTROS` / `TOwner`) com papéis vinculados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CadastroUnificado {
    pub id: u64,
    pub empresa_id: u64,
    pub nome_razao: String,
    pub documento: String,
    #[serde(default)]
    pub documento_secundario: String,
    #[serde(default)]
    pub uf: String,
    #[serde(default)]
    pub endereco: String,
    #[serde(default)]
    pub numero: String,
    #[serde(default)]
    pub complemento: String,
    #[serde(default)]
    pub cep: String,
    #[serde(default)]
    pub area_atuacao: String,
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
            nome_fantasia: String::new(),
            cnpj: cnpj.to_string(),
            inscricao_estadual: String::new(),
            uf: String::new(),
            endereco: String::new(),
            numero: String::new(),
            complemento: String::new(),
            cep: String::new(),
            telefone_comercial: String::new(),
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
            documento_secundario: String::new(),
            uf: String::new(),
            endereco: String::new(),
            numero: String::new(),
            complemento: String::new(),
            cep: String::new(),
            area_atuacao: String::new(),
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

    /// Garante que os próximos IDs em memória fiquem acima dos maiores IDs carregados do PostgreSQL.
    pub fn sincronizar_ids(&mut self) {
        if let Some(&max_e) = self.empresas.keys().max() {
            self.next_empresa_id = self.next_empresa_id.max(max_e + 1);
        }
        if let Some(&max_c) = self.cadastros.keys().max() {
            self.next_cadastro_id = self.next_cadastro_id.max(max_c + 1);
        }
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

    #[test]
    fn limpa_e_formata_cpf_e_cnpj_alfanumerico() {
        assert_eq!(limpar_documento("123.456.789-00", true), "12345678900");
        assert_eq!(formatar_documento("12345678900", true), "123.456.789-00");
        assert_eq!(limpar_documento("12.abc.345/0001-99", false), "12ABC345000199");
        assert_eq!(formatar_documento("12ABC345000199", false), "12.ABC.345/0001-99");
    }

    #[test]
    fn converte_papel_cadastro_para_banco() {
        for papel in [
            PapelCadastro::Cliente,
            PapelCadastro::Fornecedor,
            PapelCadastro::Funcionario,
            PapelCadastro::Representante,
        ] {
            assert_eq!(PapelCadastro::from_str_db(papel.as_str()), Some(papel));
        }
        assert_eq!(PapelCadastro::from_str_db("Desconhecido"), None);
    }
}
