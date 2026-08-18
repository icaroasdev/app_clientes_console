use crate::tela::operacoes_basicas::{esperar, limpar_tela};
use crate::tela::*;

pub fn mostra_menu() {
    loop {
        limpar_tela();
        println!(
            "\
            ========= Menu ===========\n\
            Escolha uma das opções abaixo\n\
            1 - Cadastrar cliente\n\
            2 - Alterar o cliente\n\
            3 - Excluir o cliente\n\
            4 - Listar clientes\n\
            0 - Sair do programa\n
        "
        );

        let opcao: i32 = ler::ler_dados_int();
        limpar_tela();
        match opcao {
            1 => println!("Cadastrar Cl"),
            2 => println!("Opção 2"),
            3 => println!("Opção 3"),
            4 => println!("Opção 4"),
            0 => {
                println!("Finalizando...");
                return;
            }
            _ => println!("Opção inválida"),
        }

        // println!("Digite Enter para continuar...");
        // ler::ler_dados();
        esperar(2)
    }
}
