# Compilar a partir do código-fonte

A maioria das pessoas não precisa desta página: a [página de download](install.md) tem um jogo pronto para Windows, Mac
e Linux. Os scripts e suas opções são descritos por completo em
[`build/README.md`](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/build/README.md).

Você compila o branch `release`, que contém o último commit que passou na verificação completa no Linux, Windows e macOS.

## Usando os scripts de instalação (recomendado)

Os scripts em `build/` verificam cada dependência necessária antes de compilar e instalar o `oxysol` em `~/.cargo/bin`
(`%USERPROFILE%\.cargo\bin` no Windows):

- `--check` — verifica todas as dependências, imprime cada parte ausente com seu comando de instalação e termina com código `1` se faltar algo.
- `--list` — lista todas as dependências ausentes e o comando de instalação para o seu sistema.
- `--install` — pergunta antes de instalar as dependências ausentes pelo seu gerenciador de pacotes, verifica de novo,
  e compila somente se a segunda verificação passar.
- `--no-audio` — pula no Linux a verificação de ALSA/`pkg-config` e compila com `--no-default-features`.

Sem uma flag de modo, um terminal interativo pergunta qual modo usar; uma execução não interativa se comporta como
`--list`.

**Linux e macOS** (`--check` e `--list` verificados no CI; `--install` ainda não verificado):

```sh
curl -fsSL https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.sh | sh -s -- --list
```

**Windows (PowerShell)** (`--check` e `--list` verificados no Windows; `--install` ainda não verificado):

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/beoArcha/oXyFlow.Solitaire/release/build/install.ps1))) --list
```

Troque `--list` por `--install` para instalar as dependências ausentes e compilar.

## Passos manuais

**É preciso ter Rust.** Instale com [rustup](https://rustup.rs). A toolchain exata está fixada em
`rust-toolchain.toml`; o rustup a detecta sozinho e a instala no primeiro build, então você não precisa de outra
configuração. O build também compila um pouco de código C (SQLite), então você precisa de uma toolchain de C:

- **Windows:** as Build Tools do Visual Studio (ou o Visual Studio) com a carga de trabalho "Desktop development with
  C++". O rustup oferece instalá-las.
- **macOS:** as ferramentas de linha de comando do Xcode: `xcode-select --install`.
- **Linux:** um compilador C (`gcc` ou `cc`), `curl` e `tar`. Para ter som, também `pkg-config` e os cabeçalhos do
  ALSA, por exemplo `sudo apt install build-essential pkg-config libasound2-dev` no Debian e no Ubuntu. Sem eles,
  compile com `cargo build --release --no-default-features`, que deixa o som de fora.

O primeiro build leva alguns minutos.

## Windows (PowerShell)

Verificado no Windows 10 em 19/11/2026.

```powershell
curl.exe -L -o oxysol-source.zip https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.zip
Expand-Archive oxysol-source.zip -DestinationPath oxysol-source
cd oxysol-source\oXyFlow.Solitaire-release
cargo build --release
.\target\release\oxysol.exe
```

## Linux

Ainda não verificado: os comandos estão escritos, não executados.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## macOS

Ainda não verificado: os comandos estão escritos, não executados.

```sh
curl -L -o oxysol-source.tar.gz https://github.com/beoArcha/oXyFlow.Solitaire/archive/refs/heads/release.tar.gz
tar -xzf oxysol-source.tar.gz
cd oXyFlow.Solitaire-release
cargo build --release
./target/release/oxysol
```

## Onde o programa fica

O build grava o programa em `target/release/oxysol` (`target\release\oxysol.exe` no Windows) dentro da pasta
descompactada. Execute-o de lá, ou copie para uma pasta no seu `PATH`.

## Alternativa: cargo install

Se você preferir, o cargo pode baixar, compilar e instalar o programa em um só passo. Os requisitos são os mesmos de cima.

```sh
cargo install --git https://github.com/beoArcha/oXyFlow.Solitaire --branch release --locked oxysol
```

Isso coloca o `oxysol` na pasta `bin` do cargo (`~/.cargo/bin`, ou `%USERPROFILE%\.cargo\bin` no Windows), que o
rustup adiciona ao seu `PATH`. Depois execute `oxysol`. Verificado no Windows 10 em 19/11/2026; no Linux e no macOS
ainda não verificado.

Para atualizar, repita os passos: o download sempre traz o branch `release` mais recente.
