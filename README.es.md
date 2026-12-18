<p align="center"><img src="assets/logo.svg" width="120" alt="ara1671 logo"></p>

# ara1671 — Laboratorio de Ecología de Agua Dulce

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

> Laboratorio de muestreo ecológico de estanques y ríos — local, private, trilingual.

## Qué hace

Laboratorio de muestreo ecológico de estanques y ríos local y privado. Panel oscuro premium con héroe «stream transect line», interfaz trilingüe EN/PT/ES (inglés por defecto, elección guardada), cero dependencias, solo biblioteca estándar.

- Records: **Samples** × **Dissolved O₂ (mg/L)**, with totals, average, top record and share.
- Built-in calculator: **Water quality index (simplified)** (pts).
- Deterministic offline demo (fictional data, reference date 2026-12-18).

![print](assets/print.png)

![chart](assets/grafico.svg)

## Cómo ejecutarlo

```sh
make check
make demo
make serve
```

Abre http://127.0.0.1:16710 tras `make serve`. CLI: `demo`, `analyze exemplo/items.json`, `grafico [ruta]`, `serve`, `--version`, `--lang en|pt|es`.

## Ejemplo (salida real de la demo)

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

`GET /api/health`, `GET /api/demo`, `POST /api/analyze` con `{"items":[{"name":"x","value":1,"secondary":2}]}`.

## Pruebas

`make check` ejecuta todas las pruebas (incluidas las trilingües), regenera el gráfico y verifica el diff, y corre demo + analyze en el ejemplo.

## Privacidad

Funciona solo en 127.0.0.1. Sin nube, sin telemetría, sin peticiones externas; tus datos no salen de esta máquina.

## Límites honestos

Índice de campo simplificado: no sustituye el análisis de laboratorio ni las normas oficiales de calidad del agua.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
