//! Gráfico SVG do turno da demo, gerado pelo próprio código do agente
//! (determinístico byte a byte): permanência de cada visitante e dias de
//! espera das encomendas nos escaninhos.

use crate::exemplo::turno_demo;
use crate::nucleo::{dias_desde_epoch, fmt1, minutos, HOJE_DEMO};

pub fn grafico_svg() -> String {
    let turno = turno_demo();
    let ref_dias = dias_desde_epoch(HOJE_DEMO).expect("referência da demo");
    let mut svg = String::new();
    svg.push_str(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" \
         viewBox=\"0 0 820 460\" role=\"img\" aria-label=\"Turno da demo do ARA 584\">\n",
    );
    svg.push_str("<rect width=\"820\" height=\"460\" fill=\"#ece5d3\"/>\n");
    svg.push_str(
        "<text x=\"40\" y=\"48\" font-family=\"Georgia,serif\" font-size=\"26\" \
         fill=\"#33302a\">ARA 584 — Portaria &amp; Recepção</text>\n",
    );
    svg.push_str(
        "<text x=\"40\" y=\"74\" font-family=\"Georgia,serif\" font-size=\"14\" \
         fill=\"#6b6455\">Permanência dos visitantes · dados fictícios da demo</text>\n",
    );
    let mut y = 104;
    for v in &turno.visitantes {
        let (minutos_perm, rotulo, cor) = match &v.saida {
            Some(saida) => {
                let m = minutos(saida).unwrap() - minutos(&v.entrada).unwrap();
                (m, format!("{m} min"), "#2e6f5e")
            }
            None => (0, "ainda dentro".to_string(), "#b3402e"),
        };
        let largura = (minutos_perm as f64 / 60.0 * 400.0).min(400.0);
        svg.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#33302a\">{} ({})</text>\n",
            y + 14, v.nome, v.destino
        ));
        svg.push_str(&format!(
            "<rect x=\"300\" y=\"{y}\" width=\"400\" height=\"16\" rx=\"4\" fill=\"#d8cfb4\"/>\n"
        ));
        if largura > 0.0 {
            svg.push_str(&format!(
                "<rect x=\"300\" y=\"{y}\" width=\"{largura:.1}\" height=\"16\" rx=\"4\" fill=\"{cor}\"/>\n"
            ));
        }
        svg.push_str(&format!(
            "<text x=\"712\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"{cor}\">{rotulo}</text>\n",
            y + 14
        ));
        y += 34;
    }
    y += 14;
    svg.push_str(&format!(
        "<text x=\"40\" y=\"{y}\" font-family=\"Georgia,serif\" font-size=\"17\" fill=\"#33302a\">Encomendas aguardando nos escaninhos (dias de espera)</text>\n"
    ));
    y += 16;
    for e in turno.encomendas.iter().filter(|e| !e.retirada) {
        let espera = ref_dias - dias_desde_epoch(&e.recebida_em).unwrap();
        let largura = (espera as f64 / 7.0 * 400.0).min(400.0).max(8.0);
        let cor = if espera > 3 { "#b3402e" } else { "#8a6d2f" };
        svg.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"15\" fill=\"#33302a\">{} · {}</text>\n",
            y + 14, e.destinatario, e.descricao
        ));
        svg.push_str(&format!(
            "<rect x=\"300\" y=\"{y}\" width=\"400\" height=\"16\" rx=\"4\" fill=\"#d8cfb4\"/>\n"
        ));
        svg.push_str(&format!(
            "<rect x=\"300\" y=\"{y}\" width=\"{largura:.1}\" height=\"16\" rx=\"4\" fill=\"{cor}\"/>\n"
        ));
        svg.push_str(&format!(
            "<text x=\"712\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"13\" fill=\"{cor}\">{} dias</text>\n",
            y + 14,
            fmt1(espera as f64).trim_end_matches(",0")
        ));
        y += 34;
    }
    svg.push_str(
        "<text x=\"40\" y=\"440\" font-family=\"Georgia,serif\" font-size=\"12\" \
         fill=\"#8a7f63\">Gráfico gerado pelo próprio ARA 584 (comando grafico).</text>\n",
    );
    svg.push_str("</svg>\n");
    svg
}
