# ARA 1731 — Quadro Tático de Futsal

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1731 logo">

> Cinco jogadores, uma quadra pequena — cada seta conquista seu espaço.

## O que faz

Rotações, pressão e jogadas ensaiadas para a quadra pequena — local e privado. Calcula: cobertura da quadra, carga da pressão, risco de faltas, ritmo de rotação — mais um índice geral, uma recomendação e um cardápio de jogadas/notas.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo (offline, determinística)

```console
$ ./bin/ara1731 demo
Quadro Tático de Futsal
Cobertura da quadra: 84
Carga da pressão: 65
Risco de faltas: 50%
Ritmo de rotação: 62
Índice: 70.2/100
Recomendação: Quadro equilibrado — afie a corrida no segundo poste
```

## Como rodar

```console
./bin/ara1731 serve        # http://127.0.0.1:17310
./bin/ara1731 board exemplo/futsal.json
./bin/ara1731 grafico assets/grafico.svg
./bin/ara1731 demo --lang pt
make check
```

Só local: o servidor escuta em `127.0.0.1:17310`. Sem chamadas de rede, sem telemetria, sem dependências — só a biblioteca padrão de Rust. A interface web é totalmente trilíngue (seletor EN/PT/ES, preferência salva no navegador, inglês por padrão).

## API

`GET /api/health` → `{"ok":true,"agente":"ara1731","porta":17310}` · `GET /api/demo` · `POST /api/board` com o JSON de exemplo.

## Testes

`make check` roda a suíte de testes (incluindo cobertura trilíngue de UI/README), regenera o gráfico e compara byte a byte, e executa a demo mais o comando principal no exemplo incluído.

## Privacidade

Tudo roda na sua máquina. Seus dados nunca saem de `127.0.0.1`; a única preferência guardada é o idioma da interface no localStorage.

## Limites honestos

Sistema: 1 = 3-1 com pivô, 2 = 4-0 girando, 3 = 2-2. Os índices são heurísticas de treino, não garantia — observe o jogo real. Os dados da demo são fictícios e fixos (data de referência 2026-12-18); os índices são heurísticas transparentes a partir dos dados que você digita, não medições de atletas ou times reais.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
