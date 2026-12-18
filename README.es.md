<p align="center"><img src="assets/demo.gif" alt="ARA 1823 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1823 logo" width="120"></p>

# ARA 1823 — Planificador de Barcos y Ferrys

**Travesías, plazos de embarque y ajuste en la cubierta — antes de que cierre la rampa.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1823/actions/workflows/ci.yml/badge.svg)

## Qué hace

Comprueba travesías en ferry según tu llegada al puerto y el tamaño del vehículo: plazo de embarque, margen en minutos, ajuste de altura/longitud en cubierta, llegada y tarifa.

- Panel oscuro premium con metáfora visual propia, números grandes y tarjetas de cristal
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión
- Gráfico (`assets/grafico.svg`) generado por el propio código, verificado byte a byte

## Interfaz

![ARA 1823](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1823 demo
./bin/ara1823 plan exemplo/travessias.json
./bin/ara1823 grafico assets/grafico.svg
./bin/ara1823 serve   # http://127.0.0.1:18230
make check
```

## Demo determinista

```text
ARA 1823 — Boat and Ferry Planner (demo, 2026-12-18)
- Aurora 07:30     departs   450 deadline   405 slack   -15 min arrival   545 fare    120 missed
- Brisa 09:00      departs   540 deadline   500 slack    80 min arrival   620 fare     95 too_small
- Maré 11:15       departs   675 deadline   615 slack   195 min arrival   785 fare    150 feasible
- Noturna 22:00    departs  1320 deadline  1230 slack   810 min arrival  1740 fare    260 feasible
feasible=2 best_arrival_min=785 min_fare=150 max_slack_min=810
verdict=caution warnings=w_missed_checkin,w_deck_too_small
```

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/): datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Edita el JSON en la página o pasa tu archivo al comando `plan`.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | comprobación de salud |
| GET | `/api/demo` | resultado de la demo determinista |
| POST | `/api/plan` | analiza tu plan en JSON |

Health returns `{"ok":true,"agente":"ara1823","porta":18230}`.

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Los horarios y límites de cubierta son los que escribes; no hay horarios en vivo, clima ni reglas del operador. Confirma plazos y límites del vehículo con el operador del ferry.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
