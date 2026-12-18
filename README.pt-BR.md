<p align="center"><img src="assets/demo.gif" alt="ARA 1823 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1823 logo" width="120"></p>

# ARA 1823 — Planejador de Barcos e Balsas

**Travessias, prazos de embarque e encaixe no convés — antes de a rampa fechar.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1823/actions/workflows/ci.yml/badge.svg)

## O que faz

Confere travessias de balsa contra sua chegada ao porto e o tamanho do veículo: prazo de embarque, folga em minutos, encaixe de altura/comprimento no convés, chegada e tarifa.

- Dashboard escuro premium com metáfora visual própria, números grandes e cartões de vidro
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline
- Gráfico (`assets/grafico.svg`) gerado pelo próprio código, conferido byte a byte

## Interface

![ARA 1823](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1823 demo
./bin/ara1823 plan exemplo/travessias.json
./bin/ara1823 grafico assets/grafico.svg
./bin/ara1823 serve   # http://127.0.0.1:18230
make check
```

## Demo determinística

```text
ARA 1823 — Boat and Ferry Planner (demo, 2026-12-18)
- Aurora 07:30     departs   450 deadline   405 slack   -15 min arrival   545 fare    120 missed
- Brisa 09:00      departs   540 deadline   500 slack    80 min arrival   620 fare     95 too_small
- Maré 11:15       departs   675 deadline   615 slack   195 min arrival   785 fare    150 feasible
- Noturna 22:00    departs  1320 deadline  1230 slack   810 min arrival  1740 fare    260 feasible
feasible=2 best_arrival_min=785 min_fare=150 max_slack_min=810
verdict=caution warnings=w_missed_checkin,w_deck_too_small
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Edite o JSON na página ou passe seu arquivo ao comando `plan`.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | verificação de saúde |
| GET | `/api/demo` | resultado da demo determinística |
| POST | `/api/plan` | analisa seu plano em JSON |

Health returns `{"ok":true,"agente":"ara1823","porta":18230}`.

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Horários e limites de convés são os que você digita; não há tabelas ao vivo, clima nem regras da operadora. Confirme prazos e limites do veículo com a operadora da balsa.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
