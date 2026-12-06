//! Módulos complementares migrados do DelphiProcessaERP:
//! `SysConf` (acabamentos), `SysBr` (ocorrências), `SysBuy` (compras/cotações),
//! `SysPCP` (ordens de produção), `SysTec` (ficha técnica) e `SysEvt` (eventos).

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// `SysConf`: variação configurável de produto (`TIPO_ACABAMENTOS`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Acabamento {
    pub id: u64,
    pub descricao: String,
    pub cor: String,
    pub material: String,
}

/// `SysBr`: ocorrência de praça/pista (`OCORRENCIAS`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OcorrenciaRodoviaria {
    pub id: u64,
    pub praca: String,
    pub pista: String,
    pub descricao: String,
}

/// `SysBuy`: solicitação/cotação de compra.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CotacaoCompra {
    pub id: u64,
    pub fornecedor_id: u64,
    pub produto_id: u64,
    pub quantidade: f64,
    pub valor_unitario: f64,
    pub aprovada: bool,
}

/// `SysPCP`: ordem de produção.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrdemProducao {
    pub id: u64,
    pub produto_id: u64,
    pub quantidade_planejada: f64,
    pub concluida: bool,
}

/// `SysTec`: item de ficha técnica (`FICHA_TECNICA` / `PECAS`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemFichaTecnica {
    pub produto_pai_id: u64,
    pub peca_id: u64,
    pub quantidade: f64,
}

/// `SysEvt`: evento (`EVENTOS` — feiras/congressos).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evento {
    pub id: u64,
    pub nome: String,
    pub inscritos: Vec<u64>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SysExtService {
    next_id: u64,
    pub acabamentos: HashMap<u64, Acabamento>,
    pub ocorrencias: Vec<OcorrenciaRodoviaria>,
    pub cotacoes: HashMap<u64, CotacaoCompra>,
    pub ordens_producao: HashMap<u64, OrdemProducao>,
    pub fichas_tecnicas: Vec<ItemFichaTecnica>,
    pub eventos: HashMap<u64, Evento>,
}

