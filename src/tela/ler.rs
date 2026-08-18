use std::io;

pub fn ler_dados(){
    let mut dados: String = String::new();
    io::stdin().read_line(&mut dados).expect("Falha ao ler dados");
    dados.trim().to_string(); 
}
