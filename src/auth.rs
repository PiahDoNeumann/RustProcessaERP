//! Módulo de autenticação e controle de acesso.

use std::collections::HashMap;

/// Papéis básicos de acesso no ERP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Role {
    Admin,
    Operador,
}

/// Erros possíveis no processo de autenticação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    CredenciaisInvalidas,
    SenhaInvalida,
    UsuarioJaExiste,
}

/// Usuário cadastrado no sistema.
#[derive(Debug, Clone)]
pub struct Usuario {
    pub login: String,
    senha_hash: u64,
    pub role: Role,
    pub ativo: bool,
}

/// Sessão autenticada retornada após login bem-sucedido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sessao {
    pub login: String,
    pub role: Role,
}

/// Serviço de autenticação em memória.
#[derive(Debug, Default)]
pub struct AuthService {
    usuarios: HashMap<String, Usuario>,
}

impl AuthService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Cadastra um novo usuário ativo.
    pub fn cadastrar_usuario(
        &mut self,
        login: &str,
        senha: &str,
        role: Role,
    ) -> Result<(), AuthError> {
        if senha.len() < 4 {
            return Err(AuthError::SenhaInvalida);
        }
        if self.usuarios.contains_key(login) {
            return Err(AuthError::UsuarioJaExiste);
        }
        self.usuarios.insert(
            login.to_string(),
            Usuario {
                login: login.to_string(),
                senha_hash: Self::hash_senha(senha),
                role,
                ativo: true,
            },
        );
        Ok(())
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
}
