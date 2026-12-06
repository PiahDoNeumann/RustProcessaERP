//! Módulo de autenticação e controle de acesso (`SysMan` / `OPERADORES`).

use crate::syscad::PermissoesPrograma;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Módulos controlados pela matriz `ACESSOS` por operador.
pub const MODULOS_SISTEMA: [&str; 10] = [
    "SysCad", "SysEstq", "SysPed", "SysFin", "SysSrv",
    "SysCtb", "SysTrans", "SysCrm", "Pdv", "SysExt",
];

fn default_empresa_padrao() -> u64 {
    1
}

/// Papéis básicos de acesso no ERP.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Admin,
    Operador,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Admin => "ADMIN",
            Role::Operador => "OPERADOR",
        }
    }

    pub fn from_str_db(s: &str) -> Self {
        match s {
            "ADMIN" => Role::Admin,
            _ => Role::Operador,
        }
    }
}

/// Erros possíveis no processo de autenticação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    CredenciaisInvalidas,
    SenhaInvalida,
    UsuarioJaExiste,
}

/// Usuário / Operador cadastrado no sistema.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usuario {
    pub login: String,
    senha_hash: u64,
    pub role: Role,
    #[serde(default)]
    pub email: String,
    #[serde(default = "default_empresa_padrao")]
    pub empresa_padrao_id: u64,
    #[serde(default)]
    pub limite_desconto: f64,
    #[serde(default)]
    pub permissoes: HashMap<String, PermissoesPrograma>,
    pub ativo: bool,
}

impl Usuario {
    pub fn senha_hash(&self) -> u64 {
        self.senha_hash
    }

    pub fn from_db(
        login: String,
        senha_hash: u64,
        role: Role,
        email: String,
        empresa_padrao_id: u64,
        limite_desconto: f64,
        ativo: bool,
    ) -> Self {
        Self {
            login,
            senha_hash,
            role,
            email,
            empresa_padrao_id,
            limite_desconto,
            permissoes: HashMap::new(),
            ativo,
        }
    }
}

/// Sessão autenticada retornada após login bem-sucedido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sessao {
    pub login: String,
    pub role: Role,
}

/// Serviço de autenticação e gestão de operadores.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AuthService {
    usuarios: HashMap<String, Usuario>,
}

