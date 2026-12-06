# TSP

Visualizador interativo do problema do caixeiro-viajante.

## Como rodar

É preciso ter o Nix instalado, com `nixpkgs` disponível, e uma sessão gráfica. O `nix-shell` baixa as dependências declaradas em `shell.nix`, incluindo Rust, Cargo e as bibliotecas gráficas e de áudio. Na primeira execução, o Cargo baixa as crates do projeto dentro desse ambiente e compila o executável.

Execute o comando na raiz do repositório.

```sh
nix-shell --run 'cargo run --locked --release'
```

O TSP abre em uma janela própria, em tela cheia. Escolha uma instância no menu, informe quantas tours gerar e clique em **Gerar**. Use `Esc` para voltar ao menu e `Q` para fechar o programa.
