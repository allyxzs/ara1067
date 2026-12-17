<p align="center"><img src="assets/demo.gif" alt="ARA 1067 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1067 logo" width="120"></p>

# ARA 1067 — Atlas de Transporte Público

**Líneas, estaciones y zonas en un único mapa esquemático — cobertura, accesibilidad y embarques diarios, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1067/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1067 mapea datos y lugares de transporte público: a partir de una lista de estaciones (`name`, `line`, `zone`, `x`/`y` esquemáticos de 0 a 100, `daily_boardings`, `accessible`, `interchange`) dibuja un mapa esquemático de la red y calcula nº de estaciones/líneas/zonas, embarques diarios totales, % accesibles, nº de transbordos, la estación más concurrida y un resumen por zona con puntuación de cobertura y ranking.

- Mapa esquemático SVG de la red por línea y zona — clic en una estación para detalles, en una zona para filtrar
- Búsqueda y filtros de línea/zona en la interfaz y en la CLI (`--line`, `--zone`, `--search`)
- Puntuación de cobertura por zona (0–100): estaciones 7 puntos cada una (tope 5 → 35) + líneas distintas 25/3 cada una (tope 3 → 25) + % accesible × 0,25 (→ 25) + transbordos 7,5 cada uno (tope 2 → 15)
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1067](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1067 demo
./bin/ara1067 demo --lang es
./bin/ara1067 atlas exemplo/estacoes.json
./bin/ara1067 atlas exemplo/estacoes.json --zone East
./bin/ara1067 grafico assets/grafico.svg
./bin/ara1067 serve   # http://127.0.0.1:10670
make check
```

## Demo determinista

```text
ARA 1067 — Atlas de Transporte Público (demo, 2026-12-17)
11 estaciones · 3 líneas · 4 zonas · 209000 embarques diarios · 72.73% accesibles · 3 transbordos · más concurrida Central Hub (42000/día)
- Center   cobertura  86.75 · 4 estaciones · 3 líneas · 103000 embarques diarios · 75.00% accesibles
- East     cobertura  70.17 · 3 estaciones · 2 líneas · 54000 embarques diarios · 100.00% accesibles
- South    cobertura  43.17 · 2 estaciones · 2 líneas · 30000 embarques diarios · 50.00% accesibles
- North    cobertura  34.83 · 2 estaciones · 1 líneas · 22000 embarques diarios · 50.00% accesibles
```

## Ejemplo de entrada

Mira [`exemplo/estacoes.json`](exemplo/estacoes.json) — datos ficticios y fijos (3 líneas, 4 zonas, 11 estaciones; fecha de referencia 2026-12-17), totalmente sin conexión. Es la misma red de la demo.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1067","porta":10670}` |
| GET | `/api/demo` | atlas de la demo determinista |
| POST | `/api/atlas` | analiza `{"stations":[...]}` (x/y esquemáticos 0–100) |

El servidor escucha solo en `127.0.0.1:10670`.

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de datos de transporte que aportas, con posiciones esquemáticas (no geográficas) y una puntuación de cobertura simple y documentada. **No** sustituye al organismo oficial de transporte ni a los datos GTFS oficiales, y no es un planificador de viajes. Confirma siempre rutas, horarios, tarifas y accesibilidad con la operadora.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
