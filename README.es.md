<p align="center"><img src="assets/demo.gif" alt="ARA 1895 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1895 logo" width="120"></p>

# ARA 1895 — Planificador de Viaje al Origen del Café

**Sigue la rama de cerezas — cosecha, altitud y puntaje de taza por finca, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1895/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1895 planifica viajes al origen del café desde fincas que describes: para el mes elegido marca quién está en cosecha (incluidas ventanas que cruzan el año), clasifica bandas de altitud, ordena por encaje de cosecha y puntaje de taza, suma días de visita en cosecha y encuentra el mes con más fincas cosechando.

- Héroe rama de cerezas de café con ventana de cosecha
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1895](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1895 demo
./bin/ara1895 plan exemplo/farms.json
./bin/ara1895 grafico assets/grafico.svg
./bin/ara1895 serve   # http://127.0.0.1:18950
make check
```

## Demo determinista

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

## Entrada de ejemplo

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | verificación de salud |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/plan` | planificar fincas para un mes |

## Pruebas

```bash
make check
```

Las pruebas de integración Rust cubren ventanas de cosecha (incluido el cruce de año), ranking, bandas de altitud, la página trilingüe y los tres README.

## Privacidad

Funciona solo en `127.0.0.1:18950`. Sin red externa, sin CDN, sin telemetría, sin cuentas. Tus datos nunca salen de tu máquina.

## Límites honestos

Las ventanas de cosecha son rangos típicos que aportas; las temporadas reales cambian con el clima y el calendario de cada finca. Confirma visitas, precios y caminos directamente con fincas y guías locales — este planificador no reserva nada ni conoce disponibilidad en vivo.

## Licencia

MIT — mira [LICENSE](LICENSE).
