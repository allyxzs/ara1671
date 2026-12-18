<p align="center"><img src="assets/logo.svg" width="120" alt="ara1671 logo"></p>

# ara1671 — Freshwater Ecology Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> Pond and river ecology sampling laboratory — local, private, trilingual.

## What it does

Local-first pond and river ecology sampling laboratory. Dark premium dashboard with a stream transect line hero, trilingual EN/PT/ES interface (English by default, choice saved), zero dependencies, standard library only.

- Records: **Samples** × **Dissolved O₂ (mg/L)**, with totals, average, top record and share.
- Built-in calculator: **Water quality index (simplified)** (pts).
- Deterministic offline demo (fictional data, reference date 2026-12-18).

![print](assets/print.png)

![chart](assets/grafico.svg)

## Quick start

```sh
make check
make demo
make serve
```

Open http://127.0.0.1:16710 after `make serve`. CLI: `demo`, `analyze exemplo/items.json`, `grafico [path]`, `serve`, `--version`, `--lang en|pt|es`.

## Example (real demo output)

```json
{
  "agent": "ara1671",
  "name": "Freshwater Ecology Lab",
  "reference_date": "2026-12-18",
  "items": [
    {
      "name": "Headwater riffle",
      "value": 12,
      "secondary": 9.2
    },
    {
      "name": "Slow pool",
      "value": 10,
      "secondary": 7.8
    },
    {
      "name": "Pond margin",
      "value": 14,
      "secondary": 6.9
    },
    {
      "name": "Wetland inlet",
      "value": 9,
      "secondary": 5.8
    },
    {
      "name": "River bend",
      "value": 11,
      "secondary": 8.4
    },
    {
      "name": "Dam outflow",
      "value": 8,
      "secondary": 7.1
    }
  ],
  "summary": {
    "agent": "ara1671",
    "count": 6,
    "total": 64,
    "average": 10.67,
    "top": "Pond margin",
    "top_value": 14,
    "top_share_pct": 21.9,
    "secondary_average": 7.53,
    "reference_date": "2026-12-18"
  }
}
```

## API

`GET /api/health`, `GET /api/demo`, `POST /api/analyze` with `{"items":[{"name":"x","value":1,"secondary":2}]}`.

## Tests

`make check` runs the full test suite (including trilingual checks), regenerates the chart and diffs it, and runs demo + analyze on the example.

## Privacy

Runs only on 127.0.0.1. No cloud, no telemetry, no external requests; your data never leaves this machine.

## Honest limits

A simplified field index only: it does not replace laboratory analysis or official water-quality standards.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
