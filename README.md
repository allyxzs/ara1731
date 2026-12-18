# ARA 1731 — Futsal Tactics Board

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1731 logo">

> Five players, one small court — every arrow earns its space.

## What it does

Rotations, pressing and set pieces for the small court — local and private. It computes: court coverage, pressing load, foul risk, rotation tempo — plus an overall score, a recommendation and a menu of plays/notes.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, deterministic)

```console
$ ./bin/ara1731 demo
Futsal Tactics Board
Court coverage: 84
Pressing load: 65
Foul risk: 50%
Rotation tempo: 62
Score: 70.2/100
Recommendation: Balanced board — sharpen the far-post run
```

## Run it

```console
./bin/ara1731 serve        # http://127.0.0.1:17310
./bin/ara1731 board exemplo/futsal.json
./bin/ara1731 grafico assets/grafico.svg
./bin/ara1731 demo --lang en
make check
```

Local only: the server binds to `127.0.0.1:17310`. No network calls, no telemetry, no dependencies — Rust standard library only. The web UI is fully trilingual (EN/PT/ES selector, preference saved in your browser, English by default).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1731","porta":17310}` · `GET /api/demo` · `POST /api/board` with the example JSON.

## Tests

`make check` runs the test suite (including trilingual UI/README coverage), regenerates the chart and diffs it byte-for-byte, and runs the demo plus the main command on the bundled example.

## Privacy

Everything runs on your machine. Your data never leaves `127.0.0.1`; the only stored preference is the UI language in localStorage.

## Honest limits

System: 1 = 3-1 with pivot, 2 = 4-0 rotating, 3 = 2-2. Scores are coaching heuristics, not a guarantee — watch the actual game. Demo data is fictional and fixed (reference date 2026-12-18); scores are transparent heuristics from the inputs you type, not measurements of real athletes or teams.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
