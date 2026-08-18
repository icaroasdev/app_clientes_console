mod models;
mod tela;

use models::cliente::Cliente;
use tela::menu as menu;
fn main() {
    // let cliente: Cliente = Cliente {
    //     id: 1,
    //     nome: "teste".to_string(),
    //     cpf: "22222222".to_string(),
    //     endereco: "Rua".to_string(),
    // };

    menu::mostra_menu();

}
