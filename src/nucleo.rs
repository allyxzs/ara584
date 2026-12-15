//! Núcleo do ARA 584 Portaria & Recepção: visitantes (entrada/saída e
//! permanência), encomendas aguardando retirada e ocorrências do turno.
//! Tudo local e determinístico — os dados são os registros que a portaria
//! guarda no arquivo; nada é consultado fora da máquina.

use crate::json::{escapar, lista_textos, Valor};

pub const VERSAO: &str = "1.0.0";
pub const HOJE_DEMO: &str = "2026-12-15";

fn arred1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

pub fn fmt1(x: f64) -> String {
    format!("{:.1}", x).replace('.', ",")
}

/// "HH:MM" → minutos desde a meia-noite. Erro se fora do relógio.
pub fn minutos(hora: &str) -> Result<i64, String> {
    let partes: Vec<&str> = hora.split(':').collect();
    if partes.len() != 2 {
        return Err(format!("hora inválida (esperado HH:MM): {hora}"));
    }
    let h: i64 = partes[0].parse().map_err(|_| format!("hora inválida: {hora}"))?;
    let m: i64 = partes[1].parse().map_err(|_| format!("minuto inválido: {hora}"))?;
    if !(0..=23).contains(&h) || !(0..=59).contains(&m) {
        return Err(format!("hora fora do relógio: {hora}"));
    }
    Ok(h * 60 + m)
}

