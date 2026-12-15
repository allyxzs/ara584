//! ARA 584 · Portaria & Recepção — visitantes, encomendas e controle de
//! entrada. Só stdlib: nenhuma crate externa, nenhuma rede (o servidor
//! escuta apenas em 127.0.0.1). Nenhum interfone "ao vivo" é fingido:
//! os registros são os que a portaria guarda no arquivo local.

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
