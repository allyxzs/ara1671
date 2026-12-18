<p align="center"><img src="assets/logo.svg" width="120" alt="ara1671 logo"></p>

# ara1671 — Laboratório de Ecologia de Água Doce

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> Laboratório de amostragem ecológica de lagoas e rios — local, private, trilingual.

## O que faz

Laboratório de amostragem ecológica de lagoas e rios local e privado. Dashboard escuro premium com herói “stream transect line”, interface trilíngue EN/PT/ES (inglês padrão, escolha salva), zero dependências, só biblioteca padrão.

- Records: **Samples** × **Dissolved O₂ (mg/L)**, with totals, average, top record and share.
- Built-in calculator: **Water quality index (simplified)** (pts).
- Deterministic offline demo (fictional data, reference date 2026-12-18).

![print](assets/print.png)

![chart](assets/grafico.svg)

## Como rodar

```sh
make check
make demo
make serve
```

Abra http://127.0.0.1:16710 após `make serve`. CLI: `demo`, `analyze exemplo/items.json`, `grafico [caminho]`, `serve`, `--version`, `--lang en|pt|es`.

## Exemplo (saída real da demo)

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

`GET /api/health`, `GET /api/demo`, `POST /api/analyze` com `{"items":[{"name":"x","value":1,"secondary":2}]}`.

## Testes

`make check` roda todos os testes (incluindo os trilíngues), regenera o gráfico e confere o diff, e executa demo + analyze no exemplo.

## Privacidade

Roda só em 127.0.0.1. Sem nuvem, sem telemetria, sem requisições externas; seus dados não saem desta máquina.

## Limites honestos

Índice de campo simplificado: não substitui análise laboratorial nem padrões oficiais de qualidade da água.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
