//! CLI do ARA 584 Portaria & Recepção: demo, turno, grafico, serve.

use std::process::ExitCode;

use ara584::exemplo::demo_texto;
use ara584::grafico::grafico_svg;
use ara584::json;
use ara584::nucleo::{analisar_turno, turno_do_json, HOJE_DEMO, VERSAO};
use ara584::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 584 · Portaria & Recepção — visitantes, encomendas e controle de entrada
Livro de registro do turno, escaninhos e ocorrências, 100% local.

Uso:
  ara584 demo                    demonstração determinística offline
  ara584 turno <arquivo.json> [--hoje AAAA-MM-DD]
                                 resume o turno do arquivo (exemplo/portaria.json)
  ara584 grafico [caminho]       gera o SVG do turno (padrão: assets/grafico.svg)
  ara584 serve [porta]           balcão da portaria em http://127.0.0.1:5840/
  ara584 --version | --help

Exemplos:
  ara584 turno exemplo/portaria.json --hoje 2026-12-15

Nada sai da sua máquina: o servidor escuta só em 127.0.0.1, nenhum
interfone de verdade é tocado — os registros são os do seu arquivo.
Sem crates externas — só a stdlib do Rust.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            print!("{}", demo_texto());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara584 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "turno" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara584 turno <arquivo.json> [--hoje AAAA-MM-DD]");
            };
            let hoje = args
                .windows(2)
                .find(|j| j[0] == "--hoje")
                .map(|j| j[1].as_str())
                .unwrap_or(HOJE_DEMO);
            let resultado = std::fs::read_to_string(caminho)
                .map_err(|e| format!("não li {caminho}: {e}"))
                .and_then(|t| json::analisar(&t))
                .and_then(|v| turno_do_json(&v))
                .and_then(|t| analisar_turno(&t, hoje));
            match resultado {
                Ok(resumo) => {
                    print!("{}", resumo.texto());
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}
