<p align="center"><img src="assets/demo.gif" alt="ARA 1067 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1067 logo" width="120"></p>

# ARA 1067 — Atlas de Transporte Público

**Linhas, estações e zonas num único mapa esquemático — cobertura, acessibilidade e embarques diários, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1067/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1067 mapeia dados e lugares de transporte público: a partir de uma lista de estações (`name`, `line`, `zone`, `x`/`y` esquemáticos de 0 a 100, `daily_boardings`, `accessible`, `interchange`) desenha um mapa esquemático da rede e calcula nº de estações/linhas/zonas, embarques diários totais, % acessíveis, nº de integrações, a estação mais movimentada e um resumo por zona com score de cobertura e ranking.

- Mapa esquemático SVG da rede por linha e zona — clique numa estação para detalhes, numa zona para filtrar
- Busca e filtros de linha/zona na interface e na CLI (`--line`, `--zone`, `--search`)
- Score de cobertura por zona (0–100): estações 7 pontos cada (teto 5 → 35) + linhas distintas 25/3 cada (teto 3 → 25) + % acessível × 0,25 (→ 25) + integrações 7,5 cada (teto 2 → 15)
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1067](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1067 demo
./bin/ara1067 demo --lang pt
./bin/ara1067 atlas exemplo/estacoes.json
./bin/ara1067 atlas exemplo/estacoes.json --zone East
./bin/ara1067 grafico assets/grafico.svg
./bin/ara1067 serve   # http://127.0.0.1:10670
make check
```

## Demo determinística

```text
ARA 1067 — Atlas de Transporte Público (demo, 2026-12-17)
11 estações · 3 linhas · 4 zonas · 209000 embarques diários · 72.73% acessíveis · 3 integrações · mais movimentada Central Hub (42000/dia)
- Center   cobertura  86.75 · 4 estações · 3 linhas · 103000 embarques diários · 75.00% acessíveis
- East     cobertura  70.17 · 3 estações · 2 linhas · 54000 embarques diários · 100.00% acessíveis
- South    cobertura  43.17 · 2 estações · 2 linhas · 30000 embarques diários · 50.00% acessíveis
- North    cobertura  34.83 · 2 estações · 1 linhas · 22000 embarques diários · 50.00% acessíveis
```

## Exemplo de entrada

Veja [`exemplo/estacoes.json`](exemplo/estacoes.json) — dados fictícios e fixos (3 linhas, 4 zonas, 11 estações; data de referência 2026-12-17), totalmente offline. É a mesma rede da demo.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1067","porta":10670}` |
| GET | `/api/demo` | atlas da demo determinística |
| POST | `/api/atlas` | analisa `{"stations":[...]}` (x/y esquemáticos 0–100) |

O servidor escuta só em `127.0.0.1:10670`.

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local de dados de transporte que você fornece, com posições esquemáticas (não geográficas) e um score de cobertura simples e documentado. **Não** substitui o órgão oficial de transporte nem dados GTFS oficiais, e não é um planejador de viagens. Confirme sempre rotas, horários, tarifas e acessibilidade com a operadora.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
