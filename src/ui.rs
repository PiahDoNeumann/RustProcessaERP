//! Interface gráfica nativa em egui inspirada no visual limpo e escuro do ZapFast.

use eframe::egui::{self, Color32, RichText, Rounding, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::fs;

use crate::auth::{AuthService, Role, Sessao};
use crate::cadastros::CadastroService;
use crate::operacoes::OperacaoService;
use crate::updater::{check_for_updates, github_latest_release_url, UpdateStatus, CURRENT_VERSION};

const ACCENT: Color32 = Color32::from_rgb(0, 168, 132);
const BG_DARK: Color32 = Color32::from_rgb(17, 27, 33);
const BG_PANEL: Color32 = Color32::from_rgb(32, 44, 51);
const TEXT_MUTED: Color32 = Color32::from_rgb(134, 150, 160);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Aba {
    Clientes,
    Produtos,
    Fornecedores,
    Pedidos,
    Relatorio,
    Atualizacoes,
}

pub struct ErpApp {
    auth: AuthService,
    sessao: Option<Sessao>,
    cadastros: CadastroService,
    operacoes: OperacaoService,
    aba_ativa: Aba,
    tema_aplicado: bool,

    // Campos de login
    login_usuario: String,
    login_senha: String,
    mensagem_status: String,

    // Campos de cadastro rápido
    cliente_nome: String,
    cliente_doc: String,
    produto_sku: String,
    produto_desc: String,
    produto_preco: String,
    produto_estoque: String,
    forn_razao: String,
    forn_doc: String,

    // Campos de pedido
    pedido_cliente_id: String,
    pedido_produto_id: String,
    pedido_qtd: String,
}

const DATA_FILE: &str = "erp_data.json";

#[derive(Serialize)]
struct PersistenciaDadosRef<'a> {
    cadastros: &'a CadastroService,
    operacoes: &'a OperacaoService,
}

#[derive(Deserialize)]
struct PersistenciaDados {
    cadastros: CadastroService,
    operacoes: OperacaoService,
}

impl Default for ErpApp {
    fn default() -> Self {
        let mut auth = AuthService::new();
        let _ = auth.cadastrar_usuario("admin", "1234", Role::Admin);
        let (cadastros, operacoes) = fs::read_to_string(DATA_FILE)
            .ok()
            .and_then(|s| serde_json::from_str::<PersistenciaDados>(&s).ok())
            .map(|d| (d.cadastros, d.operacoes))
            .unwrap_or_else(|| (CadastroService::new(), OperacaoService::new()));
        Self {
            auth,
            sessao: None,
            cadastros,
            operacoes,
            aba_ativa: Aba::Clientes,
            tema_aplicado: false,
            login_usuario: "admin".to_string(),
            login_senha: String::new(),
            mensagem_status: "Pronto para operar.".to_string(),
            cliente_nome: String::new(),
            cliente_doc: String::new(),
            produto_sku: String::new(),
            produto_desc: String::new(),
            produto_preco: "0.00".to_string(),
            produto_estoque: "0".to_string(),
            forn_razao: String::new(),
            forn_doc: String::new(),
            pedido_cliente_id: "1".to_string(),
            pedido_produto_id: "1".to_string(),
            pedido_qtd: "1".to_string(),
        }
    }
}

impl ErpApp {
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

    fn salvar_dados(&self) {
        let dados = PersistenciaDadosRef {
            cadastros: &self.cadastros,
            operacoes: &self.operacoes,
        };
        if let Ok(json) = serde_json::to_string_pretty(&dados) {
            let _ = fs::write(DATA_FILE, json);
        }
    }

