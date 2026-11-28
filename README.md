# niri-status

Linha de status para o [niri](https://github.com/niri-wm/niri): mostra o workspace em foco, o título da janela ativa e a bateria.

```sh
niri-status --uma-vez    # imprime uma linha e sai (útil para barras que chamam o comando)
niri-status              # atualiza a cada 2 segundos no terminal
```

Os dados vêm de `niri msg --json workspaces` e `niri msg --json focused-window`, e da bateria em `/sys/class/power_supply`. Fora do niri, a linha mostra `niri: sem dados`.

Testes: `cargo test`.
