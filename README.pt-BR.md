<p align="center"><img src="assets/demo.gif" alt="ARA 1895 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1895 logo" width="120"></p>

# ARA 1895 — Planejador de Viagem à Origem do Café

**Siga o ramo de cerejas — safra, altitude e nota de xícara por fazenda, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1895/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1895 planeja viagens à origem do café a partir de fazendas que você descreve: para o mês escolhido, marca quem está em colheita (inclusive janelas que cruzam o ano), classifica faixas de altitude, ordena por encaixe de safra e nota de xícara, soma dias de visita na safra e acha o mês com mais fazendas colhendo.

- Herói ramo de cerejas de café com janela de colheita
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1895](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1895 demo
./bin/ara1895 plan exemplo/farms.json
./bin/ara1895 grafico assets/grafico.svg
./bin/ara1895 serve   # http://127.0.0.1:18950
make check
```

## Demo determinística

```text
ARA 1895 — Coffee Origin Trip Planner (demo, 2026-12-18)
- Finca Huila Alta       Huila             1600 m  harvest 4-7  in_season   cup 88  visit 3 d
- Fazenda Cerrado Alto   Cerrado Mineiro   1100 m  harvest 5-9  in_season   cup 86  visit 2 d
- Sítio Sul de Minas     Sul de Minas      1000 m  harvest 5-9  in_season   cup 85  visit 2 d
- Yirgacheffe Garden     Yirgacheffe       2000 m  harvest 10-1  off_season  cup 90  visit 3 d
- Tarrazú Loma           Tarrazú           1900 m  harvest 11-2  off_season  cup 89  visit 2 d
- Antigua Volcán         Antigua           1550 m  harvest 11-3  off_season  cup 87  visit 2 d
month 6 · 3/6 farms in harvest · 7 visit days in season · mean altitude 1525 m · best month 1 (3 farms)
```

## Entrada de exemplo

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | verificação de saúde |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/plan` | planejar fazendas para um mês |

## Testes

```bash
make check
```

Testes de integração Rust cobrem janelas de colheita (inclusive cruzando o ano), ranking, faixas de altitude, a página trilíngue e os três READMEs.

## Privacidade

Roda só em `127.0.0.1:18950`. Sem rede externa, sem CDN, sem telemetria, sem contas. Seus dados nunca saem da sua máquina.

## Limites honestos

As janelas de colheita são faixas típicas que você fornece; safras reais mudam com o clima e o calendário de cada fazenda. Confirme visitas, preços e estradas direto com fazendas e guias locais — este planejador não reserva nada e não conhece disponibilidade ao vivo.

## Licença

MIT — veja [LICENSE](LICENSE).
