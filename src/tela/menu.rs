use crate::tela::ler::ler_dados;

pub fn mostra_menu(){
    loop{
        println!("\
            ========= Menu ===========\n\
            Escolha uma das opções abaixo\n\
            1 - Cadastrar cliente\n\
            2 - Alterar o cliente\n\
            3 - Excluir o cliente\n\
            4 - Listar clientes\n\
            0 - Sair do programa\n
        ");

        let opcao = ler_dados();
    }
}