    fn card_frame() -> egui::Frame {
        egui::Frame::none()
            .fill(BG_PANEL)
            .rounding(Rounding::same(10.0))
            .inner_margin(egui::Margin::same(16.0))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(45, 60, 69)))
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
                    (Aba::Clientes, "Clientes"),
                    (Aba::Produtos, "Produtos"),
                    (Aba::Fornecedores, "Fornecedores"),
                    (Aba::Pedidos, "Pedidos"),
                    (Aba::Relatorio, "Relatório"),
                    (Aba::Atualizacoes, "Atualizações"),
                ];
                for (aba, label) in nav {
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
                    Aba::Clientes => {
                        ui.heading("Clientes");
                        ui.add_space(6.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Nome:");
                                ui.text_edit_singleline(&mut self.cliente_nome);
                                ui.label("Documento:");
                                ui.text_edit_singleline(&mut self.cliente_doc);
                                if ui
                                    .add(egui::Button::new("Adicionar").fill(ACCENT))
                                    .clicked()
                                {
                                    match self.cadastros.criar_cliente(&self.cliente_nome, &self.cliente_doc) {
                                        Ok(c) => {
                                            self.mensagem_status = format!("Cliente #{} criado.", c.id);
                                            self.cliente_nome.clear();
                                            self.cliente_doc.clear();
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    }
                                }
                            });
                        });
                        ui.add_space(12.0);
                        Self::card_frame().show(ui, |ui| {
                            egui::Grid::new("grid_clientes").striped(true).num_columns(4).show(ui, |ui| {
                                ui.strong("ID");
                                ui.strong("Nome");
                                ui.strong("Documento");
                                ui.strong("Status");
                                ui.end_row();
                                for c in self.cadastros.clientes.values() {
                                    ui.label(format!("#{}", c.id));
                                    ui.label(&c.nome);
                                    ui.label(&c.documento);
                                    ui.label(if c.ativo { "Ativo" } else { "Inativo" });
                                    ui.end_row();
                                }
                            });
                        });
                    }
                    Aba::Produtos => {
                        ui.heading("Produtos");
                        ui.add_space(6.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("SKU:");
                                ui.text_edit_singleline(&mut self.produto_sku);
                                ui.label("Descrição:");
                                ui.text_edit_singleline(&mut self.produto_desc);
                            });
                            ui.horizontal(|ui| {
                                ui.label("Preço:");
                                ui.text_edit_singleline(&mut self.produto_preco);
                                ui.label("Estoque:");
                                ui.text_edit_singleline(&mut self.produto_estoque);
                                if ui
                                    .add(egui::Button::new("Adicionar").fill(ACCENT))
                                    .clicked()
                                {
                                    let preco = self.produto_preco.parse::<f64>().unwrap_or(-1.0);
                                    let est = self.produto_estoque.parse::<u32>().unwrap_or(0);
                                    match self.cadastros.criar_produto(
                                        &self.produto_sku,
                                        &self.produto_desc,
                                        preco,
                                        est,
                                    ) {
                                        Ok(p) => {
                                            self.mensagem_status = format!("Produto #{} criado.", p.id);
                                            self.produto_sku.clear();
                                            self.produto_desc.clear();
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    }
                                }
                            });
                        });
                        ui.add_space(12.0);
                        Self::card_frame().show(ui, |ui| {
                            egui::Grid::new("grid_produtos").striped(true).num_columns(5).show(ui, |ui| {
                                ui.strong("ID");
                                ui.strong("SKU");
                                ui.strong("Descrição");
                                ui.strong("Preço");
                                ui.strong("Estoque");
                                ui.end_row();
                                for p in self.cadastros.produtos.values() {
                                    ui.label(format!("#{}", p.id));
                                    ui.label(&p.sku);
                                    ui.label(&p.descricao);
                                    ui.label(format!("R$ {:.2}", p.preco_unitario));
                                    ui.label(format!("{}", p.estoque));
                                    ui.end_row();
                                }
                            });
                        });
                    }
                    Aba::Fornecedores => {
                        ui.heading("Fornecedores");
                        ui.add_space(6.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Razão Social:");
                                ui.text_edit_singleline(&mut self.forn_razao);
                                ui.label("Documento:");
                                ui.text_edit_singleline(&mut self.forn_doc);
                                if ui
                                    .add(egui::Button::new("Adicionar").fill(ACCENT))
                                    .clicked()
                                {
                                    match self.cadastros.criar_fornecedor(&self.forn_razao, &self.forn_doc) {
                                        Ok(f) => {
                                            self.mensagem_status = format!("Fornecedor #{} criado.", f.id);
                                            self.forn_razao.clear();
                                            self.forn_doc.clear();
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    }
                                }
                            });
                        });
                        ui.add_space(12.0);
                        Self::card_frame().show(ui, |ui| {
                            egui::Grid::new("grid_fornecedores").striped(true).num_columns(3).show(ui, |ui| {
                                ui.strong("ID");
                                ui.strong("Razão Social");
                                ui.strong("Documento");
                                ui.end_row();
                                for f in self.cadastros.fornecedores.values() {
                                    ui.label(format!("#{}", f.id));
                                    ui.label(&f.razao_social);
                                    ui.label(&f.documento);
                                    ui.end_row();
                                }
                            });
                        });
                    }
                    Aba::Pedidos => {
                        ui.heading("Pedidos de Saída");
                        ui.add_space(6.0);
                        Self::card_frame().show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label("Cliente ID:");
                                ui.text_edit_singleline(&mut self.pedido_cliente_id);
                                ui.label("Produto ID:");
                                ui.text_edit_singleline(&mut self.pedido_produto_id);
                                ui.label("Qtd:");
                                ui.text_edit_singleline(&mut self.pedido_qtd);
                                if ui
                                    .add(egui::Button::new("Confirmar Pedido").fill(ACCENT))
                                    .clicked()
                                {
                                    let cid = self.pedido_cliente_id.parse::<u64>().unwrap_or(0);
                                    let pid = self.pedido_produto_id.parse::<u64>().unwrap_or(0);
                                    let qtd = self.pedido_qtd.parse::<u32>().unwrap_or(0);
                                    match self.operacoes.confirmar_pedido(&mut self.cadastros, cid, vec![(pid, qtd)]) {
                                        Ok(ped) => {
                                            self.mensagem_status = format!("Pedido #{} confirmado (R$ {:.2}).", ped.id, ped.total);
                                            self.salvar_dados();
                                        }
                                        Err(e) => self.mensagem_status = format!("Erro: {:?}", e),
                                    }
                                }
                            });
                        });
                        ui.add_space(12.0);
                        Self::card_frame().show(ui, |ui| {
                            egui::Grid::new("grid_pedidos").striped(true).num_columns(3).show(ui, |ui| {
                                ui.strong("Pedido");
                                ui.strong("Cliente");
                                ui.strong("Total");
                                ui.end_row();
                                for ped in &self.operacoes.pedidos {
                                    ui.label(format!("#{}", ped.id));
                                    ui.label(format!("Cliente #{}", ped.cliente_id));
                                    ui.label(format!("R$ {:.2}", ped.total));
                                    ui.end_row();
                                }
                            });
                        });
                    }
                    Aba::Relatorio => {
                        ui.heading("Relatório Operacional");
                        ui.add_space(6.0);
                        let rel = self.operacoes.gerar_relatorio(&self.cadastros);
                        ui.horizontal(|ui| {
                            Self::card_frame().show(ui, |ui| {
                                ui.label(RichText::new("Pedidos Confirmados").color(TEXT_MUTED));
                                ui.label(RichText::new(format!("{}", rel.total_pedidos_confirmados)).size(24.0).strong().color(ACCENT));
                            });
                            Self::card_frame().show(ui, |ui| {
                                ui.label(RichText::new("Total Vendido").color(TEXT_MUTED));
                                ui.label(RichText::new(format!("R$ {:.2}", rel.valor_total_vendido)).size(24.0).strong().color(ACCENT));
                            });
                            Self::card_frame().show(ui, |ui| {
                                ui.label(RichText::new("Estoque Total").color(TEXT_MUTED));
                                ui.label(RichText::new(format!("{} un.", rel.estoque_total_itens)).size(24.0).strong().color(ACCENT));
                            });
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
    }
}
