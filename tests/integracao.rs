use ara584::exemplo::{demo_json, demo_texto, turno_demo, PORTARIA_JSON};
use ara584::grafico::grafico_svg;
use ara584::json;
use ara584::nucleo::{analisar_turno, dias_desde_epoch, minutos, turno_do_json, HOJE_DEMO};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

#[test]
fn horas_e_datas() {
    assert_eq!(minutos("08:10").unwrap(), 490);
    assert_eq!(minutos("23:59").unwrap(), 1439);
    assert!(minutos("24:00").is_err());
    assert!(minutos("8h10").is_err());
    assert_eq!(dias_desde_epoch("1970-01-01").unwrap(), 0);
    assert_eq!(
        dias_desde_epoch("2026-12-15").unwrap() - dias_desde_epoch("2026-12-10").unwrap(),
        5
    );
    assert!(dias_desde_epoch("15/12/2026").is_err());
}

#[test]
fn turno_da_demo_conferido() {
    let r = analisar_turno(&turno_demo(), HOJE_DEMO).unwrap();
    assert_eq!(r.visitantes_total, 5);
    assert_eq!(r.dentro_agora.len(), 2);
    assert!(r.dentro_agora[0].contains("Maria do Carmo"));
    assert_eq!(r.ja_sairam, 3);
    // permanências: 50 + 45 + 40 = 135 → média 45,0
    assert_eq!(r.permanencia_media_min, 45.0);
    assert_eq!(r.maior_permanencia_min, 50);
    assert_eq!((r.encomendas_total, r.aguardando, r.retiradas), (5, 3, 2));
    assert_eq!(r.espera_maxima_dias, 5);
    assert_eq!(r.aguardando_mais_de_3_dias, 1);
    assert_eq!((r.ocorrencias_total, r.ocorrencias_resolvidas), (4, 2));
    assert_eq!(r.ocorrencias_abertas.len(), 2);
    assert_eq!(r.tipos_abertos, vec!["portão".to_string(), "vazamento".to_string()]);
}

#[test]
fn saida_antes_da_entrada_e_erro() {
    let v = json::analisar(
        r#"{"visitantes":[{"nome":"X","destino":"apto 1","entrada":"10:00","saida":"09:00"}]}"#,
    )
    .unwrap();
    assert!(turno_do_json(&v).is_err());
}

#[test]
fn encomenda_do_futuro_e_erro() {
    let v = json::analisar(
        r#"{"encomendas":[{"destinatario":"apto 1","descricao":"caixa","recebida_em":"2026-12-20","retirada":false}]}"#,
    )
    .unwrap();
    let turno = turno_do_json(&v).unwrap();
    assert!(analisar_turno(&turno, HOJE_DEMO).is_err());
}

#[test]
fn json_do_exemplo_e_demo_deterministicos() {
    let turno = turno_do_json(&json::analisar(PORTARIA_JSON).unwrap()).unwrap();
    assert_eq!(turno, turno_demo());
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"aguardando\":3"));
    assert!(demo_json().contains("\"permanencia_media_min\":45"));
    let texto = demo_texto();
    assert_eq!(texto, demo_texto());
    for trecho in ["2 ainda dentro", "média 45,0 min", "espera máxima 5 dias", "2 abertas"] {
        assert!(texto.contains(trecho), "demo sem {trecho}:\n{texto}");
    }
}

#[test]
fn grafico_deterministico_e_igual_ao_asset() {
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    assert!(svg.contains("Maria do Carmo") && svg.contains("ainda dentro"));
    let asset = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/grafico.svg"
    ))
    .unwrap();
    assert_eq!(svg, asset);
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    s.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let porta = 15840;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara584"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let _servidor = Servidor(filho);
    let mut health = String::new();
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            health = requisicao(
                porta,
                "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
            );
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(health.contains("200 OK"), "health: {health}");
    assert!(health.contains("\"ok\":true,\"agente\":\"ara584\",\"porta\":5840"), "health: {health}");

    let demo = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(demo.contains("\"aguardando\":3"), "demo: {demo}");

    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    for trecho in ["INTERFONE", "Escaninhos de encomenda", "Livro de registro"] {
        assert!(pagina.contains(trecho), "página sem {trecho}");
    }

    let corpo = r#"{"turno":{"predio":"Teste","visitantes":[{"nome":"Ana","destino":"apto 1","entrada":"08:00","saida":"08:30"},{"nome":"Beto","destino":"apto 2","entrada":"09:00","saida":null}],"encomendas":[],"ocorrencias":[]}}"#;
    let pedido = format!(
        "POST /api/turno HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    );
    let resposta = requisicao(porta, &pedido);
    assert!(resposta.contains("\"permanencia_media_min\":30"), "resposta: {resposta}");
    assert!(resposta.contains("Beto"), "resposta: {resposta}");
}
