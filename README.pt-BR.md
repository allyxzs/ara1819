<p align="center"><img src="assets/demo.gif" alt="ARA 1819 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1819 logo" width="120"></p>

# ARA 1819 — Hotel Stay Planner

**Uma fachada de janelas acesas — custo real da diária, distância e cancelamento antes de reservar.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1819/actions/workflows/ci.yml/badge.svg)

## O que faz

ARA 1819 compara hotéis pelo custo real da diária (tarifa + taxas + imposto), total de 3 noites, distância, nota, café da manhã e janela de cancelamento grátis, com pontuação 0–100 e alertas para tarifas não reembolsáveis ou cheias de taxas.

- Dashboard escuro premium com metáfora, acento e interação próprios (clique nos cartões, filtro de preço)
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística
- Gráfico de pontuações (`assets/grafico.svg`) gerado pelo próprio código

## Interface

![ARA 1819](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1819 demo
./bin/ara1819 plan exemplo/hotels.json
./bin/ara1819 grafico assets/grafico.svg
./bin/ara1819 serve   # http://127.0.0.1:18190
make check
```

## Demo determinística

```text
ARA 1819 — Hotel Stay Planner (demo, 2026-12-18)
- Pousada Vista Mar        85.0
- Boutique Jardim          81.6
- Hotel Aurora Central     78.2
- Budget Stay Rodovia      39.9
- Airport Sleep Inn        33.7
5 options · best: Pousada Vista Mar · average score 63.7
```

## Entrada de exemplo

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline. Edite com seus números.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1819","porta":18190}` |
| GET | `/api/demo` | deterministic demo ranking |
| POST | `/api/plan` | analyze your JSON (same shape as `exemplo/hotels.json`) |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1:18190`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. Interface trilíngue (EN padrão, PT, ES) com preferência salva em `localStorage`.

## Limites honestos

Preços, taxas e condições são os números que você fornece — nada é buscado ao vivo. **Não** reserva quartos nem garante disponibilidade; confirme preço final e política de cancelamento no canal oficial antes de pagar.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
