//! UI-objeto do ARA 584: o balcão da portaria — painel de interfone de
//! metal escovado com botões por apartamento e lampadinha, escaninhos de
//! encomenda com etiquetas, livro de registro pautado e caderno de
//! ocorrências. Servidor HTTP mínimo só com stdlib, apenas em 127.0.0.1.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::demo_json;
use crate::json::{self, escapar};
use crate::nucleo::{analisar_turno, turno_do_json, HOJE_DEMO};

pub const PORTA_PADRAO: u16 = 5840;

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>ARA 584 — Portaria &amp; Recepção · balcão</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:Georgia,'Times New Roman',serif;
background:repeating-linear-gradient(90deg,#4a4238 0 46px,#443c33 46px 92px);
color:#33302a;min-height:100vh;padding:24px 12px 40px}
h1{color:#f0e7cf;text-align:center;margin:0;font-size:30px;letter-spacing:1px}
.sub{color:#cfc3a3;text-align:center;margin:6px 0 18px;font-style:italic}
.balcao{max-width:980px;margin:0 auto;background:linear-gradient(#8a6d4a,#75582f);
border:3px solid #4f3a1c;border-radius:10px;padding:18px;
box-shadow:0 20px 44px rgba(0,0,0,.55)}
.tampo{background:linear-gradient(#5d4a2e,#4f3d24);border-radius:6px;padding:10px 16px;
color:#f0e7cf;display:flex;justify-content:space-between;flex-wrap:wrap;gap:8px;
font-variant:small-caps;letter-spacing:2px}
.grade{display:grid;grid-template-columns:250px 1fr;gap:16px;margin-top:16px}
@media(max-width:720px){.grade{grid-template-columns:1fr}}
/* painel de interfone de metal escovado */
.interfone{background:repeating-linear-gradient(0deg,#b9bcc0 0 2px,#a8abb0 2px 4px);
border:3px solid #6e7176;border-radius:10px;padding:16px 14px;
box-shadow:inset 0 0 0 3px #d4d7da,3px 4px 0 rgba(0,0,0,.3)}
.interfone h2{margin:0 0 4px;font-size:16px;letter-spacing:3px;text-align:center;
color:#3c3f43}
.altofalante{height:52px;border-radius:26px;margin:10px auto;width:120px;
background:radial-gradient(circle,#55585d 2px,#8f9297 3px);background-size:9px 9px;
border:2px solid #6e7176}
.lampada{width:16px;height:16px;border-radius:50%;background:#7a2d22;margin:0 auto;
border:2px solid #5d2018}
.lampada.tocando{background:#ffcf4d;box-shadow:0 0 18px 6px rgba(255,207,77,.8)}
.botoes{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin-top:12px}
.botao-apto{font:inherit;font-size:14px;padding:9px 4px;cursor:pointer;
background:linear-gradient(#e8e9ea,#c9cbce);border:2px solid #6e7176;border-radius:6px;
color:#33363a;box-shadow:0 3px 0 #6e7176}
.botao-apto:active{transform:translateY(2px);box-shadow:0 1px 0 #6e7176}
#chamada{text-align:center;min-height:22px;font-style:italic;color:#3c3f43;
margin:10px 0 0;font-size:14px}
/* escaninhos de encomenda */
.escaninhos{background:#6e5636;border:3px solid #4f3a1c;border-radius:8px;padding:14px}
.escaninhos h2{margin:0 0 10px;color:#f0e7cf;font-variant:small-caps;letter-spacing:2px;
font-size:17px}
.nichos{display:grid;grid-template-columns:repeat(auto-fill,minmax(150px,1fr));gap:10px}
.nicho{background:#2e2a22;border:2px solid #4f3a1c;border-radius:4px;min-height:92px;
padding:8px;position:relative;color:#e8dfc8}
.nicho.vazio{color:#8a7f63;font-style:italic}
.etiqueta{background:#f5edd6;color:#4f3a1c;padding:3px 7px;border-radius:2px;
font-size:13px;display:inline-block;transform:rotate(-1.5deg)}
.pacote{margin:8px auto 2px;width:64px;height:40px;background:#c8a06a;
border:2px solid #8a6d2f;position:relative}
.pacote:before{content:"";position:absolute;left:50%;top:0;bottom:0;width:8px;
margin-left:-4px;background:#a8843f}
.nicho label{font-size:12.5px;display:block;margin-top:6px;cursor:pointer}
.nicho.antiga{outline:3px solid #b3402e}
/* livro de registro */
.livro{margin-top:16px;background:repeating-linear-gradient(#fdf8ea 0 29px,#e3d9bd 29px 30px);
border:2px solid #4f3a1c;border-radius:4px;padding:18px 24px;position:relative;
box-shadow:3px 4px 0 rgba(0,0,0,.25)}
.livro:before{content:"";position:absolute;left:34px;top:0;bottom:0;width:2px;
background:#d9a0a0}
.livro h2{margin:0 0 8px 22px;font-variant:small-caps;letter-spacing:2px;font-size:18px}
table{width:calc(100% - 22px);margin-left:22px;border-collapse:collapse;font-size:15px}
td,th{padding:6px 8px;border-bottom:1px dotted #b8a97f;text-align:left}
.dentro{color:#b3402e;font-weight:bold}.saiu{color:#2e6f5e}
.carimbo{display:inline-block;border:3px double #2e6f5e;color:#2e6f5e;font-weight:bold;
padding:3px 12px;transform:rotate(-4deg);border-radius:4px;letter-spacing:2px;
margin:12px 0 4px 22px}
form.registro{margin:12px 0 4px 22px;display:flex;gap:10px;flex-wrap:wrap;align-items:end}
label.campo{font-size:13px;display:flex;flex-direction:column;gap:4px}
input{font-family:inherit;font-size:15px;padding:7px 9px;border:1px solid #b8a97f;
border-radius:4px;background:#fffdf4}
button.acao{font:inherit;font-size:15px;padding:8px 18px;cursor:pointer;
background:#2e6f5e;color:#fff;border:2px solid #1f4d40;border-radius:20px}
.ocorrencias{margin-left:22px;font-size:15px}
.ocorrencias label{display:block;padding:5px 0;border-bottom:1px dashed #b8a97f;cursor:pointer}
.aberta{color:#b3402e;font-weight:bold}
.rodape{text-align:center;color:#cfc3a3;margin-top:18px;font-size:13px;font-style:italic}
</style></head><body>
<h1>ARA 584 — Portaria &amp; Recepção</h1>
<p class="sub">o balcão da portaria: interfone, escaninhos e livro de registro · 100% local</p>
<div class="balcao">
  <div class="tampo"><span id="predio">portaria</span><span>turno · referência <span id="ref">…</span></span><span id="placar">…</span></div>
  <div class="grade">
    <section class="interfone" aria-label="Painel de interfone">
      <h2>INTERFONE</h2>
      <div class="altofalante"></div>
      <div class="lampada" id="lampada"></div>
      <div class="botoes" id="botoes"></div>
      <p id="chamada">toque um apartamento para chamar</p>
    </section>
    <section class="escaninhos" aria-label="Escaninhos de encomenda">
      <h2>Escaninhos de encomenda</h2>
      <div class="nichos" id="nichos"></div>
    </section>
  </div>
  <section class="livro" aria-label="Livro de registro de visitantes">
    <h2>Livro de registro — visitantes</h2>
    <table><thead><tr><th>nome</th><th>destino</th><th>entrada</th><th>saída</th></tr></thead>
    <tbody id="visitantes"></tbody></table>
    <span class="carimbo" id="carimbo">REGISTRADO · 584</span>
    <p class="ocorrencias" id="resumo-linha"></p>
    <form class="registro" id="form-visita">
      <label class="campo">Visitante<input id="v-nome" required placeholder="nome"></label>
      <label class="campo">Destino<input id="v-destino" required placeholder="apto 42"></label>
      <label class="campo">Entrada<input id="v-entrada" required pattern="[0-9]{2}:[0-9]{2}" value="18:05"></label>
      <button class="acao" type="submit">Registrar entrada</button>
    </form>
    <h2 style="margin-top:20px">Caderno de ocorrências do turno</h2>
    <div class="ocorrencias" id="ocorrencias"></div>
  </section>
</div>
<p class="rodape">nenhum interfone de verdade é tocado: os registros ficam nesta máquina (127.0.0.1:5840)</p>
<script>
let turno=null, resumo=null;
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;");
async function carregar(){
  const d=await (await fetch("/api/demo")).json();
  turno=d.turno; resumo=d.resumo; mostrar();
}
async function recalcular(){
  resumo=await (await fetch("/api/turno",{method:"POST",
    headers:{"Content-Type":"application/json"},
    body:JSON.stringify({turno:turno})})).json();
  mostrar();
}
function mostrar(){
  $("predio").textContent=turno.predio;
  $("ref").textContent=resumo.referencia;
  $("placar").textContent=resumo.dentro_agora.length+" dentro · "+
    resumo.aguardando+" encomendas · "+resumo.ocorrencias_abertas.length+" ocorrências abertas";
  const aptos=[...new Set([...turno.visitantes.map(v=>v.destino),
    ...turno.encomendas.map(e=>e.destinatario)])].sort();
  $("botoes").innerHTML=aptos.map(a=>
    `<button class="botao-apto" data-apto="${esc(a)}">${esc(a)}</button>`).join("");
  document.querySelectorAll(".botao-apto").forEach(b=>b.onclick=()=>{
    $("lampada").classList.add("tocando");
    $("chamada").textContent="chamando "+b.dataset.apto+"… (demonstração local)";
    setTimeout(()=>{$("lampada").classList.remove("tocando");
      $("chamada").textContent=b.dataset.apto+" atendeu: “pode liberar, obrigado!”";},1400);
  });
  const ref=new Date(resumo.referencia+"T00:00:00");
  $("nichos").innerHTML=turno.encomendas.map((e,i)=>{
    if(e.retirada) return `<div class="nicho vazio"><span class="etiqueta">${esc(e.destinatario)}</span><p>escaninho vazio — retirado</p></div>`;
    const dias=Math.round((ref-new Date(e.recebida_em+"T00:00:00"))/86400000);
    return `<div class="nicho ${dias>3?"antiga":""}"><span class="etiqueta">${esc(e.destinatario)}</span>
      <div class="pacote"></div><div>${esc(e.descricao)}<br><small>há ${dias} dia(s)${dias>3?" — avisar o morador":""}</small></div>
      <label><input type="checkbox" data-enc="${i}"> marcar retirada</label></div>`;
  }).join("");
  document.querySelectorAll("[data-enc]").forEach(c=>c.onchange=()=>{
    turno.encomendas[+c.dataset.enc].retirada=true; recalcular();});
  $("visitantes").innerHTML=turno.visitantes.map(v=>
    `<tr><td>${esc(v.nome)}</td><td>${esc(v.destino)}</td><td>${esc(v.entrada)}</td>
     <td class="${v.saida?"saiu":"dentro"}">${v.saida?esc(v.saida):"ainda dentro"}</td></tr>`).join("");
  $("resumo-linha").textContent="Permanência média de quem saiu: "+
    String(resumo.permanencia_media_min).replace(".",",")+" min · maior "+
    resumo.maior_permanencia_min+" min · espera máxima de encomenda: "+
    resumo.espera_maxima_dias+" dias.";
  $("ocorrencias").innerHTML=turno.ocorrencias.map((o,i)=>
    `<label><input type="checkbox" data-oc="${i}" ${o.resolvida?"checked":""}>
     <span class="${o.resolvida?"":"aberta"}">${esc(o.hora)} · ${esc(o.tipo)}: ${esc(o.descricao)}${o.resolvida?" (resolvida)":" (aberta)"}</span></label>`).join("");
  document.querySelectorAll("[data-oc]").forEach(c=>c.onchange=()=>{
    turno.ocorrencias[+c.dataset.oc].resolvida=c.checked; recalcular();});
}
$("form-visita").addEventListener("submit",ev=>{
  ev.preventDefault();
  turno.visitantes.push({nome:$("v-nome").value,destino:$("v-destino").value,
    entrada:$("v-entrada").value,saida:null});
  recalcular();
});
carregar();
</script></body></html>
"#;

fn responder(stream: &mut std::net::TcpStream, codigo: u16, tipo: &str, corpo: &str) {
    let status = if codigo == 200 {
        "200 OK"
    } else if codigo == 404 {
        "404 Not Found"
    } else {
        "400 Bad Request"
    };
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn tratar(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut corpo_inicio = None;
    let mut tamanho_corpo = 0usize;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if corpo_inicio.is_none() {
                    if let Some(pos) = buf.windows(4).position(|j| j == b"\r\n\r\n") {
                        corpo_inicio = Some(pos + 4);
                        let cabecalhos = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for linha in cabecalhos.lines() {
                            if let Some(v) = linha.strip_prefix("content-length:") {
                                tamanho_corpo = v.trim().parse().unwrap_or(0);
                            }
                        }
                    }
                }
                if let Some(inicio) = corpo_inicio {
                    if buf.len() >= inicio + tamanho_corpo {
                        break;
                    }
                }
                if buf.len() > 2_000_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf);
    let mut partes = texto.split_whitespace();
    let metodo = partes.next().unwrap_or("");
    let rota = partes.next().unwrap_or("/").split('?').next().unwrap_or("/");
    let corpo = corpo_inicio.map(|i| &texto[i..]).unwrap_or("");

    match (metodo, rota) {
        ("GET", "/") => responder(&mut stream, 200, "text/html; charset=utf-8", PAGINA),
        ("GET", "/api/health") => responder(
            &mut stream,
            200,
            "application/json; charset=utf-8",
            &format!("{{\"ok\":true,\"agente\":\"ara584\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, 200, "application/json; charset=utf-8", &demo_json())
        }
        ("POST", "/api/turno") => {
            let resultado = json::analisar(corpo).and_then(|v| {
                let referencia = v
                    .get("referencia")
                    .and_then(|x| x.texto())
                    .unwrap_or(HOJE_DEMO)
                    .to_string();
                let turno_valor = v.get("turno").cloned().unwrap_or(v);
                turno_do_json(&turno_valor)
                    .and_then(|t| analisar_turno(&t, &referencia))
                    .map(|r| r.json())
            });
            match resultado {
                Ok(corpo_json) => {
                    responder(&mut stream, 200, "application/json; charset=utf-8", &corpo_json)
                }
                Err(e) => responder(
                    &mut stream,
                    400,
                    "application/json; charset=utf-8",
                    &format!("{{\"erro\":{}}}", escapar(&e)),
                ),
            }
        }
        _ => responder(
            &mut stream,
            404,
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

pub fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não consegui escutar em 127.0.0.1:{porta}: {e}"))?;
    println!("ARA 584 Portaria & Recepção em http://127.0.0.1:{porta} (Ctrl+C para parar)");
    for conexao in ouvinte.incoming() {
        match conexao {
            Ok(stream) => {
                std::thread::spawn(move || tratar(stream));
            }
            Err(_) => break,
        }
    }
    Ok(())
}
