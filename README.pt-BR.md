<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1227" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1227" width="120"></p>

# ARA 1227 — Painel de Produção Industrial

**Painel OEE laranja queimado para o chão de fábrica: disponibilidade × performance × qualidade por linha e turno, produzido vs meta — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1227/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1227 visualiza números e metas de produção industrial. Para cada linha/turno, calcula o OEE clássico (Overall Equipment Effectiveness) a partir de minutos planejados, paradas, ritmo ideal, produzido e peças boas: disponibilidade, performance (limitada a 100%, com valor bruto guardado), qualidade e o produto dos três, além de atingimento da meta, refugo, faixa de status (classe mundial ≥ 85%, bom ≥ 65%, regular ≥ 45%, crítico abaixo), fator gargalo e ações sugeridas. Linhas/turnos são ranqueados por OEE com totais da planta.

- Medidor OEE grande + medidores de disponibilidade/performance/qualidade da linha/turno selecionada
- Cartões de produzido vs meta, refugo e paradas; clique num cartão de linha/turno para inspecionar
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1227](assets/print.png)

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1227 demo
./bin/ara1227 panel exemplo/linhas.json
./bin/ara1227 grafico assets/grafico.svg
./bin/ara1227 serve   # http://127.0.0.1:12270
make check
```

## Demo determinística

```text
ARA 1227 — Industrial Production Panel (demo, 2026-12-17)
- Line B   Morning    OEE  92.1% world_class A 96.2% P 96.7% Q 99.0% produced 4020/4100 (98.0%) scrap 40 downtime 18min bottleneck availability -> cut_changeover, plan_maintenance, log_stops
- Line A   Morning    OEE  89.3% world_class A 94.2% P 96.8% Q 98.0% produced 5250/5400 (97.2%) scrap 105 downtime 28min bottleneck availability -> cut_changeover, plan_maintenance, log_stops
- Packing  Morning    OEE  79.8% good        A 91.2% P 90.2% Q 97.0% produced 7900/8500 (92.9%) scrap 237 downtime 42min bottleneck performance -> check_speed_losses, feed_material, train_operators
- Line A   Afternoon  OEE  74.7% good        A 86.7% P 89.7% Q 96.0% produced 4480/5400 (83.0%) scrap 179 downtime 64min bottleneck availability -> cut_changeover, plan_maintenance, log_stops
- Line C   Night      OEE  50.7% fair        A 77.4% P 72.0% Q 91.0% produced 3510/5600 (62.7%) scrap 316 downtime 95min bottleneck performance -> check_speed_losses, feed_material, train_operators
5 lines/shifts · mean OEE 77.3% · produced 25160/29000 (86.8%) · scrap 877 · downtime 247min · best Line B · Morning · worst Line C · Night
```

## Exemplo de entrada

Veja [`exemplo/linhas.json`](exemplo/linhas.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Cada item: `line`, `shift`, `planned_minutes`, `downtime_minutes`, `ideal_rate` (unidades/minuto), `produced`, `good`, `target`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1227","porta":12270}` |
| GET | `/api/demo` | painel da demo determinística |
| POST | `/api/panel` | painel para `{"lines":[...]}` |

O servidor escuta só em `127.0.0.1:12270`.

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

Os testes cobrem a fórmula do OEE, o teto da performance, status/gargalo, erros de validação, o arquivo de exemplo, o determinismo do gráfico e a página/READMEs trilíngues (chaves EN/PT/ES equivalentes).

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus números de produção nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

O OEE aqui segue a fórmula clássica disponibilidade × performance × qualidade a partir dos números que você fornece (performance limitada a 100%). Não conecta em máquinas, CLPs ou sistemas MES, não coleta dados automaticamente e não substitui o julgamento da engenharia de produção nem os indicadores oficiais da sua planta.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