/// Dias desde 1970-01-01 (algoritmo civil de Howard Hinnant).
pub fn dias_desde_epoch(iso: &str) -> Result<i64, String> {
    let partes: Vec<&str> = iso.split('-').collect();
    if partes.len() != 3 {
        return Err(format!("data inválida (esperado AAAA-MM-DD): {iso}"));
    }
    let ano: i64 = partes[0].parse().map_err(|_| format!("ano inválido: {iso}"))?;
    let mes: i64 = partes[1].parse().map_err(|_| format!("mês inválido: {iso}"))?;
    let dia: i64 = partes[2].parse().map_err(|_| format!("dia inválido: {iso}"))?;
    if !(1..=12).contains(&mes) || !(1..=31).contains(&dia) {
        return Err(format!("data fora do calendário: {iso}"));
    }
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Visitante {
    pub nome: String,
    pub destino: String,
    pub entrada: String,
    pub saida: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Encomenda {
    pub destinatario: String,
    pub descricao: String,
    pub recebida_em: String,
    pub retirada: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ocorrencia {
    pub hora: String,
    pub tipo: String,
    pub descricao: String,
    pub resolvida: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Turno {
    pub predio: String,
    pub visitantes: Vec<Visitante>,
    pub encomendas: Vec<Encomenda>,
    pub ocorrencias: Vec<Ocorrencia>,
}

fn campo_texto(v: &Valor, nome: &str, contexto: &str) -> Result<String, String> {
    v.get(nome)
        .and_then(|x| x.texto())
        .map(str::to_string)
        .ok_or_else(|| format!("{contexto} sem campo \"{nome}\""))
}

fn campo_bool(v: &Valor, nome: &str) -> bool {
    matches!(v.get(nome), Some(Valor::Bool(true)))
}

pub fn turno_do_json(v: &Valor) -> Result<Turno, String> {
    let predio = v
        .get("predio")
        .and_then(|x| x.texto())
        .unwrap_or("portaria")
        .to_string();
    let mut visitantes = Vec::new();
    for item in v.get("visitantes").and_then(|x| x.lista()).unwrap_or(&[]) {
        let entrada = campo_texto(item, "entrada", "visitante")?;
        minutos(&entrada)?;
        let saida = match item.get("saida") {
            Some(Valor::Texto(s)) if !s.is_empty() => {
                if minutos(s)? < minutos(&entrada)? {
                    return Err(format!(
                        "saída antes da entrada para {}",
                        campo_texto(item, "nome", "visitante")?
                    ));
                }
                Some(s.clone())
            }
            _ => None,
        };
        visitantes.push(Visitante {
            nome: campo_texto(item, "nome", "visitante")?,
            destino: campo_texto(item, "destino", "visitante")?,
            entrada,
            saida,
        });
    }
    let mut encomendas = Vec::new();
    for item in v.get("encomendas").and_then(|x| x.lista()).unwrap_or(&[]) {
        let recebida_em = campo_texto(item, "recebida_em", "encomenda")?;
        dias_desde_epoch(&recebida_em)?;
        encomendas.push(Encomenda {
            destinatario: campo_texto(item, "destinatario", "encomenda")?,
            descricao: campo_texto(item, "descricao", "encomenda")?,
            recebida_em,
            retirada: campo_bool(item, "retirada"),
        });
    }
    let mut ocorrencias = Vec::new();
    for item in v.get("ocorrencias").and_then(|x| x.lista()).unwrap_or(&[]) {
        let hora = campo_texto(item, "hora", "ocorrência")?;
        minutos(&hora)?;
        ocorrencias.push(Ocorrencia {
            hora,
            tipo: campo_texto(item, "tipo", "ocorrência")?,
            descricao: campo_texto(item, "descricao", "ocorrência")?,
            resolvida: campo_bool(item, "resolvida"),
        });
    }
    Ok(Turno { predio, visitantes, encomendas, ocorrencias })
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResumoTurno {
    pub predio: String,
    pub referencia: String,
    pub visitantes_total: usize,
    pub dentro_agora: Vec<String>,
    pub ja_sairam: usize,
    pub permanencia_media_min: f64,
    pub maior_permanencia_min: i64,
    pub encomendas_total: usize,
    pub aguardando: usize,
    pub retiradas: usize,
    pub espera_maxima_dias: i64,
    pub aguardando_mais_de_3_dias: usize,
    pub ocorrencias_total: usize,
    pub ocorrencias_abertas: Vec<String>,
    pub ocorrencias_resolvidas: usize,
    pub tipos_abertos: Vec<String>,
}

/// Resume o turno em relação à data de referência (AAAA-MM-DD): quem ainda
/// está dentro, permanências de quem saiu, encomendas esperando (e há
/// quantos dias) e ocorrências ainda abertas para o próximo turno.
pub fn analisar_turno(turno: &Turno, referencia: &str) -> Result<ResumoTurno, String> {
    let ref_dias = dias_desde_epoch(referencia)?;
    let mut dentro = Vec::new();
    let mut permanencias: Vec<i64> = Vec::new();
    for v in &turno.visitantes {
        match &v.saida {
            Some(saida) => permanencias.push(minutos(saida)? - minutos(&v.entrada)?),
            None => dentro.push(format!("{} → {} (desde {})", v.nome, v.destino, v.entrada)),
        }
    }
    let media = if permanencias.is_empty() {
        0.0
    } else {
        arred1(permanencias.iter().sum::<i64>() as f64 / permanencias.len() as f64)
    };
    let mut aguardando = 0usize;
    let mut espera_maxima = 0i64;
    let mut mais_de_3 = 0usize;
    for e in &turno.encomendas {
        if !e.retirada {
            aguardando += 1;
            let espera = ref_dias - dias_desde_epoch(&e.recebida_em)?;
            if espera < 0 {
                return Err(format!(
                    "encomenda de {} recebida depois da referência ({})",
                    e.destinatario, e.recebida_em
                ));
            }
            espera_maxima = espera_maxima.max(espera);
            if espera > 3 {
                mais_de_3 += 1;
            }
        }
    }
    let abertas: Vec<String> = turno
        .ocorrencias
        .iter()
        .filter(|o| !o.resolvida)
        .map(|o| format!("{} · {}: {}", o.hora, o.tipo, o.descricao))
        .collect();
    let mut tipos: Vec<String> = turno
        .ocorrencias
        .iter()
        .filter(|o| !o.resolvida)
        .map(|o| o.tipo.clone())
        .collect();
    tipos.sort();
    tipos.dedup();
    Ok(ResumoTurno {
        predio: turno.predio.clone(),
        referencia: referencia.to_string(),
        visitantes_total: turno.visitantes.len(),
        dentro_agora: dentro,
        ja_sairam: permanencias.len(),
        permanencia_media_min: media,
        maior_permanencia_min: permanencias.iter().max().copied().unwrap_or(0),
        encomendas_total: turno.encomendas.len(),
        aguardando,
        retiradas: turno.encomendas.len() - aguardando,
        espera_maxima_dias: espera_maxima,
        aguardando_mais_de_3_dias: mais_de_3,
        ocorrencias_total: turno.ocorrencias.len(),
        ocorrencias_resolvidas: turno.ocorrencias.iter().filter(|o| o.resolvida).count(),
        ocorrencias_abertas: abertas,
        tipos_abertos: tipos,
    })
}

impl Turno {
    pub fn json(&self) -> String {
        let visitantes: Vec<String> = self
            .visitantes
            .iter()
            .map(|v| {
                let saida = match &v.saida {
                    Some(s) => escapar(s),
                    None => "null".to_string(),
                };
                format!(
                    "{{\"nome\":{},\"destino\":{},\"entrada\":{},\"saida\":{}}}",
                    escapar(&v.nome),
                    escapar(&v.destino),
                    escapar(&v.entrada),
                    saida
                )
            })
            .collect();
        let encomendas: Vec<String> = self
            .encomendas
            .iter()
            .map(|e| {
                format!(
                    "{{\"destinatario\":{},\"descricao\":{},\"recebida_em\":{},\"retirada\":{}}}",
                    escapar(&e.destinatario),
                    escapar(&e.descricao),
                    escapar(&e.recebida_em),
                    e.retirada
                )
            })
            .collect();
        let ocorrencias: Vec<String> = self
            .ocorrencias
            .iter()
            .map(|o| {
                format!(
                    "{{\"hora\":{},\"tipo\":{},\"descricao\":{},\"resolvida\":{}}}",
                    escapar(&o.hora),
                    escapar(&o.tipo),
                    escapar(&o.descricao),
                    o.resolvida
                )
            })
            .collect();
        format!(
            "{{\"predio\":{},\"visitantes\":[{}],\"encomendas\":[{}],\"ocorrencias\":[{}]}}",
            escapar(&self.predio),
            visitantes.join(","),
            encomendas.join(","),
            ocorrencias.join(",")
        )
    }
}

impl ResumoTurno {
    pub fn json(&self) -> String {
        format!(
            "{{\"predio\":{},\"referencia\":{},\"visitantes_total\":{},\"dentro_agora\":{},\"ja_sairam\":{},\"permanencia_media_min\":{},\"maior_permanencia_min\":{},\"encomendas_total\":{},\"aguardando\":{},\"retiradas\":{},\"espera_maxima_dias\":{},\"aguardando_mais_de_3_dias\":{},\"ocorrencias_total\":{},\"ocorrencias_abertas\":{},\"ocorrencias_resolvidas\":{},\"tipos_abertos\":{}}}",
            escapar(&self.predio),
            escapar(&self.referencia),
            self.visitantes_total,
            lista_textos(&self.dentro_agora),
            self.ja_sairam,
            self.permanencia_media_min,
            self.maior_permanencia_min,
            self.encomendas_total,
            self.aguardando,
            self.retiradas,
            self.espera_maxima_dias,
            self.aguardando_mais_de_3_dias,
            self.ocorrencias_total,
            lista_textos(&self.ocorrencias_abertas),
            self.ocorrencias_resolvidas,
            lista_textos(&self.tipos_abertos),
        )
    }

    pub fn texto(&self) -> String {
        let mut s = format!(
            "ARA 584 — Portaria & Recepção · {} (referência {})\n",
            self.predio, self.referencia
        );
        s.push_str(&format!(
            "Visitantes: {} no turno · {} ainda dentro · {} já saíram\n",
            self.visitantes_total,
            self.dentro_agora.len(),
            self.ja_sairam
        ));
        for d in &self.dentro_agora {
            s.push_str(&format!("  dentro agora: {d}\n"));
        }
        s.push_str(&format!(
            "Permanência de quem saiu: média {} min · maior {} min\n",
            fmt1(self.permanencia_media_min),
            self.maior_permanencia_min
        ));
        s.push_str(&format!(
            "Encomendas: {} aguardando retirada · {} retiradas · espera máxima {} dias · {} há mais de 3 dias\n",
            self.aguardando, self.retiradas, self.espera_maxima_dias,
            self.aguardando_mais_de_3_dias
        ));
        s.push_str(&format!(
            "Ocorrências: {} no turno · {} resolvidas · {} abertas para o próximo turno\n",
            self.ocorrencias_total,
            self.ocorrencias_resolvidas,
            self.ocorrencias_abertas.len()
        ));
        for o in &self.ocorrencias_abertas {
            s.push_str(&format!("  aberta: {o}\n"));
        }
        s
    }
}
