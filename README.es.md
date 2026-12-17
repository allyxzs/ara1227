<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1227" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1227" width="120"></p>

# ARA 1227 — Panel de Producción Industrial

**Panel OEE naranja quemado para la planta: disponibilidad × rendimiento × calidad por línea y turno, producido vs meta — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1227/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1227 visualiza números y metas de producción industrial. Para cada línea/turno calcula el OEE clásico (Overall Equipment Effectiveness) a partir de minutos planificados, paradas, ritmo ideal, producido y piezas buenas: disponibilidad, rendimiento (limitado al 100%, con valor bruto guardado), calidad y el producto de los tres, además de cumplimiento de la meta, desperdicio, banda de estado (clase mundial ≥ 85%, bueno ≥ 65%, regular ≥ 45%, crítico por debajo), factor cuello de botella y acciones sugeridas. Las líneas/turnos se ordenan por OEE con totales de la planta.

- Medidor OEE grande + medidores de disponibilidad/rendimiento/calidad de la línea/turno seleccionada
- Tarjetas de producido vs meta, desperdicio y paradas; haz clic en una tarjeta de línea/turno para inspeccionarla
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1227](assets/print.png)

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externos)

```bash
./bin/ara1227 demo
./bin/ara1227 panel exemplo/linhas.json
./bin/ara1227 grafico assets/grafico.svg
./bin/ara1227 serve   # http://127.0.0.1:12270
make check
```

## Demo determinista

```text
ARA 1227 — Industrial Production Panel (demo, 2026-12-17)
- Line B   Morning    OEE  92.1% world_class A 96.2% P 96.7% Q 99.0% produced 4020/4100 (98.0%) scrap 40 downtime 18min bottleneck availability -> cut_changeover, plan_maintenance, log_stops
- Line A   Morning    OEE  89.3% world_class A 94.2% P 96.8% Q 98.0% produced 5250/5400 (97.2%) scrap 105 downtime 28min bottleneck availability -> cut_changeover, plan_maintenance, log_stops
- Packing  Morning    OEE  79.8% good        A 91.2% P 90.2% Q 97.0% produced 7900/8500 (92.9%) scrap 237 downtime 42min bottleneck performance -> check_speed_losses, feed_material, train_operators
- Line A   Afternoon  OEE  74.7% good        A 86.7% P 89.7% Q 96.0% produced 4480/5400 (83.0%) scrap 179 downtime 64min bottleneck availability -> cut_changeover, plan_maintenance, log_stops
- Line C   Night      OEE  50.7% fair        A 77.4% P 72.0% Q 91.0% produced 3510/5600 (62.7%) scrap 316 downtime 95min bottleneck performance -> check_speed_losses, feed_material, train_operators
5 lines/shifts · mean OEE 77.3% · produced 25160/29000 (86.8%) · scrap 877 · downtime 247min · best Line B · Morning · worst Line C · Night
```

## Ejemplo de entrada

Mira [`exemplo/linhas.json`](exemplo/linhas.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Cada ítem: `line`, `shift`, `planned_minutes`, `downtime_minutes`, `ideal_rate` (unidades/minuto), `produced`, `good`, `target`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1227","porta":12270}` |
| GET | `/api/demo` | panel de la demo determinista |
| POST | `/api/panel` | panel para `{"lines":[...]}` |

El servidor escucha solo en `127.0.0.1:12270`.

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

Las pruebas cubren la fórmula del OEE, el tope del rendimiento, estado/cuello de botella, errores de validación, el archivo de ejemplo, el determinismo del gráfico y la página/READMEs trilingües (claves EN/PT/ES equivalentes).

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus números de producción nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

El OEE aquí sigue la fórmula clásica disponibilidad × rendimiento × calidad a partir de los números que aportas (rendimiento limitado al 100%). No se conecta a máquinas, PLC ni sistemas MES, no recopila datos automáticamente y no sustituye el criterio de ingeniería de producción ni los indicadores oficiales de tu planta.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
