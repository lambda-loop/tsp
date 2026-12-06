# TSP

## Rodar no navegador

Use Python 3 e um toolchain Rust com o alvo `wasm32-unknown-unknown`. Se você usa `rustup`, instale o alvo uma vez com `rustup target add wasm32-unknown-unknown`.

Execute na raiz do repositório.

```sh
python3 scripts/build-web.py
python3 -m http.server --bind 127.0.0.1 --directory target/web 8000
```

Abra [localhost:8000](http://localhost:8000) em um navegador com WebAssembly e WebGL. A pasta `target/web` contém todos os arquivos para publicação em um servidor estático que sirva `.wasm` com o tipo `application/wasm`.

O workflow de GitHub Pages compila e publica os arquivos a cada push em `main`. Para ativá-lo no GitHub, selecione **GitHub Actions** como fonte em **Settings → Pages**. [Configuração do GitHub Pages](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site#publishing-with-a-custom-github-actions-workflow)