impl SysExtService {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            ..Default::default()
        }
    }

    pub fn sincronizar_ids(&mut self) {
        let max_acab = self.acabamentos.keys().copied().max().unwrap_or(0);
        let max_ocor = self.ocorrencias.iter().map(|o| o.id).max().unwrap_or(0);
        let max_cot = self.cotacoes.keys().copied().max().unwrap_or(0);
        let max_op = self.ordens_producao.keys().copied().max().unwrap_or(0);
        let max_evt = self.eventos.keys().copied().max().unwrap_or(0);
        let max_id = max_acab.max(max_ocor).max(max_cot).max(max_op).max(max_evt);
        self.next_id = self.next_id.max(max_id + 1);
    }

    fn gen_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn criar_acabamento(&mut self, descricao: &str, cor: &str, material: &str) -> Acabamento {
        let id = self.gen_id();
        let a = Acabamento {
            id,
            descricao: descricao.to_string(),
            cor: cor.to_string(),
            material: material.to_string(),
        };
        self.acabamentos.insert(id, a.clone());
        a
    }

    pub fn registrar_ocorrencia(&mut self, praca: &str, pista: &str, descricao: &str) -> OcorrenciaRodoviaria {
        let id = self.gen_id();
        let o = OcorrenciaRodoviaria {
            id,
            praca: praca.to_string(),
            pista: pista.to_string(),
            descricao: descricao.to_string(),
        };
        self.ocorrencias.push(o.clone());
        o
    }

    pub fn criar_cotacao(&mut self, fornecedor_id: u64, produto_id: u64, quantidade: f64, valor_unitario: f64) -> CotacaoCompra {
        let id = self.gen_id();
        let c = CotacaoCompra {
            id,
            fornecedor_id,
            produto_id,
            quantidade,
            valor_unitario,
            aprovada: false,
        };
        self.cotacoes.insert(id, c.clone());
        c
    }

    pub fn criar_ordem_producao(&mut self, produto_id: u64, quantidade_planejada: f64) -> OrdemProducao {
        let id = self.gen_id();
        let op = OrdemProducao {
            id,
            produto_id,
            quantidade_planejada,
            concluida: false,
        };
        self.ordens_producao.insert(id, op.clone());
        op
    }

    pub fn adicionar_peca_ficha(&mut self, produto_pai_id: u64, peca_id: u64, quantidade: f64) -> bool {
        if quantidade <= 0.0 || produto_pai_id == peca_id {
            return false; // Proteção contra quantidade inválida e ciclo direto
        }
        // Evita ciclo indireto: se peca_id já alcança produto_pai_id na árvore, adicionar pai->peca fecha um ciclo.
        let mut visitados = HashSet::new();
        let mut fila = vec![peca_id];
        while let Some(atual) = fila.pop() {
            if !visitados.insert(atual) {
                continue;
            }
            for item in &self.fichas_tecnicas {
                if item.produto_pai_id == atual {
                    if item.peca_id == produto_pai_id {
                        return false;
                    }
                    fila.push(item.peca_id);
                }
            }
        }
        self.fichas_tecnicas.push(ItemFichaTecnica {
            produto_pai_id,
            peca_id,
            quantidade,
        });
        true
    }

    pub fn aprovar_cotacao(&mut self, id: u64) -> bool {
        if let Some(c) = self.cotacoes.get_mut(&id) {
            c.aprovada = true;
            true
        } else {
            false
        }
    }

    pub fn concluir_ordem_producao(&mut self, id: u64) -> bool {
        if let Some(op) = self.ordens_producao.get_mut(&id) {
            op.concluida = true;
            true
        } else {
            false
        }
    }

    pub fn inscrever_participante(&mut self, evento_id: u64, cadastro_id: u64) -> bool {
        if let Some(ev) = self.eventos.get_mut(&evento_id) {
            if !ev.inscritos.contains(&cadastro_id) {
                ev.inscritos.push(cadastro_id);
            }
            true
        } else {
            false
        }
    }

    pub fn criar_evento(&mut self, nome: &str) -> Evento {
        let id = self.gen_id();
        let ev = Evento {
            id,
            nome: nome.to_string(),
            inscritos: Vec::new(),
        };
        self.eventos.insert(id, ev.clone());
        ev
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modulos_complementares_funcionam() {
        let mut ext = SysExtService::new();
        let acab = ext.criar_acabamento("Verniz", "Mogno", "Madeira");
        let ocor = ext.registrar_ocorrencia("Praça 1", "Pista 2", "Evasão");
        let cot = ext.criar_cotacao(1, 2, 10.0, 50.0);
        let op = ext.criar_ordem_producao(2, 100.0);
        let ev = ext.criar_evento("Feira Industrial");

        assert!(ext.adicionar_peca_ficha(2, 3, 4.0));
        assert!(!ext.adicionar_peca_ficha(2, 2, 1.0));
        assert_eq!(acab.cor, "Mogno");
        assert_eq!(ocor.praca, "Praça 1");
        assert!(!cot.aprovada);
        assert!(!op.concluida);
        assert_eq!(ev.nome, "Feira Industrial");
    }

    #[test]
    fn ciclo_indireto_ficha_tecnica_e_acoes_sysext() {
        let mut ext = SysExtService::new();
        assert!(ext.adicionar_peca_ficha(1, 2, 2.0));
        assert!(ext.adicionar_peca_ficha(2, 3, 1.0));
        // Ciclo indireto 1 -> 2 -> 3 -> 1 deve ser bloqueado
        assert!(!ext.adicionar_peca_ficha(3, 1, 1.0));
        assert!(!ext.adicionar_peca_ficha(1, 2, 0.0));

        let cot = ext.criar_cotacao(1, 1, 5.0, 20.0);
        assert!(ext.aprovar_cotacao(cot.id));
        assert!(ext.cotacoes.get(&cot.id).unwrap().aprovada);

        let op = ext.criar_ordem_producao(1, 50.0);
        assert!(ext.concluir_ordem_producao(op.id));
        assert!(ext.ordens_producao.get(&op.id).unwrap().concluida);

        let ev = ext.criar_evento("Expo Indústria");
        assert!(ext.inscrever_participante(ev.id, 10));
        assert!(ext.inscrever_participante(ev.id, 10));
        assert_eq!(ext.eventos.get(&ev.id).unwrap().inscritos, vec![10]);

        ext.sincronizar_ids();
        let next = ext.criar_evento("Novo");
        assert!(next.id > ev.id);
    }
}
