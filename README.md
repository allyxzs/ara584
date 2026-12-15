# ARA 584 — Portaria & Recepção

![Demonstração do ARA 584](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo do ARA 584: painel de interfone com lampadinha e botões de apartamento">

**O balcão da portaria na sua máquina: livro de registro de visitantes, escaninhos de encomenda e caderno de ocorrências do turno — sem nuvem e sem fingir que toca o interfone de verdade.**

Família ARA 5xx (Agentes de Domínio). Local e privado: roda em `127.0.0.1:5840`, só com a biblioteca padrão do Rust, sem crates externas, sem CDN e sem mandar dado algum para fora da máquina. Não há integração com interfone, câmera ou administradora — os registros são os que você guarda no arquivo JSON do turno.

## O que faz

- **Visitantes** — cada registro traz nome, destino, hora de entrada e de saída (ou `null` se ainda está dentro); o agente lista quem está dentro agora, quem já saiu e a permanência média/máxima de quem saiu.
- **Encomendas** — destinatário, descrição e data de recebimento viram a fila dos escaninhos: quantas aguardam retirada, quantas já foram retiradas, a espera máxima em dias e o alerta das que passam de 3 dias esperando.
- **Ocorrências do turno** — hora, tipo e descrição, com resolvidas × abertas para a passagem de turno (a lista do que o próximo porteiro precisa saber).
- **Interface web** em forma de balcão de portaria: painel de interfone de metal escovado com botões por apartamento e lampadinha que acende, escaninhos com pacotes e etiquetas, livro de registro pautado e caderno de ocorrências — registrar visitante, marcar retirada e resolver ocorrência recalcula pela API local.
- **Gráfico SVG** gerado pelo próprio código (comando `grafico`), determinístico byte a byte.

## Exemplo conferido (demo)

`./bin/ara584 demo` usa dados fictícios fixos (referência 2026-12-15) e imprime:

```text
Visitantes: 5 no turno · 2 ainda dentro · 3 já saíram
  dentro agora: Maria do Carmo → apto 63 (desde 14:05)
  dentro agora: Lúcia Ferreira → apto 28 (desde 17:10)
Permanência de quem saiu: média 45,0 min · maior 50 min
Encomendas: 3 aguardando retirada · 2 retiradas · espera máxima 5 dias · 1 há mais de 3 dias
Ocorrências: 4 no turno · 2 resolvidas · 2 abertas para o próximo turno
```

![Balcão da portaria do ARA 584](assets/print.png)

![Gráfico gerado pelo próprio ARA 584](assets/grafico.svg)

## Como rodar

Requer Rust (cargo) — nenhuma crate externa é baixada.

```bash
./bin/ara584 demo                                       # demonstração determinística offline
./bin/ara584 turno exemplo/portaria.json                # resume o turno do arquivo
./bin/ara584 turno meu-turno.json --hoje 2026-12-15     # com data de referência
./bin/ara584 grafico assets/grafico.svg                 # regenera o gráfico
./bin/ara584 serve                                      # http://127.0.0.1:5840
./bin/ara584 --version
```

O formato do arquivo está em [`exemplo/portaria.json`](exemplo/portaria.json): `predio`, `visitantes[]` (`nome`, `destino`, `entrada`/`saida` em `HH:MM`, saída `null` = ainda dentro), `encomendas[]` (`destinatario`, `descricao`, `recebida_em`, `retirada`) e `ocorrencias[]` (`hora`, `tipo`, `descricao`, `resolvida`). Saída antes da entrada e encomenda recebida depois da referência são erros claros, não números inventados.

## Interface web e API JSON

`./bin/ara584 serve` sobe só em localhost (`127.0.0.1:5840`):

| Rota | O que devolve |
|---|---|
| `GET /` | balcão da portaria: interfone, escaninhos, livro e ocorrências |
| `GET /api/health` | `{"ok":true,"agente":"ara584","porta":5840}` |
| `GET /api/demo` | turno da demo + resumo JSON |
| `POST /api/turno` | `{"turno": {...}, "referencia": "2026-12-15"}` → resumo do turno |

## Testes

```bash
make test    # cargo test
make check   # testes + gráfico com diff byte a byte + demo
make assets  # regenera print.png e demo.gif (Python + PIL)
```

Os testes cobrem horas/datas, o turno da demo conferido (dentro agora, permanência média, espera das encomendas, ocorrências abertas), erros de registro, demo e gráfico determinísticos e o servidor (`/api/health`, `/api/demo`, `/api/turno`, página). O CI (`.github/workflows/ci.yml`, ubuntu-24.04) roda testes, demo, o comando `turno` no exemplo e o gráfico com diff.

## Privacidade

Tudo local: nome de visitante e encomenda de morador não saem da máquina; não há conta, telemetria nem rede externa. O servidor escuta apenas em `127.0.0.1`. Proteja o arquivo do turno como protegeria o livro de papel da portaria.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