impl AuthService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cadastra um novo usuário ativo com configurações padrão.
    pub fn cadastrar_usuario(
        &mut self,
        login: &str,
        senha: &str,
        role: Role,
    ) -> Result<(), AuthError> {
        self.cadastrar_operador_completo(login, senha, role, "", 1, 0.0)
            .map(|_| ())
    }

    /// Cadastra um operador completo alinhado à tabela `OPERADORES` do legado.
    pub fn cadastrar_operador_completo(
        &mut self,
        login: &str,
        senha: &str,
        role: Role,
        email: &str,
        empresa_padrao_id: u64,
        limite_desconto: f64,
    ) -> Result<Usuario, AuthError> {
        let login_limpo = login.trim();
        if login_limpo.is_empty() {
            return Err(AuthError::CredenciaisInvalidas);
        }
        if senha.len() < 4 {
            return Err(AuthError::SenhaInvalida);
        }
        if self.usuarios.contains_key(login_limpo) {
            return Err(AuthError::UsuarioJaExiste);
        }
        let usuario = Usuario {
            login: login_limpo.to_string(),
            senha_hash: Self::hash_senha(senha),
            role,
            email: email.trim().to_string(),
            empresa_padrao_id: empresa_padrao_id.max(1),
            limite_desconto: limite_desconto.clamp(0.0, 100.0),
            permissoes: HashMap::new(),
            ativo: true,
        };
        self.usuarios.insert(login_limpo.to_string(), usuario.clone());
        Ok(usuario)
    }

    /// Atualiza os dados de um operador existente (opcionalmente alterando a senha).
    pub fn atualizar_operador(
        &mut self,
        login: &str,
        role: Role,
        email: &str,
        empresa_padrao_id: u64,
        limite_desconto: f64,
        nova_senha: Option<&str>,
    ) -> Result<Usuario, AuthError> {
        if let Some(s) = nova_senha {
            if !s.is_empty() && s.len() < 4 {
                return Err(AuthError::SenhaInvalida);
            }
        }
        let user = self
            .usuarios
            .get_mut(login)
            .ok_or(AuthError::CredenciaisInvalidas)?;
        if let Some(s) = nova_senha {
            if !s.is_empty() {
                user.senha_hash = Self::hash_senha(s);
            }
        }
        user.role = role;
        user.email = email.trim().to_string();
        user.empresa_padrao_id = empresa_padrao_id.max(1);
        user.limite_desconto = limite_desconto.clamp(0.0, 100.0);
        Ok(user.clone())
    }

    /// Inativa um usuário existente.
    pub fn inativar_usuario(&mut self, login: &str) -> Result<(), AuthError> {
        let user = self
            .usuarios
            .get_mut(login)
            .ok_or(AuthError::CredenciaisInvalidas)?;
        user.ativo = false;
        Ok(())
    }

    /// Reativa um usuário existente.
    pub fn reativar_usuario(&mut self, login: &str) -> Result<(), AuthError> {
        let user = self
            .usuarios
            .get_mut(login)
            .ok_or(AuthError::CredenciaisInvalidas)?;
        user.ativo = true;
        Ok(())
    }

    /// Carrega ou sobrescreve um usuário recuperado do PostgreSQL.
    pub fn carregar_usuario_db(&mut self, usuario: Usuario) {
        self.usuarios.insert(usuario.login.clone(), usuario);
    }

    /// Retorna o mapa de operadores cadastrados.
    pub fn usuarios(&self) -> &HashMap<String, Usuario> {
        &self.usuarios
    }

    /// Verifica se o login existe no cadastro em memória.
    pub fn contem_usuario(&self, login: &str) -> bool {
        self.usuarios.contains_key(login)
    }

    /// Retorna as permissões efetivas de um operador para determinado módulo.
    pub fn permissoes_efetivas(&self, login: &str, modulo: &str) -> PermissoesPrograma {
        let Some(user) = self.usuarios.get(login) else {
            return PermissoesPrograma {
                flag_brw: false,
                flag_ins: false,
                flag_upd: false,
                flag_fnd: false,
                flag_del: false,
                flag_vis: false,
            };
        };
        if !user.ativo {
            return PermissoesPrograma {
                flag_brw: false,
                flag_ins: false,
                flag_upd: false,
                flag_fnd: false,
                flag_del: false,
                flag_vis: false,
            };
        }
        if user.role == Role::Admin {
            return PermissoesPrograma::total();
        }
        user.permissoes
            .get(modulo)
            .cloned()
            .unwrap_or_else(PermissoesPrograma::total)
    }

    /// Define os flags da matriz `ACESSOS` para um operador e módulo.
    pub fn definir_permissao(
        &mut self,
        login: &str,
        modulo: &str,
        perm: PermissoesPrograma,
    ) -> Result<(), AuthError> {
        let user = self
            .usuarios
            .get_mut(login)
            .ok_or(AuthError::CredenciaisInvalidas)?;
        user.permissoes.insert(modulo.to_string(), perm);
        Ok(())
    }

    /// Carrega um registro da matriz `ACESSOS` recuperado do PostgreSQL.
    pub fn carregar_permissao_db(&mut self, login: &str, modulo: String, perm: PermissoesPrograma) {
        if let Some(user) = self.usuarios.get_mut(login) {
            user.permissoes.insert(modulo, perm);
        }
    }

    pub fn pode_ver_modulo(&self, login: &str, modulo: &str) -> bool {
        self.permissoes_efetivas(login, modulo).flag_vis
    }

    pub fn pode_inserir(&self, login: &str, modulo: &str) -> bool {
        self.permissoes_efetivas(login, modulo).flag_ins
    }

    pub fn pode_alterar(&self, login: &str, modulo: &str) -> bool {
        self.permissoes_efetivas(login, modulo).flag_upd
    }

    pub fn pode_excluir(&self, login: &str, modulo: &str) -> bool {
        self.permissoes_efetivas(login, modulo).flag_del
    }

    /// Autentica um usuário ativo com login e senha.
    pub fn autenticar(&self, login: &str, senha: &str) -> Result<Sessao, AuthError> {
        if senha.len() < 4 {
            return Err(AuthError::SenhaInvalida);
        }
        let user = self
            .usuarios
            .get(login)
            .ok_or(AuthError::CredenciaisInvalidas)?;
        if !user.ativo || user.senha_hash != Self::hash_senha(senha) {
            return Err(AuthError::CredenciaisInvalidas);
        }
        Ok(Sessao {
            login: user.login.clone(),
            role: user.role.clone(),
        })
    }

    fn hash_senha(senha: &str) -> u64 {
        // Hash determinístico simples para o núcleo sem dependências externas.
        let mut hash: u64 = 14695981039346656037;
        for byte in senha.as_bytes() {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(1099511628211);
        }
        hash
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autentica_usuario_ativo_com_sucesso() {
        let mut auth = AuthService::new();
        auth.cadastrar_usuario("admin", "1234", Role::Admin).unwrap();
        let sessao = auth.autenticar("admin", "1234").unwrap();
        assert_eq!(sessao.login, "admin");
        assert_eq!(sessao.role, Role::Admin);
    }

    #[test]
    fn rejeita_senha_incorreta_ou_curta() {
        let mut auth = AuthService::new();
        auth.cadastrar_usuario("op1", "abcd", Role::Operador).unwrap();
        assert_eq!(auth.autenticar("op1", "errada"), Err(AuthError::CredenciaisInvalidas));
        assert_eq!(auth.autenticar("op1", "12"), Err(AuthError::SenhaInvalida));
    }

    #[test]
    fn rejeita_usuario_inativo() {
        let mut auth = AuthService::new();
        auth.cadastrar_usuario("op1", "abcd", Role::Operador).unwrap();
        auth.inativar_usuario("op1").unwrap();
        assert_eq!(auth.autenticar("op1", "abcd"), Err(AuthError::CredenciaisInvalidas));
    }

    #[test]
    fn reativa_usuario_inativo_e_atualiza_operador() {
        let mut auth = AuthService::new();
        let criado = auth
            .cadastrar_operador_completo("maria", "1234", Role::Operador, "maria@erp.local", 2, 12.5)
            .unwrap();
        assert_eq!(criado.empresa_padrao_id, 2);
        assert_eq!(criado.limite_desconto, 12.5);

        auth.inativar_usuario("maria").unwrap();
        assert_eq!(auth.autenticar("maria", "1234"), Err(AuthError::CredenciaisInvalidas));

        auth.reativar_usuario("maria").unwrap();
        assert!(auth.autenticar("maria", "1234").is_ok());

        let atualizado = auth
            .atualizar_operador("maria", Role::Admin, "maria.admin@erp.local", 3, 25.0, Some("5678"))
            .unwrap();
        assert_eq!(atualizado.role, Role::Admin);
        assert_eq!(atualizado.empresa_padrao_id, 3);
        assert_eq!(atualizado.limite_desconto, 25.0);
        assert!(auth.autenticar("maria", "5678").is_ok());

        let json = serde_json::to_string(&auth).unwrap();
        let restaurado: AuthService = serde_json::from_str(&json).unwrap();
        assert!(restaurado.contem_usuario("maria"));
        assert!(restaurado.autenticar("maria", "5678").is_ok());
    }

    #[test]
    fn matriz_acessos_controla_flags_por_modulo_e_admin_tem_acesso_total() {
        let mut auth = AuthService::new();
        auth.cadastrar_usuario("admin", "1234", Role::Admin).unwrap();
        auth.cadastrar_usuario("op", "1234", Role::Operador).unwrap();

        let restrito = PermissoesPrograma {
            flag_vis: false,
            flag_brw: true,
            flag_fnd: true,
            flag_ins: false,
            flag_upd: false,
            flag_del: false,
        };
        auth.definir_permissao("op", "SysFin", restrito.clone()).unwrap();
        auth.definir_permissao("admin", "SysFin", restrito).unwrap();

        assert!(!auth.pode_ver_modulo("op", "SysFin"));
        assert!(!auth.pode_inserir("op", "SysFin"));
        assert!(!auth.pode_alterar("op", "SysFin"));
        assert!(!auth.pode_excluir("op", "SysFin"));
        // Outro módulo sem restrição explícita permanece liberado
        assert!(auth.pode_ver_modulo("op", "SysPed"));

        // Admin sempre possui acesso total independente de matriz restritiva
        assert!(auth.pode_ver_modulo("admin", "SysFin"));
        assert!(auth.pode_inserir("admin", "SysFin"));
        assert!(auth.pode_excluir("admin", "SysFin"));

        // Operador inativo perde todas as permissões
        auth.inativar_usuario("op").unwrap();
        assert!(!auth.pode_ver_modulo("op", "SysPed"));
        assert!(!auth.pode_inserir("op", "SysPed"));

        let json = serde_json::to_string(&auth).unwrap();
        let restaurado: AuthService = serde_json::from_str(&json).unwrap();
        restaurado
            .usuarios()
            .get("op")
            .unwrap()
            .permissoes
            .get("SysFin")
            .unwrap();
    }
}
