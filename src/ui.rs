//! Interface gráfica nativa em egui inspirada no visual limpo e escuro do ZapFast,
//! conectada aos módulos reais migrados do DelphiProcessaERP.

use eframe::egui::{self, Color32, RichText, Rounding, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::fs;

use crate::auth::{AuthService, Role, Sessao, MODULOS_SISTEMA};
use crate::db::{
    atualizar_ativo_cadastro, atualizar_ativo_operador, atualizar_ativo_produto,
    atualizar_cadastro, atualizar_caixa_pdv, atualizar_cotacao_aprovada, atualizar_empresa,
    atualizar_estagio_crm, atualizar_evento_inscritos, atualizar_ordem_producao_concluida,
    atualizar_pagamento_duplicata, atualizar_produto, atualizar_saldo_conta,
    atualizar_status_duplicata, atualizar_status_manifesto, atualizar_status_ordem_servico,
    atualizar_status_pedido, atualizar_tipo_pedido, conectar_e_migrar, inserir_acabamento, inserir_almoxarifado,
    inserir_cadastro, inserir_caixa_pdv, inserir_cenario_financeiro,
    inserir_conhecimento_manifesto, inserir_conta_classificacao, inserir_cotacao_compra,
    inserir_duplicata, inserir_empresa, inserir_evento, inserir_historico_os,
    inserir_historico_pedido, inserir_insumo_os, inserir_interacao_crm,
    inserir_item_ficha_tecnica, inserir_item_pedido, inserir_item_venda_pdv,
    inserir_lancamento_conta, inserir_manifesto, inserir_ocorrencia_rodoviaria, inserir_operador,
    inserir_oportunidade_crm, inserir_ordem_producao, inserir_ordem_servico,
    inserir_parcela_pedido, inserir_pedido, inserir_produto, inserir_transferencia_contas,
    inserir_venda_pdv, listar_acabamentos, listar_acessos, listar_almoxarifados, listar_cadastros,
    listar_caixas_pdv, listar_cenarios_financeiros, listar_contas_classificacao,
    listar_cotacoes_compra, listar_duplicatas, listar_empresas, listar_eventos,
    listar_fichas_tecnicas, listar_lancamentos_conta, listar_manifestos,
    listar_ocorrencias_rodoviarias, listar_operadores, listar_oportunidades_crm,
    listar_ordens_producao, listar_ordens_servico, listar_pedidos, listar_produtos,
    listar_saldos_almoxarifado, listar_saldos_gerais_produto, listar_transferencias_contas,
    listar_vendas_pdv, remover_previsoes_os, remover_previsoes_pedido, salvar_acesso,
    salvar_papeis_cadastro, salvar_saldo_almoxarifado, salvar_saldo_geral_produto, DbConfig,
};
use crate::pdv::{FormaPagamento, ItemPdv, PdvService};
use crate::syscad::{
    formatar_documento, limpar_documento, PapelCadastro, PermissoesPrograma, SysCadService,
};
use crate::syscrm::{EstagioFunil, SysCrmService};
use crate::sysctb::SysCtbService;
use crate::sysestq::{SysEstqService, TipoMovimentacaoEstoque};
use crate::sysext::SysExtService;
use crate::sysfin::{NaturezaLancamento, StatusDuplicata, SysFinService, TipoLancamento};
use crate::sysped::{ItemPedidoComercial, ParcelaPedido, StatusPedido, SysPedService, TipoPedido};
use crate::syssrv::{
    calcular_quantidade_dimensional, validar_datas_os, InsumoOS, StatusOrdemServico, SysSrvService,
    TipoInsumo,
};
use crate::systrans::{ConhecimentoTransporte, StatusManifesto, SysTransService, TipoManifesto};
use crate::updater::{check_for_updates, github_latest_release_url, UpdateStatus, CURRENT_VERSION};

const ACCENT: Color32 = Color32::from_rgb(0, 168, 132);
const BG_DARK: Color32 = Color32::from_rgb(17, 27, 33);
const BG_PANEL: Color32 = Color32::from_rgb(32, 44, 51);
const TEXT_MUTED: Color32 = Color32::from_rgb(134, 150, 160);
const DATA_FILE: &str = "erp_data.json";

fn reatribuir_id_mapa<T>(
    mapa: &mut std::collections::HashMap<u64, T>,
    old_id: u64,
    new_id: u64,
    set_id: impl FnOnce(&mut T, u64),
) -> u64 {
    if old_id != new_id {
        if let Some(mut item) = mapa.remove(&old_id) {
            set_id(&mut item, new_id);
            mapa.insert(new_id, item);
        }
    }
    new_id
}

fn reatribuir_id_vec<T>(
    lista: &mut [T],
    old_id: u64,
    new_id: u64,
    get_id: impl Fn(&T) -> u64,
    set_id: impl FnOnce(&mut T, u64),
) -> u64 {
    if old_id != new_id {
        if let Some(item) = lista.iter_mut().rev().find(|x| get_id(x) == old_id) {
            set_id(item, new_id);
        }
    }
    new_id
}

fn aplicar_aviso_db(base_msg: String, db_err: Option<String>) -> String {
    match db_err {
        Some(err) => format!("{} (aviso PostgreSQL: {})", base_msg, err),
        None => base_msg,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Aba {
    SysCad,
    SysEstq,
    SysPed,
    SysFin,
    SysSrv,
    SysCtb,
    SysTrans,
    SysCrm,
    Pdv,
    SysExt,
    Atualizacoes,
}

impl Aba {
    fn codigo_modulo(&self) -> Option<&'static str> {
        match self {
            Aba::SysCad => Some("SysCad"),
            Aba::SysEstq => Some("SysEstq"),
            Aba::SysPed => Some("SysPed"),
            Aba::SysFin => Some("SysFin"),
            Aba::SysSrv => Some("SysSrv"),
            Aba::SysCtb => Some("SysCtb"),
            Aba::SysTrans => Some("SysTrans"),
            Aba::SysCrm => Some("SysCrm"),
            Aba::Pdv => Some("Pdv"),
            Aba::SysExt => Some("SysExt"),
            Aba::Atualizacoes => None,
        }
    }
}

#[derive(Serialize)]
struct PersistenciaDadosRef<'a> {
    auth: &'a AuthService,
    syscad: &'a SysCadService,
    sysestq: &'a SysEstqService,
    sysped: &'a SysPedService,
    sysfin: &'a SysFinService,
    syssrv: &'a SysSrvService,
    sysctb: &'a SysCtbService,
    systrans: &'a SysTransService,
    syscrm: &'a SysCrmService,
    pdv: &'a PdvService,
    sysext: &'a SysExtService,
}

#[derive(Deserialize)]
struct PersistenciaDados {
    #[serde(default)]
    auth: AuthService,
    syscad: SysCadService,
    sysestq: SysEstqService,
    sysped: SysPedService,
    sysfin: SysFinService,
    syssrv: SysSrvService,
    sysctb: SysCtbService,
    #[serde(default)]
    systrans: SysTransService,
    #[serde(default)]
    syscrm: SysCrmService,
    #[serde(default)]
    pdv: PdvService,
    #[serde(default)]
    sysext: SysExtService,
}

pub struct ErpApp {
    auth: AuthService,
    sessao: Option<Sessao>,
    db_client: Option<postgres::Client>,
    syscad: SysCadService,
    sysestq: SysEstqService,
    sysped: SysPedService,
    sysfin: SysFinService,
    syssrv: SysSrvService,
    sysctb: SysCtbService,
    systrans: SysTransService,
    syscrm: SysCrmService,
    pdv: PdvService,
    sysext: SysExtService,
    aba_ativa: Aba,
    tema_aplicado: bool,

    login_usuario: String,
    login_senha: String,
    mensagem_status: String,

    // SysCad / SysMan
    syscad_subaba: usize, // 0 = Cadastro Unificado, 1 = Empresas, 2 = Operadores
    emp_drawer_aberto: bool,
    emp_edit_id: Option<u64>,
    cad_drawer_aberto: bool,
    cad_edit_id: Option<u64>,
    op_drawer_aberto: bool,
    op_edit_login: Option<String>,
    op_filtro: String,
    op_login: String,
    op_senha: String,
    op_role: Role,
    op_email: String,
    op_emp_padrao: String,
    op_lim_desc: String,
    op_permissoes: Vec<(String, PermissoesPrograma)>,
    emp_razao: String,
    emp_fantasia: String,
    emp_cnpj: String,
    emp_ie: String,
    emp_uf: String,
    emp_end: String,
    emp_num: String,
    emp_cmp: String,
    emp_cep: String,
    emp_fone: String,
    cad_emp_id: String,
    cad_nome: String,
    cad_doc: String,
    cad_doc_seq: String,
    cad_uf: String,
    cad_end: String,
    cad_num: String,
    cad_cmp: String,
    cad_cep: String,
    cad_area: String,
    cad_eh_pf: bool,
    cad_papeis: [bool; 4], // Cliente, Fornecedor, Funcionario, Representante
    cad_filtro: String,

    // SysEstq
    sysestq_subaba: usize, // 0 = Produtos, 1 = Almoxarifados & Saldos
    prod_drawer_aberto: bool,
    prod_edit_id: Option<u64>,
    prod_filtro: String,
    prod_ref: String,
    prod_desc: String,
    prod_desc_red: String,
    prod_un: String,
    prod_neg: bool,
    prod_fat: String,
    almox_nome: String,
    mov_prod_id: String,
    mov_almox_id: String,
    mov_qtd: String,
    mov_tipo_idx: usize,

    // SysPed
    ped_drawer_aberto: bool,
    ped_filtro: String,
    ped_tipo: TipoPedido,
    ped_cad_id: String,
    ped_prod_id: String,
    ped_qtd: String,
    ped_valor: String,
    ped_desc: String,
    ped_num_extr: String,
    ped_prazos: String,
    ped_entr_parc: bool,

    // SysFin
    sysfin_subaba: usize, // 0 = Duplicatas (SysFat), 1 = Lançamentos (SysBcCx), 2 = Transferências (RN-53)
    fin_drawer_aberto: bool,
    fin_parcial_dup_id: Option<u64>,
    fin_parcial_valor: String,
    fin_filtro: String,
    fin_ped_id: String,
    fin_cad_id: String,
    fin_valor: String,
    fin_num_bol: String,
    fin_dta_venc: String,
    lanc_conta_id: String,
    lanc_tipo: TipoLancamento,
    lanc_natureza: NaturezaLancamento,
    lanc_valor: String,
    lanc_hist: String,
    trf_origem_id: String,
    trf_destino_id: String,
    trf_valor: String,
    trf_hist: String,

    // SysSrv
    os_drawer_aberto: bool,
    os_insumo_alvo_id: Option<u64>,
    os_filtro: String,
    os_cad_id: String,
    os_desc: String,
    os_dta_ini: String,
    os_dta_fim: String,
    os_prazos: String,
    os_ins_desc: String,
    os_ins_tipo: TipoInsumo,
    os_ins_qtd: String,
    os_ins_custo: String,
    os_ins_dimensional: bool,
    os_ins_alt: String,
    os_ins_larg: String,
    os_ins_comp: String,

    // SysCtb
    sysctb_subaba: usize, // 0 = Contas, 1 = Cenários
    ctb_drawer_aberto: bool,
    ctb_filtro: String,
    ctb_pai_id: String,
    ctb_codigo: String,
    ctb_desc: String,
    ctb_cenario_nome: String,
    ctb_cenario_base: bool,

    // SysTrans
    trans_drawer_aberto: bool,
    trans_filtro: String,
    trans_tipo: TipoManifesto,
    trans_placa: String,
    trans_motorista: String,

    // SysCrm
    crm_drawer_aberto: bool,
    crm_filtro: String,
    crm_cad_id: String,
    crm_titulo: String,
    crm_valor: String,

    // PDV
    pdv_drawer_aberto: bool,
    pdv_caixa_id: String,
    pdv_forma: FormaPagamento,
    pdv_desc: String,
    pdv_preco: String,
    pdv_pago: String,

    // SysExt (Módulos Complementares)
    sysext_subaba: usize, // 0=SysConf, 1=SysBr, 2=SysBuy, 3=SysPCP, 4=SysTec, 5=SysEvt
    ext_drawer_aberto: bool,
    ext_filtro: String,
    ext_acab_desc: String,
    ext_acab_cor: String,
    ext_acab_mat: String,
    ext_ocor_praca: String,
    ext_ocor_pista: String,
    ext_ocor_desc: String,
    ext_cot_forn_id: String,
    ext_cot_prod_id: String,
    ext_cot_qtd: String,
    ext_cot_vlr: String,
    ext_op_prod_id: String,
    ext_op_qtd: String,
    ext_tec_pai_id: String,
    ext_tec_peca_id: String,
    ext_tec_qtd: String,
    ext_clone_orig_id: String,
    ext_clone_dest_id: String,
    ext_bom_pai_id: String,
    ext_bom_qtd: String,
    ext_evt_nome: String,
    ext_evt_inscrito_id: String,
}

impl Default for ErpApp {
    fn default() -> Self {
        let dados = fs::read_to_string(DATA_FILE)
            .ok()
            .and_then(|s| serde_json::from_str::<PersistenciaDados>(&s).ok());

        let (mut auth, mut syscad, mut sysestq, mut sysped, mut sysfin, mut syssrv, mut sysctb, mut systrans, mut syscrm, mut pdv, mut sysext) = match dados {
            Some(d) => (d.auth, d.syscad, d.sysestq, d.sysped, d.sysfin, d.syssrv, d.sysctb, d.systrans, d.syscrm, d.pdv, d.sysext),
            None => (
                AuthService::new(),
                SysCadService::new(),
                SysEstqService::new(),
                SysPedService::new(),
                SysFinService::new(),
                SysSrvService::new(),
                SysCtbService::new(),
                SysTransService::new(),
                SysCrmService::new(),
                PdvService::new(),
                SysExtService::new(),
            ),
        };

        let (mut db_client, status_inicial) = match DbConfig::from_env() {
            Some(cfg) => match conectar_e_migrar(&cfg.url) {
                Ok(c) => (Some(c), "PostgreSQL conectado e schema verificado.".to_string()),
                Err(e) => (None, format!("PostgreSQL indisponível ({}); usando JSON local.", e)),
            },
            None => (None, "Modo local (erp_data.json). Defina DATABASE_URL para PostgreSQL.".to_string()),
        };

        if let Some(client) = db_client.as_mut() {
            if let Ok(operadores) = listar_operadores(client) {
                for op in operadores {
                    auth.carregar_usuario_db(op);
                }
            }
            if let Ok(acessos) = listar_acessos(client) {
                for (login, modulo, perm) in acessos {
                    auth.carregar_permissao_db(&login, modulo, perm);
                }
            }
            if let Ok(emps) = listar_empresas(client) {
                for emp in emps {
                    syscad.empresas.insert(emp.id, emp);
                }
            }
            if let Ok(cads) = listar_cadastros(client) {
                for mut cad in cads {
                    if cad.papeis.is_empty() {
                        if let Some(local) = syscad.cadastros.get(&cad.id) {
                            cad.papeis = local.papeis.clone();
                        }
                    }
                    if cad.papeis.is_empty() {
                        cad.papeis.insert(PapelCadastro::Cliente);
                    }
                    syscad.cadastros.insert(cad.id, cad);
                }
            }
            if let Ok(prods) = listar_produtos(client) {
                for prod in prods {
                    sysestq.produtos.insert(prod.id, prod);
                }
            }
            if let Ok(almoxs) = listar_almoxarifados(client) {
                for almox in almoxs {
                    sysestq.almoxarifados.insert(almox.id, almox);
                }
            }
            if let Ok(saldos_almox) = listar_saldos_almoxarifado(client) {
                for (k, v) in saldos_almox {
                    sysestq.saldos_almox.insert(k, v);
                }
            }
            if let Ok(saldos_gerais) = listar_saldos_gerais_produto(client) {
                for (k, v) in saldos_gerais {
                    sysestq.saldos_gerais.insert(k, v);
                }
            }
            if let Ok(peds) = listar_pedidos(client) {
                for mut ped in peds {
                    if let Some(local) = sysped.pedidos.get(&ped.id) {
                        if ped.itens.is_empty() {
                            ped.itens = local.itens.clone();
                        }
                        if ped.parcelas.is_empty() {
                            ped.parcelas = local.parcelas.clone();
                        }
                        if ped.historico.is_empty() {
                            ped.historico = local.historico.clone();
                        }
                    }
                    sysped.pedidos.insert(ped.id, ped);
                }
            }
            if let Ok(dups) = listar_duplicatas(client) {
                for dup in dups {
                    sysfin.duplicatas.insert(dup.id, dup);
                }
            }
            if let Ok(lancs) = listar_lancamentos_conta(client) {
                if !lancs.is_empty() {
                    sysfin.lancamentos = lancs;
                }
            }
            if let Ok(trfs) = listar_transferencias_contas(client) {
                if !trfs.is_empty() {
                    sysfin.transferencias = trfs;
                }
            }
            if let Ok(ordens) = listar_ordens_servico(client) {
                for mut os in ordens {
                    if let Some(local) = syssrv.ordens.get(&os.id) {
                        if os.insumos.is_empty() {
                            os.insumos = local.insumos.clone();
                        }
                        if os.historicos.is_empty() {
                            os.historicos = local.historicos.clone();
                        }
                        os.historico_status = local.historico_status.clone();
                    }
                    syssrv.ordens.insert(os.id, os);
                }
            }
            if let Ok(contas) = listar_contas_classificacao(client) {
                for c in contas {
                    sysctb.contas.insert(c.id, c);
                }
            }
            if let Ok(cenarios) = listar_cenarios_financeiros(client) {
                for cen in cenarios {
                    sysctb.cenarios.insert(cen.id, cen);
                }
            }
            if let Ok(manifestos) = listar_manifestos(client) {
                for mut m in manifestos {
                    if m.conhecimentos.is_empty() {
                        if let Some(local) = systrans.manifestos.get(&m.id) {
                            m.conhecimentos = local.conhecimentos.clone();
                        }
                    }
                    systrans.manifestos.insert(m.id, m);
                }
            }
            if let Ok(oportunidades) = listar_oportunidades_crm(client) {
                for mut op in oportunidades {
                    if op.interacoes.is_empty() {
                        if let Some(local) = syscrm.oportunidades.get(&op.id) {
                            op.interacoes = local.interacoes.clone();
                        }
                    }
                    syscrm.oportunidades.insert(op.id, op);
                }
            }
            if let Ok(caixas) = listar_caixas_pdv(client) {
                for c in caixas {
                    pdv.caixas.insert(c.id, c);
                }
            }
            if let Ok(vendas) = listar_vendas_pdv(client) {
                if !vendas.is_empty() {
                    pdv.vendas = vendas;
                }
            }
            if let Ok(acabs) = listar_acabamentos(client) {
                for a in acabs {
                    sysext.acabamentos.insert(a.id, a);
                }
            }
            if let Ok(ocors) = listar_ocorrencias_rodoviarias(client) {
                if !ocors.is_empty() {
                    sysext.ocorrencias = ocors;
                }
            }
            if let Ok(cots) = listar_cotacoes_compra(client) {
                for c in cots {
                    sysext.cotacoes.insert(c.id, c);
                }
            }
            if let Ok(ops) = listar_ordens_producao(client) {
                for op in ops {
                    sysext.ordens_producao.insert(op.id, op);
                }
            }
            if let Ok(fichas) = listar_fichas_tecnicas(client) {
                if !fichas.is_empty() {
                    sysext.fichas_tecnicas = fichas;
                }
            }
            if let Ok(evts) = listar_eventos(client) {
                for ev in evts {
                    sysext.eventos.insert(ev.id, ev);
                }
            }
            syscad.sincronizar_ids();
            sysestq.sincronizar_ids();
            sysped.sincronizar_ids();
            sysfin.sincronizar_ids();
            syssrv.sincronizar_ids();
            sysctb.sincronizar_ids();
            systrans.sincronizar_ids();
            syscrm.sincronizar_ids();
            pdv.sincronizar_ids();
            sysext.sincronizar_ids();
        }

        if !auth.contem_usuario("admin") {
            if let Ok(admin) = auth.cadastrar_operador_completo("admin", "1234", Role::Admin, "", 1, 0.0) {
                if let Some(client) = db_client.as_mut() {
                    let _ = inserir_operador(client, &admin);
                }
            }
        }

        Self {
            auth,
            sessao: None,
            db_client,
            syscad,
            sysestq,
            sysped,
            sysfin,
            syssrv,
            sysctb,
            systrans,
            syscrm,
            pdv,
            sysext,
            aba_ativa: Aba::SysCad,
            tema_aplicado: false,
            login_usuario: "admin".to_string(),
            login_senha: String::new(),
            mensagem_status: status_inicial,
            syscad_subaba: 0,
            emp_drawer_aberto: false,
            emp_edit_id: None,
            cad_drawer_aberto: false,
            cad_edit_id: None,
            op_drawer_aberto: false,
            op_edit_login: None,
            op_filtro: String::new(),
            op_login: String::new(),
            op_senha: String::new(),
            op_role: Role::Operador,
            op_email: String::new(),
            op_emp_padrao: "1".to_string(),
            op_lim_desc: "0.0".to_string(),
            op_permissoes: MODULOS_SISTEMA
                .iter()
                .map(|m| ((*m).to_string(), PermissoesPrograma::total()))
                .collect(),
            emp_razao: String::new(),
            emp_fantasia: String::new(),
            emp_cnpj: String::new(),
            emp_ie: String::new(),
            emp_uf: String::new(),
            emp_end: String::new(),
            emp_num: String::new(),
            emp_cmp: String::new(),
            emp_cep: String::new(),
            emp_fone: String::new(),
            cad_emp_id: "1".to_string(),
            cad_nome: String::new(),
            cad_doc: String::new(),
            cad_doc_seq: String::new(),
            cad_uf: String::new(),
            cad_end: String::new(),
            cad_num: String::new(),
            cad_cmp: String::new(),
            cad_cep: String::new(),
            cad_area: String::new(),
            cad_eh_pf: false,
            cad_papeis: [true, false, false, false],
            cad_filtro: String::new(),
            sysestq_subaba: 0,
            prod_drawer_aberto: false,
            prod_edit_id: None,
            prod_filtro: String::new(),
            prod_ref: String::new(),
            prod_desc: String::new(),
            prod_desc_red: String::new(),
            prod_un: "UN".to_string(),
            prod_neg: false,
            prod_fat: "1.0".to_string(),
            almox_nome: String::new(),
            mov_prod_id: "1".to_string(),
            mov_almox_id: "1".to_string(),
            mov_qtd: "1".to_string(),
            mov_tipo_idx: 0,
            ped_drawer_aberto: false,
            ped_filtro: String::new(),
            ped_tipo: TipoPedido::Venda,
            ped_cad_id: "1".to_string(),
            ped_prod_id: "1".to_string(),
            ped_qtd: "1".to_string(),
            ped_valor: "100.00".to_string(),
            ped_desc: "0.00".to_string(),
            ped_num_extr: String::new(),
            ped_prazos: "30".to_string(),
            ped_entr_parc: false,
            sysfin_subaba: 0,
            fin_drawer_aberto: false,
            fin_parcial_dup_id: None,
            fin_parcial_valor: "50.00".to_string(),
            fin_filtro: String::new(),
            fin_ped_id: "1".to_string(),
            fin_cad_id: "1".to_string(),
            fin_valor: "100.00".to_string(),
            fin_num_bol: String::new(),
            fin_dta_venc: String::new(),
            lanc_conta_id: "1".to_string(),
            lanc_tipo: TipoLancamento::Efetivo,
            lanc_natureza: NaturezaLancamento::Credito,
            lanc_valor: "100.00".to_string(),
            lanc_hist: String::new(),
            trf_origem_id: "1".to_string(),
            trf_destino_id: "2".to_string(),
            trf_valor: "100.00".to_string(),
            trf_hist: String::new(),
            os_drawer_aberto: false,
            os_insumo_alvo_id: None,
            os_filtro: String::new(),
            os_cad_id: "1".to_string(),
            os_desc: String::new(),
            os_dta_ini: String::new(),
            os_dta_fim: String::new(),
            os_prazos: String::new(),
            os_ins_desc: String::new(),
            os_ins_tipo: TipoInsumo::Servico,
            os_ins_qtd: "1.0".to_string(),
            os_ins_custo: "100.00".to_string(),
            os_ins_dimensional: false,
            os_ins_alt: "1.0".to_string(),
            os_ins_larg: "1.0".to_string(),
            os_ins_comp: "1.0".to_string(),
            sysctb_subaba: 0,
            ctb_drawer_aberto: false,
            ctb_filtro: String::new(),
            ctb_pai_id: String::new(),
            ctb_codigo: String::new(),
            ctb_desc: String::new(),
            ctb_cenario_nome: String::new(),
            ctb_cenario_base: false,
            trans_drawer_aberto: false,
            trans_filtro: String::new(),
            trans_tipo: TipoManifesto::Rodoviario,
            trans_placa: String::new(),
            trans_motorista: String::new(),
            crm_drawer_aberto: false,
            crm_filtro: String::new(),
            crm_cad_id: "1".to_string(),
            crm_titulo: String::new(),
            crm_valor: "1000.00".to_string(),
            pdv_drawer_aberto: false,
            pdv_caixa_id: "1".to_string(),
            pdv_forma: FormaPagamento::Dinheiro,
            pdv_desc: String::new(),
            pdv_preco: "10.00".to_string(),
            pdv_pago: "20.00".to_string(),
            sysext_subaba: 0,
            ext_drawer_aberto: false,
            ext_filtro: String::new(),
            ext_acab_desc: String::new(),
            ext_acab_cor: String::new(),
            ext_acab_mat: String::new(),
            ext_ocor_praca: String::new(),
            ext_ocor_pista: String::new(),
            ext_ocor_desc: String::new(),
            ext_cot_forn_id: "1".to_string(),
            ext_cot_prod_id: "1".to_string(),
            ext_cot_qtd: "10".to_string(),
            ext_cot_vlr: "50.00".to_string(),
            ext_op_prod_id: "1".to_string(),
            ext_op_qtd: "10".to_string(),
            ext_tec_pai_id: "1".to_string(),
            ext_tec_peca_id: "2".to_string(),
            ext_tec_qtd: "1".to_string(),
            ext_clone_orig_id: "1".to_string(),
            ext_clone_dest_id: "2".to_string(),
            ext_bom_pai_id: "1".to_string(),
            ext_bom_qtd: "1".to_string(),
            ext_evt_nome: String::new(),
            ext_evt_inscrito_id: "1".to_string(),
        }
    }
}

impl ErpApp {
    fn salvar_dados(&self) {
        let dados = PersistenciaDadosRef {
            auth: &self.auth,
            syscad: &self.syscad,
            sysestq: &self.sysestq,
            sysped: &self.sysped,
            sysfin: &self.sysfin,
            syssrv: &self.syssrv,
            sysctb: &self.sysctb,
            systrans: &self.systrans,
            syscrm: &self.syscrm,
            pdv: &self.pdv,
            sysext: &self.sysext,
        };
        if let Ok(json) = serde_json::to_string_pretty(&dados) {
            let _ = fs::write(DATA_FILE, json);
        }
    }

    fn aplicar_tema(&mut self, ctx: &egui::Context) {
        if self.tema_aplicado {
            return;
        }
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_DARK;
        visuals.window_fill = BG_PANEL;
        visuals.extreme_bg_color = Color32::from_rgb(11, 20, 26);
        visuals.selection.bg_fill = ACCENT;
        visuals.widgets.noninteractive.rounding = Rounding::same(8.0);
        visuals.widgets.inactive.rounding = Rounding::same(8.0);
        visuals.widgets.hovered.rounding = Rounding::same(8.0);
        visuals.widgets.active.rounding = Rounding::same(8.0);
        visuals.widgets.inactive.bg_fill = BG_PANEL;
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 57, 66);
        ctx.set_visuals(visuals);

        let mut style = (*ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(14.0, 8.0);
        ctx.set_style(style);

        self.tema_aplicado = true;
    }

    fn card_frame() -> egui::Frame {
        egui::Frame::none()
            .fill(BG_PANEL)
            .rounding(Rounding::same(10.0))
            .inner_margin(egui::Margin::same(16.0))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
    }

    fn pode_ver(&self, modulo: &str) -> bool {
        self.sessao
            .as_ref()
            .map(|s| self.auth.pode_ver_modulo(&s.login, modulo))
            .unwrap_or(false)
    }

    fn pode_ins(&self, modulo: &str) -> bool {
        self.sessao
            .as_ref()
            .map(|s| self.auth.pode_inserir(&s.login, modulo))
            .unwrap_or(false)
    }

    fn pode_upd(&self, modulo: &str) -> bool {
        self.sessao
            .as_ref()
            .map(|s| self.auth.pode_alterar(&s.login, modulo))
            .unwrap_or(false)
    }

    fn pode_del(&self, modulo: &str) -> bool {
        self.sessao
            .as_ref()
            .map(|s| self.auth.pode_excluir(&s.login, modulo))
            .unwrap_or(false)
    }

    fn carregar_permissoes_para_edicao(&mut self, login: Option<&str>) {
        self.op_permissoes = MODULOS_SISTEMA
            .iter()
            .map(|m| {
                let perm = login
                    .and_then(|l| self.auth.usuarios().get(l))
                    .and_then(|u| u.permissoes.get(*m))
                    .cloned()
                    .unwrap_or_else(PermissoesPrograma::total);
                ((*m).to_string(), perm)
            })
            .collect();
    }
}

impl eframe::App for ErpApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.aplicar_tema(ctx);

        if self.sessao.is_none() {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(90.0);
                    ui.allocate_ui(Vec2::new(360.0, 260.0), |ui| {
                        Self::card_frame().show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new("RustProcessaERP")
                                        .size(24.0)
                                        .strong()
                                        .color(ACCENT),
                                );
                                ui.label(
                                    RichText::new(format!("v{} • Nativo em Rust + egui", CURRENT_VERSION))
                                        .size(12.0)
                                        .color(TEXT_MUTED),
                                );
                            });
                            ui.add_space(16.0);

                            ui.label(RichText::new("Usuário").size(12.0).color(TEXT_MUTED));
                            ui.add(
                                egui::TextEdit::singleline(&mut self.login_usuario)
                                    .desired_width(f32::INFINITY),
                            );
                            ui.add_space(6.0);

                            ui.label(RichText::new("Senha").size(12.0).color(TEXT_MUTED));
                            let resp = ui.add(
                                egui::TextEdit::singleline(&mut self.login_senha)
                                    .password(true)
                                    .desired_width(f32::INFINITY),
                            );
                            ui.add_space(14.0);

                            let enter = resp.lost_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            let btn = ui.add_sized(
                                [ui.available_width(), 36.0],
                                egui::Button::new(RichText::new("Entrar").strong().color(Color32::WHITE))
                                    .fill(ACCENT),
                            );

                            if btn.clicked() || enter {
                                match self.auth.autenticar(&self.login_usuario, &self.login_senha) {
                                    Ok(s) => {
                                        self.sessao = Some(s);
                                        self.mensagem_status = "Autenticado com sucesso.".to_string();
                                    }
                                    Err(e) => {
                                        self.mensagem_status = format!("Erro de login: {:?}", e);
                                    }
                                }
                            }
                            ui.add_space(8.0);
                            ui.label(RichText::new(&self.mensagem_status).size(12.0).color(TEXT_MUTED));
                        });
                    });
                });
            });
            return;
        }

        // Barra lateral estilo ZapFast
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .default_width(210.0)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(17, 27, 33))
                    .inner_margin(egui::Margin::same(14.0))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(35, 48, 56))),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new("ProcessaERP").size(20.0).strong().color(ACCENT));
                if let Some(s) = &self.sessao {
                    ui.label(
                        RichText::new(format!("{} • {:?}", s.login, s.role))
                            .size(12.0)
                            .color(TEXT_MUTED),
                    );
                }
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(8.0);

                let nav = [
                    (Aba::SysCad, "Cadastros (SysCad)"),
                    (Aba::SysEstq, "Estoque (SysEstq)"),
                    (Aba::SysPed, "Pedidos (SysPed)"),
                    (Aba::SysFin, "Financeiro (SysFin)"),
                    (Aba::SysSrv, "Serviços (SysSrv)"),
                    (Aba::SysCtb, "Contábil (SysCtb)"),
                    (Aba::SysTrans, "Transportes (SysTrans)"),
                    (Aba::SysCrm, "CRM (SysCrm)"),
                    (Aba::Pdv, "PDV (Caixa)"),
                    (Aba::SysExt, "Complementares (SysExt)"),
                    (Aba::Atualizacoes, "Atualizações"),
                ];
                let nav_visiveis: Vec<(Aba, &str)> = nav
                    .into_iter()
                    .filter(|(aba, _)| {
                        aba.codigo_modulo()
                            .map(|m| self.pode_ver(m))
                            .unwrap_or(true)
                    })
                    .collect();
                if !nav_visiveis.iter().any(|(a, _)| *a == self.aba_ativa) {
                    if let Some((primeira, _)) = nav_visiveis.first() {
                        self.aba_ativa = *primeira;
                    }
                }
                for (aba, label) in nav_visiveis {
                    let selected = self.aba_ativa == aba;
                    let text = if selected {
                        RichText::new(label).strong().color(Color32::WHITE)
                    } else {
                        RichText::new(label).color(Color32::from_rgb(209, 215, 219))
                    };
                    let btn = egui::Button::new(text)
                        .fill(if selected { ACCENT } else { Color32::TRANSPARENT })
                        .min_size(Vec2::new(ui.available_width(), 34.0));
                    if ui.add(btn).clicked() {
                        self.aba_ativa = aba;
                    }
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if ui
                        .add_sized([ui.available_width(), 32.0], egui::Button::new("Sair"))
                        .clicked()
                    {
                        self.sessao = None;
                        self.login_senha.clear();
                    }
                });
            });

        // Painel principal
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(11, 20, 26))
                    .inner_margin(egui::Margin::same(20.0)),
            )
            .show(ctx, |ui| {
                match self.aba_ativa {
                    Aba::SysCad => {
                        ui.horizontal(|ui| {
                            ui.heading("SysMan + SysCad");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let can_ins = self.pode_ins("SysCad");
                                if self.syscad_subaba == 0 {
                                    if ui.add_enabled(can_ins, egui::Button::new("+ Novo Cadastro").fill(ACCENT)).clicked() {
                                        self.cad_edit_id = None;
                                        self.cad_nome.clear();
                                        self.cad_doc.clear();
                                        self.cad_doc_seq.clear();
                                        self.cad_uf.clear();
                                        self.cad_end.clear();
                                        self.cad_num.clear();
                                        self.cad_cmp.clear();
                                        self.cad_cep.clear();
                                        self.cad_area.clear();
                                        self.cad_eh_pf = false;
                                        self.cad_papeis = [true, false, false, false];
                                        self.cad_drawer_aberto = true;
                                    }
                                } else if self.syscad_subaba == 1 {
                                    if ui.add_enabled(can_ins, egui::Button::new("+ Nova Empresa").fill(ACCENT)).clicked() {
                                        self.emp_edit_id = None;
                                        self.emp_razao.clear();
                                        self.emp_fantasia.clear();
                                        self.emp_cnpj.clear();
                                        self.emp_ie.clear();
                                        self.emp_uf.clear();
                                        self.emp_end.clear();
                                        self.emp_num.clear();
                                        self.emp_cmp.clear();
                                        self.emp_cep.clear();
                                        self.emp_fone.clear();
                                        self.emp_drawer_aberto = true;
                                    }
                                } else if ui.add_enabled(can_ins, egui::Button::new("+ Novo Operador").fill(ACCENT)).clicked() {
                                    self.op_edit_login = None;
                                    self.op_login.clear();
                                    self.op_senha.clear();
                                    self.op_role = Role::Operador;
                                    self.op_email.clear();
                                    self.op_emp_padrao = "1".to_string();
                                    self.op_lim_desc = "0.0".to_string();
                                    self.carregar_permissoes_para_edicao(None);
                                    self.op_drawer_aberto = true;
                                }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.syscad_subaba, 0, "Cadastro Unificado");
                            ui.selectable_value(&mut self.syscad_subaba, 1, "Empresas");
                            ui.selectable_value(&mut self.syscad_subaba, 2, "Operadores (SysMan)");
                        });
                        ui.add_space(8.0);

                        if self.syscad_subaba == 0 {
                            Self::card_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Buscar:");
                                    ui.add(egui::TextEdit::singleline(&mut self.cad_filtro).hint_text("Nome ou documento...").desired_width(260.0));
                                });
                                ui.separator();
                                let filtro = self.cad_filtro.to_lowercase();
                                let mut cads_ord: Vec<_> = self.syscad.cadastros.values().cloned().collect();
                                cads_ord.sort_by_key(|c| c.id);
                                let mut toggle_id: Option<(u64, bool)> = None;
                                let mut editar_cad: Option<u64> = None;
                                let can_upd = self.pode_upd("SysCad");
                                let can_del = self.pode_del("SysCad");
                                egui::Grid::new("grid_syscad").striped(true).num_columns(7).show(ui, |ui| {
                                    ui.strong("ID");
                                    ui.strong("Emp");
                                    ui.strong("Nome/Razão");
                                    ui.strong("CPF/CNPJ");
                                    ui.strong("Papéis");
                                    ui.strong("Status");
                                    ui.strong("Ações");
                                    ui.end_row();
                                    for c in cads_ord {
                                        if !filtro.is_empty()
                                            && !c.nome_razao.to_lowercase().contains(&filtro)
                                            && !c.documento.to_lowercase().contains(&filtro)
                                        {
                                            continue;
                                        }
                                        let mut papeis_lbl: Vec<&str> = Vec::new();
                                        if c.papeis.contains(&PapelCadastro::Cliente) { papeis_lbl.push("Cli"); }
                                        if c.papeis.contains(&PapelCadastro::Fornecedor) { papeis_lbl.push("Forn"); }
                                        if c.papeis.contains(&PapelCadastro::Funcionario) { papeis_lbl.push("Func"); }
                                        if c.papeis.contains(&PapelCadastro::Representante) { papeis_lbl.push("Rep"); }

                                        ui.label(format!("#{}", c.id));
                                        ui.label(format!("{}", c.empresa_id));
                                        ui.label(&c.nome_razao);
                                        ui.label(formatar_documento(&c.documento, c.documento.len() <= 11));
                                        ui.label(papeis_lbl.join(", "));
                                        ui.label(if c.ativo { "Ativo" } else { "Inativo" });
                                        ui.horizontal(|ui| {
                                            if ui.add_enabled(can_upd, egui::Button::new("Editar")).clicked() {
                                                editar_cad = Some(c.id);
                                            }
                                            let btn_lbl = if c.ativo { "Inativar" } else { "Reativar" };
                                            let can_toggle = if c.ativo { can_del } else { can_upd };
                                            if ui.add_enabled(can_toggle, egui::Button::new(btn_lbl)).clicked() {
                                                toggle_id = Some((c.id, !c.ativo));
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                                if let Some(id) = editar_cad {
                                    if let Some(c) = self.syscad.cadastros.get(&id) {
                                        self.cad_edit_id = Some(id);
                                        self.cad_emp_id = c.empresa_id.to_string();
                                        self.cad_nome = c.nome_razao.clone();
                                        self.cad_eh_pf = c.documento.len() <= 11;
                                        self.cad_doc = formatar_documento(&c.documento, self.cad_eh_pf);
                                        self.cad_doc_seq = c.documento_secundario.clone();
                                        self.cad_uf = c.uf.clone();
                                        self.cad_end = c.endereco.clone();
                                        self.cad_num = c.numero.clone();
                                        self.cad_cmp = c.complemento.clone();
                                        self.cad_cep = c.cep.clone();
                                        self.cad_area = c.area_atuacao.clone();
                                        self.cad_papeis = [
                                            c.papeis.contains(&PapelCadastro::Cliente),
                                            c.papeis.contains(&PapelCadastro::Fornecedor),
                                            c.papeis.contains(&PapelCadastro::Funcionario),
                                            c.papeis.contains(&PapelCadastro::Representante),
                                        ];
                                        self.cad_drawer_aberto = true;
                                    }
                                }
                                if let Some((id, novo_ativo)) = toggle_id {
                                    if let Some(c) = self.syscad.cadastros.get_mut(&id) {
                                        c.ativo = novo_ativo;
                                    }
                                    if let Some(client) = self.db_client.as_mut() {
                                        let _ = atualizar_ativo_cadastro(client, id as i64, novo_ativo);
                                    }
                                    self.mensagem_status = format!(
                                        "Cadastro #{} {}.",
                                        id,
                                        if novo_ativo { "reativado" } else { "inativado" }
                                    );
                                    self.salvar_dados();
                                }
                            });
                        } else if self.syscad_subaba == 1 {
                            Self::card_frame().show(ui, |ui| {
                                let mut empresas_ord: Vec<_> = self.syscad.empresas.values().cloned().collect();
                                empresas_ord.sort_by_key(|e| e.id);
                                let mut editar_emp: Option<(u64, String, String)> = None;
                                let can_upd = self.pode_upd("SysCad");
                                egui::Grid::new("grid_empresas").striped(true).num_columns(4).show(ui, |ui| {
                                    ui.strong("ID");
                                    ui.strong("Razão Social");
                                    ui.strong("CNPJ");
                                    ui.strong("Ação");
                                    ui.end_row();
                                    for emp in empresas_ord {
                                        ui.label(format!("#{}", emp.id));
                                        ui.label(&emp.razao_social);
                                        ui.label(formatar_documento(&emp.cnpj, false));
                                        if ui.add_enabled(can_upd, egui::Button::new("Editar")).clicked() {
                                            editar_emp = Some((emp.id, emp.razao_social.clone(), emp.cnpj.clone()));
                                        }
                                        ui.end_row();
                                    }
                                });
                                if let Some((id, razao, cnpj)) = editar_emp {
                                    if let Some(emp) = self.syscad.empresas.get(&id) {
                                        self.emp_edit_id = Some(id);
                                        self.emp_razao = razao;
                                        self.emp_fantasia = emp.nome_fantasia.clone();
                                        self.emp_cnpj = formatar_documento(&cnpj, false);
                                        self.emp_ie = emp.inscricao_estadual.clone();
                                        self.emp_uf = emp.uf.clone();
                                        self.emp_end = emp.endereco.clone();
                                        self.emp_num = emp.numero.clone();
                                        self.emp_cmp = emp.complemento.clone();
                                        self.emp_cep = emp.cep.clone();
                                        self.emp_fone = emp.telefone_comercial.clone();
                                        self.emp_drawer_aberto = true;
                                    }
                                }
                            });
                        } else {
                            Self::card_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Buscar:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.op_filtro)
                                            .hint_text("Login ou e-mail...")
                                            .desired_width(260.0),
                                    );
                                });
                                ui.separator();
                                let filtro = self.op_filtro.to_lowercase();
                                let mut ops_ord: Vec<_> = self.auth.usuarios().values().cloned().collect();
                                ops_ord.sort_by(|a, b| a.login.cmp(&b.login));
                                let mut editar_op: Option<String> = None;
                                let mut toggle_op: Option<(String, bool)> = None;
                                let can_upd = self.pode_upd("SysCad");
                                let can_del = self.pode_del("SysCad");
                                egui::Grid::new("grid_operadores").striped(true).num_columns(7).show(ui, |ui| {
                                    ui.strong("Login");
                                    ui.strong("Perfil");
                                    ui.strong("E-mail");
                                    ui.strong("Emp. Padrão");
                                    ui.strong("Lim. Desc.%");
                                    ui.strong("Status");
                                    ui.strong("Ações");
                                    ui.end_row();
                                    for op in ops_ord {
                                        if !filtro.is_empty()
                                            && !op.login.to_lowercase().contains(&filtro)
                                            && !op.email.to_lowercase().contains(&filtro)
                                        {
                                            continue;
                                        }
                                        ui.label(&op.login);
                                        ui.label(op.role.as_str());
                                        ui.label(if op.email.is_empty() { "-" } else { &op.email });
                                        ui.label(format!("#{}", op.empresa_padrao_id));
                                        ui.label(format!("{:.1}%", op.limite_desconto));
                                        ui.label(if op.ativo { "Ativo" } else { "Inativo" });
                                        ui.horizontal(|ui| {
                                            if ui.add_enabled(can_upd, egui::Button::new("Editar")).clicked() {
                                                editar_op = Some(op.login.clone());
                                            }
                                            let lbl = if op.ativo { "Inativar" } else { "Reativar" };
                                            let can_toggle = if op.ativo { can_del } else { can_upd };
                                            if ui.add_enabled(can_toggle, egui::Button::new(lbl)).clicked() {
                                                toggle_op = Some((op.login.clone(), !op.ativo));
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                                if let Some(login) = editar_op {
                                    if let Some(op) = self.auth.usuarios().get(&login).cloned() {
                                        self.op_edit_login = Some(op.login.clone());
                                        self.op_login = op.login;
                                        self.op_senha.clear();
                                        self.op_role = op.role;
                                        self.op_email = op.email;
                                        self.op_emp_padrao = op.empresa_padrao_id.to_string();
                                        self.op_lim_desc = format!("{:.1}", op.limite_desconto);
                                        self.carregar_permissoes_para_edicao(Some(&login));
                                        self.op_drawer_aberto = true;
                                    }
                                }
                                if let Some((login, novo_ativo)) = toggle_op {
                                    let eh_proprio = self
                                        .sessao
                                        .as_ref()
                                        .map(|s| s.login.as_str())
                                        == Some(login.as_str());
                                    if !novo_ativo && eh_proprio {
                                        self.mensagem_status =
                                            "Não é possível inativar o operador conectado na sessão atual."
                                                .to_string();
                                    } else {
                                        let res = if novo_ativo {
                                            self.auth.reativar_usuario(&login)
                                        } else {
                                            self.auth.inativar_usuario(&login)
                                        };
                                        match res {
                                            Ok(()) => {
                                                if let Some(client) = self.db_client.as_mut() {
                                                    let _ = atualizar_ativo_operador(
                                                        client,
                                                        &login,
                                                        novo_ativo,
                                                    );
                                                }
                                                self.mensagem_status = format!(
                                                    "Operador '{}' {}.",
                                                    login,
                                                    if novo_ativo { "reativado" } else { "inativado" }
                                                );
                                                self.salvar_dados();
                                            }
                                            Err(e) => {
                                                self.mensagem_status = format!("Erro: {:?}", e);
                                            }
                                        }
                                    }
                                }
                            });
                        }
                    }
                    Aba::SysEstq => {
                        ui.horizontal(|ui| {
                            ui.heading("SysEstq — Produtos e Estoques");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if self.sysestq_subaba == 0
                                    && ui
                                        .add_enabled(
                                            self.pode_ins("SysEstq"),
                                            egui::Button::new("+ Novo Produto").fill(ACCENT),
                                        )
                                        .clicked()
                                {
                                    self.prod_edit_id = None;
                                    self.prod_ref.clear();
                                    self.prod_desc.clear();
                                    self.prod_desc_red.clear();
                                    self.prod_un = "UN".to_string();
                                    self.prod_neg = false;
                                    self.prod_fat = "1.0".to_string();
                                    self.prod_drawer_aberto = true;
                                }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.sysestq_subaba, 0, "Produtos");
                            ui.selectable_value(&mut self.sysestq_subaba, 1, "Almoxarifados & Saldos");
                        });
                        ui.add_space(8.0);

                        if self.sysestq_subaba == 0 {
                            Self::card_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Buscar:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.prod_filtro)
                                            .hint_text("Referência ou descrição...")
                                            .desired_width(260.0),
                                    );
                                });
                                ui.separator();
                                let filtro = self.prod_filtro.to_lowercase();
                                let mut prods_ord: Vec<_> = self.sysestq.produtos.values().cloned().collect();
                                prods_ord.sort_by_key(|p| p.id);
                                let mut editar_prod: Option<u64> = None;
                                let mut toggle_prod: Option<(u64, bool)> = None;
                                let can_upd = self.pode_upd("SysEstq");
                                let can_del = self.pode_del("SysEstq");
                                egui::Grid::new("grid_produtos").striped(true).num_columns(6).show(ui, |ui| {
                                    ui.strong("ID");
                                    ui.strong("Referência");
                                    ui.strong("Descrição");
                                    ui.strong("Un");
                                    ui.strong("Status");
                                    ui.strong("Ações");
                                    ui.end_row();
                                    for p in prods_ord {
                                        if !filtro.is_empty()
                                            && !p.referencia.to_lowercase().contains(&filtro)
                                            && !p.descricao.to_lowercase().contains(&filtro)
                                        {
                                            continue;
                                        }
                                        ui.label(format!("#{}", p.id));
                                        ui.label(&p.referencia);
                                        ui.label(&p.descricao);
                                        ui.label(&p.unidade);
                                        ui.label(if p.ativo { "Ativo" } else { "Inativo" });
                                        ui.horizontal(|ui| {
                                            if ui.add_enabled(can_upd, egui::Button::new("Editar")).clicked() {
                                                editar_prod = Some(p.id);
                                            }
                                            let lbl = if p.ativo { "Inativar" } else { "Reativar" };
                                            let can_toggle = if p.ativo { can_del } else { can_upd };
                                            if ui.add_enabled(can_toggle, egui::Button::new(lbl)).clicked() {
                                                toggle_prod = Some((p.id, !p.ativo));
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                                if let Some(id) = editar_prod {
                                    if let Some(p) = self.sysestq.produtos.get(&id) {
                                        self.prod_edit_id = Some(id);
                                        self.prod_ref = p.referencia.clone();
                                        self.prod_desc = p.descricao.clone();
                                        self.prod_desc_red = p.descricao_reduzida.clone();
                                        self.prod_un = p.unidade.clone();
                                        self.prod_neg = p.permite_negativo;
                                        self.prod_fat = format!("{}", p.fator_conversao);
                                        self.prod_drawer_aberto = true;
                                    }
                                }
                                if let Some((id, novo_ativo)) = toggle_prod {
                                    if let Some(p) = self.sysestq.produtos.get_mut(&id) {
                                        p.ativo = novo_ativo;
                                    }
                                    if let Some(client) = self.db_client.as_mut() {
                                        let _ = atualizar_ativo_produto(client, id as i64, novo_ativo);
                                    }
                                    self.mensagem_status = format!(
                                        "Produto #{} {}.",
                                        id,
                                        if novo_ativo { "reativado" } else { "inativado" }
                                    );
                                    self.salvar_dados();
                                }
                            });
                        } else {
                            Self::card_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Novo Almoxarifado:");
                                    ui.text_edit_singleline(&mut self.almox_nome);
                                    if ui.add(egui::Button::new("Criar").fill(ACCENT)).clicked() {
                                        let a = self.sysestq.criar_almoxarifado(1, &self.almox_nome);
                                        let mut id_final = a.id;
                                        let mut db_err = None;
                                        if let Some(client) = self.db_client.as_mut() {
                                            match inserir_almoxarifado(client, 1, &a.nome) {
                                                Ok(db_id) => {
                                                    id_final = reatribuir_id_mapa(
                                                        &mut self.sysestq.almoxarifados,
                                                        a.id,
                                                        db_id as u64,
                                                        |item, nid| item.id = nid,
                                                    );
                                                    self.sysestq.sincronizar_ids();
                                                }
                                                Err(e) => db_err = Some(e.to_string()),
                                            }
                                        }
                                        self.mensagem_status = aplicar_aviso_db(
                                            format!("Almoxarifado #{} criado.", id_final),
                                            db_err,
                                        );
                                        self.almox_nome.clear();
                                        self.salvar_dados();
                                    }
                                });
                                ui.separator();
                                ui.horizontal(|ui| {
                                    let catalogo = TipoMovimentacaoEstoque::catalogo_padrao();
                                    let idx = self.mov_tipo_idx.min(catalogo.len().saturating_sub(1));
                                    ui.label("Prod ID:");
                                    ui.add(egui::TextEdit::singleline(&mut self.mov_prod_id).desired_width(45.0));
                                    ui.label("Almox ID:");
                                    ui.add(egui::TextEdit::singleline(&mut self.mov_almox_id).desired_width(45.0));
                                    ui.label("Qtd:");
                                    ui.add(egui::TextEdit::singleline(&mut self.mov_qtd).desired_width(55.0));
                                    egui::ComboBox::from_id_salt("cb_tipo_mov_rn43")
                                        .selected_text(&catalogo[idx].descricao)
                                        .show_ui(ui, |ui| {
                                            for (i, t) in catalogo.iter().enumerate() {
                                                ui.selectable_value(&mut self.mov_tipo_idx, i, &t.descricao);
                                            }
                                        });
                                    if ui
                                        .add_enabled(
                                            self.pode_upd("SysEstq"),
                                            egui::Button::new("Movimentar (RN-43)").fill(ACCENT),
                                        )
                                        .clicked()
                                    {
                                        let pid = self.mov_prod_id.parse::<u64>().unwrap_or(1);
                                        let aid = self.mov_almox_id.parse::<u64>().unwrap_or(1);
                                        let qtd = self.mov_qtd.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                        let tipo = &catalogo[self.mov_tipo_idx.min(catalogo.len().saturating_sub(1))];
                                        match self.sysestq.movimentar(pid, aid, qtd, tipo) {
                                            Ok(()) => {
                                                let mut db_err = None;
                                                let s_almox = self.sysestq.saldos_almox.get(&(pid, aid)).cloned();
                                                let s_geral = self.sysestq.saldos_gerais.get(&pid).cloned();
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Some(sa) = s_almox.as_ref() {
                                                        if let Err(e) = salvar_saldo_almoxarifado(client, pid as i64, aid as i64, sa) {
                                                            db_err = Some(e.to_string());
                                                        }
                                                    }
                                                    if let Some(sg) = s_geral.as_ref() {
                                                        if let Err(e) = salvar_saldo_geral_produto(client, pid as i64, sg) {
                                                            db_err.get_or_insert_with(|| e.to_string());
                                                        }
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Movimentação '{}' registrada.", tipo.codigo),
                                                    db_err,
                                                );
                                                self.salvar_dados();
                                            }
                                            Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                        }
                                    }
                                });
                            });
                            ui.add_space(10.0);
                            Self::card_frame().show(ui, |ui| {
                                egui::Grid::new("grid_sysestq").striped(true).num_columns(6).show(ui, |ui| {
                                    ui.strong("Prod/Almox");
                                    ui.strong("Físico");
                                    ui.strong("Reserva");
                                    ui.strong("Garantia");
                                    ui.strong("Quarentena");
                                    ui.strong("Ped. Aberto");
                                    ui.end_row();
                                    for ((pid, aid), s) in &self.sysestq.saldos_almox {
                                        let ped_ab = self.sysestq.saldos_gerais.get(pid).map(|g| g.pedido_aberto).unwrap_or(0.0);
                                        ui.label(format!("P{} / A{}", pid, aid));
                                        ui.label(format!("{:.2}", s.fisico));
                                        ui.label(format!("{:.2}", s.reserva));
                                        ui.label(format!("{:.2}", s.garantia));
                                        ui.label(format!("{:.2}", s.quarentena));
                                        ui.label(format!("{:.2}", ped_ab));
                                        ui.end_row();
                                    }
                                });
                            });
                        }
                    }
                    Aba::SysPed => {
                        #[derive(Clone, Copy)]
                        enum AcaoPedido {
                            Promover,
                            Liberar,
                            Faturar,
                            Cancelar,
                        }

                        ui.horizontal(|ui| {
                            ui.heading("SysPed — Pedidos Comerciais");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add_enabled(self.pode_ins("SysPed"), egui::Button::new("+ Novo Pedido").fill(ACCENT)).clicked() {
                                    self.ped_num_extr.clear();
                                    self.ped_desc = "0.00".to_string();
                                    self.ped_entr_parc = false;
                                    self.ped_drawer_aberto = true;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Buscar:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.ped_filtro)
                                        .hint_text("ID, cadastro ou nº externo...")
                                        .desired_width(260.0),
                                );
                            });
                            ui.separator();
                            let filtro = self.ped_filtro.to_lowercase();
                            let mut peds_ord: Vec<_> = self.sysped.pedidos.values().cloned().collect();
                            peds_ord.sort_by_key(|p| p.id);
                            let mut acao: Option<(u64, AcaoPedido)> = None;
                            let can_upd = self.pode_upd("SysPed");
                            let can_del = self.pode_del("SysPed");
                            egui::Grid::new("grid_sysped").striped(true).num_columns(7).show(ui, |ui| {
                                ui.strong("ID");
                                ui.strong("Tipo");
                                ui.strong("Cadastro");
                                ui.strong("Nº Ext.");
                                ui.strong("Status");
                                ui.strong("Total");
                                ui.strong("Ações");
                                ui.end_row();
                                for p in peds_ord {
                                    if !filtro.is_empty()
                                        && !p.id.to_string().contains(&filtro)
                                        && !p.cadastro_id.to_string().contains(&filtro)
                                        && !p.numero_externo.to_lowercase().contains(&filtro)
                                    {
                                        continue;
                                    }
                                    ui.label(format!("#{}", p.id));
                                    ui.label(p.tipo.as_str());
                                    ui.label(format!("Cad #{}", p.cadastro_id));
                                    ui.label(&p.numero_externo);
                                    ui.label(p.status.as_str());
                                    ui.label(format!("R$ {:.2}", p.total()));
                                    ui.horizontal(|ui| {
                                        if p.tipo == TipoPedido::Orcamento && p.status == StatusPedido::Aberto {
                                            if ui.add_enabled(can_upd, egui::Button::new("Promover Venda")).clicked() {
                                                acao = Some((p.id, AcaoPedido::Promover));
                                            }
                                        }
                                        if ui.button("Liberar").clicked() {
                                            acao = Some((p.id, AcaoPedido::Liberar));
                                        }
                                        if ui.button("Faturar").clicked() {
                                            acao = Some((p.id, AcaoPedido::Faturar));
                                        }
                                        if ui.add_enabled(can_del, egui::Button::new("Cancelar")).clicked() {
                                            acao = Some((p.id, AcaoPedido::Cancelar));
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                            if let Some((id, op_ped)) = acao {
                                let op = self.sessao.as_ref().map(|s| s.login.as_str()).unwrap_or("admin");
                                if matches!(op_ped, AcaoPedido::Promover) {
                                    match self.sysped.promover_orcamento(id, op) {
                                        Ok(()) => {
                                            let mut db_err = None;
                                            if let Some(client) = self.db_client.as_mut() {
                                                if let Err(e) = atualizar_tipo_pedido(client, id as i64, "Venda") {
                                                    db_err = Some(e.to_string());
                                                } else if let Err(e) = inserir_historico_pedido(
                                                    client,
                                                    id as i64,
                                                    "Promovido para Venda",
                                                    op,
                                                ) {
                                                    db_err = Some(e.to_string());
                                                }
                                            }
                                            self.mensagem_status = aplicar_aviso_db(
                                                format!("Orçamento #{} promovido para Pedido de Venda.", id),
                                                db_err,
                                            );
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    }
                                } else {
                                    let mut db_err_fat = None;
                                    let (res, novo_status) = match op_ped {
                                        AcaoPedido::Promover => unreachable!(),
                                        AcaoPedido::Liberar => {
                                            let r = self.sysped.liberar_pedido(id, op);
                                            if r.is_ok() {
                                                let total = self
                                                    .sysped
                                                    .pedidos
                                                    .get(&id)
                                                    .map(|p| p.total())
                                                    .unwrap_or(0.0);
                                                self.sysfin.atualizar_previsao_pedido(1, 1, id, total);
                                                let prev = self
                                                    .sysfin
                                                    .lancamentos
                                                    .iter()
                                                    .rev()
                                                    .find(|l| {
                                                        l.pedido_id == Some(id)
                                                            && l.tipo == TipoLancamento::Previsao
                                                    })
                                                    .cloned();
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Err(e) = remover_previsoes_pedido(client, id as i64) {
                                                        db_err_fat = Some(e.to_string());
                                                    } else if let Some(p_lanc) = prev {
                                                        match inserir_lancamento_conta(client, &p_lanc) {
                                                            Ok(db_id) => {
                                                                reatribuir_id_vec(
                                                                    &mut self.sysfin.lancamentos,
                                                                    p_lanc.id,
                                                                    db_id as u64,
                                                                    |item| item.id,
                                                                    |item, nid| item.id = nid,
                                                                );
                                                                self.sysfin.sincronizar_ids();
                                                            }
                                                            Err(e) => db_err_fat = Some(e.to_string()),
                                                        }
                                                    }
                                                }
                                            }
                                            (r, "Liberado")
                                        }
                                        AcaoPedido::Faturar => {
                                            let (total, cad_id) = self
                                                .sysped
                                                .pedidos
                                                .get(&id)
                                                .map(|p| (p.total(), p.cadastro_id))
                                                .unwrap_or((0.0, 1));
                                            let parcela = ParcelaPedido {
                                                numero: 1,
                                                valor: total,
                                                dias_vencimento: 30,
                                            };
                                            let r = self.sysped.faturar_pedido(
                                                id,
                                                vec![parcela.clone()],
                                                op,
                                            );
                                            if r.is_ok() {
                                                self.sysfin.atualizar_previsao_pedido(1, 1, id, 0.0);
                                                if let Some(client) = self.db_client.as_mut() {
                                                    let _ = remover_previsoes_pedido(client, id as i64);
                                                    if let Err(e) = inserir_parcela_pedido(client, id as i64, &parcela) {
                                                        db_err_fat = Some(e.to_string());
                                                    }
                                                }
                                                // Regra do Delphi: faturamento gera duplicata automaticamente no SysFin
                                                if let Ok(dup) = self.sysfin.emitir_duplicata(1, id, cad_id, 1, total) {
                                                    if let Some(client) = self.db_client.as_mut() {
                                                        match inserir_duplicata(
                                                            client,
                                                            1,
                                                            id as i64,
                                                            cad_id as i64,
                                                            1,
                                                            total,
                                                            "",
                                                            "",
                                                            "Aberta",
                                                        ) {
                                                            Ok(db_id) => {
                                                                reatribuir_id_mapa(
                                                                    &mut self.sysfin.duplicatas,
                                                                    dup.id,
                                                                    db_id as u64,
                                                                    |item, nid| item.id = nid,
                                                                );
                                                                self.sysfin.sincronizar_ids();
                                                            }
                                                            Err(e) => {
                                                                db_err_fat.get_or_insert_with(|| e.to_string());
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            (r, "Faturado")
                                        }
                                        AcaoPedido::Cancelar => {
                                            let r = self.sysped.cancelar_pedido(id, op);
                                            if r.is_ok() {
                                                self.sysfin.atualizar_previsao_pedido(1, 1, id, 0.0);
                                                if let Some(client) = self.db_client.as_mut() {
                                                    let _ = remover_previsoes_pedido(client, id as i64);
                                                }
                                            }
                                            (r, "Cancelado")
                                        }
                                    };
                                    match res {
                                        Ok(()) => {
                                            let mut db_err = db_err_fat;
                                            if let Some(client) = self.db_client.as_mut() {
                                                if let Err(e) = atualizar_status_pedido(client, id as i64, novo_status) {
                                                    db_err.get_or_insert_with(|| e.to_string());
                                                } else if let Err(e) = inserir_historico_pedido(client, id as i64, novo_status, op) {
                                                    db_err.get_or_insert_with(|| e.to_string());
                                                }
                                            }
                                            self.mensagem_status = aplicar_aviso_db(
                                                format!("Pedido #{} -> {}.", id, novo_status),
                                                db_err,
                                            );
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    }
                                }
                            }
                        });
                    }
                    Aba::SysFin => {
                        #[derive(Clone, Copy)]
                        enum AcaoDup {
                            Baixar,
                            Cancelar,
                        }

                        ui.horizontal(|ui| {
                            ui.heading("SysFat + SysBcCx — Duplicatas e Lançamentos");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let btn_lbl = match self.sysfin_subaba {
                                    0 => "+ Nova Duplicata",
                                    1 => "+ Novo Lançamento",
                                    _ => "+ Nova Transferência",
                                };
                                if ui.add_enabled(self.pode_ins("SysFin"), egui::Button::new(btn_lbl).fill(ACCENT)).clicked() {
                                    match self.sysfin_subaba {
                                        0 => {
                                            self.fin_parcial_dup_id = None;
                                            self.fin_num_bol.clear();
                                            self.fin_dta_venc.clear();
                                        }
                                        1 => {
                                            self.lanc_hist.clear();
                                            self.lanc_valor = "100.00".to_string();
                                        }
                                        _ => {
                                            self.trf_hist.clear();
                                            self.trf_valor = "100.00".to_string();
                                        }
                                    }
                                    self.fin_drawer_aberto = true;
                                }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.sysfin_subaba, 0, "Duplicatas (SysFat)");
                            ui.selectable_value(&mut self.sysfin_subaba, 1, "Lançamentos (SysBcCx)");
                            ui.selectable_value(&mut self.sysfin_subaba, 2, "Transferências (RN-53)");
                        });
                        ui.add_space(8.0);
                        if self.sysfin_subaba == 0 {
                            Self::card_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Buscar:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.fin_filtro)
                                            .hint_text("ID, pedido ou boleto...")
                                            .desired_width(260.0),
                                    );
                                });
                                ui.separator();
                                let filtro = self.fin_filtro.to_lowercase();
                                let mut dups_ord: Vec<_> = self.sysfin.duplicatas.values().cloned().collect();
                                dups_ord.sort_by_key(|d| d.id);
                                let mut acao: Option<(u64, AcaoDup)> = None;
                                let mut abrir_parcial_dup: Option<(u64, f64)> = None;
                                let can_upd = self.pode_upd("SysFin");
                                let can_del = self.pode_del("SysFin");
                                egui::Grid::new("grid_sysfin").striped(true).num_columns(8).show(ui, |ui| {
                                    ui.strong("ID");
                                    ui.strong("Pedido");
                                    ui.strong("Boleto");
                                    ui.strong("Vencimento");
                                    ui.strong("Valor");
                                    ui.strong("Pago / Saldo");
                                    ui.strong("Status");
                                    ui.strong("Ações");
                                    ui.end_row();
                                    for d in dups_ord {
                                        if !filtro.is_empty()
                                            && !d.id.to_string().contains(&filtro)
                                            && !d.pedido_id.to_string().contains(&filtro)
                                            && !d.numero_boleto.to_lowercase().contains(&filtro)
                                        {
                                            continue;
                                        }
                                        let status_lbl = if d.flag_parcial && d.status == StatusDuplicata::Aberta {
                                            "Aberta [PARC]"
                                        } else {
                                            d.status.as_str()
                                        };
                                        ui.label(format!("#{}", d.id));
                                        ui.label(format!("Ped #{}", d.pedido_id));
                                        ui.label(&d.numero_boleto);
                                        ui.label(&d.data_vencimento);
                                        ui.label(format!("R$ {:.2}", d.valor));
                                        ui.label(format!("R$ {:.2} / R$ {:.2}", d.valor_pago, d.saldo_aberto()));
                                        ui.label(status_lbl);
                                        ui.horizontal(|ui| {
                                            if d.status == StatusDuplicata::Aberta {
                                                if ui
                                                    .add_enabled(can_upd, egui::Button::new("Baixa Parcial"))
                                                    .clicked()
                                                {
                                                    abrir_parcial_dup = Some((d.id, d.saldo_aberto()));
                                                }
                                                if ui
                                                    .add_enabled(can_upd, egui::Button::new("Baixar Total"))
                                                    .clicked()
                                                {
                                                    acao = Some((d.id, AcaoDup::Baixar));
                                                }
                                                if d.valor_pago <= 0.0
                                                    && ui
                                                        .add_enabled(can_del, egui::Button::new("Cancelar"))
                                                        .clicked()
                                                {
                                                    acao = Some((d.id, AcaoDup::Cancelar));
                                                }
                                            } else {
                                                ui.label("-");
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                                if let Some((dup_id, saldo)) = abrir_parcial_dup {
                                    self.fin_parcial_dup_id = Some(dup_id);
                                    self.fin_parcial_valor = format!("{:.2}", (saldo * 0.5).max(1.0).min(saldo));
                                    self.fin_drawer_aberto = true;
                                }
                                if let Some((id, op_dup)) = acao {
                                    match op_dup {
                                        AcaoDup::Baixar => match self.sysfin.baixar_duplicata(id, 1) {
                                            Ok(lanc) => {
                                                let (vlr_pago, flag_parc) = self
                                                    .sysfin
                                                    .duplicatas
                                                    .get(&id)
                                                    .map(|d| (d.valor_pago, d.flag_parcial))
                                                    .unwrap_or((lanc.valor, false));
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Err(e) = atualizar_pagamento_duplicata(
                                                        client,
                                                        id as i64,
                                                        vlr_pago,
                                                        flag_parc,
                                                        "Paga",
                                                    ) {
                                                        db_err = Some(e.to_string());
                                                    }
                                                    match inserir_lancamento_conta(client, &lanc) {
                                                        Ok(db_id) => {
                                                            reatribuir_id_vec(
                                                                &mut self.sysfin.lancamentos,
                                                                lanc.id,
                                                                db_id as u64,
                                                                |item| item.id,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.sysfin.sincronizar_ids();
                                                        }
                                                        Err(e) => {
                                                            db_err.get_or_insert_with(|| e.to_string());
                                                        }
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Duplicata #{} quitada e lançamento gerado.", id),
                                                    db_err,
                                                );
                                                self.salvar_dados();
                                            }
                                            Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                        },
                                        AcaoDup::Cancelar => match self.sysfin.cancelar_duplicata(id) {
                                            Ok(()) => {
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Err(e) = atualizar_status_duplicata(client, id as i64, "Cancelada") {
                                                        db_err = Some(e.to_string());
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Duplicata #{} cancelada.", id),
                                                    db_err,
                                                );
                                                self.salvar_dados();
                                            }
                                            Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                        },
                                    }
                                }
                            });
                        } else if self.sysfin_subaba == 1 {
                            Self::card_frame().show(ui, |ui| {
                                let mut saldo_efetivo = 0.0;
                                let mut total_previsao = 0.0;
                                for l in &self.sysfin.lancamentos {
                                    let sinal = if l.natureza == NaturezaLancamento::Credito {
                                        1.0
                                    } else {
                                        -1.0
                                    };
                                    if l.tipo == TipoLancamento::Efetivo {
                                        saldo_efetivo += sinal * l.valor;
                                    } else {
                                        total_previsao += sinal * l.valor;
                                    }
                                }
                                ui.horizontal(|ui| {
                                    ui.strong(format!("Saldo Efetivo: R$ {:.2}", saldo_efetivo));
                                    ui.separator();
                                    ui.label(
                                        RichText::new(format!("Previsão Líquida: R$ {:.2}", total_previsao))
                                            .color(TEXT_MUTED),
                                    );
                                    ui.separator();
                                    ui.label("Buscar:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.fin_filtro)
                                            .hint_text("Histórico, conta ou pedido...")
                                            .desired_width(220.0),
                                    );
                                });
                                ui.separator();
                                let filtro = self.fin_filtro.to_lowercase();
                                let mut lancs_ord = self.sysfin.lancamentos.clone();
                                lancs_ord.sort_by_key(|l| l.id);
                                egui::Grid::new("grid_lancamentos").striped(true).num_columns(7).show(ui, |ui| {
                                    ui.strong("ID");
                                    ui.strong("Conta");
                                    ui.strong("Origem");
                                    ui.strong("Tipo");
                                    ui.strong("Natureza");
                                    ui.strong("Valor");
                                    ui.strong("Histórico");
                                    ui.end_row();
                                    for l in lancs_ord {
                                        let orig_str = if let Some(p) = l.pedido_id {
                                            format!("Ped #{}", p)
                                        } else if let Some(o) = l.os_id {
                                            format!("OS #{}", o)
                                        } else {
                                            "-".into()
                                        };
                                        if !filtro.is_empty()
                                            && !l.historico.to_lowercase().contains(&filtro)
                                            && !l.conta_id.to_string().contains(&filtro)
                                            && !orig_str.to_lowercase().contains(&filtro)
                                        {
                                            continue;
                                        }
                                        ui.label(format!("#{}", l.id));
                                        ui.label(format!("Conta #{}", l.conta_id));
                                        ui.label(orig_str);
                                        ui.label(l.tipo.as_str());
                                        ui.label(l.natureza.as_str());
                                        ui.label(format!("R$ {:.2}", l.valor));
                                        ui.label(&l.historico);
                                        ui.end_row();
                                    }
                                });
                            });
                        } else {
                            Self::card_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Buscar:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.fin_filtro)
                                            .hint_text("Conta origem/destino ou histórico...")
                                            .desired_width(260.0),
                                    );
                                });
                                ui.separator();
                                let filtro = self.fin_filtro.to_lowercase();
                                let mut trfs_ord = self.sysfin.transferencias.clone();
                                trfs_ord.sort_by_key(|t| t.id);
                                egui::Grid::new("grid_transferencias").striped(true).num_columns(7).show(ui, |ui| {
                                    ui.strong("ID");
                                    ui.strong("Conta Origem");
                                    ui.strong("Conta Destino");
                                    ui.strong("Lanç. Débito");
                                    ui.strong("Lanç. Crédito");
                                    ui.strong("Valor");
                                    ui.strong("Histórico");
                                    ui.end_row();
                                    for t in trfs_ord {
                                        if !filtro.is_empty()
                                            && !t.historico.to_lowercase().contains(&filtro)
                                            && !t.conta_origem_id.to_string().contains(&filtro)
                                            && !t.conta_destino_id.to_string().contains(&filtro)
                                        {
                                            continue;
                                        }
                                        ui.label(format!("#{}", t.id));
                                        ui.label(format!("Conta #{}", t.conta_origem_id));
                                        ui.label(format!("Conta #{}", t.conta_destino_id));
                                        ui.label(format!("#{}", t.lancamento_debito_id));
                                        ui.label(format!("#{}", t.lancamento_credito_id));
                                        ui.label(format!("R$ {:.2}", t.valor));
                                        ui.label(&t.historico);
                                        ui.end_row();
                                    }
                                });
                            });
                        }
                    }
                    Aba::SysSrv => {
                        ui.horizontal(|ui| {
                            ui.heading("SysSrv — Ordens de Serviço");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add_enabled(self.pode_ins("SysSrv"), egui::Button::new("+ Nova OS").fill(ACCENT)).clicked() {
                                    self.os_insumo_alvo_id = None;
                                    self.os_desc.clear();
                                    self.os_dta_ini.clear();
                                    self.os_dta_fim.clear();
                                    self.os_prazos.clear();
                                    self.os_drawer_aberto = true;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Buscar:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.os_filtro)
                                        .hint_text("OS, cadastro ou descrição...")
                                        .desired_width(260.0),
                                );
                            });
                            ui.separator();
                            let filtro = self.os_filtro.to_lowercase();
                            let mut os_ord: Vec<_> = self.syssrv.ordens.values().cloned().collect();
                            os_ord.sort_by_key(|o| o.id);
                            let mut acao_os: Option<(u64, StatusOrdemServico)> = None;
                            let mut abrir_insumo_os: Option<u64> = None;
                            let can_upd = self.pode_upd("SysSrv");
                            let can_del = self.pode_del("SysSrv");
                            egui::Grid::new("grid_syssrv").striped(true).num_columns(8).show(ui, |ui| {
                                ui.strong("OS");
                                ui.strong("Cad");
                                ui.strong("Descrição");
                                ui.strong("Período");
                                ui.strong("Aprov.");
                                ui.strong("Status");
                                ui.strong("Total");
                                ui.strong("Ações");
                                ui.end_row();
                                for os in os_ord {
                                    if !filtro.is_empty()
                                        && !os.id.to_string().contains(&filtro)
                                        && !os.cadastro_id.to_string().contains(&filtro)
                                        && !os.descricao_problema.to_lowercase().contains(&filtro)
                                    {
                                        continue;
                                    }
                                    let periodo = if os.data_fim.is_empty() {
                                        os.data_inicio.clone()
                                    } else {
                                        format!("{} -> {}", os.data_inicio, os.data_fim)
                                    };
                                    ui.label(format!("#{}", os.id));
                                    ui.label(format!("#{}", os.cadastro_id));
                                    ui.label(&os.descricao_problema);
                                    ui.label(periodo);
                                    ui.label(if os.aprovada { "Sim" } else { "Não" });
                                    ui.label(os.status.as_str());
                                    ui.label(format!("R$ {:.2} ({} it.)", os.custo_total(), os.insumos.len()));
                                    ui.horizontal(|ui| {
                                        let encerrada = matches!(
                                            os.status,
                                            StatusOrdemServico::Faturada | StatusOrdemServico::Cancelada
                                        );
                                        if !encerrada
                                            && ui.add_enabled(can_upd, egui::Button::new("+ Insumo")).clicked()
                                        {
                                            abrir_insumo_os = Some(os.id);
                                        }
                                        if !os.aprovada
                                            && matches!(
                                                os.status,
                                                StatusOrdemServico::Aberta | StatusOrdemServico::EmExecucao
                                            )
                                            && ui.add_enabled(can_upd, egui::Button::new("Aprovar")).clicked()
                                        {
                                            acao_os = Some((os.id, StatusOrdemServico::Aprovada));
                                        }
                                        if matches!(
                                            os.status,
                                            StatusOrdemServico::Aberta | StatusOrdemServico::Aprovada
                                        ) && ui.add_enabled(can_upd, egui::Button::new("Executar")).clicked()
                                        {
                                            acao_os = Some((os.id, StatusOrdemServico::EmExecucao));
                                        }
                                        if matches!(
                                            os.status,
                                            StatusOrdemServico::Aprovada | StatusOrdemServico::EmExecucao
                                        ) && ui.add_enabled(can_upd, egui::Button::new("Concluir")).clicked()
                                        {
                                            acao_os = Some((os.id, StatusOrdemServico::Concluida));
                                        }
                                        if os.status == StatusOrdemServico::Concluida
                                            && ui.add_enabled(can_upd, egui::Button::new("Faturar")).clicked()
                                        {
                                            acao_os = Some((os.id, StatusOrdemServico::Faturada));
                                        }
                                        if !encerrada
                                            && ui.add_enabled(can_del, egui::Button::new("Cancelar")).clicked()
                                        {
                                            acao_os = Some((os.id, StatusOrdemServico::Cancelada));
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                            if let Some(os_id) = abrir_insumo_os {
                                self.os_insumo_alvo_id = Some(os_id);
                                self.os_ins_desc.clear();
                                self.os_ins_qtd = "1.0".to_string();
                                self.os_ins_custo = "100.00".to_string();
                                self.os_ins_dimensional = false;
                                self.os_ins_alt = "1.0".to_string();
                                self.os_ins_larg = "1.0".to_string();
                                self.os_ins_comp = "1.0".to_string();
                                self.os_drawer_aberto = true;
                            }
                            if let Some((id, novo_status)) = acao_os {
                                let op = self.sessao.as_ref().map(|s| s.login.as_str()).unwrap_or("admin");
                                match self.syssrv.avancar_status_com_operador(id, novo_status, op) {
                                    Ok(()) => {
                                        let (aprovada, total, hist_desc) = self
                                            .syssrv
                                            .ordens
                                            .get(&id)
                                            .map(|o| {
                                                let h = o
                                                    .historicos
                                                    .last()
                                                    .map(|x| x.descricao.clone())
                                                    .unwrap_or_else(|| novo_status.as_str().to_string());
                                                (o.aprovada, o.custo_total(), h)
                                            })
                                            .unwrap_or((false, 0.0, novo_status.as_str().to_string()));
                                        let mut db_err = None;
                                        if let Some(client) = self.db_client.as_mut() {
                                            if let Err(e) = atualizar_status_ordem_servico(
                                                client,
                                                id as i64,
                                                novo_status.as_str(),
                                                aprovada,
                                            ) {
                                                db_err = Some(e.to_string());
                                            } else if let Err(e) = inserir_historico_os(
                                                client,
                                                id as i64,
                                                &hist_desc,
                                                op,
                                            ) {
                                                db_err = Some(e.to_string());
                                            }
                                        }
                                        // RN-34: sincroniza previsão/faturamento financeiro da OS em SysBcCx
                                        match novo_status {
                                            StatusOrdemServico::Aprovada => {
                                                self.sysfin.atualizar_previsao_os(1, 1, id, total);
                                                let prev = self
                                                    .sysfin
                                                    .lancamentos
                                                    .iter()
                                                    .rev()
                                                    .find(|l| {
                                                        l.os_id == Some(id)
                                                            && l.tipo == TipoLancamento::Previsao
                                                    })
                                                    .cloned();
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Err(e) = remover_previsoes_os(client, id as i64) {
                                                        db_err.get_or_insert_with(|| e.to_string());
                                                    } else if let Some(p_lanc) = prev {
                                                        match inserir_lancamento_conta(client, &p_lanc) {
                                                            Ok(db_id) => {
                                                                reatribuir_id_vec(
                                                                    &mut self.sysfin.lancamentos,
                                                                    p_lanc.id,
                                                                    db_id as u64,
                                                                    |item| item.id,
                                                                    |item, nid| item.id = nid,
                                                                );
                                                                self.sysfin.sincronizar_ids();
                                                            }
                                                            Err(e) => {
                                                                db_err.get_or_insert_with(|| e.to_string());
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            StatusOrdemServico::Faturada => {
                                                if let Ok(efetivo) = self.sysfin.faturar_os_financeiro(1, 1, id, total) {
                                                    if let Some(client) = self.db_client.as_mut() {
                                                        if let Err(e) = remover_previsoes_os(client, id as i64) {
                                                            db_err.get_or_insert_with(|| e.to_string());
                                                        }
                                                        match inserir_lancamento_conta(client, &efetivo) {
                                                            Ok(db_id) => {
                                                                reatribuir_id_vec(
                                                                    &mut self.sysfin.lancamentos,
                                                                    efetivo.id,
                                                                    db_id as u64,
                                                                    |item| item.id,
                                                                    |item, nid| item.id = nid,
                                                                );
                                                                self.sysfin.sincronizar_ids();
                                                            }
                                                            Err(e) => {
                                                                db_err.get_or_insert_with(|| e.to_string());
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            StatusOrdemServico::Cancelada => {
                                                self.sysfin.atualizar_previsao_os(1, 1, id, 0.0);
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Err(e) = remover_previsoes_os(client, id as i64) {
                                                        db_err.get_or_insert_with(|| e.to_string());
                                                    }
                                                }
                                            }
                                            _ => {}
                                        }
                                        self.mensagem_status = aplicar_aviso_db(
                                            format!("OS #{} -> {}.", id, novo_status.as_str()),
                                            db_err,
                                        );
                                        self.salvar_dados();
                                    }
                                    Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                }
                            }
                        });
                    }
                    Aba::SysCtb => {
                        ui.horizontal(|ui| {
                            ui.heading("SysCtb — Classificação e Cenários");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let lbl = if self.sysctb_subaba == 0 { "+ Nova Conta" } else { "+ Novo Cenário" };
                                if ui.add_enabled(self.pode_ins("SysCtb"), egui::Button::new(lbl).fill(ACCENT)).clicked() {
                                    self.ctb_pai_id.clear();
                                    self.ctb_codigo.clear();
                                    self.ctb_desc.clear();
                                    self.ctb_cenario_nome.clear();
                                    self.ctb_cenario_base = false;
                                    self.ctb_drawer_aberto = true;
                                }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.sysctb_subaba, 0, "Contas");
                            ui.selectable_value(&mut self.sysctb_subaba, 1, "Cenários");
                        });
                        ui.add_space(8.0);

                        if self.sysctb_subaba == 0 {
                            Self::card_frame().show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label("Buscar:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.ctb_filtro)
                                            .hint_text("Código ou descrição...")
                                            .desired_width(260.0),
                                    );
                                });
                                ui.separator();
                                let filtro = self.ctb_filtro.to_lowercase();
                                let mut contas_ord: Vec<_> = self.sysctb.contas.values().cloned().collect();
                                contas_ord.sort_by_key(|c| c.id);
                                let mut lancar_id: Option<u64> = None;
                                egui::Grid::new("grid_sysctb").striped(true).num_columns(6).show(ui, |ui| {
                                    ui.strong("ID");
                                    ui.strong("Pai");
                                    ui.strong("Código");
                                    ui.strong("Descrição");
                                    ui.strong("Saldo");
                                    ui.strong("Ação");
                                    ui.end_row();
                                    for c in contas_ord {
                                        if !filtro.is_empty()
                                            && !c.codigo.to_lowercase().contains(&filtro)
                                            && !c.descricao.to_lowercase().contains(&filtro)
                                        {
                                            continue;
                                        }
                                        ui.label(format!("#{}", c.id));
                                        ui.label(c.pai_id.map(|p| format!("#{}", p)).unwrap_or_else(|| "-".into()));
                                        ui.label(&c.codigo);
                                        ui.label(&c.descricao);
                                        ui.label(format!("R$ {:.2}", c.saldo));
                                        if ui.button("+ R$100").clicked() {
                                            lancar_id = Some(c.id);
                                        }
                                        ui.end_row();
                                    }
                                });
                                if let Some(id) = lancar_id {
                                    match self.sysctb.propagar_saldo(id, 100.0) {
                                        Ok(()) => {
                                            if let Some(client) = self.db_client.as_mut() {
                                                let mut atual = Some(id);
                                                while let Some(cid) = atual {
                                                    if let Some(conta) = self.sysctb.contas.get(&cid) {
                                                        let _ = atualizar_saldo_conta(client, cid as i64, conta.saldo);
                                                        atual = conta.pai_id;
                                                    } else {
                                                        break;
                                                    }
                                                }
                                            }
                                            self.mensagem_status = format!("Saldo propagado a partir da conta #{}.", id);
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    }
                                }
                            });
                        } else {
                            Self::card_frame().show(ui, |ui| {
                                let mut cen_ord: Vec<_> = self.sysctb.cenarios.values().cloned().collect();
                                cen_ord.sort_by_key(|c| c.id);
                                egui::Grid::new("grid_cenarios").striped(true).num_columns(3).show(ui, |ui| {
                                    ui.strong("ID");
                                    ui.strong("Nome");
                                    ui.strong("Tipo");
                                    ui.end_row();
                                    for cen in cen_ord {
                                        ui.label(format!("#{}", cen.id));
                                        ui.label(&cen.nome);
                                        ui.label(if cen.base { "Base" } else { "Alternativo" });
                                        ui.end_row();
                                    }
                                });
                            });
                        }
                    }
                    Aba::SysTrans => {
                        #[derive(Clone, Copy)]
                        enum AcaoManifesto {
                            AddConhecimento,
                            Despachar,
                            Entregar,
                            Cancelar,
                        }

                        ui.horizontal(|ui| {
                            ui.heading("SysTrans — Manifestos de Transporte");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add_enabled(self.pode_ins("SysTrans"), egui::Button::new("+ Novo Manifesto").fill(ACCENT)).clicked() {
                                    self.trans_placa.clear();
                                    self.trans_motorista.clear();
                                    self.trans_tipo = TipoManifesto::Rodoviario;
                                    self.trans_drawer_aberto = true;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Buscar:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.trans_filtro)
                                        .hint_text("ID, placa ou motorista...")
                                        .desired_width(260.0),
                                );
                            });
                            ui.separator();
                            let filtro = self.trans_filtro.to_lowercase();
                            let mut man_ord: Vec<_> = self.systrans.manifestos.values().cloned().collect();
                            man_ord.sort_by_key(|m| m.id);
                            let mut acao: Option<(u64, AcaoManifesto)> = None;
                            let can_del = self.pode_del("SysTrans");
                            egui::Grid::new("grid_systrans").striped(true).num_columns(6).show(ui, |ui| {
                                ui.strong("ID");
                                ui.strong("Tipo");
                                ui.strong("Placa");
                                ui.strong("Motorista");
                                ui.strong("Status");
                                ui.strong("Ações");
                                ui.end_row();
                                for m in man_ord {
                                    if !filtro.is_empty()
                                        && !m.id.to_string().contains(&filtro)
                                        && !m.placa_veiculo.to_lowercase().contains(&filtro)
                                        && !m.motorista.to_lowercase().contains(&filtro)
                                    {
                                        continue;
                                    }
                                    ui.label(format!("#{}", m.id));
                                    ui.label(m.tipo.as_str());
                                    ui.label(&m.placa_veiculo);
                                    ui.label(&m.motorista);
                                    ui.label(format!("{} ({})", m.status.as_str(), m.conhecimentos.len()));
                                    ui.horizontal(|ui| {
                                        if ui.button("+ CTe").clicked() {
                                            acao = Some((m.id, AcaoManifesto::AddConhecimento));
                                        }
                                        if ui.button("Despachar").clicked() {
                                            acao = Some((m.id, AcaoManifesto::Despachar));
                                        }
                                        if ui.button("Entregar").clicked() {
                                            acao = Some((m.id, AcaoManifesto::Entregar));
                                        }
                                        if ui.add_enabled(can_del, egui::Button::new("Cancelar")).clicked() {
                                            acao = Some((m.id, AcaoManifesto::Cancelar));
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                            if let Some((id, op_m)) = acao {
                                match op_m {
                                    AcaoManifesto::AddConhecimento => {
                                        let num = self
                                            .systrans
                                            .manifestos
                                            .get(&id)
                                            .map(|m| m.conhecimentos.len() as u64 + 1)
                                            .unwrap_or(1);
                                        let cte = ConhecimentoTransporte {
                                            numero: num,
                                            pedido_id: 1,
                                            destinatario_id: 1,
                                            valor_frete: 100.0,
                                            peso_kg: 10.0,
                                        };
                                        match self.systrans.adicionar_conhecimento(id, cte.clone()) {
                                            Ok(()) => {
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Err(e) = inserir_conhecimento_manifesto(client, id as i64, &cte) {
                                                        db_err = Some(e.to_string());
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("CTe #{} adicionado ao manifesto #{}.", num, id),
                                                    db_err,
                                                );
                                                self.salvar_dados();
                                            }
                                            Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                        }
                                    }
                                    AcaoManifesto::Despachar => match self.systrans.despachar(id) {
                                        Ok(()) => {
                                            if let Some(client) = self.db_client.as_mut() {
                                                let _ = atualizar_status_manifesto(client, id as i64, StatusManifesto::EmTransito.as_str());
                                            }
                                            self.mensagem_status = format!("Manifesto #{} despachado.", id);
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro ao despachar: {:?}", e),
                                    },
                                    AcaoManifesto::Entregar => match self.systrans.marcar_entregue(id) {
                                        Ok(()) => {
                                            if let Some(client) = self.db_client.as_mut() {
                                                let _ = atualizar_status_manifesto(client, id as i64, StatusManifesto::Entregue.as_str());
                                            }
                                            self.mensagem_status = format!("Manifesto #{} entregue.", id);
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    },
                                    AcaoManifesto::Cancelar => match self.systrans.cancelar(id) {
                                        Ok(()) => {
                                            if let Some(client) = self.db_client.as_mut() {
                                                let _ = atualizar_status_manifesto(client, id as i64, StatusManifesto::Cancelado.as_str());
                                            }
                                            self.mensagem_status = format!("Manifesto #{} cancelado.", id);
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    },
                                }
                            }
                        });
                    }
                    Aba::SysCrm => {
                        ui.horizontal(|ui| {
                            ui.heading("SysCrm — Funil de Oportunidades");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add_enabled(self.pode_ins("SysCrm"), egui::Button::new("+ Nova Oportunidade").fill(ACCENT)).clicked() {
                                    self.crm_titulo.clear();
                                    self.crm_valor = "1000.00".to_string();
                                    self.crm_drawer_aberto = true;
                                }
                            });
                        });
                        ui.add_space(8.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Buscar:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.crm_filtro)
                                        .hint_text("ID, cadastro ou título...")
                                        .desired_width(260.0),
                                );
                            });
                            ui.separator();
                            let filtro = self.crm_filtro.to_lowercase();
                            let mut ops_ord: Vec<_> = self.syscrm.oportunidades.values().cloned().collect();
                            ops_ord.sort_by_key(|o| o.id);
                            let mut mover: Option<(u64, EstagioFunil)> = None;
                            egui::Grid::new("grid_syscrm").striped(true).num_columns(6).show(ui, |ui| {
                                ui.strong("ID");
                                ui.strong("Cad");
                                ui.strong("Título");
                                ui.strong("Valor");
                                ui.strong("Estágio");
                                ui.strong("Ações");
                                ui.end_row();
                                for op in ops_ord {
                                    if !filtro.is_empty()
                                        && !op.id.to_string().contains(&filtro)
                                        && !op.cadastro_id.to_string().contains(&filtro)
                                        && !op.titulo.to_lowercase().contains(&filtro)
                                    {
                                        continue;
                                    }
                                    ui.label(format!("#{}", op.id));
                                    ui.label(format!("#{}", op.cadastro_id));
                                    ui.label(&op.titulo);
                                    ui.label(format!("R$ {:.2}", op.valor_estimado));
                                    ui.label(op.estagio.as_str());
                                    ui.horizontal(|ui| {
                                        if ui.button("Proposta").clicked() {
                                            mover = Some((op.id, EstagioFunil::Proposta));
                                        }
                                        if ui.button("Ganho").clicked() {
                                            mover = Some((op.id, EstagioFunil::Ganho));
                                        }
                                        if ui.button("Perdido").clicked() {
                                            mover = Some((op.id, EstagioFunil::Perdido));
                                        }
                                    });
                                    ui.end_row();
                                }
                            });
                            if let Some((id, estagio)) = mover {
                                match self.syscrm.mover_estagio(id, estagio) {
                                    Ok(()) => {
                                        let op = self.sessao.as_ref().map(|s| s.login.as_str()).unwrap_or("admin");
                                        let resumo = format!("Estágio alterado para {}", estagio.as_str());
                                        let _ = self.syscrm.registrar_interacao(id, op, &resumo);
                                        let mut db_err = None;
                                        if let Some(client) = self.db_client.as_mut() {
                                            if let Err(e) = atualizar_estagio_crm(client, id as i64, estagio.as_str()) {
                                                db_err = Some(e.to_string());
                                            } else if let Err(e) = inserir_interacao_crm(client, id as i64, op, &resumo) {
                                                db_err = Some(e.to_string());
                                            }
                                        }
                                        self.mensagem_status = aplicar_aviso_db(
                                            format!("Oportunidade #{} -> {}.", id, estagio.as_str()),
                                            db_err,
                                        );
                                        self.salvar_dados();
                                    }
                                    Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                }
                            }
                        });
                    }
                    Aba::Pdv => {
                        ui.horizontal(|ui| {
                            ui.heading("PDV — Frente de Caixa");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let can_ins = self.pode_ins("Pdv");
                                if ui.add_enabled(can_ins, egui::Button::new("+ Nova Venda").fill(ACCENT)).clicked() {
                                    self.pdv_desc.clear();
                                    self.pdv_drawer_aberto = true;
                                }
                                if ui.add_enabled(can_ins, egui::Button::new("Abrir Caixa")).clicked() {
                                    let op = self.sessao.as_ref().map(|s| s.login.as_str()).unwrap_or("admin");
                                    let c = self.pdv.abrir_caixa(op, 100.0);
                                    let mut id_final = c.id;
                                    let mut db_err = None;
                                    if let Some(client) = self.db_client.as_mut() {
                                        match inserir_caixa_pdv(client, op, c.saldo_inicial) {
                                            Ok(db_id) => {
                                                id_final = reatribuir_id_mapa(
                                                    &mut self.pdv.caixas,
                                                    c.id,
                                                    db_id as u64,
                                                    |item, nid| item.id = nid,
                                                );
                                                self.pdv.sincronizar_ids();
                                            }
                                            Err(e) => db_err = Some(e.to_string()),
                                        }
                                    }
                                    self.pdv_caixa_id = id_final.to_string();
                                    self.mensagem_status = aplicar_aviso_db(
                                        format!("Caixa #{} aberto.", id_final),
                                        db_err,
                                    );
                                    self.salvar_dados();
                                }
                            });
                        });
                        ui.add_space(8.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.strong("Caixas");
                            ui.separator();
                            let mut caixas_ord: Vec<_> = self.pdv.caixas.values().cloned().collect();
                            caixas_ord.sort_by_key(|c| c.id);
                            let mut fechar_id: Option<u64> = None;
                            egui::Grid::new("grid_caixas_pdv").striped(true).num_columns(5).show(ui, |ui| {
                                ui.strong("Caixa");
                                ui.strong("Operador");
                                ui.strong("Total Vendas");
                                ui.strong("Status");
                                ui.strong("Ação");
                                ui.end_row();
                                for c in caixas_ord {
                                    ui.label(format!("#{}", c.id));
                                    ui.label(&c.operador);
                                    ui.label(format!("R$ {:.2}", c.total_vendas));
                                    ui.label(if c.aberto { "Aberto" } else { "Fechado" });
                                    if c.aberto && ui.button("Fechar Caixa").clicked() {
                                        fechar_id = Some(c.id);
                                    }
                                    ui.end_row();
                                }
                            });
                            if let Some(id) = fechar_id {
                                match self.pdv.fechar_caixa(id) {
                                    Ok(c) => {
                                        if let Some(client) = self.db_client.as_mut() {
                                            let _ = atualizar_caixa_pdv(client, id as i64, c.total_vendas, false);
                                        }
                                        self.mensagem_status = format!("Caixa #{} fechado.", id);
                                        self.salvar_dados();
                                    }
                                    Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                }
                            }
                        });
                        ui.add_space(10.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.strong("Vendas Registradas");
                            ui.separator();
                            let mut vendas_ord = self.pdv.vendas.clone();
                            vendas_ord.sort_by_key(|v| v.id);
                            egui::Grid::new("grid_pdv").striped(true).num_columns(6).show(ui, |ui| {
                                ui.strong("Venda");
                                ui.strong("Caixa");
                                ui.strong("Pagamento");
                                ui.strong("Total");
                                ui.strong("Pago");
                                ui.strong("Troco");
                                ui.end_row();
                                for v in vendas_ord {
                                    ui.label(format!("#{}", v.id));
                                    ui.label(format!("#{}", v.caixa_id));
                                    ui.label(v.forma_pagamento.as_str());
                                    ui.label(format!("R$ {:.2}", v.total));
                                    ui.label(format!("R$ {:.2}", v.valor_pago));
                                    ui.label(format!("R$ {:.2}", v.troco));
                                    ui.end_row();
                                }
                            });
                        });
                    }
                    Aba::SysExt => {
                        ui.horizontal(|ui| {
                            ui.heading("SysExt — Módulos Complementares");
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let btn_label = match self.sysext_subaba {
                                    0 => "+ Novo Acabamento",
                                    1 => "+ Nova Ocorrência",
                                    2 => "+ Nova Cotação",
                                    3 => "+ Nova OP",
                                    4 => "+ Nova Peça",
                                    _ => "+ Novo Evento",
                                };
                                if ui.add_enabled(self.pode_ins("SysExt"), egui::Button::new(btn_label).fill(ACCENT)).clicked() {
                                    match self.sysext_subaba {
                                        0 => {
                                            self.ext_acab_desc.clear();
                                            self.ext_acab_cor.clear();
                                            self.ext_acab_mat.clear();
                                        }
                                        1 => {
                                            self.ext_ocor_praca.clear();
                                            self.ext_ocor_pista.clear();
                                            self.ext_ocor_desc.clear();
                                        }
                                        5 => {
                                            self.ext_evt_nome.clear();
                                        }
                                        _ => {}
                                    }
                                    self.ext_drawer_aberto = true;
                                }
                            });
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.selectable_value(&mut self.sysext_subaba, 0, "Acabamentos (SysConf)");
                            ui.selectable_value(&mut self.sysext_subaba, 1, "Ocorrências (SysBr)");
                            ui.selectable_value(&mut self.sysext_subaba, 2, "Compras (SysBuy)");
                            ui.selectable_value(&mut self.sysext_subaba, 3, "Produção (SysPCP)");
                            ui.selectable_value(&mut self.sysext_subaba, 4, "Ficha Técnica (SysTec)");
                            ui.selectable_value(&mut self.sysext_subaba, 5, "Eventos (SysEvt)");
                        });
                        ui.add_space(8.0);

                        Self::card_frame().show(ui, |ui| {
                            if self.sysext_subaba == 0 || self.sysext_subaba == 1 || self.sysext_subaba == 5 {
                                ui.horizontal(|ui| {
                                    ui.label("Buscar:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.ext_filtro)
                                            .hint_text("Filtrar por nome, descrição, cor ou praça...")
                                            .desired_width(280.0),
                                    );
                                });
                                ui.separator();
                            }
                            let filtro = self.ext_filtro.to_lowercase();
                            match self.sysext_subaba {
                                0 => {
                                    let mut lista: Vec<_> = self.sysext.acabamentos.values().cloned().collect();
                                    lista.sort_by_key(|a| a.id);
                                    egui::Grid::new("grid_sysext_acab").striped(true).num_columns(4).show(ui, |ui| {
                                        ui.strong("ID");
                                        ui.strong("Descrição");
                                        ui.strong("Cor");
                                        ui.strong("Material");
                                        ui.end_row();
                                        for a in lista {
                                            if !filtro.is_empty()
                                                && !a.descricao.to_lowercase().contains(&filtro)
                                                && !a.cor.to_lowercase().contains(&filtro)
                                                && !a.material.to_lowercase().contains(&filtro)
                                            {
                                                continue;
                                            }
                                            ui.label(format!("#{}", a.id));
                                            ui.label(&a.descricao);
                                            ui.label(&a.cor);
                                            ui.label(&a.material);
                                            ui.end_row();
                                        }
                                    });
                                }
                                1 => {
                                    let mut lista = self.sysext.ocorrencias.clone();
                                    lista.sort_by_key(|o| o.id);
                                    egui::Grid::new("grid_sysext_ocor").striped(true).num_columns(4).show(ui, |ui| {
                                        ui.strong("ID");
                                        ui.strong("Praça");
                                        ui.strong("Pista");
                                        ui.strong("Descrição");
                                        ui.end_row();
                                        for o in lista {
                                            if !filtro.is_empty()
                                                && !o.praca.to_lowercase().contains(&filtro)
                                                && !o.pista.to_lowercase().contains(&filtro)
                                                && !o.descricao.to_lowercase().contains(&filtro)
                                            {
                                                continue;
                                            }
                                            ui.label(format!("#{}", o.id));
                                            ui.label(&o.praca);
                                            ui.label(&o.pista);
                                            ui.label(&o.descricao);
                                            ui.end_row();
                                        }
                                    });
                                }
                                2 => {
                                    let mut lista: Vec<_> = self.sysext.cotacoes.values().cloned().collect();
                                    lista.sort_by_key(|c| c.id);
                                    let mut aprovar_id: Option<u64> = None;
                                    egui::Grid::new("grid_sysext_buy").striped(true).num_columns(8).show(ui, |ui| {
                                        ui.strong("ID");
                                        ui.strong("Fornecedor");
                                        ui.strong("Produto");
                                        ui.strong("Qtd");
                                        ui.strong("Vlr Unit.");
                                        ui.strong("Total");
                                        ui.strong("Status");
                                        ui.strong("Ação");
                                        ui.end_row();
                                        for c in lista {
                                            ui.label(format!("#{}", c.id));
                                            ui.label(format!("#{}", c.fornecedor_id));
                                            ui.label(format!("#{}", c.produto_id));
                                            ui.label(format!("{:.2}", c.quantidade));
                                            ui.label(format!("R$ {:.2}", c.valor_unitario));
                                            ui.label(format!("R$ {:.2}", c.quantidade * c.valor_unitario));
                                            ui.label(if c.aprovada { "Aprovada" } else { "Pendente" });
                                            if !c.aprovada && ui.button("Aprovar").clicked() {
                                                aprovar_id = Some(c.id);
                                            } else if c.aprovada {
                                                ui.label("-");
                                            }
                                            ui.end_row();
                                        }
                                    });
                                    if let Some(id) = aprovar_id {
                                        if self.sysext.aprovar_cotacao(id) {
                                            if let Some(client) = self.db_client.as_mut() {
                                                let _ = atualizar_cotacao_aprovada(client, id as i64, true);
                                            }
                                            self.mensagem_status = format!("Cotação #{} aprovada.", id);
                                            self.salvar_dados();
                                        }
                                    }
                                }
                                3 => {
                                    let mut lista: Vec<_> = self.sysext.ordens_producao.values().cloned().collect();
                                    lista.sort_by_key(|op| op.id);
                                    let mut concluir_id: Option<u64> = None;
                                    egui::Grid::new("grid_sysext_pcp").striped(true).num_columns(5).show(ui, |ui| {
                                        ui.strong("ID");
                                        ui.strong("Produto");
                                        ui.strong("Qtd Planejada");
                                        ui.strong("Status");
                                        ui.strong("Ação");
                                        ui.end_row();
                                        for op in lista {
                                            ui.label(format!("#{}", op.id));
                                            ui.label(format!("#{}", op.produto_id));
                                            ui.label(format!("{:.2}", op.quantidade_planejada));
                                            ui.label(if op.concluida { "Concluída" } else { "Aberta" });
                                            if !op.concluida && ui.button("Concluir").clicked() {
                                                concluir_id = Some(op.id);
                                            } else if op.concluida {
                                                ui.label("-");
                                            }
                                            ui.end_row();
                                        }
                                    });
                                    if let Some(id) = concluir_id {
                                        if self.sysext.concluir_ordem_producao(id) {
                                            if let Some(client) = self.db_client.as_mut() {
                                                let _ = atualizar_ordem_producao_concluida(client, id as i64, true);
                                            }
                                            self.mensagem_status = format!("Ordem de Produção #{} concluída.", id);
                                            self.salvar_dados();
                                        }
                                    }
                                }
                                4 => {
                                    ui.horizontal(|ui| {
                                        ui.label("Clonar de Pai ID:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_clone_orig_id).desired_width(50.0));
                                        ui.label("-> Destino Pai ID:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_clone_dest_id).desired_width(50.0));
                                        if ui
                                            .add_enabled(
                                                self.pode_ins("SysExt"),
                                                egui::Button::new("Clonar Ficha (RN-15)").fill(ACCENT),
                                            )
                                            .clicked()
                                        {
                                            let orig = self.ext_clone_orig_id.trim().parse::<u64>().unwrap_or(1);
                                            let dest = self.ext_clone_dest_id.trim().parse::<u64>().unwrap_or(2);
                                            let clonados = self.sysext.clonar_ficha_tecnica(orig, dest);
                                            if clonados.is_empty() {
                                                self.mensagem_status = "Nenhum item novo clonado (verifique origem/destino ou ciclos).".to_string();
                                            } else {
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    for item in &clonados {
                                                        if let Err(e) = inserir_item_ficha_tecnica(
                                                            client,
                                                            item.produto_pai_id as i64,
                                                            item.peca_id as i64,
                                                            item.quantidade,
                                                        ) {
                                                            db_err.get_or_insert_with(|| e.to_string());
                                                        }
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!(
                                                        "{} componente(s) clonado(s) do Produto #{} para #{}.",
                                                        clonados.len(),
                                                        orig,
                                                        dest
                                                    ),
                                                    db_err,
                                                );
                                                self.salvar_dados();
                                            }
                                        }
                                    });
                                    ui.separator();
                                    let mut lista = self.sysext.fichas_tecnicas.clone();
                                    lista.sort_by_key(|i| (i.produto_pai_id, i.peca_id));
                                    egui::Grid::new("grid_sysext_tec").striped(true).num_columns(3).show(ui, |ui| {
                                        ui.strong("Produto Pai");
                                        ui.strong("Peça");
                                        ui.strong("Quantidade");
                                        ui.end_row();
                                        for item in lista {
                                            ui.label(format!("#{}", item.produto_pai_id));
                                            ui.label(format!("#{}", item.peca_id));
                                            ui.label(format!("{:.2}", item.quantidade));
                                            ui.end_row();
                                        }
                                    });
                                    ui.add_space(10.0);
                                    ui.separator();
                                    ui.horizontal(|ui| {
                                        ui.strong("Explosão Recursiva BOM (RN-39) — Produto Pai ID:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_bom_pai_id).desired_width(55.0));
                                        ui.label("Qtd Base:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_bom_qtd).desired_width(60.0));
                                    });
                                    let bom_pai = self.ext_bom_pai_id.trim().parse::<u64>().unwrap_or(1);
                                    let bom_qtd = self.ext_bom_qtd.trim().replace(',', ".").parse::<f64>().unwrap_or(1.0);
                                    let explosao = self.sysext.explodir_arvore_pecas(bom_pai, bom_qtd);
                                    egui::Grid::new("grid_sysext_bom_rn39").striped(true).num_columns(5).show(ui, |ui| {
                                        ui.strong("Nível");
                                        ui.strong("Pai");
                                        ui.strong("Peça");
                                        ui.strong("Qtd/Peça");
                                        ui.strong("Qtd Gerada");
                                        ui.end_row();
                                        for linha in explosao {
                                            ui.label(format!("N{}", linha.nivel));
                                            ui.label(format!("#{}", linha.produto_pai_id));
                                            ui.label(format!("#{}", linha.peca_id));
                                            ui.label(format!("{:.2}", linha.qtd_por_peca));
                                            ui.label(format!("{:.2}", linha.qtd_gerada));
                                            ui.end_row();
                                        }
                                    });
                                }
                                _ => {
                                    ui.horizontal(|ui| {
                                        ui.label("Cadastro ID para inscrever:");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.ext_evt_inscrito_id)
                                                .desired_width(80.0),
                                        );
                                    });
                                    ui.separator();
                                    let mut lista: Vec<_> = self.sysext.eventos.values().cloned().collect();
                                    lista.sort_by_key(|e| e.id);
                                    let mut inscrever_ev_id: Option<u64> = None;
                                    egui::Grid::new("grid_sysext_evt").striped(true).num_columns(4).show(ui, |ui| {
                                        ui.strong("ID");
                                        ui.strong("Nome");
                                        ui.strong("Inscritos");
                                        ui.strong("Ação");
                                        ui.end_row();
                                        for ev in lista {
                                            if !filtro.is_empty() && !ev.nome.to_lowercase().contains(&filtro) {
                                                continue;
                                            }
                                            let ids_str: Vec<String> =
                                                ev.inscritos.iter().map(|id| format!("#{}", id)).collect();
                                            ui.label(format!("#{}", ev.id));
                                            ui.label(&ev.nome);
                                            ui.label(format!("{} ({})", ev.inscritos.len(), ids_str.join(", ")));
                                            if ui.button("+ Inscrever").clicked() {
                                                inscrever_ev_id = Some(ev.id);
                                            }
                                            ui.end_row();
                                        }
                                    });
                                    if let Some(ev_id) = inscrever_ev_id {
                                        let cad_id = self.ext_evt_inscrito_id.trim().parse::<u64>().unwrap_or(1).max(1);
                                        if self.sysext.inscrever_participante(ev_id, cad_id) {
                                            if let Some(ev) = self.sysext.eventos.get(&ev_id) {
                                                if let Some(client) = self.db_client.as_mut() {
                                                    let _ = atualizar_evento_inscritos(
                                                        client,
                                                        ev_id as i64,
                                                        &ev.inscritos,
                                                    );
                                                }
                                            }
                                            self.mensagem_status = format!(
                                                "Cadastro #{} inscrito no Evento #{}.",
                                                cad_id, ev_id
                                            );
                                            self.salvar_dados();
                                        }
                                    }
                                }
                            }
                        });
                    }
                    Aba::Atualizacoes => {
                        ui.heading("Atualização Automática");
                        ui.add_space(6.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.label(format!("Versão atual: v{}", CURRENT_VERSION));
                            ui.label(
                                RichText::new(format!("GitHub Releases: {}", github_latest_release_url()))
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                            );
                            ui.add_space(8.0);
                            if ui
                                .add(egui::Button::new("Verificar atualizações agora").fill(ACCENT))
                                .clicked()
                            {
                                self.mensagem_status = match check_for_updates() {
                                    UpdateStatus::Atualizado { versao } => {
                                        format!("Sistema atualizado (v{}).", versao)
                                    }
                                    UpdateStatus::Disponivel { atual, nova, url } => {
                                        format!("Nova versão {} disponível (atual: {}). Acesse: {}", nova, atual, url)
                                    }
                                    UpdateStatus::Erro(e) => format!("Verificação: {}", e),
                                };
                            }
                        });
                    }
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(RichText::new(&self.mensagem_status).size(12.0).color(TEXT_MUTED));
                    ui.separator();
                });
            });

        // Backdrop modal para fechar SlideOver ao clicar fora ou pressionar Esc
        let drawer_aberto = (self.aba_ativa == Aba::SysCad
            && (self.emp_drawer_aberto || self.cad_drawer_aberto || self.op_drawer_aberto))
            || (self.aba_ativa == Aba::SysEstq && self.prod_drawer_aberto)
            || (self.aba_ativa == Aba::SysPed && self.ped_drawer_aberto)
            || (self.aba_ativa == Aba::SysFin && self.fin_drawer_aberto)
            || (self.aba_ativa == Aba::SysSrv && self.os_drawer_aberto)
            || (self.aba_ativa == Aba::SysCtb && self.ctb_drawer_aberto)
            || (self.aba_ativa == Aba::SysTrans && self.trans_drawer_aberto)
            || (self.aba_ativa == Aba::SysCrm && self.crm_drawer_aberto)
            || (self.aba_ativa == Aba::Pdv && self.pdv_drawer_aberto)
            || (self.aba_ativa == Aba::SysExt && self.ext_drawer_aberto);
        if drawer_aberto {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.emp_drawer_aberto = false;
                self.cad_drawer_aberto = false;
                self.op_drawer_aberto = false;
                self.prod_drawer_aberto = false;
                self.ped_drawer_aberto = false;
                self.fin_drawer_aberto = false;
                self.os_drawer_aberto = false;
                self.ctb_drawer_aberto = false;
                self.trans_drawer_aberto = false;
                self.crm_drawer_aberto = false;
                self.pdv_drawer_aberto = false;
                self.ext_drawer_aberto = false;
                self.emp_edit_id = None;
                self.cad_edit_id = None;
                self.op_edit_login = None;
                self.prod_edit_id = None;
            }
            let screen_rect = ctx.screen_rect();
            egui::Area::new(egui::Id::new("slideover_backdrop"))
                .fixed_pos(screen_rect.min)
                .order(egui::Order::Middle)
                .show(ctx, |ui| {
                    let resp = ui.allocate_rect(screen_rect, egui::Sense::click());
                    ui.painter()
                        .rect_filled(screen_rect, 0.0, Color32::from_black_alpha(130));
                    if resp.clicked() {
                        self.emp_drawer_aberto = false;
                        self.cad_drawer_aberto = false;
                        self.op_drawer_aberto = false;
                        self.prod_drawer_aberto = false;
                        self.ped_drawer_aberto = false;
                        self.fin_drawer_aberto = false;
                        self.os_drawer_aberto = false;
                        self.ctb_drawer_aberto = false;
                        self.trans_drawer_aberto = false;
                        self.crm_drawer_aberto = false;
                        self.pdv_drawer_aberto = false;
                        self.ext_drawer_aberto = false;
                        self.emp_edit_id = None;
                        self.cad_edit_id = None;
                        self.op_edit_login = None;
                        self.prod_edit_id = None;
                    }
                });
        }

        // SlideOver direito para Empresa (Order::Foreground acima do backdrop)
        if self.aba_ativa == Aba::SysCad && self.emp_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_empresa"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            ui.heading(if self.emp_edit_id.is_some() { "Editar Empresa" } else { "Nova Empresa" });
                            ui.separator();
                            egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                ui.add_space(6.0);
                                ui.label("Razão Social:");
                                ui.add(egui::TextEdit::singleline(&mut self.emp_razao).hint_text("Ex: Processa Ltda").desired_width(ui.available_width()));
                                ui.label("Nome Fantasia:");
                                ui.add(egui::TextEdit::singleline(&mut self.emp_fantasia).hint_text("Nome fantasia").desired_width(ui.available_width()));
                                ui.label("CNPJ:");
                                if ui.add(egui::TextEdit::singleline(&mut self.emp_cnpj).hint_text("00.000.000/0001-00 ou alfanumérico").desired_width(ui.available_width())).changed() {
                                    self.emp_cnpj = formatar_documento(&self.emp_cnpj, false);
                                }
                                ui.label("Inscrição Estadual:");
                                ui.add(egui::TextEdit::singleline(&mut self.emp_ie).desired_width(ui.available_width()));
                                ui.horizontal(|ui| {
                                    ui.label("UF:");
                                    ui.add(egui::TextEdit::singleline(&mut self.emp_uf).hint_text("SP").desired_width(45.0));
                                    ui.label("CEP:");
                                    ui.add(egui::TextEdit::singleline(&mut self.emp_cep).hint_text("00000000").desired_width(110.0));
                                });
                                ui.label("Endereço:");
                                ui.add(egui::TextEdit::singleline(&mut self.emp_end).desired_width(ui.available_width()));
                                ui.horizontal(|ui| {
                                    ui.label("Nº:");
                                    ui.add(egui::TextEdit::singleline(&mut self.emp_num).desired_width(60.0));
                                    ui.label("Compl.:");
                                    ui.add(egui::TextEdit::singleline(&mut self.emp_cmp).desired_width(140.0));
                                });
                                ui.label("Telefone Comercial:");
                                ui.add(egui::TextEdit::singleline(&mut self.emp_fone).desired_width(ui.available_width()));
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                let lbl = if self.emp_edit_id.is_some() { "Salvar Alteração" } else { "Salvar" };
                                if ui.add(egui::Button::new(lbl).fill(ACCENT)).clicked() {
                                    let cnpj_limpo = limpar_documento(&self.emp_cnpj, false);
                                    if self.emp_razao.trim().is_empty() || cnpj_limpo.is_empty() {
                                        self.mensagem_status = "Preencha Razão Social e CNPJ.".to_string();
                                    } else if let Some(eid) = self.emp_edit_id {
                                        if let Some(emp) = self.syscad.empresas.get_mut(&eid) {
                                            emp.razao_social = self.emp_razao.trim().to_string();
                                            emp.nome_fantasia = self.emp_fantasia.trim().to_string();
                                            emp.cnpj = cnpj_limpo.clone();
                                            emp.inscricao_estadual = self.emp_ie.trim().to_string();
                                            emp.uf = self.emp_uf.trim().to_uppercase();
                                            emp.endereco = self.emp_end.trim().to_string();
                                            emp.numero = self.emp_num.trim().to_string();
                                            emp.complemento = self.emp_cmp.trim().to_string();
                                            emp.cep = self.emp_cep.trim().to_string();
                                            emp.telefone_comercial = self.emp_fone.trim().to_string();
                                        }
                                        if let Some(client) = self.db_client.as_mut() {
                                            let _ = atualizar_empresa(
                                                client,
                                                eid as i64,
                                                self.emp_razao.trim(),
                                                self.emp_fantasia.trim(),
                                                &cnpj_limpo,
                                                self.emp_ie.trim(),
                                                &self.emp_uf.trim().to_uppercase(),
                                                self.emp_end.trim(),
                                                self.emp_num.trim(),
                                                self.emp_cmp.trim(),
                                                self.emp_cep.trim(),
                                                self.emp_fone.trim(),
                                            );
                                        }
                                        self.mensagem_status = format!("Empresa #{} atualizada.", eid);
                                        self.emp_edit_id = None;
                                        self.emp_drawer_aberto = false;
                                        self.salvar_dados();
                                    } else {
                                        match self.syscad.criar_empresa(self.emp_razao.trim(), &cnpj_limpo) {
                                            Ok(e) => {
                                                if let Some(emp) = self.syscad.empresas.get_mut(&e.id) {
                                                    emp.nome_fantasia = self.emp_fantasia.trim().to_string();
                                                    emp.inscricao_estadual = self.emp_ie.trim().to_string();
                                                    emp.uf = self.emp_uf.trim().to_uppercase();
                                                    emp.endereco = self.emp_end.trim().to_string();
                                                    emp.numero = self.emp_num.trim().to_string();
                                                    emp.complemento = self.emp_cmp.trim().to_string();
                                                    emp.cep = self.emp_cep.trim().to_string();
                                                    emp.telefone_comercial = self.emp_fone.trim().to_string();
                                                }
                                                let mut id_final = e.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    match inserir_empresa(
                                                        client,
                                                        &e.razao_social,
                                                        self.emp_fantasia.trim(),
                                                        &e.cnpj,
                                                        self.emp_ie.trim(),
                                                        &self.emp_uf.trim().to_uppercase(),
                                                        self.emp_end.trim(),
                                                        self.emp_num.trim(),
                                                        self.emp_cmp.trim(),
                                                        self.emp_cep.trim(),
                                                        self.emp_fone.trim(),
                                                        0,
                                                    ) {
                                                        Ok(db_id) => {
                                                            id_final = reatribuir_id_mapa(
                                                                &mut self.syscad.empresas,
                                                                e.id,
                                                                db_id as u64,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.syscad.sincronizar_ids();
                                                        }
                                                        Err(err) => db_err = Some(err.to_string()),
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Empresa #{} criada.", id_final),
                                                    db_err,
                                                );
                                                self.emp_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                            Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                        }
                                    }
                                }
                                if ui.button("Fechar").clicked() {
                                    self.emp_drawer_aberto = false;
                                    self.emp_edit_id = None;
                                }
                            });
                        });
                });
        }

        // SlideOver direito para Cadastro Unificado (Order::Foreground acima do backdrop)
        if self.aba_ativa == Aba::SysCad && self.cad_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_cadastro"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            ui.heading(if self.cad_edit_id.is_some() { "Editar Cadastro" } else { "Novo Cadastro" });
                            ui.separator();
                            egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                ui.add_space(6.0);
                                ui.label("Empresa ID:");
                                ui.add(egui::TextEdit::singleline(&mut self.cad_emp_id).desired_width(ui.available_width()));
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.label("Tipo:");
                                    ui.radio_value(&mut self.cad_eh_pf, false, "PJ (CNPJ)");
                                    ui.radio_value(&mut self.cad_eh_pf, true, "PF (CPF)");
                                });
                                ui.label("Nome / Razão Social:");
                                ui.add(egui::TextEdit::singleline(&mut self.cad_nome).hint_text("Nome completo ou razão social").desired_width(ui.available_width()));
                                ui.label(if self.cad_eh_pf { "CPF:" } else { "CNPJ:" });
                                if ui.add(egui::TextEdit::singleline(&mut self.cad_doc).hint_text(if self.cad_eh_pf { "000.000.000-00" } else { "AA.AAA.AAA/AAAA-00" }).desired_width(ui.available_width())).changed() {
                                    self.cad_doc = formatar_documento(&self.cad_doc, self.cad_eh_pf);
                                }
                                ui.label(if self.cad_eh_pf { "RG:" } else { "Inscrição Estadual:" });
                                ui.add(egui::TextEdit::singleline(&mut self.cad_doc_seq).desired_width(ui.available_width()));
                                ui.horizontal(|ui| {
                                    ui.label("UF:");
                                    ui.add(egui::TextEdit::singleline(&mut self.cad_uf).hint_text("SP").desired_width(45.0));
                                    ui.label("CEP:");
                                    ui.add(egui::TextEdit::singleline(&mut self.cad_cep).hint_text("00000000").desired_width(110.0));
                                });
                                ui.label("Endereço:");
                                ui.add(egui::TextEdit::singleline(&mut self.cad_end).desired_width(ui.available_width()));
                                ui.horizontal(|ui| {
                                    ui.label("Nº:");
                                    ui.add(egui::TextEdit::singleline(&mut self.cad_num).desired_width(60.0));
                                    ui.label("Compl.:");
                                    ui.add(egui::TextEdit::singleline(&mut self.cad_cmp).desired_width(140.0));
                                });
                                ui.label("Área de Atuação:");
                                ui.add(egui::TextEdit::singleline(&mut self.cad_area).desired_width(ui.available_width()));
                                ui.add_space(6.0);
                                ui.label("Papéis (mesmo CPF/CNPJ pode acumular papéis):");
                                ui.checkbox(&mut self.cad_papeis[0], "Cliente");
                                ui.checkbox(&mut self.cad_papeis[1], "Fornecedor");
                                ui.checkbox(&mut self.cad_papeis[2], "Funcionário");
                                ui.checkbox(&mut self.cad_papeis[3], "Representante");
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                let lbl = if self.cad_edit_id.is_some() { "Salvar Alteração" } else { "Salvar" };
                                if ui.add(egui::Button::new(lbl).fill(ACCENT)).clicked() {
                                    let mut papeis = Vec::new();
                                    if self.cad_papeis[0] { papeis.push(PapelCadastro::Cliente); }
                                    if self.cad_papeis[1] { papeis.push(PapelCadastro::Fornecedor); }
                                    if self.cad_papeis[2] { papeis.push(PapelCadastro::Funcionario); }
                                    if self.cad_papeis[3] { papeis.push(PapelCadastro::Representante); }
                                    let tcad: i16 = if self.cad_eh_pf { 1 } else { 0 };

                                    let doc_limpo = limpar_documento(&self.cad_doc, self.cad_eh_pf);
                                    if self.cad_nome.trim().is_empty() || doc_limpo.is_empty() || papeis.is_empty() {
                                        self.mensagem_status = "Preencha Nome, Documento e ao menos 1 papel.".to_string();
                                    } else if let Some(cid) = self.cad_edit_id {
                                        let papeis_set: std::collections::HashSet<PapelCadastro> = papeis.into_iter().collect();
                                        if let Some(c) = self.syscad.cadastros.get_mut(&cid) {
                                            c.nome_razao = self.cad_nome.trim().to_string();
                                            c.documento = doc_limpo.clone();
                                            c.documento_secundario = self.cad_doc_seq.trim().to_string();
                                            c.uf = self.cad_uf.trim().to_uppercase();
                                            c.endereco = self.cad_end.trim().to_string();
                                            c.numero = self.cad_num.trim().to_string();
                                            c.complemento = self.cad_cmp.trim().to_string();
                                            c.cep = self.cad_cep.trim().to_string();
                                            c.area_atuacao = self.cad_area.trim().to_string();
                                            c.papeis = papeis_set.clone();
                                        }
                                        let mut db_err = None;
                                        if let Some(client) = self.db_client.as_mut() {
                                            if let Err(e) = atualizar_cadastro(
                                                client,
                                                cid as i64,
                                                tcad,
                                                self.cad_nome.trim(),
                                                &doc_limpo,
                                                self.cad_doc_seq.trim(),
                                                &self.cad_uf.trim().to_uppercase(),
                                                self.cad_end.trim(),
                                                self.cad_num.trim(),
                                                self.cad_cmp.trim(),
                                                self.cad_cep.trim(),
                                                self.cad_area.trim(),
                                            ) {
                                                db_err = Some(e.to_string());
                                            } else if let Err(e) = salvar_papeis_cadastro(client, cid as i64, &papeis_set) {
                                                db_err = Some(e.to_string());
                                            }
                                        }
                                        self.mensagem_status = aplicar_aviso_db(
                                            format!("Cadastro #{} atualizado.", cid),
                                            db_err,
                                        );
                                        self.cad_edit_id = None;
                                        self.cad_drawer_aberto = false;
                                        self.salvar_dados();
                                    } else {
                                        let eid = self.cad_emp_id.parse::<u64>().unwrap_or(1);
                                        let papeis_set: std::collections::HashSet<PapelCadastro> = papeis.iter().copied().collect();
                                        match self.syscad.criar_cadastro(eid, self.cad_nome.trim(), &doc_limpo, papeis) {
                                            Ok(c) => {
                                                if let Some(cad) = self.syscad.cadastros.get_mut(&c.id) {
                                                    cad.documento_secundario = self.cad_doc_seq.trim().to_string();
                                                    cad.uf = self.cad_uf.trim().to_uppercase();
                                                    cad.endereco = self.cad_end.trim().to_string();
                                                    cad.numero = self.cad_num.trim().to_string();
                                                    cad.complemento = self.cad_cmp.trim().to_string();
                                                    cad.cep = self.cad_cep.trim().to_string();
                                                    cad.area_atuacao = self.cad_area.trim().to_string();
                                                }
                                                let mut id_final = c.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    match inserir_cadastro(
                                                        client,
                                                        eid as i64,
                                                        tcad,
                                                        &c.nome_razao,
                                                        &c.documento,
                                                        self.cad_doc_seq.trim(),
                                                        &self.cad_uf.trim().to_uppercase(),
                                                        self.cad_end.trim(),
                                                        self.cad_num.trim(),
                                                        self.cad_cmp.trim(),
                                                        self.cad_cep.trim(),
                                                        self.cad_area.trim(),
                                                    ) {
                                                        Ok(db_id) => {
                                                            id_final = reatribuir_id_mapa(
                                                                &mut self.syscad.cadastros,
                                                                c.id,
                                                                db_id as u64,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.syscad.sincronizar_ids();
                                                            if let Err(e) = salvar_papeis_cadastro(client, id_final as i64, &papeis_set) {
                                                                db_err = Some(e.to_string());
                                                            }
                                                        }
                                                        Err(e) => db_err = Some(e.to_string()),
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Cadastro #{} criado.", id_final),
                                                    db_err,
                                                );
                                                self.cad_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                            Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                        }
                                    }
                                }
                                if ui.button("Fechar").clicked() {
                                    self.cad_drawer_aberto = false;
                                    self.cad_edit_id = None;
                                }
                            });
                        });
                });
        }

        // SlideOver direito para Operador (SysMan / Order::Foreground acima do backdrop)
        if self.aba_ativa == Aba::SysCad && self.op_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 430.0;
            egui::Area::new(egui::Id::new("slideover_operador"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            ui.heading(if self.op_edit_login.is_some() {
                                "Editar Operador"
                            } else {
                                "Novo Operador"
                            });
                            ui.separator();
                            egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                ui.add_space(6.0);
                                ui.label("Login:");
                                ui.add_enabled(
                                    self.op_edit_login.is_none(),
                                    egui::TextEdit::singleline(&mut self.op_login)
                                        .hint_text("Ex: joao.silva")
                                        .desired_width(ui.available_width()),
                                );
                                ui.label("Senha:");
                                let senha_hint = if self.op_edit_login.is_some() {
                                    "Deixe em branco para manter"
                                } else {
                                    "Mínimo 4 caracteres"
                                };
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.op_senha)
                                        .password(true)
                                        .hint_text(senha_hint)
                                        .desired_width(ui.available_width()),
                                );
                                ui.label("Perfil:");
                                egui::ComboBox::from_id_salt("cb_op_role")
                                    .selected_text(self.op_role.as_str())
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut self.op_role, Role::Operador, "OPERADOR");
                                        ui.selectable_value(&mut self.op_role, Role::Admin, "ADMIN");
                                    });
                                ui.label("E-mail:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.op_email)
                                        .hint_text("operador@empresa.com")
                                        .desired_width(ui.available_width()),
                                );
                                ui.horizontal(|ui| {
                                    ui.label("Empresa Padrão (ID):");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.op_emp_padrao)
                                            .desired_width(60.0),
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Limite de Desconto (%):");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.op_lim_desc)
                                            .desired_width(80.0),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.separator();
                                ui.strong("Matriz de Acessos (ACESSOS)");
                                if self.op_role == Role::Admin {
                                    ui.label(
                                        RichText::new(
                                            "Perfil ADMIN possui acesso total automático a todos os módulos.",
                                        )
                                        .size(12.0)
                                        .color(TEXT_MUTED),
                                    );
                                } else {
                                    egui::Grid::new("grid_op_acessos")
                                        .striped(true)
                                        .num_columns(7)
                                        .show(ui, |ui| {
                                            ui.strong("Módulo");
                                            ui.strong("VIS");
                                            ui.strong("BRW");
                                            ui.strong("FND");
                                            ui.strong("INS");
                                            ui.strong("UPD");
                                            ui.strong("DEL");
                                            ui.end_row();
                                            for (modulo, perm) in &mut self.op_permissoes {
                                                ui.label(modulo.as_str());
                                                ui.checkbox(&mut perm.flag_vis, "");
                                                ui.checkbox(&mut perm.flag_brw, "");
                                                ui.checkbox(&mut perm.flag_fnd, "");
                                                ui.checkbox(&mut perm.flag_ins, "");
                                                ui.checkbox(&mut perm.flag_upd, "");
                                                ui.checkbox(&mut perm.flag_del, "");
                                                ui.end_row();
                                            }
                                        });
                                }
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                let lbl = if self.op_edit_login.is_some() {
                                    "Salvar Alteração"
                                } else {
                                    "Salvar"
                                };
                                if ui.add(egui::Button::new(lbl).fill(ACCENT)).clicked() {
                                    let emp_id = self.op_emp_padrao.trim().parse::<u64>().unwrap_or(1).max(1);
                                    let lim_desc = self
                                        .op_lim_desc
                                        .trim()
                                        .replace(',', ".")
                                        .parse::<f64>()
                                        .unwrap_or(0.0)
                                        .clamp(0.0, 100.0);

                                    if let Some(edit_login) = self.op_edit_login.clone() {
                                        let nova_senha = if self.op_senha.is_empty() {
                                            None
                                        } else {
                                            Some(self.op_senha.as_str())
                                        };
                                        match self.auth.atualizar_operador(
                                            &edit_login,
                                            self.op_role.clone(),
                                            &self.op_email,
                                            emp_id,
                                            lim_desc,
                                            nova_senha,
                                        ) {
                                            Ok(u) => {
                                                for (modulo, perm) in &self.op_permissoes {
                                                    let _ = self.auth.definir_permissao(
                                                        &u.login,
                                                        modulo,
                                                        perm.clone(),
                                                    );
                                                }
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Err(e) = inserir_operador(client, &u) {
                                                        db_err = Some(e.to_string());
                                                    } else {
                                                        for (modulo, perm) in &self.op_permissoes {
                                                            if let Err(e) = salvar_acesso(
                                                                client, &u.login, modulo, perm,
                                                            ) {
                                                                db_err.get_or_insert_with(|| {
                                                                    e.to_string()
                                                                });
                                                            }
                                                        }
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Operador '{}' atualizado.", u.login),
                                                    db_err,
                                                );
                                                self.op_edit_login = None;
                                                self.op_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                            Err(e) => {
                                                self.mensagem_status = format!("Erro: {:?}", e);
                                            }
                                        }
                                    } else {
                                        match self.auth.cadastrar_operador_completo(
                                            &self.op_login,
                                            &self.op_senha,
                                            self.op_role.clone(),
                                            &self.op_email,
                                            emp_id,
                                            lim_desc,
                                        ) {
                                            Ok(u) => {
                                                for (modulo, perm) in &self.op_permissoes {
                                                    let _ = self.auth.definir_permissao(
                                                        &u.login,
                                                        modulo,
                                                        perm.clone(),
                                                    );
                                                }
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Err(e) = inserir_operador(client, &u) {
                                                        db_err = Some(e.to_string());
                                                    } else {
                                                        for (modulo, perm) in &self.op_permissoes {
                                                            if let Err(e) = salvar_acesso(
                                                                client, &u.login, modulo, perm,
                                                            ) {
                                                                db_err.get_or_insert_with(|| {
                                                                    e.to_string()
                                                                });
                                                            }
                                                        }
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Operador '{}' criado.", u.login),
                                                    db_err,
                                                );
                                                self.op_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                            Err(e) => {
                                                self.mensagem_status = format!("Erro: {:?}", e);
                                            }
                                        }
                                    }
                                }
                                if ui.button("Fechar").clicked() {
                                    self.op_drawer_aberto = false;
                                    self.op_edit_login = None;
                                }
                            });
                        });
                });
        }

        // SlideOver direito para Produto (Order::Foreground acima do backdrop)
        if self.aba_ativa == Aba::SysEstq && self.prod_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_produto"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            ui.heading(if self.prod_edit_id.is_some() {
                                "Editar Produto"
                            } else {
                                "Novo Produto"
                            });
                            ui.separator();
                            egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                ui.add_space(6.0);
                                ui.label("Referência (REF_PROD):");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.prod_ref)
                                        .hint_text("Ex: 01-001")
                                        .desired_width(ui.available_width()),
                                );
                                ui.label("Descrição (DSC_PROD):");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.prod_desc)
                                        .hint_text("Descrição do produto")
                                        .desired_width(ui.available_width()),
                                );
                                ui.label("Descrição Reduzida (DSC_PROD_RED):");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.prod_desc_red)
                                        .hint_text("Descrição curta")
                                        .desired_width(ui.available_width()),
                                );
                                ui.horizontal(|ui| {
                                    ui.label("Unidade:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.prod_un)
                                            .hint_text("UN")
                                            .desired_width(60.0),
                                    );
                                    ui.label("Fator Conv.:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.prod_fat)
                                            .hint_text("1.0")
                                            .desired_width(70.0),
                                    );
                                });
                                ui.add_space(6.0);
                                ui.checkbox(&mut self.prod_neg, "Permite estoque negativo (FLAG_NEG)");
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                let lbl = if self.prod_edit_id.is_some() {
                                    "Salvar Alteração"
                                } else {
                                    "Salvar"
                                };
                                if ui.add(egui::Button::new(lbl).fill(ACCENT)).clicked() {
                                    let fator = self.prod_fat.trim().parse::<f64>().unwrap_or(1.0);
                                    let un = if self.prod_un.trim().is_empty() {
                                        "UN".to_string()
                                    } else {
                                        self.prod_un.trim().to_uppercase()
                                    };
                                    if self.prod_desc.trim().is_empty() {
                                        self.mensagem_status = "Preencha a Descrição do produto.".to_string();
                                    } else if let Some(pid) = self.prod_edit_id {
                                        if let Some(p) = self.sysestq.produtos.get_mut(&pid) {
                                            p.referencia = self.prod_ref.trim().to_string();
                                            p.descricao = self.prod_desc.trim().to_string();
                                            p.descricao_reduzida = self.prod_desc_red.trim().to_string();
                                            p.unidade = un.clone();
                                            p.permite_negativo = self.prod_neg;
                                            p.fator_conversao = fator;
                                        }
                                        if let Some(client) = self.db_client.as_mut() {
                                            let _ = atualizar_produto(
                                                client,
                                                pid as i64,
                                                self.prod_ref.trim(),
                                                self.prod_desc.trim(),
                                                self.prod_desc_red.trim(),
                                                &un,
                                                self.prod_neg,
                                                fator,
                                            );
                                        }
                                        self.mensagem_status = format!("Produto #{} atualizado.", pid);
                                        self.prod_edit_id = None;
                                        self.prod_drawer_aberto = false;
                                        self.salvar_dados();
                                    } else {
                                        let prod = self.sysestq.criar_produto(
                                            self.prod_ref.trim(),
                                            self.prod_desc.trim(),
                                            self.prod_desc_red.trim(),
                                            &un,
                                            self.prod_neg,
                                            fator,
                                        );
                                        let mut id_final = prod.id;
                                        let mut db_err = None;
                                        if let Some(client) = self.db_client.as_mut() {
                                            match inserir_produto(
                                                client,
                                                &prod.referencia,
                                                &prod.descricao,
                                                &prod.descricao_reduzida,
                                                &prod.unidade,
                                                prod.permite_negativo,
                                                prod.fator_conversao,
                                            ) {
                                                Ok(db_id) => {
                                                    id_final = reatribuir_id_mapa(
                                                        &mut self.sysestq.produtos,
                                                        prod.id,
                                                        db_id as u64,
                                                        |item, nid| item.id = nid,
                                                    );
                                                    self.sysestq.sincronizar_ids();
                                                }
                                                Err(e) => db_err = Some(e.to_string()),
                                            }
                                        }
                                        self.mensagem_status = aplicar_aviso_db(
                                            format!("Produto #{} criado.", id_final),
                                            db_err,
                                        );
                                        self.prod_drawer_aberto = false;
                                        self.salvar_dados();
                                    }
                                }
                                if ui.button("Fechar").clicked() {
                                    self.prod_drawer_aberto = false;
                                    self.prod_edit_id = None;
                                }
                            });
                        });
                });
        }

        // SlideOver direito para Novo Pedido (Order::Foreground acima do backdrop)
        if self.aba_ativa == Aba::SysPed && self.ped_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_pedido"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            ui.heading("Novo Pedido");
                            ui.separator();
                            egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                ui.add_space(6.0);
                                ui.label("Tipo de Pedido:");
                                egui::ComboBox::from_id_salt("ped_tipo_cb")
                                    .selected_text(self.ped_tipo.as_str())
                                    .show_ui(ui, |ui| {
                                        ui.selectable_value(&mut self.ped_tipo, TipoPedido::Venda, "Venda");
                                        ui.selectable_value(&mut self.ped_tipo, TipoPedido::Orcamento, "Orcamento");
                                        ui.selectable_value(&mut self.ped_tipo, TipoPedido::Compra, "Compra");
                                        ui.selectable_value(&mut self.ped_tipo, TipoPedido::Exportacao, "Exportacao");
                                        ui.selectable_value(&mut self.ped_tipo, TipoPedido::Filial, "Filial");
                                        ui.selectable_value(&mut self.ped_tipo, TipoPedido::Internet, "Internet");
                                        ui.selectable_value(&mut self.ped_tipo, TipoPedido::Assistencia, "Assistencia");
                                    });
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.label("Cadastro ID:");
                                    ui.add(egui::TextEdit::singleline(&mut self.ped_cad_id).desired_width(70.0));
                                    ui.label("Produto ID:");
                                    ui.add(egui::TextEdit::singleline(&mut self.ped_prod_id).desired_width(70.0));
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Qtd:");
                                    ui.add(egui::TextEdit::singleline(&mut self.ped_qtd).desired_width(60.0));
                                    ui.label("Valor:");
                                    ui.add(egui::TextEdit::singleline(&mut self.ped_valor).desired_width(75.0));
                                    ui.label("Desc:");
                                    ui.add(egui::TextEdit::singleline(&mut self.ped_desc).desired_width(60.0));
                                });
                                ui.label("Nº Externo (NUM_EXTR):");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.ped_num_extr)
                                        .hint_text("Ordem / referência externa")
                                        .desired_width(ui.available_width()),
                                );
                                ui.label("Prazos (LST_PRZ):");
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.ped_prazos)
                                        .hint_text("Ex: 30/60/90")
                                        .desired_width(ui.available_width()),
                                );
                                ui.add_space(6.0);
                                ui.checkbox(&mut self.ped_entr_parc, "Entrega parcial (FLAG_ENTR_PARC)");
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new("Salvar").fill(ACCENT)).clicked() {
                                    let cid = self.ped_cad_id.parse::<u64>().unwrap_or(1);
                                    let pid = self.ped_prod_id.parse::<u64>().unwrap_or(1);
                                    let qtd = self.ped_qtd.parse::<f64>().unwrap_or(0.0);
                                    let val = self.ped_valor.parse::<f64>().unwrap_or(0.0);
                                    let desc = self.ped_desc.parse::<f64>().unwrap_or(0.0);
                                    let op = self.sessao.as_ref().map(|s| s.login.as_str()).unwrap_or("admin");
                                    let item_ped = ItemPedidoComercial {
                                        produto_id: pid,
                                        quantidade: qtd,
                                        valor_unitario: val,
                                        desconto: desc,
                                    };
                                    match self.sysped.criar_pedido(
                                        1,
                                        cid,
                                        self.ped_tipo,
                                        vec![item_ped.clone()],
                                        op,
                                    ) {
                                        Ok(p) => {
                                            let num_extr = self.ped_num_extr.trim().to_string();
                                            let prazos = self.ped_prazos.trim().to_string();
                                            if let Some(ped) = self.sysped.pedidos.get_mut(&p.id) {
                                                ped.numero_externo = num_extr.clone();
                                                ped.prazos = prazos.clone();
                                                ped.entrega_parcial = self.ped_entr_parc;
                                            }
                                            let mut id_final = p.id;
                                            let mut db_err = None;
                                            if let Some(client) = self.db_client.as_mut() {
                                                match inserir_pedido(
                                                    client,
                                                    1,
                                                    cid as i64,
                                                    p.tipo.as_str(),
                                                    "Aberto",
                                                    p.total(),
                                                    &num_extr,
                                                    &prazos,
                                                    self.ped_entr_parc,
                                                ) {
                                                    Ok(db_id) => {
                                                        id_final = reatribuir_id_mapa(
                                                            &mut self.sysped.pedidos,
                                                            p.id,
                                                            db_id as u64,
                                                            |item, nid| item.id = nid,
                                                        );
                                                        self.sysped.sincronizar_ids();
                                                        if let Err(e) = inserir_item_pedido(client, id_final as i64, &item_ped) {
                                                            db_err = Some(e.to_string());
                                                        }
                                                        if let Err(e) = inserir_historico_pedido(client, id_final as i64, "Abertura", op) {
                                                            db_err.get_or_insert_with(|| e.to_string());
                                                        }
                                                    }
                                                    Err(e) => db_err = Some(e.to_string()),
                                                }
                                            }
                                            self.mensagem_status = aplicar_aviso_db(
                                                format!("Pedido #{} criado.", id_final),
                                                db_err,
                                            );
                                            self.ped_drawer_aberto = false;
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    }
                                }
                                if ui.button("Fechar").clicked() {
                                    self.ped_drawer_aberto = false;
                                }
                            });
                        });
                });
        }

        // SlideOver direito para Financeiro (Duplicata ou Lançamento — Order::Foreground)
        if self.aba_ativa == Aba::SysFin && self.fin_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_duplicata"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            if self.sysfin_subaba == 0 {
                                if let Some(dup_id) = self.fin_parcial_dup_id {
                                    ui.heading(format!("Baixa Parcial — Dup #{} (RN-24)", dup_id));
                                    ui.separator();
                                    let (vlr_tot, vlr_pg, saldo_ab) = self
                                        .sysfin
                                        .duplicatas
                                        .get(&dup_id)
                                        .map(|d| (d.valor, d.valor_pago, d.saldo_aberto()))
                                        .unwrap_or((0.0, 0.0, 0.0));
                                    egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                        ui.add_space(6.0);
                                        ui.label(format!("Valor Total: R$ {:.2}", vlr_tot));
                                        ui.label(format!("Já Pago: R$ {:.2}", vlr_pg));
                                        ui.strong(format!("Saldo em Aberto: R$ {:.2}", saldo_ab));
                                        ui.add_space(6.0);
                                        ui.label("Conta Destino ID:");
                                        ui.add(egui::TextEdit::singleline(&mut self.lanc_conta_id).desired_width(ui.available_width()));
                                        ui.label("Valor a Pagar Agora:");
                                        ui.add(egui::TextEdit::singleline(&mut self.fin_parcial_valor).desired_width(ui.available_width()));
                                    });
                                    ui.add_space(12.0);
                                    ui.horizontal(|ui| {
                                        if ui.add(egui::Button::new("Registrar Pagamento").fill(ACCENT)).clicked() {
                                            let conta_id = self.lanc_conta_id.trim().parse::<u64>().unwrap_or(1).max(1);
                                            let vlr_pgto = self.fin_parcial_valor.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                            match self.sysfin.baixar_duplicata_parcial(dup_id, conta_id, vlr_pgto) {
                                                Ok(lanc) => {
                                                    let (novo_pago, flag_parc, status_str) = self
                                                        .sysfin
                                                        .duplicatas
                                                        .get(&dup_id)
                                                        .map(|d| (d.valor_pago, d.flag_parcial, d.status.as_str()))
                                                        .unwrap_or((vlr_pgto, true, "Aberta"));
                                                    let mut db_err = None;
                                                    if let Some(client) = self.db_client.as_mut() {
                                                        if let Err(e) = atualizar_pagamento_duplicata(
                                                            client,
                                                            dup_id as i64,
                                                            novo_pago,
                                                            flag_parc,
                                                            status_str,
                                                        ) {
                                                            db_err = Some(e.to_string());
                                                        }
                                                        match inserir_lancamento_conta(client, &lanc) {
                                                            Ok(db_id) => {
                                                                reatribuir_id_vec(
                                                                    &mut self.sysfin.lancamentos,
                                                                    lanc.id,
                                                                    db_id as u64,
                                                                    |item| item.id,
                                                                    |item, nid| item.id = nid,
                                                                );
                                                                self.sysfin.sincronizar_ids();
                                                            }
                                                            Err(e) => {
                                                                db_err.get_or_insert_with(|| e.to_string());
                                                            }
                                                        }
                                                    }
                                                    self.mensagem_status = aplicar_aviso_db(
                                                        format!(
                                                            "Pagamento de R$ {:.2} registrado na Duplicata #{} ({}).",
                                                            lanc.valor, dup_id, status_str
                                                        ),
                                                        db_err,
                                                    );
                                                    self.fin_parcial_dup_id = None;
                                                    self.fin_drawer_aberto = false;
                                                    self.salvar_dados();
                                                }
                                                Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                            }
                                        }
                                        if ui.button("Fechar").clicked() {
                                            self.fin_parcial_dup_id = None;
                                            self.fin_drawer_aberto = false;
                                        }
                                    });
                                } else {
                                    ui.heading("Nova Duplicata");
                                    ui.separator();
                                    egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                        ui.add_space(6.0);
                                        ui.horizontal(|ui| {
                                            ui.label("Pedido ID:");
                                            ui.add(egui::TextEdit::singleline(&mut self.fin_ped_id).desired_width(70.0));
                                            ui.label("Cadastro ID:");
                                            ui.add(egui::TextEdit::singleline(&mut self.fin_cad_id).desired_width(70.0));
                                        });
                                        ui.label("Valor:");
                                        ui.add(egui::TextEdit::singleline(&mut self.fin_valor).desired_width(ui.available_width()));
                                        ui.label("Nº Boleto (NUM_BOL):");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.fin_num_bol)
                                                .hint_text("Número bancário / boleto")
                                                .desired_width(ui.available_width()),
                                        );
                                        ui.label("Data de Vencimento (DTA_VENC):");
                                        ui.add(
                                            egui::TextEdit::singleline(&mut self.fin_dta_venc)
                                                .hint_text("DD/MM/AAAA")
                                                .desired_width(ui.available_width()),
                                        );
                                    });
                                    ui.add_space(12.0);
                                    ui.horizontal(|ui| {
                                        if ui.add(egui::Button::new("Emitir").fill(ACCENT)).clicked() {
                                            let pid = self.fin_ped_id.parse::<u64>().unwrap_or(1);
                                            let cid = self.fin_cad_id.parse::<u64>().unwrap_or(1);
                                            let val = self.fin_valor.parse::<f64>().unwrap_or(0.0);
                                            match self.sysfin.emitir_duplicata(1, pid, cid, 1, val) {
                                                Ok(d) => {
                                                    let bol = self.fin_num_bol.trim().to_string();
                                                    let venc = self.fin_dta_venc.trim().to_string();
                                                    if let Some(dup) = self.sysfin.duplicatas.get_mut(&d.id) {
                                                        dup.numero_boleto = bol.clone();
                                                        dup.data_vencimento = venc.clone();
                                                    }
                                                    let mut id_final = d.id;
                                                    let mut db_err = None;
                                                    if let Some(client) = self.db_client.as_mut() {
                                                        match inserir_duplicata(
                                                            client,
                                                            1,
                                                            pid as i64,
                                                            cid as i64,
                                                            1,
                                                            val,
                                                            &bol,
                                                            &venc,
                                                            "Aberta",
                                                        ) {
                                                            Ok(db_id) => {
                                                                id_final = reatribuir_id_mapa(
                                                                    &mut self.sysfin.duplicatas,
                                                                    d.id,
                                                                    db_id as u64,
                                                                    |item, nid| item.id = nid,
                                                                );
                                                                self.sysfin.sincronizar_ids();
                                                            }
                                                            Err(e) => db_err = Some(e.to_string()),
                                                        }
                                                    }
                                                    self.mensagem_status = aplicar_aviso_db(
                                                        format!("Duplicata #{} emitida.", id_final),
                                                        db_err,
                                                    );
                                                    self.fin_drawer_aberto = false;
                                                    self.salvar_dados();
                                                }
                                                Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                            }
                                        }
                                        if ui.button("Fechar").clicked() {
                                            self.fin_drawer_aberto = false;
                                        }
                                    });
                                }
                            } else if self.sysfin_subaba == 1 {
                                ui.heading("Novo Lançamento (SysBcCx)");
                                ui.separator();
                                egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                    ui.add_space(6.0);
                                    ui.label("Conta ID:");
                                    ui.add(egui::TextEdit::singleline(&mut self.lanc_conta_id).desired_width(ui.available_width()));
                                    ui.label("Tipo:");
                                    egui::ComboBox::from_id_salt("cb_lanc_tipo")
                                        .selected_text(self.lanc_tipo.as_str())
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(&mut self.lanc_tipo, TipoLancamento::Efetivo, "Efetivo");
                                            ui.selectable_value(&mut self.lanc_tipo, TipoLancamento::Previsao, "Previsao");
                                        });
                                    ui.label("Natureza:");
                                    egui::ComboBox::from_id_salt("cb_lanc_nat")
                                        .selected_text(self.lanc_natureza.as_str())
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(&mut self.lanc_natureza, NaturezaLancamento::Credito, "Credito");
                                            ui.selectable_value(&mut self.lanc_natureza, NaturezaLancamento::Debito, "Debito");
                                        });
                                    ui.label("Valor:");
                                    ui.add(egui::TextEdit::singleline(&mut self.lanc_valor).desired_width(ui.available_width()));
                                    ui.label("Histórico:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.lanc_hist)
                                            .hint_text("Descrição do movimento")
                                            .desired_width(ui.available_width()),
                                    );
                                });
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    if ui.add(egui::Button::new("Lançar").fill(ACCENT)).clicked() {
                                        let conta_id = self.lanc_conta_id.trim().parse::<u64>().unwrap_or(1).max(1);
                                        let valor = self.lanc_valor.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                        let hist = if self.lanc_hist.trim().is_empty() {
                                            "Lançamento manual"
                                        } else {
                                            self.lanc_hist.trim()
                                        };
                                        match self.sysfin.registrar_lancamento(
                                            1,
                                            conta_id,
                                            None,
                                            self.lanc_tipo,
                                            self.lanc_natureza,
                                            valor,
                                            hist,
                                        ) {
                                            Ok(l) => {
                                                let mut id_final = l.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    match inserir_lancamento_conta(client, &l) {
                                                        Ok(db_id) => {
                                                            id_final = reatribuir_id_vec(
                                                                &mut self.sysfin.lancamentos,
                                                                l.id,
                                                                db_id as u64,
                                                                |item| item.id,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.sysfin.sincronizar_ids();
                                                        }
                                                        Err(e) => db_err = Some(e.to_string()),
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Lançamento #{} registrado.", id_final),
                                                    db_err,
                                                );
                                                self.fin_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                            Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                        }
                                    }
                                    if ui.button("Fechar").clicked() {
                                        self.fin_drawer_aberto = false;
                                    }
                                });
                            } else {
                                ui.heading("Nova Transferência (RN-53)");
                                ui.separator();
                                egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                    ui.add_space(6.0);
                                    ui.label("Conta Origem ID (Débito):");
                                    ui.add(egui::TextEdit::singleline(&mut self.trf_origem_id).desired_width(ui.available_width()));
                                    ui.label("Conta Destino ID (Crédito):");
                                    ui.add(egui::TextEdit::singleline(&mut self.trf_destino_id).desired_width(ui.available_width()));
                                    ui.label("Valor:");
                                    ui.add(egui::TextEdit::singleline(&mut self.trf_valor).desired_width(ui.available_width()));
                                    ui.label("Histórico:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.trf_hist)
                                            .hint_text("Motivo da transferência")
                                            .desired_width(ui.available_width()),
                                    );
                                });
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    if ui.add(egui::Button::new("Transferir").fill(ACCENT)).clicked() {
                                        let orig_id = self.trf_origem_id.trim().parse::<u64>().unwrap_or(1).max(1);
                                        let dest_id = self.trf_destino_id.trim().parse::<u64>().unwrap_or(2).max(1);
                                        let valor = self.trf_valor.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                        match self.sysfin.transferir_entre_contas(
                                            1,
                                            orig_id,
                                            dest_id,
                                            valor,
                                            &self.trf_hist,
                                        ) {
                                            Ok((deb, cred, mut trf)) => {
                                                let mut id_final = trf.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    let mut deb_final = deb.id;
                                                    let mut cred_final = cred.id;
                                                    match inserir_lancamento_conta(client, &deb) {
                                                        Ok(db_id) => {
                                                            deb_final = reatribuir_id_vec(
                                                                &mut self.sysfin.lancamentos,
                                                                deb.id,
                                                                db_id as u64,
                                                                |item| item.id,
                                                                |item, nid| item.id = nid,
                                                            );
                                                        }
                                                        Err(e) => db_err = Some(e.to_string()),
                                                    }
                                                    if db_err.is_none() {
                                                        match inserir_lancamento_conta(client, &cred) {
                                                            Ok(db_id) => {
                                                                cred_final = reatribuir_id_vec(
                                                                    &mut self.sysfin.lancamentos,
                                                                    cred.id,
                                                                    db_id as u64,
                                                                    |item| item.id,
                                                                    |item, nid| item.id = nid,
                                                                );
                                                            }
                                                            Err(e) => db_err = Some(e.to_string()),
                                                        }
                                                    }
                                                    if db_err.is_none() {
                                                        trf.lancamento_debito_id = deb_final;
                                                        trf.lancamento_credito_id = cred_final;
                                                        if let Some(t_mem) = self
                                                            .sysfin
                                                            .transferencias
                                                            .iter_mut()
                                                            .rev()
                                                            .find(|x| x.id == trf.id)
                                                        {
                                                            t_mem.lancamento_debito_id = deb_final;
                                                            t_mem.lancamento_credito_id = cred_final;
                                                        }
                                                        match inserir_transferencia_contas(client, &trf) {
                                                            Ok(db_id) => {
                                                                id_final = reatribuir_id_vec(
                                                                    &mut self.sysfin.transferencias,
                                                                    trf.id,
                                                                    db_id as u64,
                                                                    |item| item.id,
                                                                    |item, nid| item.id = nid,
                                                                );
                                                            }
                                                            Err(e) => db_err = Some(e.to_string()),
                                                        }
                                                    }
                                                    self.sysfin.sincronizar_ids();
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!(
                                                        "Transferência #{} registrada (Conta #{} -> Conta #{}).",
                                                        id_final, orig_id, dest_id
                                                    ),
                                                    db_err,
                                                );
                                                self.fin_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                            Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                        }
                                    }
                                    if ui.button("Fechar").clicked() {
                                        self.fin_drawer_aberto = false;
                                    }
                                });
                            }
                        });
                });
        }

        // SlideOver direito para Nova Ordem de Serviço (Order::Foreground acima do backdrop)
        if self.aba_ativa == Aba::SysSrv && self.os_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_os"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            if let Some(alvo_id) = self.os_insumo_alvo_id {
                                ui.heading(format!("Insumo — OS #{}", alvo_id));
                                ui.separator();
                                let alt = self.os_ins_alt.trim().replace(',', ".").parse::<f64>().unwrap_or(1.0);
                                let larg = self.os_ins_larg.trim().replace(',', ".").parse::<f64>().unwrap_or(1.0);
                                let comp = self.os_ins_comp.trim().replace(',', ".").parse::<f64>().unwrap_or(1.0);
                                let qtd_dim = calcular_quantidade_dimensional(alt, larg, comp);
                                egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                    ui.add_space(6.0);
                                    ui.label("Descrição do Insumo:");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.os_ins_desc)
                                            .hint_text("Peça, material ou atividade")
                                            .desired_width(ui.available_width()),
                                    );
                                    ui.label("Tipo (FLAG_TINS):");
                                    egui::ComboBox::from_id_salt("cb_os_ins_tipo")
                                        .selected_text(self.os_ins_tipo.as_str())
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(&mut self.os_ins_tipo, TipoInsumo::Material, "Material");
                                            ui.selectable_value(&mut self.os_ins_tipo, TipoInsumo::MaoDeObra, "MaoDeObra");
                                            ui.selectable_value(&mut self.os_ins_tipo, TipoInsumo::Servico, "Servico");
                                        });
                                    ui.add_space(4.0);
                                    ui.checkbox(
                                        &mut self.os_ins_dimensional,
                                        "Quantidade dimensional (Alt × Larg × Comp — RN-SRV-11)",
                                    );
                                    if self.os_ins_dimensional {
                                        ui.horizontal(|ui| {
                                            ui.label("Alt:");
                                            ui.add(egui::TextEdit::singleline(&mut self.os_ins_alt).desired_width(55.0));
                                            ui.label("Larg:");
                                            ui.add(egui::TextEdit::singleline(&mut self.os_ins_larg).desired_width(55.0));
                                            ui.label("Comp:");
                                            ui.add(egui::TextEdit::singleline(&mut self.os_ins_comp).desired_width(55.0));
                                        });
                                        ui.label(
                                            RichText::new(format!("Quantidade calculada: {:.2}", qtd_dim))
                                                .color(TEXT_MUTED),
                                        );
                                    } else {
                                        ui.label("Quantidade:");
                                        ui.add(egui::TextEdit::singleline(&mut self.os_ins_qtd).desired_width(ui.available_width()));
                                    }
                                    ui.label("Custo Unitário:");
                                    ui.add(egui::TextEdit::singleline(&mut self.os_ins_custo).desired_width(ui.available_width()));
                                });
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    if ui.add(egui::Button::new("Adicionar Insumo").fill(ACCENT)).clicked() {
                                        let qtd = if self.os_ins_dimensional {
                                            qtd_dim
                                        } else {
                                            self.os_ins_qtd.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0)
                                        };
                                        let custo = self.os_ins_custo.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                        if self.os_ins_desc.trim().is_empty() || qtd <= 0.0 || custo <= 0.0 {
                                            self.mensagem_status = "Preencha descrição, quantidade > 0 e custo > 0.".to_string();
                                        } else {
                                            let novo_ins = InsumoOS {
                                                descricao: self.os_ins_desc.trim().to_string(),
                                                tipo: self.os_ins_tipo,
                                                quantidade: qtd,
                                                custo_unitario: custo,
                                            };
                                            match self.syssrv.adicionar_insumo(alvo_id, novo_ins.clone()) {
                                                Ok(()) => {
                                                    let mut db_err = None;
                                                    if let Some(client) = self.db_client.as_mut() {
                                                        if let Err(e) = inserir_insumo_os(client, alvo_id as i64, &novo_ins) {
                                                            db_err = Some(e.to_string());
                                                        }
                                                    }
                                                    // RN-23 / RN-34: se a OS já estiver aprovada, regenera a previsão financeira
                                                    let (aprovada, novo_total) = self
                                                        .syssrv
                                                        .ordens
                                                        .get(&alvo_id)
                                                        .map(|o| (o.aprovada, o.custo_total()))
                                                        .unwrap_or((false, 0.0));
                                                    if aprovada {
                                                        self.sysfin.atualizar_previsao_os(1, 1, alvo_id, novo_total);
                                                        let prev = self
                                                            .sysfin
                                                            .lancamentos
                                                            .iter()
                                                            .rev()
                                                            .find(|l| {
                                                                l.os_id == Some(alvo_id)
                                                                    && l.tipo == TipoLancamento::Previsao
                                                            })
                                                            .cloned();
                                                        if let Some(client) = self.db_client.as_mut() {
                                                            if let Err(e) = remover_previsoes_os(client, alvo_id as i64) {
                                                                db_err.get_or_insert_with(|| e.to_string());
                                                            } else if let Some(p_lanc) = prev {
                                                                match inserir_lancamento_conta(client, &p_lanc) {
                                                                    Ok(db_id) => {
                                                                        reatribuir_id_vec(
                                                                            &mut self.sysfin.lancamentos,
                                                                            p_lanc.id,
                                                                            db_id as u64,
                                                                            |item| item.id,
                                                                            |item, nid| item.id = nid,
                                                                        );
                                                                        self.sysfin.sincronizar_ids();
                                                                    }
                                                                    Err(e) => {
                                                                        db_err.get_or_insert_with(|| e.to_string());
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    self.mensagem_status = aplicar_aviso_db(
                                                        format!("Insumo adicionado à OS #{}.", alvo_id),
                                                        db_err,
                                                    );
                                                    self.os_insumo_alvo_id = None;
                                                    self.os_drawer_aberto = false;
                                                    self.salvar_dados();
                                                }
                                                Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                            }
                                        }
                                    }
                                    if ui.button("Fechar").clicked() {
                                        self.os_insumo_alvo_id = None;
                                        self.os_drawer_aberto = false;
                                    }
                                });
                            } else {
                                ui.heading("Nova Ordem de Serviço");
                                ui.separator();
                                egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                    ui.add_space(6.0);
                                    ui.label("Cadastro ID:");
                                    ui.add(egui::TextEdit::singleline(&mut self.os_cad_id).desired_width(ui.available_width()));
                                    ui.label("Descrição do Problema (DSC_ORD):");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.os_desc)
                                            .hint_text("Descreva o serviço/problema")
                                            .desired_width(ui.available_width()),
                                    );
                                    ui.horizontal(|ui| {
                                        ui.label("Início:");
                                        ui.add(egui::TextEdit::singleline(&mut self.os_dta_ini).hint_text("DD/MM/AAAA").desired_width(100.0));
                                        ui.label("Fim:");
                                        ui.add(egui::TextEdit::singleline(&mut self.os_dta_fim).hint_text("DD/MM/AAAA").desired_width(100.0));
                                    });
                                    ui.label("Prazos (LST_PRZ):");
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.os_prazos)
                                            .hint_text("Ex: 30 dias")
                                            .desired_width(ui.available_width()),
                                    );
                                });
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    if ui.add(egui::Button::new("Abrir OS").fill(ACCENT)).clicked() {
                                        if self.os_desc.trim().is_empty() {
                                            self.mensagem_status = "Preencha a Descrição da OS.".to_string();
                                        } else if let Err(e) = validar_datas_os(&self.os_dta_ini, &self.os_dta_fim) {
                                            self.mensagem_status = format!("Datas inválidas (RN-57): {:?}.", e);
                                        } else {
                                            let cid = self.os_cad_id.parse::<u64>().unwrap_or(1);
                                            let os = self.syssrv.abrir_os(1, cid, self.os_desc.trim());
                                            let ini = self.os_dta_ini.trim().to_string();
                                            let fim = self.os_dta_fim.trim().to_string();
                                            let prazos = self.os_prazos.trim().to_string();
                                            if let Some(item) = self.syssrv.ordens.get_mut(&os.id) {
                                                item.data_inicio = ini.clone();
                                                item.data_fim = fim.clone();
                                                item.prazos = prazos.clone();
                                            }
                                            let insumo_inicial = InsumoOS {
                                                descricao: "Atendimento inicial".into(),
                                                tipo: TipoInsumo::Servico,
                                                quantidade: 1.0,
                                                custo_unitario: 100.0,
                                            };
                                            let _ = self.syssrv.adicionar_insumo(
                                                os.id,
                                                insumo_inicial.clone(),
                                            );
                                            let mut id_final = os.id;
                                            let mut db_err = None;
                                            if let Some(client) = self.db_client.as_mut() {
                                                match inserir_ordem_servico(
                                                    client,
                                                    1,
                                                    cid as i64,
                                                    &os.descricao_problema,
                                                    &ini,
                                                    &fim,
                                                    &prazos,
                                                    "Aberta",
                                                ) {
                                                    Ok(db_id) => {
                                                        id_final = reatribuir_id_mapa(
                                                            &mut self.syssrv.ordens,
                                                            os.id,
                                                            db_id as u64,
                                                            |item, nid| item.id = nid,
                                                        );
                                                        self.syssrv.sincronizar_ids();
                                                        if let Err(e) = inserir_insumo_os(client, id_final as i64, &insumo_inicial) {
                                                            db_err = Some(e.to_string());
                                                        }
                                                    }
                                                    Err(e) => db_err = Some(e.to_string()),
                                                }
                                            }
                                            self.mensagem_status = aplicar_aviso_db(
                                                format!("OS #{} aberta.", id_final),
                                                db_err,
                                            );
                                            self.os_drawer_aberto = false;
                                            self.salvar_dados();
                                        }
                                    }
                                    if ui.button("Fechar").clicked() {
                                        self.os_drawer_aberto = false;
                                    }
                                });
                            }
                        });
                });
        }

        // SlideOver direito para SysCtb (Conta ou Cenário)
        if self.aba_ativa == Aba::SysCtb && self.ctb_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_ctb"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            if self.sysctb_subaba == 0 {
                                ui.heading("Nova Conta de Classificação");
                                ui.separator();
                                ui.add_space(8.0);
                                ui.label("Conta Pai ID (opcional):");
                                ui.add(egui::TextEdit::singleline(&mut self.ctb_pai_id).hint_text("Vazio para raiz").desired_width(ui.available_width()));
                                ui.label("Código:");
                                ui.add(egui::TextEdit::singleline(&mut self.ctb_codigo).hint_text("Ex: 1.1").desired_width(ui.available_width()));
                                ui.label("Descrição:");
                                ui.add(egui::TextEdit::singleline(&mut self.ctb_desc).hint_text("Nome da conta").desired_width(ui.available_width()));
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    if ui.add(egui::Button::new("Salvar").fill(ACCENT)).clicked() {
                                        if self.ctb_codigo.trim().is_empty() || self.ctb_desc.trim().is_empty() {
                                            self.mensagem_status = "Preencha Código e Descrição.".to_string();
                                        } else {
                                            let pai_id = self.ctb_pai_id.trim().parse::<u64>().ok();
                                            let c = self.sysctb.criar_conta(1, pai_id, self.ctb_codigo.trim(), self.ctb_desc.trim());
                                            let mut id_final = c.id;
                                            let mut db_err = None;
                                            if let Some(client) = self.db_client.as_mut() {
                                                match inserir_conta_classificacao(client, 1, pai_id.map(|v| v as i64), &c.codigo, &c.descricao) {
                                                    Ok(db_id) => {
                                                        id_final = reatribuir_id_mapa(
                                                            &mut self.sysctb.contas,
                                                            c.id,
                                                            db_id as u64,
                                                            |item, nid| item.id = nid,
                                                        );
                                                        self.sysctb.sincronizar_ids();
                                                    }
                                                    Err(e) => db_err = Some(e.to_string()),
                                                }
                                            }
                                            self.mensagem_status = aplicar_aviso_db(
                                                format!("Conta #{} criada.", id_final),
                                                db_err,
                                            );
                                            self.ctb_drawer_aberto = false;
                                            self.salvar_dados();
                                        }
                                    }
                                    if ui.button("Fechar").clicked() {
                                        self.ctb_drawer_aberto = false;
                                    }
                                });
                            } else {
                                ui.heading("Novo Cenário Financeiro");
                                ui.separator();
                                ui.add_space(8.0);
                                ui.label("Nome do Cenário:");
                                ui.add(egui::TextEdit::singleline(&mut self.ctb_cenario_nome).hint_text("Ex: Orçamento 2026").desired_width(ui.available_width()));
                                ui.add_space(6.0);
                                ui.checkbox(&mut self.ctb_cenario_base, "Cenário Base (único por empresa)");
                                ui.add_space(12.0);
                                ui.horizontal(|ui| {
                                    if ui.add(egui::Button::new("Salvar").fill(ACCENT)).clicked() {
                                        if self.ctb_cenario_nome.trim().is_empty() {
                                            self.mensagem_status = "Preencha o Nome do Cenário.".to_string();
                                        } else {
                                            match self.sysctb.criar_cenario(1, self.ctb_cenario_nome.trim(), self.ctb_cenario_base) {
                                                Ok(cen) => {
                                                    let mut id_final = cen.id;
                                                    let mut db_err = None;
                                                    if let Some(client) = self.db_client.as_mut() {
                                                        match inserir_cenario_financeiro(client, 1, &cen.nome, cen.base) {
                                                            Ok(db_id) => {
                                                                id_final = reatribuir_id_mapa(
                                                                    &mut self.sysctb.cenarios,
                                                                    cen.id,
                                                                    db_id as u64,
                                                                    |item, nid| item.id = nid,
                                                                );
                                                                self.sysctb.sincronizar_ids();
                                                            }
                                                            Err(e) => db_err = Some(e.to_string()),
                                                        }
                                                    }
                                                    self.mensagem_status = aplicar_aviso_db(
                                                        format!("Cenário #{} criado.", id_final),
                                                        db_err,
                                                    );
                                                    self.ctb_drawer_aberto = false;
                                                    self.salvar_dados();
                                                }
                                                Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                            }
                                        }
                                    }
                                    if ui.button("Fechar").clicked() {
                                        self.ctb_drawer_aberto = false;
                                    }
                                });
                            }
                        });
                });
        }

        // SlideOver direito para SysTrans (Novo Manifesto)
        if self.aba_ativa == Aba::SysTrans && self.trans_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_trans"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            ui.heading("Novo Manifesto");
                            ui.separator();
                            ui.add_space(8.0);
                            ui.label("Tipo de Manifesto:");
                            egui::ComboBox::from_id_salt("trans_tipo_cb")
                                .selected_text(self.trans_tipo.as_str())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.trans_tipo, TipoManifesto::Rodoviario, "Rodoviario");
                                    ui.selectable_value(&mut self.trans_tipo, TipoManifesto::Aereo, "Aereo");
                                    ui.selectable_value(&mut self.trans_tipo, TipoManifesto::Fluvial, "Fluvial");
                                    ui.selectable_value(&mut self.trans_tipo, TipoManifesto::Proprio, "Proprio");
                                });
                            ui.label("Placa do Veículo:");
                            ui.add(egui::TextEdit::singleline(&mut self.trans_placa).hint_text("ABC-1234").desired_width(ui.available_width()));
                            ui.label("Motorista:");
                            ui.add(egui::TextEdit::singleline(&mut self.trans_motorista).hint_text("Nome do motorista").desired_width(ui.available_width()));
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new("Salvar").fill(ACCENT)).clicked() {
                                    if self.trans_placa.trim().is_empty() {
                                        self.mensagem_status = "Preencha a Placa do Veículo.".to_string();
                                    } else {
                                        let m = self.systrans.criar_manifesto(1, self.trans_tipo, self.trans_placa.trim());
                                        let motorista = self.trans_motorista.trim().to_string();
                                        if let Some(man) = self.systrans.manifestos.get_mut(&m.id) {
                                            man.motorista = motorista.clone();
                                        }
                                        let mut id_final = m.id;
                                        let mut db_err = None;
                                        if let Some(client) = self.db_client.as_mut() {
                                            match inserir_manifesto(
                                                client,
                                                1,
                                                m.tipo.as_str(),
                                                &m.placa_veiculo,
                                                &motorista,
                                                m.status.as_str(),
                                            ) {
                                                Ok(db_id) => {
                                                    id_final = reatribuir_id_mapa(
                                                        &mut self.systrans.manifestos,
                                                        m.id,
                                                        db_id as u64,
                                                        |item, nid| item.id = nid,
                                                    );
                                                    self.systrans.sincronizar_ids();
                                                }
                                                Err(e) => db_err = Some(e.to_string()),
                                            }
                                        }
                                        self.mensagem_status = aplicar_aviso_db(
                                            format!("Manifesto #{} criado.", id_final),
                                            db_err,
                                        );
                                        self.trans_drawer_aberto = false;
                                        self.salvar_dados();
                                    }
                                }
                                if ui.button("Fechar").clicked() {
                                    self.trans_drawer_aberto = false;
                                }
                            });
                        });
                });
        }

        // SlideOver direito para SysCrm (Nova Oportunidade)
        if self.aba_ativa == Aba::SysCrm && self.crm_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_crm"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            ui.heading("Nova Oportunidade");
                            ui.separator();
                            ui.add_space(8.0);
                            ui.label("Cadastro ID:");
                            ui.add(egui::TextEdit::singleline(&mut self.crm_cad_id).desired_width(ui.available_width()));
                            ui.label("Título:");
                            ui.add(egui::TextEdit::singleline(&mut self.crm_titulo).hint_text("Ex: Implantação ERP").desired_width(ui.available_width()));
                            ui.label("Valor Estimado:");
                            ui.add(egui::TextEdit::singleline(&mut self.crm_valor).desired_width(ui.available_width()));
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new("Salvar").fill(ACCENT)).clicked() {
                                    if self.crm_titulo.trim().is_empty() {
                                        self.mensagem_status = "Preencha o Título da oportunidade.".to_string();
                                    } else {
                                        let cid = self.crm_cad_id.parse::<u64>().unwrap_or(1);
                                        let val = self.crm_valor.parse::<f64>().unwrap_or(-1.0);
                                        match self.syscrm.criar_oportunidade(1, cid, self.crm_titulo.trim(), val) {
                                            Ok(op) => {
                                                let mut id_final = op.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    match inserir_oportunidade_crm(
                                                        client,
                                                        1,
                                                        cid as i64,
                                                        &op.titulo,
                                                        op.valor_estimado,
                                                        op.estagio.as_str(),
                                                    ) {
                                                        Ok(db_id) => {
                                                            id_final = reatribuir_id_mapa(
                                                                &mut self.syscrm.oportunidades,
                                                                op.id,
                                                                db_id as u64,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.syscrm.sincronizar_ids();
                                                        }
                                                        Err(e) => db_err = Some(e.to_string()),
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Oportunidade #{} criada.", id_final),
                                                    db_err,
                                                );
                                                self.crm_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                            Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                        }
                                    }
                                }
                                if ui.button("Fechar").clicked() {
                                    self.crm_drawer_aberto = false;
                                }
                            });
                        });
                });
        }

        // SlideOver direito para PDV (Nova Venda)
        if self.aba_ativa == Aba::Pdv && self.pdv_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_pdv"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            ui.heading("Nova Venda PDV");
                            ui.separator();
                            ui.add_space(8.0);
                            ui.label("Caixa ID:");
                            ui.add(egui::TextEdit::singleline(&mut self.pdv_caixa_id).desired_width(ui.available_width()));
                            ui.label("Forma de Pagamento:");
                            egui::ComboBox::from_id_salt("pdv_forma_cb")
                                .selected_text(self.pdv_forma.as_str())
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.pdv_forma, FormaPagamento::Dinheiro, "Dinheiro");
                                    ui.selectable_value(&mut self.pdv_forma, FormaPagamento::Cartao, "Cartao");
                                    ui.selectable_value(&mut self.pdv_forma, FormaPagamento::Pix, "Pix");
                                });
                            ui.label("Item:");
                            ui.add(egui::TextEdit::singleline(&mut self.pdv_desc).hint_text("Descrição do item").desired_width(ui.available_width()));
                            ui.horizontal(|ui| {
                                ui.label("Preço:");
                                ui.add(egui::TextEdit::singleline(&mut self.pdv_preco).desired_width(90.0));
                                ui.label("Pago:");
                                ui.add(egui::TextEdit::singleline(&mut self.pdv_pago).desired_width(90.0));
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new("Finalizar Venda").fill(ACCENT)).clicked() {
                                    let caixa_id = self.pdv_caixa_id.parse::<u64>().unwrap_or(1);
                                    let preco = self.pdv_preco.parse::<f64>().unwrap_or(0.0);
                                    let pago = self.pdv_pago.parse::<f64>().unwrap_or(0.0);
                                    let desc = if self.pdv_desc.trim().is_empty() {
                                        "Item Balcão".to_string()
                                    } else {
                                        self.pdv_desc.trim().to_string()
                                    };
                                    let item_pdv = ItemPdv {
                                        produto_id: 1,
                                        descricao: desc,
                                        quantidade: 1.0,
                                        preco_unitario: preco,
                                    };
                                    match self.pdv.registrar_venda(
                                        caixa_id,
                                        vec![item_pdv.clone()],
                                        self.pdv_forma,
                                        pago,
                                    ) {
                                        Ok(v) => {
                                            let total_caixa = self.pdv.caixas.get(&caixa_id).map(|c| c.total_vendas).unwrap_or(v.total);
                                            let aberto = self.pdv.caixas.get(&caixa_id).map(|c| c.aberto).unwrap_or(true);
                                            let mut id_final = v.id;
                                            let mut db_err = None;
                                            if let Some(client) = self.db_client.as_mut() {
                                                match inserir_venda_pdv(
                                                    client,
                                                    caixa_id as i64,
                                                    v.forma_pagamento.as_str(),
                                                    v.total,
                                                    v.valor_pago,
                                                    v.troco,
                                                ) {
                                                    Ok(db_id) => {
                                                        id_final = reatribuir_id_vec(
                                                            &mut self.pdv.vendas,
                                                            v.id,
                                                            db_id as u64,
                                                            |item| item.id,
                                                            |item, nid| item.id = nid,
                                                        );
                                                        self.pdv.sincronizar_ids();
                                                        if let Err(e) = inserir_item_venda_pdv(client, id_final as i64, &item_pdv) {
                                                            db_err = Some(e.to_string());
                                                        }
                                                    }
                                                    Err(e) => db_err = Some(e.to_string()),
                                                }
                                                if let Err(e) = atualizar_caixa_pdv(client, caixa_id as i64, total_caixa, aberto) {
                                                    db_err.get_or_insert_with(|| e.to_string());
                                                }
                                            }
                                            self.mensagem_status = aplicar_aviso_db(
                                                format!("Venda #{} concluída (Troco: R$ {:.2}).", id_final, v.troco),
                                                db_err,
                                            );
                                            self.pdv_drawer_aberto = false;
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    }
                                }
                                if ui.button("Fechar").clicked() {
                                    self.pdv_drawer_aberto = false;
                                }
                            });
                        });
                });
        }

        // SlideOver direito para SysExt (Módulos Complementares)
        if self.aba_ativa == Aba::SysExt && self.ext_drawer_aberto {
            let screen = ctx.screen_rect();
            let width = 360.0;
            egui::Area::new(egui::Id::new("slideover_sysext"))
                .fixed_pos(egui::pos2(screen.max.x - width, screen.min.y))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(BG_PANEL)
                        .inner_margin(egui::Margin::same(20.0))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
                        .show(ui, |ui| {
                            ui.set_min_size(Vec2::new(width - 40.0, screen.height() - 40.0));
                            ui.set_max_width(width - 40.0);
                            let titulo = match self.sysext_subaba {
                                0 => "Novo Acabamento (SysConf)",
                                1 => "Nova Ocorrência (SysBr)",
                                2 => "Nova Cotação (SysBuy)",
                                3 => "Nova Ordem de Produção (SysPCP)",
                                4 => "Nova Peça na Ficha (SysTec)",
                                _ => "Novo Evento (SysEvt)",
                            };
                            ui.heading(titulo);
                            ui.separator();
                            egui::ScrollArea::vertical().max_height(screen.height() - 120.0).show(ui, |ui| {
                                ui.add_space(6.0);
                                match self.sysext_subaba {
                                    0 => {
                                        ui.label("Descrição:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_acab_desc).hint_text("Ex: Verniz Fosco").desired_width(ui.available_width()));
                                        ui.label("Cor:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_acab_cor).hint_text("Ex: Mogno").desired_width(ui.available_width()));
                                        ui.label("Material:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_acab_mat).hint_text("Ex: Madeira").desired_width(ui.available_width()));
                                    }
                                    1 => {
                                        ui.label("Praça:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_ocor_praca).hint_text("Ex: Praça 1").desired_width(ui.available_width()));
                                        ui.label("Pista:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_ocor_pista).hint_text("Ex: Pista 2").desired_width(ui.available_width()));
                                        ui.label("Descrição da Ocorrência:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_ocor_desc).hint_text("Descreva o ocorrido").desired_width(ui.available_width()));
                                    }
                                    2 => {
                                        ui.label("Fornecedor ID:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_cot_forn_id).desired_width(ui.available_width()));
                                        ui.label("Produto ID:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_cot_prod_id).desired_width(ui.available_width()));
                                        ui.horizontal(|ui| {
                                            ui.label("Qtd:");
                                            ui.add(egui::TextEdit::singleline(&mut self.ext_cot_qtd).desired_width(80.0));
                                            ui.label("Vlr Unit.:");
                                            ui.add(egui::TextEdit::singleline(&mut self.ext_cot_vlr).desired_width(90.0));
                                        });
                                    }
                                    3 => {
                                        ui.label("Produto ID:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_op_prod_id).desired_width(ui.available_width()));
                                        ui.label("Quantidade Planejada:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_op_qtd).desired_width(ui.available_width()));
                                    }
                                    4 => {
                                        ui.label("Produto Pai ID:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_tec_pai_id).desired_width(ui.available_width()));
                                        ui.label("Peça ID:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_tec_peca_id).desired_width(ui.available_width()));
                                        ui.label("Quantidade:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_tec_qtd).desired_width(ui.available_width()));
                                    }
                                    _ => {
                                        ui.label("Nome do Evento:");
                                        ui.add(egui::TextEdit::singleline(&mut self.ext_evt_nome).hint_text("Ex: Feira Industrial").desired_width(ui.available_width()));
                                    }
                                }
                            });
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new("Salvar").fill(ACCENT)).clicked() {
                                    match self.sysext_subaba {
                                        0 => {
                                            if self.ext_acab_desc.trim().is_empty() {
                                                self.mensagem_status = "Preencha a Descrição do acabamento.".to_string();
                                            } else {
                                                let a = self.sysext.criar_acabamento(
                                                    self.ext_acab_desc.trim(),
                                                    self.ext_acab_cor.trim(),
                                                    self.ext_acab_mat.trim(),
                                                );
                                                let mut id_final = a.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    match inserir_acabamento(client, &a.descricao, &a.cor, &a.material) {
                                                        Ok(db_id) => {
                                                            id_final = reatribuir_id_mapa(
                                                                &mut self.sysext.acabamentos,
                                                                a.id,
                                                                db_id as u64,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.sysext.sincronizar_ids();
                                                        }
                                                        Err(e) => db_err = Some(e.to_string()),
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Acabamento #{} criado.", id_final),
                                                    db_err,
                                                );
                                                self.ext_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                        }
                                        1 => {
                                            if self.ext_ocor_praca.trim().is_empty() || self.ext_ocor_desc.trim().is_empty() {
                                                self.mensagem_status = "Preencha Praça e Descrição da ocorrência.".to_string();
                                            } else {
                                                let o = self.sysext.registrar_ocorrencia(
                                                    self.ext_ocor_praca.trim(),
                                                    self.ext_ocor_pista.trim(),
                                                    self.ext_ocor_desc.trim(),
                                                );
                                                let mut id_final = o.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    match inserir_ocorrencia_rodoviaria(client, &o.praca, &o.pista, &o.descricao) {
                                                        Ok(db_id) => {
                                                            id_final = reatribuir_id_vec(
                                                                &mut self.sysext.ocorrencias,
                                                                o.id,
                                                                db_id as u64,
                                                                |item| item.id,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.sysext.sincronizar_ids();
                                                        }
                                                        Err(e) => db_err = Some(e.to_string()),
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Ocorrência #{} registrada.", id_final),
                                                    db_err,
                                                );
                                                self.ext_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                        }
                                        2 => {
                                            let forn_id = self.ext_cot_forn_id.trim().parse::<u64>().unwrap_or(1).max(1);
                                            let prod_id = self.ext_cot_prod_id.trim().parse::<u64>().unwrap_or(1).max(1);
                                            let qtd = self.ext_cot_qtd.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                            let vlr = self.ext_cot_vlr.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                            if qtd <= 0.0 || vlr < 0.0 {
                                                self.mensagem_status = "Informe quantidade > 0 e valor unitário >= 0.".to_string();
                                            } else {
                                                let c = self.sysext.criar_cotacao(forn_id, prod_id, qtd, vlr);
                                                let mut id_final = c.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    match inserir_cotacao_compra(client, forn_id as i64, prod_id as i64, qtd, vlr, c.aprovada) {
                                                        Ok(db_id) => {
                                                            id_final = reatribuir_id_mapa(
                                                                &mut self.sysext.cotacoes,
                                                                c.id,
                                                                db_id as u64,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.sysext.sincronizar_ids();
                                                        }
                                                        Err(e) => db_err = Some(e.to_string()),
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Cotação #{} criada.", id_final),
                                                    db_err,
                                                );
                                                self.ext_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                        }
                                        3 => {
                                            let prod_id = self.ext_op_prod_id.trim().parse::<u64>().unwrap_or(1).max(1);
                                            let qtd = self.ext_op_qtd.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                            if qtd <= 0.0 {
                                                self.mensagem_status = "Informe quantidade planejada > 0.".to_string();
                                            } else {
                                                let op = self.sysext.criar_ordem_producao(prod_id, qtd);
                                                let mut id_final = op.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    match inserir_ordem_producao(client, prod_id as i64, qtd, op.concluida) {
                                                        Ok(db_id) => {
                                                            id_final = reatribuir_id_mapa(
                                                                &mut self.sysext.ordens_producao,
                                                                op.id,
                                                                db_id as u64,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.sysext.sincronizar_ids();
                                                        }
                                                        Err(e) => db_err = Some(e.to_string()),
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Ordem de Produção #{} criada.", id_final),
                                                    db_err,
                                                );
                                                self.ext_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                        }
                                        4 => {
                                            let pai_id = self.ext_tec_pai_id.trim().parse::<u64>().unwrap_or(1).max(1);
                                            let peca_id = self.ext_tec_peca_id.trim().parse::<u64>().unwrap_or(2).max(1);
                                            let qtd = self.ext_tec_qtd.trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                                            if self.sysext.adicionar_peca_ficha(pai_id, peca_id, qtd) {
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    if let Err(e) = inserir_item_ficha_tecnica(client, pai_id as i64, peca_id as i64, qtd) {
                                                        db_err = Some(e.to_string());
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Peça #{} adicionada ao produto #{}.", peca_id, pai_id),
                                                    db_err,
                                                );
                                                self.ext_drawer_aberto = false;
                                                self.salvar_dados();
                                            } else {
                                                self.mensagem_status = "Peça rejeitada (quantidade inválida ou ciclo na ficha técnica).".to_string();
                                            }
                                        }
                                        _ => {
                                            if self.ext_evt_nome.trim().is_empty() {
                                                self.mensagem_status = "Preencha o Nome do evento.".to_string();
                                            } else {
                                                let ev = self.sysext.criar_evento(self.ext_evt_nome.trim());
                                                let mut id_final = ev.id;
                                                let mut db_err = None;
                                                if let Some(client) = self.db_client.as_mut() {
                                                    match inserir_evento(client, &ev.nome, &ev.inscritos) {
                                                        Ok(db_id) => {
                                                            id_final = reatribuir_id_mapa(
                                                                &mut self.sysext.eventos,
                                                                ev.id,
                                                                db_id as u64,
                                                                |item, nid| item.id = nid,
                                                            );
                                                            self.sysext.sincronizar_ids();
                                                        }
                                                        Err(e) => db_err = Some(e.to_string()),
                                                    }
                                                }
                                                self.mensagem_status = aplicar_aviso_db(
                                                    format!("Evento #{} criado.", id_final),
                                                    db_err,
                                                );
                                                self.ext_drawer_aberto = false;
                                                self.salvar_dados();
                                            }
                                        }
                                    }
                                }
                                if ui.button("Fechar").clicked() {
                                    self.ext_drawer_aberto = false;
                                }
                            });
                        });
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct ItemFake {
        id: u64,
        nome: String,
    }

    #[test]
    fn reatribuir_id_mapa_atualiza_chave_e_campo_id() {
        let mut mapa = std::collections::HashMap::new();
        mapa.insert(
            1,
            ItemFake {
                id: 1,
                nome: "A".into(),
            },
        );
        let novo = reatribuir_id_mapa(&mut mapa, 1, 42, |item, nid| item.id = nid);
        assert_eq!(novo, 42);
        assert!(!mapa.contains_key(&1));
        assert_eq!(mapa.get(&42).unwrap().id, 42);
    }

    #[test]
    fn reatribuir_id_vec_atualiza_ultimo_registro_correspondente() {
        let mut lista = vec![
            ItemFake {
                id: 1,
                nome: "Antigo".into(),
            },
            ItemFake {
                id: 1,
                nome: "Novo".into(),
            },
        ];
        let novo = reatribuir_id_vec(&mut lista, 1, 99, |i| i.id, |item, nid| item.id = nid);
        assert_eq!(novo, 99);
        assert_eq!(lista[0].id, 1);
        assert_eq!(lista[1].id, 99);
    }

    #[test]
    fn aplicar_aviso_db_formata_mensagem_com_e_sem_erro() {
        assert_eq!(aplicar_aviso_db("Ok.".into(), None), "Ok.");
        assert_eq!(
            aplicar_aviso_db("Ok.".into(), Some("falha".into())),
            "Ok. (aviso PostgreSQL: falha)"
        );
    }
}
