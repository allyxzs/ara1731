# ARA 1731 — Tablero Táctico de Futsal

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1731 logo">

> Cinco jugadores, una cancha pequeña — cada flecha gana su espacio.

## Qué hace

Rotaciones, presión y jugadas ensayadas para la cancha pequeña — local y privado. Calcula: cobertura de la cancha, carga de presión, riesgo de faltas, ritmo de rotación — más un índice general, una recomendación y un menú de jugadas/notas.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (sin conexión, determinista)

```console
$ ./bin/ara1731 demo
Tablero Táctico de Futsal
Cobertura de la cancha: 84
Carga de presión: 65
Riesgo de faltas: 50%
Ritmo de rotación: 62
Índice: 70.2/100
Recomendación: Tablero equilibrado — afina la llegada al segundo palo
```

## Cómo ejecutarlo

```console
./bin/ara1731 serve        # http://127.0.0.1:17310
./bin/ara1731 board exemplo/futsal.json
./bin/ara1731 grafico assets/grafico.svg
./bin/ara1731 demo --lang es
make check
```

Solo local: el servidor escucha en `127.0.0.1:17310`. Sin llamadas de red, sin telemetría, sin dependencias — solo la biblioteca estándar de Rust. La interfaz web es totalmente trilingüe (selector EN/PT/ES, preferencia guardada en el navegador, inglés por defecto).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1731","porta":17310}` · `GET /api/demo` · `POST /api/board` con el JSON de ejemplo.

## Pruebas

`make check` ejecuta la suite de pruebas (incluida la cobertura trilingüe de UI/README), regenera el gráfico y lo compara byte a byte, y ejecuta la demo más el comando principal con el ejemplo incluido.

## Privacidad

Todo corre en tu máquina. Tus datos nunca salen de `127.0.0.1`; la única preferencia guardada es el idioma de la interfaz en localStorage.

## Límites honestos

Sistema: 1 = 3-1 con pívot, 2 = 4-0 rotando, 3 = 2-2. Los índices son heurísticas de entrenamiento, no una garantía — mira el partido real. Los datos de la demo son ficticios y fijos (fecha de referencia 2026-12-18); los índices son heurísticas transparentes a partir de los datos que escribes, no mediciones de atletas o equipos reales.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
