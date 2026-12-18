<p align="center"><img src="assets/demo.gif" alt="ARA 1819 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1819 logo" width="120"></p>

# ARA 1819 — Hotel Stay Planner

**Una fachada de ventanas encendidas: coste real por noche, distancia y cancelación antes de reservar.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1819/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1819 compara hoteles por coste real por noche (tarifa + tasas + impuesto), total de 3 noches, distancia, nota, desayuno y ventana de cancelación gratuita, con puntuación 0–100 y avisos de tarifas no reembolsables o con muchas tasas.

- Panel oscuro premium con metáfora, acento e interacción propios (clic en tarjetas, filtro de precio)
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo offline determinista
- Gráfico de puntuaciones (`assets/grafico.svg`) generado por el propio código

## Interfaz

![ARA 1819](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1819 demo
./bin/ara1819 plan exemplo/hotels.json
./bin/ara1819 grafico assets/grafico.svg
./bin/ara1819 serve   # http://127.0.0.1:18190
make check
```

## Demo determinista

```text
ARA 1819 — Hotel Stay Planner (demo, 2026-12-18)
- Pousada Vista Mar        85.0
- Boutique Jardim          81.6
- Hotel Aurora Central     78.2
- Budget Stay Rodovia      39.9
- Airport Sleep Inn        33.7
5 options · best: Pousada Vista Mar · average score 63.7
```

## Entrada de ejemplo

Ver [`exemplo/`](exemplo/): datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente offline. Edítalos con tus números.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1819","porta":18190}` |
| GET | `/api/demo` | deterministic demo ranking |
| POST | `/api/plan` | analyze your JSON (same shape as `exemplo/hotels.json`) |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1:18190`, offline, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. Interfaz trilingüe (EN por defecto, PT, ES) con preferencia guardada en `localStorage`.

## Límites honestos

Precios, tasas y condiciones son los números que aportas: nada se consulta en vivo. **No** reserva habitaciones ni garantiza disponibilidad; confirma el precio final y la cancelación en el canal oficial antes de pagar.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
