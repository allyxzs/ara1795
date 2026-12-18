# ARA 1795 — Playbook de Ultimate Frisbee

[English](README.md) · Português · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Cortes, stacks e lançamentos que aguentam o vento.**

## O que faz

Avalia jogadas por taxa de conclusão, distância de ganho, vento e dificuldade, para a chamada combinar com as condições do campo hoje.

Input JSON: `{"items":[{"name":"...", `success`, `distance_m`, `wind_kmh`, `difficulty`}]}` — see `exemplo/exemplo.json`.
Interface: frisbee flight arc, dark premium dashboard, accent `#34d399`. Trilingual EN/PT/ES
(selector + saved preference, English by default).

## Resultado da demo (dados fixos offline, 2026-12-18)

| Item | Nota | Veredito |
|---|---:|---|
| Vertical stack strike | 67.48 | Solid option |
| Horizontal flow reset | 65.13 | Solid option |
| Huck to the end zone | 58.02 | Solid option |
| Break-side flick | 51.78 | Solid option |

Average **60.60** · best **Vertical stack strike** · totals `{"success": 2.86, "distance_m": 79.0, "wind_kmh": 52.0, "difficulty": 21.0}`

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Como rodar

```sh
make check
./bin/ara1795 demo
./bin/ara1795 playbook exemplo/exemplo.json
./bin/ara1795 grafico assets/grafico.svg
./bin/ara1795 serve   # http://127.0.0.1:17950
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1795","porta":17950}`
- `GET /api/demo`
- `POST /api/playbook` with the JSON above

## Testes

`make check` — unit/integration tests (including EN/PT/ES dictionary parity and the
three READMEs), deterministic `grafico.svg` diff, demo and the example command.

## Privacidade

Local-first: binds only `127.0.0.1:17950`, standard library only, zero
dependencies, no CDN, no telemetry, no external network.

## Limites honestos

Estimates from your own logged rates, not a guarantee: spirit of the game and player safety come first; stop play for lightning or injury.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE).
