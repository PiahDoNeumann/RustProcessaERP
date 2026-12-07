# RustProcessaERP

**Versão atual:** `v0.8.0`

Clone moderno e nativo em **Rust + `egui` (`eframe`)** do legado `DelphiProcessaERP`, com interface escura limpa inspirada no ZapFast, formulários em painéis modais **SlideOver** e persistência híbrida (**PostgreSQL** com fallback automático para `erp_data.json`).

---

## Módulos Migrados

| Módulo | Subsistema | Funcionalidades Principais |
|---|---|---|
| **SysMan / SysCad** | Cadastros, Empresas & Operadores | Multiempresa, Cadastro Unificado multipapel (`cadastros_papeis`), Gestão de Operadores (`OPERADORES`) e Matriz Granular de Permissões (`ACESSOS`: `VIS`, `BRW`, `FND`, `INS`, `UPD`, `DEL`) |
| **SysEstq** | Produtos & Estoque | Cadastro de produtos (`REF_PROD`, `DSC_PROD`, `DSC_PROD_RED`, fator de conversão, flag de estoque negativo), almoxarifados e catálogo de matrizes de transição (`RN-43`) sobre os 4 saldos por almoxarifado (`produtos_estoques`) + 5 saldos gerais (`produtos_custos`) |
| **SysPed** | Pedidos Comerciais | Promoção de Orçamento para Pedido de Venda (`RN-50`/`RN-51`), ciclo `Aberto` → `Liberado` → `Faturado` / `Cancelado`, previsão automática no liberar (`RN-48`/`RN-49`) e geração de duplicata ao faturar |
| **SysFin** | Financeiro (`SysFat` + `SysBcCx`) | Emissão, baixa parcial (`RN-24` / `FLAG_PARC`) e quitação de duplicatas (`NUM_BOL`, `DTA_VENC`), Lançamentos/Previsões em Contas (`contas_lancamentos`) e Transferências Amarradas entre Contas (`RN-53` / `contas_lancamentos_trf`) |
| **SysSrv** | Ordens de Serviço | Ciclo completo com aprovação obrigatória pré-conclusão (`RN-55`), bloqueio pós-faturamento (`RN-56`), validação de datas encadeadas (`RN-57`), exigência de insumos (`RN-58`), quantidade dimensional `Alt × Larg × Comp` (`RN-SRV-11`/`12`), histórico auditado (`os_historicos`) e previsão/faturamento financeiro (`RN-34`/`RN-23`) |
| **SysCtb** | Contábil | Plano de contas em árvore com propagação de saldo e cenário financeiro base único por empresa |
| **SysTrans** | Transportes | Manifestos rodoviários/aéreos/fluviais/próprios, motorista, despacho, entrega e cancelamento |
| **SysCrm** | CRM | Oportunidades, estágios de funil e registro de interações |
| **PDV** | Frente de Caixa | Abertura e fechamento de caixa e registro de vendas (Dinheiro, Cartão, Pix) com cálculo de troco |
| **SysExt** | Módulos Complementares | `SysConf` (Acabamentos), `SysBr` (Ocorrências), `SysBuy` (Cotações/Compras), `SysPCP` (Ordens de Produção), `SysTec` (Ficha Técnica com bloqueio de ciclos, clonagem `RN-15` e explosão recursiva BOM `RN-39`) e `SysEvt` (Eventos e inscritos) |
| **Atualizações** | Auto-Update | Verificação de novas versões diretamente na API de Releases do GitHub |

---

## Regras de Domínio e Recursos Técnicos

- **CNPJ Alfanumérico (padrão 2026):** Aceita letras e dígitos em maiúsculas (`AA.AAA.AAA/AAAA-00`), persistindo apenas o valor limpo (sem máscara) no PostgreSQL/JSON e formatando apenas na camada de apresentação.
- **Cadastro Unificado Multipapel (`CADASTROS`):** Um mesmo CPF/CNPJ pode acumular múltiplos papéis simultaneamente por empresa.
- **Persistência 100% Relacional no PostgreSQL:** Todas as tabelas centrais e filhas (`acessos` sem cascade destrutivo conforme `INV-01`/`B-05`, `cadastros_papeis`, `produtos_estoques`, `produtos_custos`, `pedidos_itens`, `pedidos_parcelas`, `pedidos_historicos`, `contas_lancamentos`, `contas_lancamentos_trf`, `ordens_servico_insumos`, `os_historicos`, `manifestos_conhecimentos`, `oportunidades_crm_interacoes`, `vendas_pdv_itens`) são persistidas e hidratadas automaticamente, sincronizando o `BIGSERIAL` (`RETURNING id`) em tempo real.
- **UI SlideOver Modal:** Listagens limpas com busca/ordenação e formulários laterais direitos em `Order::Foreground`, com bloqueio de fundo e fechamento via clique externo ou `Esc`.

---

## Como Executar

### Pré-requisitos
- **Rust Toolchain** (`cargo` e `rustc`, edition 2021)
- **PostgreSQL** *(opcional — caso `DATABASE_URL` não esteja definida ou o banco esteja indisponível, o sistema opera automaticamente em modo local via `erp_data.json`)*

### Executando no Windows (PowerShell)

```powershell
# Opcional: conectar ao PostgreSQL local
$env:DATABASE_URL="postgres://postgres:Postgres@localhost:5435/processaerp"

# Iniciar a aplicação desktop
cargo run
```

### Executando no Linux / macOS

```bash
export DATABASE_URL="postgres://postgres:Postgres@localhost:5435/processaerp"
cargo run
```

> **Acesso inicial padrão:** usuário `admin` · senha `1234` (gerenciável após o login na subaba **Operadores (SysMan)** dentro de **Cadastros (SysCad)**).

---

## Testes

```bash
cargo test --lib
```

Para validar também os testes de integração (com a aplicação desktop fechada):

```bash
cargo test
```

---

## Estrutura do Projeto

```text
src/
├── auth.rs       # Autenticação e gestão de operadores (SysMan / OPERADORES)
├── cadastros.rs  # Estruturas base de cadastros
├── db.rs         # Schema idempotente e queries PostgreSQL
├── lib.rs        # Exportação dos módulos da biblioteca
├── main.rs       # Ponto de entrada eframe / egui
├── operacoes.rs  # Operações atômicas do núcleo MVP
├── pdv.rs        # Frente de caixa (PDV)
├── syscad.rs     # Empresas, Cadastro Unificado e limpeza/formatação CPF/CNPJ
├── syscrm.rs     # Funil e interações CRM
├── sysctb.rs     # Plano de contas e cenários financeiros
├── sysestq.rs    # Produtos, almoxarifados e saldos atômicos
├── sysext.rs     # SysConf, SysBr, SysBuy, SysPCP, SysTec e SysEvt
├── sysfin.rs     # Duplicatas e lançamentos financeiros
├── sysped.rs     # Pedidos comerciais
├── syssrv.rs     # Ordens de serviço
├── systrans.rs   # Manifestos e conhecimentos de transporte
├── ui.rs         # Interface gráfica egui + SlideOvers + persistência híbrida
└── updater.rs    # Verificação de atualização via GitHub Releases
tests/
└── integration_tests.rs
```

---

## Releases

Versões e executáveis publicados disponíveis em:
https://github.com/PiahDoNeumann/RustProcessaERP/releases
