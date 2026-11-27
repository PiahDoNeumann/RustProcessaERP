use rust_processa_erp::auth::{AuthService, Role};
use rust_processa_erp::cadastros::CadastroService;
use rust_processa_erp::operacoes::OperacaoService;

#[test]
fn fluxo_completo_erp_mvp() {
    let mut auth = AuthService::new();
    auth.cadastrar_usuario("operador", "senha123", Role::Operador)
        .unwrap();
    let sessao = auth.autenticar("operador", "senha123").unwrap();
    assert_eq!(sessao.role, Role::Operador);

    let mut cad = CadastroService::new();
    let cli = cad.criar_cliente("Mercado Central", "123456").unwrap();
    let _forn = cad.criar_fornecedor("Distribuidora Sul", "654321").unwrap();
    let prod = cad.criar_produto("ARZ-1", "Arroz 5kg", 25.0, 20).unwrap();

    let mut ops = OperacaoService::new();
    let pedido = ops.confirmar_pedido(&mut cad, cli.id, vec![(prod.id, 4)]).unwrap();
    assert_eq!(pedido.total, 100.0);

    let relatorio = ops.gerar_relatorio(&cad);
    assert_eq!(relatorio.total_pedidos_confirmados, 1);
    assert_eq!(relatorio.valor_total_vendido, 100.0);
    assert_eq!(relatorio.estoque_total_itens, 16);
}
